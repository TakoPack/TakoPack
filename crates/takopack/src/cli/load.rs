//! Shared loading pipeline for CLI commands.
//!
//! Every command that needs a canonical `Output` creates a temporary
//! extraction directory, builds a [`Process`] and keeps the directory alive
//! until the command finishes. [`Loaded`] owns both so command modules do not
//! repeat the setup.

use anyhow::Result;
use takopack_rust::cargo::Process;
use takopack_rust::cargo::source::CargoSource;
use tempfile::TempDir;

/// A [`Process`] plus the temporary directory it extracts into.
pub(crate) struct Loaded<S>
where
    S: CargoSource,
{
    process: Process<S>,
    // Kept alive for as long as the process may still read the extracted tree.
    _tempdir: TempDir,
}

impl<S> Loaded<S>
where
    S: CargoSource,
{
    pub(crate) fn new(source: S, prefix: &str) -> Result<Self> {
        let tempdir = TempDir::with_prefix(prefix)?;
        let process = Process::from(source, tempdir.path());
        Ok(Self {
            process,
            _tempdir: tempdir,
        })
    }

    pub(crate) fn process(&mut self) -> &mut Process<S> {
        &mut self.process
    }
}
