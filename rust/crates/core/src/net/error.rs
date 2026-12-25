use std::{fmt, io};

pub type Result<T> = std::result::Result<T, Error>;

#[derive(Debug)]
pub enum Error {
    /// Reading or writing a file, or opening a network port.
    Io(io::Error),
    /// Couldn't connect, or the connection was lost.
    Connection(String),
    /// Nothing at that address replied.
    NoAnswer,
    /// The pairing code is mistyped, or it was already used.
    BadCode,
    /// Nobody used the pairing code in time.
    CodeExpired,
    /// One of the devices doesn't trust the other.
    NotTrusted,
    /// The paired device isn't connected right now.
    Away,
    /// The other person said no.
    Declined,
    /// The other device stopped halfway.
    Cancelled,
    /// The file changed while it was being sent.
    FileChanged,
    /// What arrived isn't what was sent.
    Damaged,
    /// The other device sent something that makes no sense.
    BadMessage,
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::Io(error) => write!(f, "{error}"),
            Error::Connection(reason) => write!(f, "Lost the connection: {reason}"),
            Error::NoAnswer => write!(f, "Nobody answered"),
            Error::BadCode => write!(f, "That pairing code doesn't work"),
            Error::CodeExpired => write!(f, "The pairing code expired"),
            Error::NotTrusted => write!(f, "These devices don't trust each other yet"),
            Error::Away => write!(f, "The other device is away"),
            Error::Cancelled => write!(f, "The other device stopped it"),
            Error::Declined => write!(f, "The other device declined"),
            Error::FileChanged => write!(f, "The file changed while it was being sent"),
            Error::Damaged => write!(f, "The file was damaged on the way"),
            Error::BadMessage => write!(f, "The other device sent something unexpected"),
        }
    }
}

impl std::error::Error for Error {}

impl From<io::Error> for Error {
    fn from(error: io::Error) -> Self {
        Error::Io(error)
    }
}

impl From<quinn::ConnectionError> for Error {
    fn from(error: quinn::ConnectionError) -> Self {
        use quinn::ConnectionError::{
            ApplicationClosed, ConnectionClosed, TimedOut, TransportError,
        };

        // TLS problems arrive as QUIC "crypto" errors, numbered 0x100 to 0x1ff.
        let code = match &error {
            TransportError(error) => u64::from(error.code),
            ConnectionClosed(close) => u64::from(close.error_code),
            _ => 0,
        };
        match error {
            // "No application protocol": they speak another version, or one of them is pairing.
            _ if code == 0x178 => Error::Connection("the devices expected different things".into()),
            _ if (0x100..0x200).contains(&code) => Error::NotTrusted,
            ApplicationClosed(_) => Error::Connection("the other device left".into()),
            TimedOut => Error::Connection("the other device went quiet".into()),
            error => Error::Connection(error.to_string()),
        }
    }
}

impl From<quinn::WriteError> for Error {
    fn from(error: quinn::WriteError) -> Self {
        match error {
            quinn::WriteError::ConnectionLost(error) => error.into(),
            quinn::WriteError::Stopped(_) => Error::Cancelled,
            error => Error::Connection(error.to_string()),
        }
    }
}

impl From<quinn::ReadExactError> for Error {
    fn from(error: quinn::ReadExactError) -> Self {
        match error {
            quinn::ReadExactError::ReadError(error) => error.into(),
            quinn::ReadExactError::FinishedEarly(_) => Error::BadMessage,
        }
    }
}

impl From<quinn::ReadError> for Error {
    fn from(error: quinn::ReadError) -> Self {
        match error {
            quinn::ReadError::ConnectionLost(error) => error.into(),
            quinn::ReadError::Reset(_) => Error::Cancelled,
            error => Error::Connection(error.to_string()),
        }
    }
}

impl From<quinn::ResetError> for Error {
    fn from(error: quinn::ResetError) -> Self {
        match error {
            quinn::ResetError::ConnectionLost(error) => error.into(),
            error => Error::Connection(error.to_string()),
        }
    }
}
