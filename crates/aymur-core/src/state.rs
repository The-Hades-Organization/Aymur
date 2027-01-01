use crate::{
    Result,
    lang::Words,
    memory::{ACTIVE, LIGHTS, Memory, PROFILES, RATES, buttons, check, cut, dpi_of, level_address, macros},
    ops::{Light, Mode},
    words,
};

/// A mouse as the screen shows it. Profiles and levels count from 0.
#[derive(Debug, Clone, PartialEq)]
pub struct State {
    pub active: Option<u8>,
    /// Why nothing can be written.
    pub problem: Option<Words>,
    pub profiles: Vec<Profile>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Profile {
    pub levels: [Level; 5],
    /// The level in use.
    pub level: Option<u8>,
    pub light: Light,
    pub speed: u8,
    /// In hertz.
    pub rate: Option<u16>,
    pub buttons: [Words; 9],
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Level {
    pub on: bool,
    pub dpi: u32,
    /// Whether `dpi` is one of the values offered. If not, it is an estimate.
    pub exact: bool,
}

impl State {
    pub fn read(memory: &Memory) -> Result<Self> {
        let [active] = cut(memory, ACTIVE)?;
        let profiles = (0..5)
            .map(|profile| Profile::read(memory, profile))
            .collect::<Result<_>>()?;
        Ok(Self {
            active: (active < 5).then_some(active),
            problem: check(memory).err().map(|e| e.words()),
            profiles,
        })
    }
}

impl Profile {
    fn read(memory: &Memory, profile: usize) -> Result<Self> {
        let mut levels = [Level {
            on: false,
            dpi: 0,
            exact: false,
        }; 5];
        for (number, level) in (0..).zip(&mut levels) {
            let [on, low, high] = cut(memory, level_address(profile, number))?;
            let (dpi, exact) = dpi_of([low, high]);
            *level = Level {
                on: on == 1,
                dpi,
                exact,
            };
        }
        let [level] = cut(memory, PROFILES[profile])?;
        let [red, green, blue, first, speed, second, brightness] = cut(memory, LIGHTS[profile])?;
        let [rate] = cut(memory, RATES[profile])?;
        let mut names = <[Words; 9]>::default();
        for (name, address) in names.iter_mut().zip(buttons(profile)) {
            *name = button_name(cut(memory, address)?);
        }
        Ok(Self {
            levels,
            level: (level < 5).then_some(level),
            light: Light {
                color: [red, green, blue],
                brightness: Some(brightness),
                mode: Mode::from_code([first, second]),
            },
            speed,
            rate: [1, 2, 4, 8].contains(&rate).then(|| 1000 / u16::from(rate)),
            buttons: names,
        })
    }
}

fn button_name(code: [u8; 4]) -> Words {
    match code {
        [0, 0, 0, 0] => words!("No action", "Nenhuma ação"),
        [0x81, 0, 0, 0] => words!("Left click", "Clique esquerdo"),
        [0x82, 0, 0, 0] => words!("Right click", "Clique direito"),
        [0x83, 0, 0, 0] => words!("Middle click", "Clique do meio"),
        [0x84, 0, 0, 0] => words!("Back", "Voltar"),
        [0x85, 0, 0, 0] => words!("Forward", "Avançar"),
        [0x88, 0, 0, 0] => words!("Change DPI", "Trocar DPI"),
        [0x89, 0, 0, 0] => words!("Lower DPI", "Diminuir DPI"),
        [0x8a, 0, 0, 0] => words!("Raise DPI", "Aumentar DPI"),
        [0x8b, 0, 0, 0] => words!("Scroll up", "Rolar para cima"),
        [0x8c, 0, 0, 0] => words!("Scroll down", "Rolar para baixo"),
        [0x8d, 0, 0, 0] => words!("Change profile", "Trocar perfil"),
        [0x9b, 4, 0, 0] => words!("Change light", "Trocar luz"),
        [a, b, c, d] => words!(
            "Unknown ({a:02x}{b:02x}{c:02x}{d:02x})",
            "Desconhecido ({a:02x}{b:02x}{c:02x}{d:02x})"
        ),
    }
}

/// What lives at an address, in words.
pub fn place(address: u16) -> Words {
    let within = |start: u16, size: u16| (start..start + size).contains(&address);
    if address == ACTIVE {
        return words!("active profile", "perfil ativo");
    }
    for profile in 0..5 {
        let name = profile + 1;
        if within(RATES[profile], 1) {
            return words!("polling rate of profile {name}", "taxa de envio do perfil {name}");
        }
        if within(LIGHTS[profile], 7) {
            return words!("light of profile {name}", "luz do perfil {name}");
        }
        if within(PROFILES[profile], 2) {
            return words!("level in use of profile {name}", "nível em uso do perfil {name}");
        }
        if let Some(level) = (0..5).find(|level| within(level_address(profile, *level), 6)) {
            let level = level + 1;
            return words!(
                "DPI of profile {name}, level {level}",
                "DPI do perfil {name}, nível {level}"
            );
        }
        if buttons(profile).into_iter().any(|button| within(button, 4)) {
            return words!("buttons of profile {name}", "botões do perfil {name}");
        }
    }
    if macros().into_iter().any(|(_, start, size)| within(start, size.into())) {
        return Words::same("macros");
    }
    Words::same(format!("{address:#06x}"))
}
