//! Source selection for the Rust CLI commands.
//!
//! Sources are represented as an enum: crates.io needs a crate name/version,
//! a remote archive needs a URL and optional checksum, and a local archive
//! needs a filesystem path.

use std::path::PathBuf;

use clap::Subcommand;

/// Source to load for `spec` and `output`.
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

use anyhow::Result;
use takopack_rust::cargo::source::{
    CargoSource, FromLocalArchive, TarGzArchive,
    crates_io::{FromCratesIo, FromCratesIoBuilder},
    remote::{FromRemote, FromRemoteBuilder},
};

/// A concrete Rust source selected by [`SourceCommand`].
#[derive(Debug)]
pub(crate) enum RustSource {
    CratesIo(FromCratesIo),
    Remote(FromRemote),
    Local(FromLocalArchive),
}

/// Unified error for the CLI-selected Rust source.
#[derive(Debug)]
pub(crate) struct RustSourceError(Box<dyn std::error::Error + Send + Sync>);

impl std::fmt::Display for RustSourceError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.0.fmt(formatter)
    }
}

impl std::error::Error for RustSourceError {}

impl SourceCommand {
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

    fn fetch(&self, destination: &std::path::Path) -> Result<Self::Archive, Self::Error> {
        match self {
            Self::CratesIo(source) => source
                .fetch(destination)
                .map_err(|error| RustSourceError(Box::new(error))),
            Self::Remote(source) => source
                .fetch(destination)
                .map_err(|error| RustSourceError(Box::new(error))),
            Self::Local(source) => source
                .fetch(destination)
                .map_err(|error| RustSourceError(Box::new(error))),
        }
    }
}
