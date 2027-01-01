use std::collections::BTreeMap;

use crate::{Error, Result, lang::Words, words};

pub type Memory = BTreeMap<u16, u8>;

/// What is read at once: report, address and size.
pub type Area = (u8, u16, u8);

pub const ACTIVE: u16 = 0x2c;
/// A profile: level in use, zero, and five levels of `[on, X, X, Y, Y, spare]`.
pub const PROFILES: [u16; 5] = [0x42, 0x102, 0x1b2, 0x262, 0x312];
/// Red, green, blue, mode, speed, mode, brightness.
pub const LIGHTS: [u16; 5] = [0x449, 0x451, 0x459, 0x461, 0x469];
pub const RATES: [u16; 5] = [0x32, 0x34, 0x36, 0x38, 0x3a];
const BUTTON_BASES: [u16; 5] = [0x82, 0x142, 0x1f2, 0x2a2, 0x352];
const BUTTON_OFFSETS: [u16; 9] = [0, 4, 8, 12, 16, 20, 28, 40, 44];
const LEFT_CLICK: [u8; 4] = [0x81, 0, 0, 0];
const PROFILE_SIZE: u8 = 0x20;

pub fn buttons(profile: usize) -> [u16; 9] {
    BUTTON_OFFSETS.map(|offset| BUTTON_BASES[profile] + offset)
}

pub fn level_address(profile: usize, level: u16) -> u16 {
    PROFILES[profile] + 2 + 6 * level
}

/// All that is understood of the mouse.
pub fn settings() -> Vec<Area> {
    let mut areas = vec![(2, ACTIVE, 1), (2, 0x32, 5), (2, 0x38, 3)];
    areas.extend(LIGHTS.map(|a| (2, a, 7)));
    areas.extend(PROFILES.map(|a| (3, a, PROFILE_SIZE)));
    areas.extend((0..5).flat_map(buttons).map(|a| (2, a, 4)));
    areas
}

/// Macros: only kept, never written.
pub fn macros() -> Vec<Area> {
    (0..80).map(|i| (3, 0x478 + 50 * i, 50)).collect()
}

pub fn addresses(areas: &[Area]) -> impl Iterator<Item = u16> + '_ {
    areas
        .iter()
        .flat_map(|&(_, start, size)| start..start + u16::from(size))
}

pub fn cut<const N: usize>(memory: &Memory, start: u16) -> Result<[u8; N]> {
    let mut out = [0; N];
    for (address, byte) in (start..).zip(&mut out) {
        *byte = *memory.get(&address).ok_or_else(|| {
            Error::Refused(words!(
                "Missing address {address:#06x}",
                "Falta o endereço {address:#06x}"
            ))
        })?;
    }
    Ok(out)
}

/// Codes of the factory settings. Elsewhere the scale is 37.5 DPI per unit.
const FACTORY: [(u16, [u8; 2]); 5] = [
    (800, [0x15, 0]),
    (1200, [0x20, 0]),
    (1600, [0x2b, 0]),
    (2400, [0x3f, 0]),
    (7200, [0x30, 2]),
];

pub fn dpi_code(dpi: u16) -> Option<[u8; 2]> {
    if let Some((_, code)) = FACTORY.iter().find(|(known, _)| *known == dpi) {
        return Some(*code);
    }
    let valid = (100..=4300).contains(&dpi) && dpi.is_multiple_of(100);
    valid.then(|| [((u32::from(dpi) * 2 + 37) / 75) as u8, 0])
}

/// The DPI, and whether it is one of the values offered (if not, it is only what the scale gives).
pub fn dpi_of(code: [u8; 2]) -> (u32, bool) {
    let known = (100..=4300)
        .step_by(100)
        .chain([7200])
        .find(|dpi| dpi_code(*dpi) == Some(code));
    match known {
        Some(dpi) => (u32::from(dpi), true),
        None => ((u32::from(code[0]) * 75 / 2) << code[1].min(8), false),
    }
}

/// The format expected of the whole mouse. Anything else blocks writing.
pub fn check(memory: &Memory) -> Result<()> {
    let refuse = |message: Words| Err(Error::Refused(message));
    let [active] = cut(memory, ACTIVE)?;
    if active > 4 {
        return refuse(words!(
            "Unexpected active profile: {active}",
            "Perfil ativo inesperado: {active}"
        ));
    }
    for (profile, base) in PROFILES.into_iter().enumerate() {
        let name = profile + 1;
        let mut on = [false; 5];
        for (level, on) in (0..).zip(&mut on) {
            let [enabled, xl, xh, yl, yh] = cut(memory, level_address(profile, level))?;
            if enabled > 1 || !(2..=0x8c).contains(&xl) || xh > 2 || (xl, xh) != (yl, yh) {
                let level = level + 1;
                return refuse(words!(
                    "Profile {name}, level {level}: unknown format",
                    "Perfil {name}, nível {level}: formato desconhecido"
                ));
            }
            *on = enabled == 1;
        }
        let [current] = cut(memory, base)?;
        if on.get(usize::from(current)) != Some(&true) {
            return refuse(words!(
                "Profile {name}: the level in use does not exist or is off",
                "Perfil {name}: o nível em uso não existe ou está desligado"
            ));
        }
        let mut left_click = false;
        for button in buttons(profile) {
            left_click |= cut(memory, button)? == LEFT_CLICK;
        }
        if !left_click {
            return refuse(words!(
                "Profile {name}: no button is the left click",
                "Perfil {name}: nenhum botão é o clique esquerdo"
            ));
        }
        cut::<7>(memory, LIGHTS[profile])?;
        let [rate] = cut(memory, RATES[profile])?;
        if ![1, 2, 4, 8].contains(&rate) {
            return refuse(words!(
                "Profile {name}: unexpected polling rate",
                "Perfil {name}: taxa de envio inesperada"
            ));
        }
    }
    Ok(())
}
