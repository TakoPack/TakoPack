use anyhow::Result;
use clap::Parser;
use nu_ansi_term::Color::Red;
use std::path::Path;
use takopack_python::pypi::PypiFetcher;

use super::options::{Cli, Opt, PythonCommands, RustCommands};
use super::source::SourceCommand;
use super::{binary, output, spec};

pub fn run() {
    env_logger::init();
    match real_main() {
        Ok(code) => std::process::exit(code),
        Err(e) => {
            eprintln!("{}", Red.bold().paint(format!("takopack failed: {e:#}")));
            std::process::exit(1);
        }
    }
}

fn real_main() -> Result<i32> {
    let m = Cli::parse();
    match m.command {
        Opt::Rust(command) => run_rust(command),
        Opt::Python(command) => run_python(command),
    }
}

fn run_rust(command: RustCommands) -> Result<i32> {
    match command {
        RustCommands::Spec { source } => run_spec(source)?,
        RustCommands::Output { source } => run_output(source)?,
        RustCommands::Binary {
            url,
            path,
            checksum,
            package,
        } => binary::run(url, path, checksum, package)?,
    }
    Ok(0)
}

fn run_python(command: PythonCommands) -> Result<i32> {
    match command {
        PythonCommands::Spec {
            name,
            version,
            output: output_dir,
        } => {
            let package = fetch_package(&name, version.as_deref())?;
            let output = package.output()?;
            let directory = output_dir.as_deref().unwrap_or(Path::new("."));
            let path = crate::rpm::python::write(&output, directory)?;
            println!("Generated spec file: {}", path.display());
        }
        PythonCommands::Output { name, version } => {
            let package = fetch_package(&name, version.as_deref())?;
            let output = package.output()?;
            output::print_output(&output);
        }
    }
    Ok(0)
}

fn fetch_package<'a>(
    name: &'a str,
    version: Option<&'a str>,
) -> Result<takopack_python::pypi::Pypi<'a>> {
    PypiFetcher::new(name, version)
        .fetch()
        .map_err(|error| anyhow::anyhow!("{error:?}"))
}

fn run_spec(source: SourceCommand) -> Result<()> {
    spec::run(source.into_source()?)?;
    Ok(())
}

fn run_output(source: SourceCommand) -> Result<()> {
    output::run(source.into_source()?)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use clap::CommandFactory;

    use super::Cli;

    #[test]
    fn verify_app() {
        Cli::command().debug_assert()
    }
}
