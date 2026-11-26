use std::path::{Path, PathBuf};

use cargo_metadata::{Metadata, MetadataCommand};

/// Internal runner for `cargo metadata` in an extracted workspace.
#[derive(Debug)]
pub(crate) struct CargoDir {
    dir_path: PathBuf,
    manifest_path: PathBuf,
}

impl CargoDir {
    pub(crate) fn new(dir: impl AsRef<Path>) -> Self {
        let manifest_path = dir.as_ref().join("Cargo.toml");

        Self {
            dir_path: dir.as_ref().into(),
            manifest_path,
        }
    }

    /// Run `cargo metadata --no-deps`.
    ///
    /// This is offline, does not resolve dependencies and does not create
    /// `Cargo.lock` or `target/` artifacts. `Package` still carries the full
    /// dependency declarations, targets and feature table.
    pub(crate) fn get_metadata_no_deps(&self) -> Result<Metadata, Error> {
        let mut command = self.command();
        command.no_deps();
        Ok(command.exec()?)
    }

    fn command(&self) -> MetadataCommand {
        let mut command = MetadataCommand::new();
        command
            .manifest_path(&self.manifest_path)
            .current_dir(&self.dir_path);
        command
    }
}

/// Failure while invoking `cargo metadata`.
#[derive(Debug)]
pub struct Error {
    source: cargo_metadata::Error,
}

impl std::fmt::Display for Error {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(formatter, "cargo metadata failed: {}", self.source)
    }
}

impl std::error::Error for Error {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        Some(&self.source)
    }
}

impl From<cargo_metadata::Error> for Error {
    fn from(source: cargo_metadata::Error) -> Self {
        Self { source }
    }
}
