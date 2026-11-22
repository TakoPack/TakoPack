//! CLI entry point for registry-style Rust specs.

use anyhow::Result;
use takopack_rust::cargo::Process;
use takopack_rust::cargo::source::CargoSource;
use tempfile::TempDir;

/// Load `source` and print one generated spec per workspace package.
pub fn run<S>(source: S) -> Result<()>
where
    S: CargoSource,
{
    let tempdir = TempDir::with_prefix("takopack-spec-")?;

    let mut process = Process::from(source, tempdir.path());
    process.load()?;
    let output = process.output()?;

    print!("{}", crate::rpm::registry::render_specs(output));
    Ok(())
}
