//! CLI entry point for registry-style Rust specs.

use anyhow::Result;
use takopack_rust::cargo::source::CargoSource;

use super::load::Loaded;

/// Load `source` and print one generated spec per workspace package.
pub fn run<S>(source: S) -> Result<()>
where
    S: CargoSource,
{
    let mut loaded = Loaded::new(source, "takopack-spec-")?;
    let output = loaded.process().load()?;

    print!("{}", crate::rpm::registry::render_specs(output));
    Ok(())
}
