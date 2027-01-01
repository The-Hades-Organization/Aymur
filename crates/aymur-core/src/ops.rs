use crate::{
    Error, Result,
    backup::Store,
    device::{Session, Transport, with_session},
    memory::{self, ACTIVE, Area, LIGHTS, Memory, PROFILES, addresses, buttons, check, cut, dpi_code, level_address},
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    Fixed,
    Breathing,
    Rainbow,
    Wave,
    Off,
}

impl Mode {
    const CODES: [(Self, [u8; 2]); 5] = [
        (Self::Fixed, [1, 2]),
        (Self::Breathing, [1, 4]),
        (Self::Rainbow, [1, 8]),
        (Self::Wave, [2, 0]),
        (Self::Off, [0, 0]),
    ];

    pub fn from_code(code: [u8; 2]) -> Option<Self> {
        Self::CODES.iter().find(|(_, c)| *c == code).map(|(mode, _)| *mode)
    }

    fn code(self) -> [u8; 2] {
        Self::CODES
            .iter()
            .find(|(mode, _)| *mode == self)
            .map_or([0, 0], |(_, code)| *code)
    }
}

#[derive(Debug)]
pub struct Written {
    pub memory: Memory,
    pub before: String,
    pub after: Option<String>,
    pub unchanged: bool,
}

#[derive(Debug)]
pub struct Restored {
    pub memory: Memory,
    pub before: Option<String>,
    pub after: Option<String>,
    pub written: usize,
    pub warnings: Vec<String>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Difference {
    pub address: u16,
    pub backup: u8,
    pub mouse: u8,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Light {
    pub color: [u8; 3],
    pub brightness: Option<u8>,
    pub mode: Option<Mode>,
}

fn read_areas(session: &mut Session<'_>, areas: &[Area]) -> Result<Memory> {
    let mut memory = Memory::new();
    for &(report, start, size) in areas {
        memory.extend((start..).zip(session.read(report, start, size)?));
    }
    Ok(memory)
}

pub fn read_state(transport: &mut dyn Transport) -> Result<Memory> {
    with_session(transport, |s| read_areas(s, &memory::settings()))
}

/// The state and its backup, only if all of it is recognized and the screen is up to date.
fn state_for_write(session: &mut Session<'_>, store: &Store, profile: u8) -> Result<(Memory, String)> {
    let before = read_areas(session, &memory::settings())?;
    check(&before)?;
    if before[&ACTIVE] != profile {
        return Err(Error::Stale);
    }
    let file = store.save("antes-set", &before, None)?;
    Ok((before, file))
}

/// Writes, reads everything again and demands that only what was asked changed.
fn write_checked(
    session: &mut Session<'_>,
    store: &Store,
    (before, file): (Memory, String),
    writes: &[(u16, Vec<u8>)],
    commit: u8,
) -> Result<Written> {
    let partial = |message: String| Error::Partial {
        message,
        backup: Some(file.clone()),
    };
    let mut wanted = before.clone();
    wanted.extend(
        writes
            .iter()
            .flat_map(|(start, data)| (*start..).zip(data.iter().copied())),
    );
    let mut write = || {
        for (start, data) in writes {
            session.write(*start, data)?;
        }
        session.commit(commit)?;
        read_areas(session, &memory::settings())
    };
    let after = write().map_err(|e| partial(format!("A gravação pode ter parado no meio. {e}")))?;
    if let Some((address, _)) = after.iter().find(|(a, v)| wanted[*a] != **v) {
        let asked = writes
            .iter()
            .any(|(start, data)| (*start..).take(data.len()).any(|a| a == *address));
        return Err(partial(match asked {
            true => format!("O mouse não ficou como pedido ({address:#06x})"),
            false => format!("O pedido foi gravado, mas outra configuração mudou ({address:#06x})"),
        }));
    }
    let saved = store.save("depois", &after, None).ok();
    Ok(Written {
        unchanged: wanted == before,
        memory: after,
        before: file,
        after: saved,
    })
}

/// Checks the request without opening the mouse, and answers the code of the DPI.
pub fn check_dpi(profile: u8, level: u8, dpi: u16) -> Result<[u8; 2]> {
    if profile > 4 || level > 4 {
        return Err(Error::Refused("Perfil ou nível inexistente".into()));
    }
    dpi_code(dpi).ok_or_else(|| Error::Refused("DPI inválido: use 100 a 4300, ou 7200".into()))
}

/// `profile` and `level` from 0. `profile` is the one the screen shows as active.
pub fn set_dpi(transport: &mut dyn Transport, store: &Store, profile: u8, level: u8, dpi: u16) -> Result<Written> {
    let code = check_dpi(profile, level, dpi)?;
    with_session(transport, |s| {
        let state = state_for_write(s, store, profile)?;
        let start = level_address(profile.into(), level.into());
        // X and Y always the same: an axis at zero stops the movement.
        let data = vec![state.0[&start], code[0], code[1], code[0], code[1]];
        write_checked(s, store, state, &[(start, data)], 0x10)
    })
}

pub fn set_light(transport: &mut dyn Transport, store: &Store, profile: u8, light: &Light) -> Result<Written> {
    if profile > 4 || light.brightness.is_some_and(|b| !(1..=3).contains(&b)) {
        return Err(Error::Refused("Perfil inexistente ou brilho fora de 1 a 3".into()));
    }
    with_session(transport, |s| {
        let state = state_for_write(s, store, profile)?;
        let start = LIGHTS[usize::from(profile)];
        let [first, speed, second] = cut(&state.0, start + 3)?;
        let [first, second] = light.mode.map_or([first, second], Mode::code);
        let [red, green, blue] = light.color;
        let mut writes = vec![(start, vec![red, green, blue, first, speed, second])];
        writes.extend(light.brightness.map(|b| (start + 6, vec![b])));
        write_checked(s, store, state, &writes, 4)
    })
}

/// The file and, if it cannot be restored, why.
pub fn full_backup(transport: &mut dyn Transport, store: &Store) -> Result<(String, Option<String>)> {
    with_session(transport, |s| {
        let mut state = read_areas(s, &memory::settings())?;
        let unstable = read_areas(s, &memory::settings())? != state;
        let mut read_macros = || read_areas(s, &memory::macros());
        if let (Ok(one), Ok(two)) = (read_macros(), read_macros())
            && one == two
        {
            state.extend(one);
        }
        let problem = if unstable {
            Some("Duas leituras seguidas deram valores diferentes".to_owned())
        } else {
            check(&state).err().map(|e| e.to_string())
        };
        Ok((store.save("completo", &state, problem.clone())?, problem))
    })
}

pub fn compare(transport: &mut dyn Transport, store: &Store, file: &str) -> Result<Vec<Difference>> {
    let wanted = store.load(file)?.memory;
    let mut areas = memory::settings();
    areas.extend(
        memory::macros()
            .into_iter()
            .filter(|area| addresses(&[*area]).all(|a| wanted.contains_key(&a))),
    );
    let now = with_session(transport, |s| read_areas(s, &areas))?;
    let differs = |(address, mouse): (&u16, &u8)| {
        let (address, mouse, backup) = (*address, *mouse, *wanted.get(address)?);
        (backup != mouse).then_some(Difference { address, backup, mouse })
    };
    Ok(now.iter().filter_map(differs).collect())
}

/// Spans (address and size) and the commits that come after them.
type Group = (Vec<(u16, u16)>, &'static [u8]);

/// What is written, and the commits of each group, in the order of the original software.
fn restore_groups() -> [Group; 4] {
    let mut general = vec![(0x32, 6), (0x38, 4)];
    general.extend(LIGHTS.iter().flat_map(|a| [(*a, 6), (a + 6, 1)]));
    general.extend(PROFILES.map(|a| (a, 2)));
    let levels = (0..5)
        .flat_map(|level| (0..5).map(move |profile| (level_address(profile, level), 5)))
        .collect();
    let keys = (0..5).flat_map(buttons).map(|a| (a, 4)).collect();
    [
        (general, &[2, 0x10]),
        (levels, &[0x10]),
        (vec![(ACTIVE, 2)], &[1]),
        (keys, &[4, 1, 2, 8]),
    ]
}

pub fn restore(transport: &mut dyn Transport, store: &Store, file: &str) -> Result<Restored> {
    let backup = store.load(file)?;
    if !backup.restorable {
        let why = backup
            .problem
            .unwrap_or_else(|| "não está marcado como restaurável".into());
        return Err(Error::Refused(format!("Este backup não pode ser restaurado: {why}")));
    }
    let wanted = backup.memory;
    check(&wanted)?;
    with_session(transport, |s| {
        // The state is kept as it is: a mouse in a bad state is the reason to restore.
        let (mut now, mut warnings) = (Memory::new(), vec![]);
        for area in memory::settings() {
            match read_areas(s, &[area]) {
                Ok(part) => now.extend(part),
                Err(e) => warnings.push(format!("Não consegui ler {:#06x} antes de restaurar: {e}", area.1)),
            }
        }
        let before = store.save("antes-restore", &now, None).ok();
        if before.is_none() {
            warnings.push("Não consegui salvar o estado anterior".into());
        }
        let partial = |why: String| Error::Partial {
            message: format!("A restauração não terminou. {why}"),
            backup: Some(file.to_owned()),
        };
        let mut count = 0;
        let mut targets = vec![];
        let mut write = || {
            for (spans, commits) in restore_groups() {
                for (start, size) in spans {
                    let known: Vec<u16> = (start..start + size).filter(|a| wanted.contains_key(a)).collect();
                    if known.iter().any(|a| now.get(a) != wanted.get(a)) {
                        // The bytes that are not read are zero in the original software too.
                        let data: Vec<u8> = (start..start + size)
                            .map(|a| wanted.get(&a).copied().unwrap_or(0))
                            .collect();
                        s.write(start, &data)?;
                        count += 1;
                    }
                    targets.extend(known);
                }
                // Always commits: an earlier restore may have stopped before this.
                for code in commits {
                    s.commit(*code)?;
                }
            }
            read_areas(s, &memory::settings())
        };
        let after = write().map_err(|e| partial(e.to_string()))?;
        if let Some(address) = targets.iter().find(|a| after.get(a) != wanted.get(a)) {
            return Err(partial(format!(
                "O endereço {address:#06x} não voltou ao valor do backup"
            )));
        }
        let saved = store.save("depois", &after, None).ok();
        Ok(Restored {
            memory: after,
            before,
            after: saved,
            written: count,
            warnings,
        })
    })
}
