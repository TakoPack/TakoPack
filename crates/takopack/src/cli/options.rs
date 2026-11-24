use std::path::PathBuf;

use clap::{Parser, Subcommand, builder::Styles, builder::styling::AnsiColor};

use super::source::SourceCommand;

const CLI_STYLE: Styles = Styles::styled()
    .header(AnsiColor::Yellow.on_default())
    .usage(AnsiColor::Green.on_default())
    .literal(AnsiColor::Green.on_default())
    .placeholder(AnsiColor::Green.on_default());

#[derive(Debug, Clone, Parser)]
#[command(
    name = "takopack",
    about = "Generate Linux distribution RPM specs from language package metadata."
)]
#[command(version)]
#[command(styles = CLI_STYLE)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Opt,
}

#[derive(Debug, Clone, Subcommand)]
pub enum Opt {
    /// Rust/Cargo operations
    #[command(subcommand)]
    Rust(RustCommands),
    /// Python/PyPI operations
    #[command(alias = "py", subcommand)]
    Python(PythonCommands),
}

/// Rust/Cargo operations.
#[derive(Debug, Clone, Subcommand)]
pub enum RustCommands {
    /// Render registry-style RPM specs to stdout
    Spec {
        #[command(subcommand)]
        source: SourceCommand,
    },
    /// Print the curated canonical Output
    Output {
        #[command(subcommand)]
        source: SourceCommand,
    },
    /// Render a binary/workspace RPM spec skeleton
    Binary {
        /// Remote archive URL.
        #[arg(long, value_name = "URL", conflicts_with = "path")]
        url: Option<String>,
        /// Local archive path.
        #[arg(long, value_name = "PATH", conflicts_with = "url")]
        path: Option<PathBuf>,
        /// Expected SHA-256 checksum for `--url`.
        #[arg(long, value_name = "SHA256", requires = "url")]
        checksum: Option<String>,
        /// Workspace package used for the main package metadata.
        #[arg(long, value_name = "PACKAGE")]
        package: Option<String>,
    },
}

/// Python/PyPI operations.
#[derive(Debug, Clone, Subcommand)]
pub enum PythonCommands {
    /// Generate a Python RPM spec and write it to disk
    #[command(alias = "package", alias = "pkg")]
    Spec {
        /// PyPI package name.
        #[arg(value_name = "NAME")]
        name: String,
        /// Package version (optional, latest if omitted).
        #[arg(value_name = "VERSION")]
        version: Option<String>,
        /// Output directory for the generated spec.
        #[arg(short, long, value_name = "DIR")]
        output: Option<PathBuf>,
    },
    /// Fetch a PyPI package and print the canonical Output
    Output {
        /// PyPI package name.
        #[arg(value_name = "NAME")]
        name: String,
        /// Package version (optional, latest if omitted).
        #[arg(value_name = "VERSION")]
        version: Option<String>,
    },
}
