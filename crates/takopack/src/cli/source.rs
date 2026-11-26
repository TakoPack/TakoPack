//! Source selection for the Rust CLI commands.
//!
//! Sources are represented as an enum: crates.io needs a crate name/version,
//! a remote archive needs a URL and optional checksum, and a local archive
//! needs a filesystem path.
//!
//! `binary` still exposes `--url` / `--path`, but converts those flags into the
//! same [`SourceCommand`] used by `spec` and `output` so there is only one
//! concrete source adapter.

use std::path::{Path, PathBuf};

use anyhow::{Result, bail};
use clap::Subcommand;
use takopack_rust::cargo::source::{
    CargoSource, Error as SourceError, FromLocalArchive, TarGzArchive,
    crates_io::{Error as CratesIoError, FromCratesIo, FromCratesIoBuilder},
    remote::{Error as RemoteError, FromRemote, FromRemoteBuilder},
};

/// Source to load for Rust commands.
#[derive(Debug, Clone, Subcommand)]
pub enum SourceCommand {
    /// Resolve a crate and version from crates.io.
    CratesIo {
        /// Name of the Rust crate.
        #[arg(value_name = "CRATE")]
        name: String,
        /// Version; defaults to the latest stable crates.io release.
        #[arg(value_name = "VERSION")]
        version: Option<String>,
    },
    /// Download a gzip-compressed tar archive.
    ///
    /// The archive may contain a single crate or a whole Cargo workspace,
    /// including an unmodified Git repository archive.
    Remote {
        /// Archive URL.
        #[arg(long, value_name = "URL")]
        url: String,
        /// Expected SHA-256 checksum of the archive.
        #[arg(long, value_name = "SHA256")]
        checksum: Option<String>,
    },
    /// Use a local archive file.
    Local {
        /// Path to the local gzip-compressed tar archive.
        #[arg(long, value_name = "PATH")]
        path: PathBuf,
    },
}

/// A concrete Rust source selected by [`SourceCommand`].
#[derive(Debug)]
pub(crate) enum RustSource {
    CratesIo(FromCratesIo),
    Remote(FromRemote),
    Local(FromLocalArchive),
}

/// Failure from a CLI-selected Rust source.
#[derive(Debug)]
pub(crate) enum RustSourceError {
    CratesIo(CratesIoError),
    Remote(RemoteError),
    Local(SourceError),
}

impl std::fmt::Display for RustSourceError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::CratesIo(error) => error.fmt(formatter),
            Self::Remote(error) => error.fmt(formatter),
            Self::Local(error) => error.fmt(formatter),
        }
    }
}

impl std::error::Error for RustSourceError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::CratesIo(error) => Some(error),
            Self::Remote(error) => Some(error),
            Self::Local(error) => Some(error),
        }
    }
}

impl SourceCommand {
    /// Convert the `binary` command's `--url` / `--path` flags into a source.
    pub(crate) fn from_binary_args(
        url: Option<String>,
        path: Option<PathBuf>,
        checksum: Option<String>,
    ) -> Result<Self> {
        match (url, path) {
            (Some(url), None) => Ok(Self::Remote { url, checksum }),
            (None, Some(path)) => {
                if checksum.is_some() {
                    bail!("--checksum is only valid with --url");
                }
                Ok(Self::Local { path })
            }
            (Some(_), Some(_)) => bail!("--url and --path are mutually exclusive"),
            (None, None) => bail!("one of --url or --path is required"),
        }
    }

    pub(crate) fn into_source(self) -> Result<RustSource> {
        match self {
            Self::CratesIo { name, version } => {
                let mut builder = FromCratesIoBuilder::new(name);
                if let Some(version) = version {
                    builder.version(version);
                }
                Ok(RustSource::CratesIo(builder.resolve()?))
            }
            Self::Remote { url, checksum } => {
                let mut builder = FromRemoteBuilder::new(url);
                if let Some(checksum) = checksum {
                    builder = builder.checksum(checksum);
                }
                Ok(RustSource::Remote(builder.build()))
            }
            Self::Local { path } => Ok(RustSource::Local(FromLocalArchive::new(path))),
        }
    }
}

impl CargoSource for RustSource {
    type Error = RustSourceError;
    type Archive = TarGzArchive;

    fn fetch(&self, destination: &Path) -> Result<Self::Archive, Self::Error> {
        match self {
            Self::CratesIo(source) => source.fetch(destination).map_err(RustSourceError::CratesIo),
            Self::Remote(source) => source.fetch(destination).map_err(RustSourceError::Remote),
            Self::Local(source) => source.fetch(destination).map_err(RustSourceError::Local),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn binary_args_become_remote_or_local_sources() {
        let remote = SourceCommand::from_binary_args(
            Some("https://example.com/app.tar.gz".to_owned()),
            None,
            Some("abc".to_owned()),
        )
        .unwrap();
        assert!(matches!(remote, SourceCommand::Remote { .. }));

        let local =
            SourceCommand::from_binary_args(None, Some(PathBuf::from("app.tar.gz")), None).unwrap();
        assert!(matches!(local, SourceCommand::Local { .. }));
    }

    #[test]
    fn binary_args_reject_conflicts_and_missing_values() {
        assert!(
            SourceCommand::from_binary_args(
                Some("https://example.com/app.tar.gz".to_owned()),
                Some(PathBuf::from("app.tar.gz")),
                None,
            )
            .is_err()
        );
        assert!(SourceCommand::from_binary_args(None, None, None).is_err());
        assert!(
            SourceCommand::from_binary_args(
                None,
                Some(PathBuf::from("app.tar.gz")),
                Some("abc".to_owned()),
            )
            .is_err()
        );
    }

    #[test]
    fn typed_error_preserves_display_and_source() {
        let error = RustSourceError::Local(SourceError::ChecksumMismatch {
            got: "actual".to_owned(),
            expected: "expected".to_owned(),
        });

        assert_eq!(
            error.to_string(),
            "checksum mismatch, expected expected, got actual"
        );
        assert!(std::error::Error::source(&error).is_some());
    }
}
