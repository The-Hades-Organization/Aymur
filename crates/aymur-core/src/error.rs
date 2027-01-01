use std::{fmt, io};

use crate::{lang::Words, words};

pub type Result<T> = std::result::Result<T, Error>;

/// What went wrong, told apart by what the person should do next.
#[derive(Debug)]
pub enum Error {
    /// No mouse.
    Missing,
    /// The device may not be opened.
    Permission,
    /// Another program holds the configuration channel.
    Busy,
    /// Nothing was written: the state, the request or the file was not accepted.
    Refused(Words),
    /// The mouse changed since the reading on screen.
    Stale,
    /// The write may have stopped midway, or did not come out as asked.
    Partial {
        message: Words,
        backup: Option<String>,
    },
    Io(io::Error),
}

impl Error {
    pub fn kind(&self) -> &'static str {
        match self {
            Self::Missing => "missing",
            Self::Permission => "permission",
            Self::Busy => "busy",
            Self::Refused(_) => "refused",
            Self::Stale => "stale",
            Self::Partial { .. } => "partial",
            Self::Io(_) => "io",
        }
    }
}

impl Error {
    pub fn words(&self) -> Words {
        match self {
            Self::Missing => words!("Mouse not found", "Mouse não encontrado"),
            Self::Permission => words!(
                "No permission to access the mouse",
                "Sem permissão para acessar o mouse"
            ),
            Self::Busy => words!(
                "Another program is configuring the mouse",
                "Outro programa está configurando o mouse"
            ),
            Self::Refused(message) | Self::Partial { message, .. } => message.clone(),
            Self::Stale => words!(
                "The mouse changed since the last reading",
                "O mouse mudou desde a última leitura"
            ),
            Self::Io(error) => words!("Communication error: {error}", "Erro de comunicação: {error}"),
        }
    }
}

/// For logs: in English.
impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.words().en)
    }
}

impl std::error::Error for Error {}

impl From<io::Error> for Error {
    fn from(error: io::Error) -> Self {
        match error.kind() {
            io::ErrorKind::PermissionDenied => Self::Permission,
            _ => Self::Io(error),
        }
    }
}
