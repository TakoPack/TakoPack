use std::env;
use std::fs::{self, File};
use std::path::{Path, PathBuf};
use std::process::Command;

use anyhow::{Context, Result, bail};
use serde::Deserialize;

pub(crate) fn examples() -> Result<()> {
    let root = workspace_root();
    build_takopack(root)?;

    let examples_dir = root.join("examples");
    let mut dirs: Vec<PathBuf> = fs::read_dir(&examples_dir)
        .with_context(|| format!("failed to read {}", examples_dir.display()))?
        .map(|entry| entry.map(|entry| entry.path()))
        .collect::<Result<Vec<_>, _>>()?;
    dirs.sort();

    for dir in dirs {
        if !dir.is_dir() {
            continue;
        }
        if !dir.join("target.spec").is_file() {
            continue;
        }

        let example = Example::new(dir);
        example.generate(root)?;
    }

    Ok(())
}

struct Example {
    dir: PathBuf,
    generated: PathBuf,
    diff: PathBuf,
}

impl Example {
    fn new(dir: PathBuf) -> Self {
        Self {
            generated: dir.join("generated.spec"),
            diff: dir.join("diff"),
            dir,
        }
    }

    fn generate(&self, root: &Path) -> Result<()> {
        let name = self
            .dir
            .file_name()
            .and_then(|name| name.to_str())
            .context("example directory has no name")?;
        let config_path = self.dir.join("example.toml");
        let config: Config = toml::from_str(
            &fs::read_to_string(&config_path)
                .with_context(|| format!("failed to read {}", config_path.display()))?,
        )
        .with_context(|| format!("failed to parse {}", config_path.display()))?;

        let spec = match config.source {
            Source::Remote { url, package } => run_takopack(
                root,
                &["rust", "binary", "--url", &url, "--package", &package],
            )?,
            Source::Local { path, package } => {
                let path = self.dir.join(path);
                let path = path.to_str().context("non-UTF-8 local archive path")?;
                run_takopack(
                    root,
                    &["rust", "binary", "--path", path, "--package", &package],
                )?
            }
        };

        fs::write(&self.generated, spec)
            .with_context(|| format!("failed to write {}", self.generated.display()))?;

        let target = self.dir.join("target.spec");
        let diff = Command::new("diff")
            .args(["-u", "--label", "generated.spec", "--label", "target.spec"])
            .arg(&self.generated)
            .arg(&target)
            .output()
            .context("failed to run diff")?;

        if !diff.status.success() && diff.status.code() != Some(1) {
            eprint!("{}", String::from_utf8_lossy(&diff.stderr));
            bail!("diff failed for {}", self.dir.display());
        }

        fs::write(&self.diff, &diff.stdout)
            .with_context(|| format!("failed to write {}", self.diff.display()))?;

        println!(
            "{name}: generated {}, wrote {}",
            self.generated.display(),
            self.diff.display()
        );
        Ok(())
    }
}

#[derive(Deserialize)]
struct Config {
    source: Source,
}

#[derive(Deserialize)]
#[serde(tag = "kind", rename_all = "lowercase")]
enum Source {
    Remote { url: String, package: String },
    Local { path: String, package: String },
}

fn workspace_root() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("xtask has no workspace parent")
}

fn build_takopack(root: &Path) -> Result<()> {
    let output = Command::new("cargo")
        .args(["build", "--quiet", "-p", "takopack"])
        .current_dir(root)
        .output()
        .context("failed to run cargo build")?;

    if !output.status.success() {
        eprint!("{}", String::from_utf8_lossy(&output.stderr));
        bail!("failed to build takopack");
    }

    Ok(())
}

fn takopack_path(root: &Path) -> PathBuf {
    let target_dir = env::var_os("CARGO_TARGET_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|| root.join("target"));
    target_dir.join("debug/takopack")
}

fn cargo_home(root: &Path) -> PathBuf {
    let configured = env::var_os("CARGO_HOME")
        .map(PathBuf::from)
        .or_else(|| env::var_os("HOME").map(|home| PathBuf::from(home).join(".cargo")));

    if let Some(configured) = configured
        && is_writable_dir(&configured)
    {
        return configured;
    }

    let fallback = root.join("target/xtask-examples-cargo-home");
    fs::create_dir_all(&fallback).expect("failed to create fallback CARGO_HOME");
    fallback
}

fn is_writable_dir(path: &Path) -> bool {
    let probe = path.join(".xtask-write-test");
    let Ok(_) = fs::create_dir_all(path) else {
        return false;
    };
    let writable = File::create(&probe).is_ok();
    let _ = fs::remove_file(probe);
    writable
}

fn run_takopack(root: &Path, args: &[&str]) -> Result<Vec<u8>> {
    let output = Command::new(takopack_path(root))
        .args(args)
        .current_dir(root)
        .env("CARGO_HOME", cargo_home(root))
        .output()
        .context("failed to run takopack")?;

    if !output.status.success() {
        eprint!("{}", String::from_utf8_lossy(&output.stderr));
        bail!("takopack failed");
    }

    Ok(output.stdout)
}
