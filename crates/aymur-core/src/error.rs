use std::{fmt, io};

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
    Refused(String),
    /// The mouse changed since the reading on screen.
    Stale,
    /// The write may have stopped midway, or did not come out as asked.
    Partial {
        message: String,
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

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Missing => f.write_str("Mouse não encontrado"),
            Self::Permission => f.write_str("Sem permissão para acessar o mouse"),
            Self::Busy => f.write_str("Outro programa está configurando o mouse"),
            Self::Refused(message) | Self::Partial { message, .. } => f.write_str(message),
            Self::Stale => f.write_str("O mouse mudou desde a última leitura"),
            Self::Io(error) => write!(f, "Erro de comunicação: {error}"),
        }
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
