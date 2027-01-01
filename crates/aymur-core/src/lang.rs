//! English and Brazilian Portuguese.
//!
//! Texts are made in both languages ([`Words`]) and the interface picks one when it draws. So the language can change at
//! any time, without reading the mouse again. What goes to files does not depend on it.

use std::{fs, io, ops::Add, path::Path};

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Lang {
    #[default]
    English,
    Portuguese,
}

impl Lang {
    pub const ALL: [Self; 2] = [Self::English, Self::Portuguese];

    /// `en`, `pt-BR` and close spellings (`pt`, `pt_BR.UTF-8`).
    pub fn from_code(code: &str) -> Option<Self> {
        let code = code.trim().to_ascii_lowercase();
        match code.split(['-', '_', '.']).next() {
            Some("en") => Some(Self::English),
            Some("pt") => Some(Self::Portuguese),
            _ => None,
        }
    }

    pub fn code(self) -> &'static str {
        match self {
            Self::English => "en",
            Self::Portuguese => "pt-BR",
        }
    }

    /// Its own name, in itself.
    pub fn name(self) -> &'static str {
        match self {
            Self::English => "English",
            Self::Portuguese => "Português",
        }
    }
}

/// What was asked for this run, then what was chosen before, then the language of the system, then English.
pub fn choose(asked: Option<&str>, saved: Option<Lang>, system: Option<&str>) -> Lang {
    asked
        .and_then(Lang::from_code)
        .or(saved)
        .or_else(|| system.and_then(Lang::from_code))
        .unwrap_or_default()
}

pub fn load(file: &Path) -> Option<Lang> {
    Lang::from_code(&fs::read_to_string(file).ok()?)
}

pub fn save(file: &Path, lang: Lang) -> io::Result<()> {
    if let Some(dir) = file.parent() {
        fs::create_dir_all(dir)?;
    }
    fs::write(file, format!("{}\n", lang.code()))
}

/// The same text in each language. Made by [`words!`](crate::words) and joined with `+`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Words {
    pub en: String,
    pub pt: String,
}

impl Words {
    /// What reads the same in any language.
    pub fn same(text: impl Into<String>) -> Self {
        let text = text.into();
        Self {
            en: text.clone(),
            pt: text,
        }
    }

    pub fn get(&self, lang: Lang) -> &str {
        match lang {
            Lang::English => &self.en,
            Lang::Portuguese => &self.pt,
        }
    }

    pub fn is_empty(&self) -> bool {
        self.en.is_empty()
    }

    pub fn join(all: impl IntoIterator<Item = Self>, between: &str) -> Self {
        all.into_iter()
            .reduce(|all, next| all + Self::same(between) + next)
            .unwrap_or_default()
    }
}

impl Add for Words {
    type Output = Self;
    fn add(mut self, next: Self) -> Self {
        self.en += &next.en;
        self.pt += &next.pt;
        self
    }
}

/// [`Words`] from two formats, English first: `words!("Level {n}", "Nível {n}")`.
#[macro_export]
macro_rules! words {
    ($en:literal, $pt:literal $(,)?) => {
        $crate::lang::Words {
            en: ::std::format!($en),
            pt: ::std::format!($pt),
        }
    };
}
