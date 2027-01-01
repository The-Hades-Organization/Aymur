//! The choices the screen offers. The screen asks, and shows the answer.

use crate::{
    ops::{Difference, Light, Mode},
    state::{Level, place},
};

/// Every DPI that can be written.
pub fn dpis() -> impl DoubleEndedIterator<Item = u16> {
    (100..=4300).step_by(100).chain([7200])
}

pub fn step(dpi: u32, up: bool) -> u16 {
    if up {
        dpis().find(|next| u32::from(*next) > dpi).unwrap_or(7200)
    } else {
        dpis().rfind(|next| u32::from(*next) < dpi).unwrap_or(100)
    }
}

/// The ruler counts in hundreds, from 1 to 43. 7200 stands apart, at 45.
pub const RULER: (f64, f64) = (1.0, 45.0);

pub fn to_ruler(dpi: u32) -> f64 {
    if dpi > 4300 {
        RULER.1
    } else {
        (f64::from(dpi) / 100.0).max(RULER.0)
    }
}

/// `now` says which way to cross the gap before 7200.
pub fn from_ruler(at: f64, now: u32) -> u16 {
    let last = if now > 4300 { 44.5 } else { 43.5 };
    if at >= last {
        7200
    } else {
        at.round().clamp(1.0, 43.0) as u16 * 100
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum LightEdit {
    Color([u8; 3]),
    Brightness(u8),
    Mode(Mode),
}

impl Mode {
    pub const ALL: [Self; 5] = [Self::Fixed, Self::Breathing, Self::Rainbow, Self::Wave, Self::Off];

    /// The others ignore the chosen color.
    pub fn uses_color(self) -> bool {
        matches!(self, Self::Fixed | Self::Breathing)
    }
}

/// The light to write after one more choice, `None` if it is what the mouse has.
pub fn change_light(stored: &Light, pending: Option<&Light>, edit: LightEdit) -> Option<Light> {
    let mut light = *pending.unwrap_or(stored);
    match edit {
        LightEdit::Color(color) => {
            light.color = color;
            light.mode = light.mode.filter(|mode| mode.uses_color());
        }
        LightEdit::Brightness(brightness) => light.brightness = Some(brightness),
        LightEdit::Mode(mode) => {
            light.mode = Some(mode);
            if !mode.uses_color() {
                light.color = stored.color;
            }
        }
    }
    light.mode = light.mode.or(Some(Mode::Fixed));
    light.brightness = light.brightness.filter(|b| (1..=3).contains(b)).or(Some(3));
    (light != *stored).then_some(light)
}

pub fn parse_color(text: &str) -> Option<[u8; 3]> {
    let text = text.trim().trim_start_matches('#');
    if text.len() != 6 || !text.bytes().all(|b| b.is_ascii_hexdigit()) {
        return None;
    }
    let [_, red, green, blue] = u32::from_str_radix(text, 16).ok()?.to_be_bytes();
    Some([red, green, blue])
}

pub fn hex([red, green, blue]: [u8; 3]) -> String {
    format!("{red:02x}{green:02x}{blue:02x}")
}

pub fn level_text(level: &Level) -> String {
    format!("{}{}", if level.exact { "" } else { "~" }, level.dpi)
}

pub fn mode_name(mode: Option<Mode>) -> &'static str {
    match mode {
        Some(Mode::Fixed) => "Fixo",
        Some(Mode::Breathing) => "Respirando",
        Some(Mode::Rainbow) => "Arco-íris",
        Some(Mode::Wave) => "Onda",
        Some(Mode::Off) => "Desligado",
        None => "Desconhecido",
    }
}

pub fn light_text(light: &Light) -> String {
    match light.mode {
        Some(Mode::Fixed) => format!("{} fixa", hex(light.color)),
        Some(Mode::Breathing) => format!("{} respirando", hex(light.color)),
        Some(Mode::Rainbow) => "arco-íris".into(),
        Some(Mode::Wave) => "onda".into(),
        Some(Mode::Off) => "desligada".into(),
        None => "modo desconhecido".into(),
    }
}

/// `2027-01-01T19:17:41` as people here write it.
pub fn when_text(when: &str) -> String {
    let parts: Vec<&str> = when.split(['-', 'T', ':']).collect();
    match parts.as_slice() {
        [year, month, day, hour, minute, _] => format!("{day}/{month}/{year}, {hour}:{minute}"),
        _ => when.into(),
    }
}

pub fn kind_text(kind: &str) -> &str {
    match kind {
        "antes-set" => "antes de gravar",
        "antes-restore" => "antes de restaurar",
        "depois" => "depois de gravar",
        other => other,
    }
}

/// Which settings differ, without repeating a name.
pub fn differences_text(differences: &[Difference]) -> String {
    let mut names: Vec<String> = vec![];
    for name in differences.iter().map(|difference| place(difference.address)) {
        if !names.contains(&name) {
            names.push(name);
        }
    }
    names.join("; ")
}
