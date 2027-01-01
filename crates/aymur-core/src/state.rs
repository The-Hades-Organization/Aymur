use crate::{
    Result,
    memory::{ACTIVE, LIGHTS, Memory, PROFILES, RATES, buttons, check, cut, dpi_of, level_address, macros},
    ops::{Light, Mode},
};

/// A mouse as the screen shows it. Profiles and levels count from 0.
#[derive(Debug, Clone, PartialEq)]
pub struct State {
    pub active: Option<u8>,
    /// Why nothing can be written.
    pub problem: Option<String>,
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
    pub buttons: [String; 9],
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
            problem: check(memory).err().map(|e| e.to_string()),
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
        let mut names = [const { String::new() }; 9];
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

fn button_name(code: [u8; 4]) -> String {
    let name = match code {
        [0, 0, 0, 0] => "Nenhuma ação",
        [0x81, 0, 0, 0] => "Clique esquerdo",
        [0x82, 0, 0, 0] => "Clique direito",
        [0x83, 0, 0, 0] => "Clique do meio",
        [0x84, 0, 0, 0] => "Voltar",
        [0x85, 0, 0, 0] => "Avançar",
        [0x88, 0, 0, 0] => "Trocar DPI",
        [0x89, 0, 0, 0] => "Diminuir DPI",
        [0x8a, 0, 0, 0] => "Aumentar DPI",
        [0x8b, 0, 0, 0] => "Rolar para cima",
        [0x8c, 0, 0, 0] => "Rolar para baixo",
        [0x8d, 0, 0, 0] => "Trocar perfil",
        [0x9b, 4, 0, 0] => "Trocar luz",
        [a, b, c, d] => return format!("Desconhecido ({a:02x}{b:02x}{c:02x}{d:02x})"),
    };
    name.into()
}

/// What lives at an address, in words.
pub fn place(address: u16) -> String {
    let within = |start: u16, size: u16| (start..start + size).contains(&address);
    if address == ACTIVE {
        return "perfil ativo".into();
    }
    for profile in 0..5 {
        let name = profile + 1;
        if within(RATES[profile], 1) {
            return format!("taxa de envio do perfil {name}");
        }
        if within(LIGHTS[profile], 7) {
            return format!("luz do perfil {name}");
        }
        if within(PROFILES[profile], 2) {
            return format!("nível em uso do perfil {name}");
        }
        if let Some(level) = (0..5).find(|level| within(level_address(profile, *level), 6)) {
            return format!("DPI do perfil {name}, nível {}", level + 1);
        }
        if buttons(profile).into_iter().any(|button| within(button, 4)) {
            return format!("botões do perfil {name}");
        }
    }
    if macros().into_iter().any(|(_, start, size)| within(start, size.into())) {
        return "macros".into();
    }
    format!("{address:#06x}")
}
