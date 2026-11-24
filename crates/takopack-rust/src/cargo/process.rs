//! Loading pipeline: source archive -> extracted manifest -> parsed metadata.
//!
//! [`Process`] owns a [`CargoSource`], loads and extracts it into the caller
//! provided base directory, asks cargo for metadata, parses that metadata with
//! the internal metadata parser and projects it into a downstream-facing
//! `Output`. Package selection is left to callers through `Output`.

use std::{
    cell::OnceCell,
    path::{Path, PathBuf},
};

use crate::cargo::{
    MetadataError,
    cargo_dir::CargoDir,
    metadata, output,
    source::{Archive, CargoSource},
};
#[cfg(feature = "resolution")]
use crate::cargo::{Resolution, ResolutionError};
use takopack_core::Output;

/// Loading pipeline for one source archive.
#[derive(Debug)]
pub struct Process<S>
where
    S: CargoSource,
{
    source: S,
    output: OnceCell<Output>,
    #[cfg(feature = "resolution")]
    resolution: OnceCell<Resolution>,
    base_path: PathBuf,
}

impl<S> Process<S>
where
    S: CargoSource,
{
    /// Create a process that extracts `source` into `base_dir`.
    pub fn from(source: S, base_dir: impl AsRef<Path>) -> Self {
        Self {
            source,
            output: OnceCell::new(),
            #[cfg(feature = "resolution")]
            resolution: OnceCell::new(),
            base_path: base_dir.as_ref().to_path_buf(),
        }
    }

    /// The source this process loads.
    pub fn source(&self) -> &S {
        &self.source
    }

    /// Load the source, extract it, obtain cargo metadata, parse it and build
    /// the downstream `Output`.
    ///
    /// The first successful call returns the output; later calls return the
    /// same output without doing the work again.
    pub fn load(&mut self) -> Result<&Output, Error> {
        if let Some(output) = self.output.get() {
            return Ok(output);
        }

        std::fs::create_dir_all(&self.base_path)?;

        let archive_path = self.base_path.join("source.archive");
        let extract_dir = self.base_path.join("extracted");

        let archive = self
            .source
            .fetch(&archive_path)
            .map_err(|error| Error::Source(Box::new(error)))?;
        let extracted = archive
            .extract(&extract_dir)
            .map_err(|error| Error::Archive(Box::new(error)))?;

        let cargo_dir = CargoDir::new(extracted.root);
        let raw_metadata = cargo_dir.get_metadata_no_deps()?;
        let metadata = metadata::from_metadata(&raw_metadata)?;
        let output = output::from_metadata(metadata, archive.metadata());

        self.output.set(output).expect("output cell is empty");
        Ok(self.output.get().expect("output was just set"))
    }

    /// Resolve the full dependency graph into canonical data.
    #[cfg(feature = "resolution")]
    pub fn resolve(&mut self) -> Result<&Resolution, Error> {
        if self.resolution.get().is_none() {
            let resolution = {
                let output = self.load()?;
                crate::cargo::resolution::resolve(&output.root, output)?
            };
            self.resolution
                .set(resolution)
                .expect("resolution cell is empty");
        }
        Ok(self.resolution.get().expect("resolution was just set"))
    }

    /// The downstream output produced by [`Self::load`].
    pub fn output(&self) -> Result<&Output, Error> {
        self.output.get().ok_or(Error::NotLoaded)
    }
}

/// Failure while loading or parsing a crate source.
#[derive(Debug)]
pub enum Error {
    /// [`Process::load`] has not completed successfully yet.
    NotLoaded,
    /// The source archive could not be loaded.
    Source(Box<dyn std::error::Error + Send + Sync + 'static>),
    /// The source archive could not be extracted.
    Archive(Box<dyn std::error::Error + Send + Sync + 'static>),
    /// `cargo metadata` could not be obtained.
    CargoDir(crate::cargo::cargo_dir::Error),
    /// Cargo metadata could not be parsed.
    Metadata(MetadataError),
    /// The full dependency graph could not be resolved.
    #[cfg(feature = "resolution")]
    Resolution(ResolutionError),
    /// A filesystem operation failed.
    Io(std::io::Error),
}

impl Error {
    /// The concrete source or archive error, when one is available.
    ///
    /// The source and archive traits have their own error types, so this crate
    /// keeps them boxed. Callers that know the concrete type can recover it
    /// with `downcast_ref`.
    pub fn source_error(&self) -> Option<&(dyn std::error::Error + Send + Sync + 'static)> {
        match self {
            Self::Source(error) | Self::Archive(error) => Some(error.as_ref()),
            _ => None,
        }
    }
}

impl std::fmt::Display for Error {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::NotLoaded => formatter.write_str("process has not been loaded yet"),
            Self::Source(error) => write!(formatter, "failed to load source: {error}"),
            Self::Archive(error) => write!(formatter, "failed to extract source archive: {error}"),
            Self::CargoDir(error) => write!(formatter, "failed to read cargo metadata: {error}"),
            Self::Metadata(error) => write!(formatter, "failed to parse cargo metadata: {error}"),
            #[cfg(feature = "resolution")]
            Self::Resolution(error) => write!(formatter, "failed to resolve dependencies: {error}"),
            Self::Io(error) => write!(formatter, "i/o error: {error}"),
        }
    }
}

impl std::error::Error for Error {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Source(error) | Self::Archive(error) => Some(error.as_ref()),
            Self::CargoDir(error) => Some(error),
            Self::Metadata(error) => Some(error),
            #[cfg(feature = "resolution")]
            Self::Resolution(error) => Some(error),
            Self::Io(error) => Some(error),
            Self::NotLoaded => None,
        }
    }
}

impl From<std::io::Error> for Error {
    fn from(error: std::io::Error) -> Self {
        Self::Io(error)
    }
}

impl From<crate::cargo::cargo_dir::Error> for Error {
    fn from(error: crate::cargo::cargo_dir::Error) -> Self {
        Self::CargoDir(error)
    }
}

impl From<MetadataError> for Error {
    fn from(error: MetadataError) -> Self {
        Self::Metadata(error)
    }
}

#[cfg(feature = "resolution")]
impl From<ResolutionError> for Error {
    fn from(error: ResolutionError) -> Self {
        Self::Resolution(error)
    }
}

#[cfg(test)]
mod tests {
    use std::fs::File;
    use std::process::Command;

    use flate2::Compression;
    use flate2::write::GzEncoder;
    use tar::{Builder, Header};

    use crate::cargo::source::{Error as SourceError, TarGzArchive, archive::metadata};

    use super::*;

    #[derive(Debug)]
    struct FakeSource {
        archive_path: PathBuf,
        url: String,
    }

    impl CargoSource for FakeSource {
        type Error = SourceError;
        type Archive = TarGzArchive;

        fn fetch(&self, destination: &Path) -> Result<Self::Archive, Self::Error> {
            std::fs::copy(&self.archive_path, destination)?;
            let metadata = metadata(destination, Some(self.url.clone()))?;
            Ok(TarGzArchive::new(metadata))
        }
    }

    fn cargo_available() -> bool {
        Command::new("cargo")
            .arg("--version")
            .output()
            .map(|output| output.status.success())
            .unwrap_or(false)
    }

    fn make_crate(dir: &Path) -> PathBuf {
        const MANIFEST: &str = r#"
[package]
name = "demo"
version = "0.1.0"
edition = "2021"

[lib]
path = "lib.rs"

[workspace]
"#;

        let archive_path = dir.join("demo-0.1.0.crate");
        let file = File::create(&archive_path).unwrap();
        let encoder = GzEncoder::new(file, Compression::default());
        let mut builder = Builder::new(encoder);

        for (name, contents) in [("Cargo.toml", MANIFEST), ("lib.rs", "")] {
            let mut header = Header::new_gnu();
            header.set_size(contents.len() as u64);
            header.set_mode(0o644);
            header.set_cksum();
            builder
                .append_data(
                    &mut header,
                    format!("demo-0.1.0/{name}"),
                    contents.as_bytes(),
                )
                .unwrap();
        }

        let encoder = builder.into_inner().unwrap();
        encoder.finish().unwrap();
        archive_path
    }

    #[test]
    fn load_returns_output_and_is_idempotent() {
        if !cargo_available() {
            return;
        }

        let dir = tempfile::tempdir().unwrap();
        let archive_path = make_crate(dir.path());
        let source = FakeSource {
            archive_path,
            url: "https://example.com/demo-0.1.0.crate".to_owned(),
        };

        let mut process = Process::from(source, dir.path());

        {
            let output = process.load().unwrap();
            assert_eq!(output.packages.len(), 1);
            assert_eq!(output.packages[0].base.identity.name, "demo");
            assert_eq!(output.source.checksum.as_deref().unwrap().len(), 64);
            assert_eq!(
                process.output().unwrap().packages[0].base.identity.name,
                "demo"
            );
        }

        // Loading is idempotent.
        let first = process.load().unwrap() as *const Output;
        let second = process.load().unwrap() as *const Output;
        assert_eq!(first, second);
    }

    #[test]
    fn metadata_error_displays_and_chains() {
        let error = Error::from(crate::cargo::MetadataError::NoWorkspaceMembers);

        assert_eq!(
            error.to_string(),
            "failed to parse cargo metadata: cargo metadata contains no workspace members"
        );
        assert!(std::error::Error::source(&error).is_some());
    }
}
