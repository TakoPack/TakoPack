pub type Result<T> = std::result::Result<T, Error>;

#[derive(Debug)]
pub enum Error {
    #[cfg(feature = "network")]
    Network(Box<ureq::Error>),
    Io(std::io::Error),
    #[cfg(feature = "network")]
    DataContent(serde_json::Error),
}

impl std::error::Error for Error {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            #[cfg(feature = "network")]
            Self::Network(error) => Some(error.as_ref()),
            Self::Io(error) => Some(error),
            #[cfg(feature = "network")]
            Self::DataContent(error) => Some(error),
        }
    }
}

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            #[cfg(feature = "network")]
            Self::Network(error) => write!(f, "network error: {error}"),
            Self::Io(error) => write!(f, "i/o error: {error}"),
            #[cfg(feature = "network")]
            Self::DataContent(error) => write!(f, "invalid JSON data: {error}"),
        }
    }
}

impl From<std::io::Error> for Error {
    fn from(value: std::io::Error) -> Self {
        Self::Io(value)
    }
}

#[cfg(feature = "network")]
impl From<ureq::Error> for Error {
    fn from(value: ureq::Error) -> Self {
        Self::Network(Box::new(value))
    }
}

#[cfg(feature = "network")]
impl From<serde_json::Error> for Error {
    fn from(value: serde_json::Error) -> Self {
        Self::DataContent(value)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn io_error_displays_and_chains() {
        let error = Error::from(std::io::Error::new(
            std::io::ErrorKind::NotFound,
            "missing file",
        ));

        assert_eq!(error.to_string(), "i/o error: missing file");
        assert!(std::error::Error::source(&error).is_some());
    }
}
