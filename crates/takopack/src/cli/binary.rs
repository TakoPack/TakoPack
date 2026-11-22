//! Binary RPM spec framework for workspace application archives (remote or local).
//!
//! The registry spec in [`super::spec`] installs normalized crate sources.
//! This module instead targets workspace applications: one source RPM builds
//! the workspace and installs executable files from `target/release`.
//!
//! BuildRequires for the full resolved crates.io dependency graph are generated
//! from `cargo metadata`. Git and non-crates.io sources are emitted as spec
//! comments instead of aborting, and generation falls back to direct
//! dependencies so a reviewable skeleton is still produced. Project-specific
//! assets, completions, man pages and build flags remain manual.

use std::collections::BTreeSet;
use std::fmt::Write as _;
use std::path::PathBuf;

use anyhow::{Result, anyhow, bail};
use semver::Version;
use takopack_core::util::calculate_compat_version;
use takopack_rust::cargo::source::{CargoSource, FromLocalArchive, remote::FromRemoteBuilder};
use takopack_rust::cargo::{DependencySource, Ecosystem, Output, Package, Process, TargetKind};
use tempfile::TempDir;

use super::output::{dependency_capabilities, normalize_name};
use super::spec::{package_summary, rpm_version, source_line};

const SPDX_HEADER: &str = "\
# SPDX-FileCopyrightText: (C) 2026 Institute of Software, Chinese Academy of Sciences (ISCAS)
# SPDX-FileCopyrightText: (C) 2026 openRuyi Project Contributors
#
# SPDX-License-Identifier: MulanPSL-2.0
";

#[derive(Default)]
struct BuildRequirements {
    requires: Vec<String>,
    comments: Vec<String>,
}

/// Load a workspace archive and print a binary RPM spec skeleton.
pub fn run(
    url: Option<String>,
    path: Option<PathBuf>,
    checksum: Option<String>,
    package: Option<String>,
) -> Result<()> {
    match (url, path) {
        (Some(url), None) => {
            let mut builder = FromRemoteBuilder::new(url);
            if let Some(checksum) = checksum {
                builder = builder.checksum(checksum);
            }
            run_source(builder.build(), package.as_deref())
        }
        (None, Some(path)) => {
            if checksum.is_some() {
                bail!("--checksum is only valid with --url");
            }
            run_source(FromLocalArchive::new(path), package.as_deref())
        }
        (Some(_), Some(_)) => bail!("--url and --path are mutually exclusive"),
        (None, None) => bail!("one of --url or --path is required"),
    }
}

fn run_source<S>(source: S, package: Option<&str>) -> Result<()>
where
    S: CargoSource,
{
    let tempdir = TempDir::with_prefix("takopack-binary-")?;
    let mut process = Process::from(source, tempdir.path());
    process.load()?;
    let output = process.output()?;
    let main = select_main(output, package)?;
    let requirements = build_requires(output)?;

    print!("{}", render_binary_spec(output, main, &requirements)?);
    Ok(())
}

fn select_main<'a>(output: &'a Output, package: Option<&str>) -> Result<&'a Package> {
    let main = match package {
        Some(name) => output
            .packages
            .iter()
            .find(|package| package.base.identity.name == name)
            .ok_or_else(|| anyhow!("package {name:?} is not in the workspace"))?,
        None => output
            .packages
            .iter()
            .find(|package| package_has_bin(package))
            .ok_or_else(|| anyhow!("workspace has no binary targets"))?,
    };

    if !package_has_bin(main) {
        bail!(
            "package {:?} has no binary targets",
            main.base.identity.name
        );
    }
    Ok(main)
}

fn package_has_bin(package: &Package) -> bool {
    package
        .base
        .targets
        .iter()
        .any(|target| target.kind == TargetKind::Binary)
}

fn workspace_bins(output: &Output) -> Result<Vec<&str>> {
    let mut bins: Vec<&str> = output
        .packages
        .iter()
        .flat_map(|package| {
            package
                .base
                .targets
                .iter()
                .filter(|target| target.kind == TargetKind::Binary)
                .map(|target| target.name.as_str())
        })
        .collect();
    bins.sort_unstable();

    if bins.is_empty() {
        bail!("workspace has no binary targets");
    }
    for pair in bins.windows(2) {
        if pair[0] == pair[1] {
            bail!("duplicate binary target {:?}", pair[0]);
        }
    }
    Ok(bins)
}

fn direct_requirements(output: &Output) -> (Vec<String>, Vec<String>) {
    let mut requires = BTreeSet::new();
    let mut comments = BTreeSet::new();

    for package in &output.packages {
        let dependencies = package.base.dependencies.iter().chain(
            package
                .base
                .features
                .iter()
                .flat_map(|feature| feature.dependencies.iter()),
        );

        for dependency in dependencies {
            match &dependency.source {
                DependencySource::CratesIo => {
                    let version = dependency
                        .lower_bound
                        .as_ref()
                        .map(|version| format!(" >= {version}"))
                        .unwrap_or_default();
                    for capability in dependency_capabilities(dependency) {
                        requires.insert(format!("crate({capability}){version}"));
                    }
                }
                DependencySource::Path => {}
                DependencySource::Git => {
                    comments.insert(fixme(format!(
                        "dependency {:?} comes from git; vendor it and add the required BuildRequires.",
                        dependency.package_name
                    )));
                }
                DependencySource::Registry { url } => {
                    comments.insert(fixme(format!(
                        "dependency {:?} uses non-crates.io registry {url}; vendor it and add the required BuildRequires.",
                        dependency.package_name
                    )));
                }
                DependencySource::PyPI => {
                    comments.insert(fixme(format!(
                        "dependency {:?} comes from PyPI; add the required BuildRequires.",
                        dependency.package_name
                    )));
                }
                DependencySource::Other => {
                    comments.insert(fixme(format!(
                        "dependency {:?} has an unsupported source; vendor it and add the required BuildRequires.",
                        dependency.package_name
                    )));
                }
            }
        }
    }

    (
        requires.into_iter().collect(),
        comments.into_iter().collect(),
    )
}

fn lock_source_comments(output: &Output) -> Result<Vec<String>> {
    let lock_path = output.root.join("Cargo.lock");
    let lock = match std::fs::read_to_string(&lock_path) {
        Ok(lock) => lock,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(error) => return Err(error.into()),
    };
    let lock: toml::Value = toml::from_str(&lock)?;

    let Some(packages) = lock.get("package").and_then(toml::Value::as_array) else {
        return Ok(Vec::new());
    };

    let mut comments = BTreeSet::new();
    for package in packages {
        let Some(source) = package.get("source").and_then(toml::Value::as_str) else {
            continue;
        };
        let name = package
            .get("name")
            .and_then(toml::Value::as_str)
            .unwrap_or("<unknown>");

        if source.starts_with("git+") {
            comments.insert(fixme(format!(
                "dependency {name:?} comes from git; vendor it and add the required BuildRequires."
            )));
        } else if !source.contains("crates.io") {
            comments.insert(fixme(format!(
                "dependency {name:?} uses unsupported source {source}; vendor it and add the required BuildRequires."
            )));
        }
    }

    Ok(comments.into_iter().collect())
}

fn full_requirements(output: &Output) -> Result<Vec<String>> {
    let mut command = cargo_metadata::MetadataCommand::new();
    command
        .manifest_path(output.root.join("Cargo.toml"))
        .current_dir(&output.root);
    let metadata = command.exec().map_err(|error| {
        anyhow!(
            "failed to resolve the full dependency graph; a git or other non-crates.io source may require vendoring: {error}"
        )
    })?;

    requirements_from_packages(metadata.packages.iter().map(|package| {
        (
            package.name.as_ref(),
            &package.version,
            package.source.as_ref().map(|source| source.repr.as_str()),
        )
    }))
}

fn build_requires(output: &Output) -> Result<BuildRequirements> {
    let (requires, mut comments) = direct_requirements(output);

    match lock_source_comments(output) {
        Ok(lock_comments) => comments.extend(lock_comments),
        Err(error) => comments.push(fixme(format!(
            "could not inspect Cargo.lock: {error}; BuildRequires may be incomplete."
        ))),
    }
    comments.sort();
    comments.dedup();

    if comments.is_empty() {
        match full_requirements(output) {
            Ok(full) => return Ok(BuildRequirements {
                requires: full,
                comments,
            }),
            Err(error) => comments.push(fixme(format!(
                "could not resolve the full dependency graph: {error}; BuildRequires may be incomplete."
            ))),
        }
    }

    Ok(BuildRequirements { requires, comments })
}

fn fixme(message: impl AsRef<str>) -> String {
    format!("# FIXME: {}", message.as_ref().replace('\n', " "))
}

fn workspace_rust_version(output: &Output) -> Option<&Version> {
    output
        .packages
        .iter()
        .filter_map(|package| match &package.ecosystem {
            Ecosystem::Rust(package) => package.rust_version.as_ref(),
            _ => None,
        })
        .max()
}

fn requirements_from_packages<'a>(
    packages: impl Iterator<Item = (&'a str, &'a Version, Option<&'a str>)>,
) -> Result<Vec<String>> {
    let mut requirements = BTreeSet::new();

    for (name, version, source) in packages {
        let Some(source) = source else {
            continue;
        };

        if !source.contains("crates.io") {
            bail!(
                "dependency {name:?} uses unsupported source {source}; vendor it before generating the spec"
            );
        }

        let capability = format!(
            "crate({}-{})",
            normalize_name(name),
            calculate_compat_version(version)
        );
        requirements.insert(format!("{capability} >= {version}"));
    }

    Ok(requirements.into_iter().collect())
}

fn render_binary_spec(
    output: &Output,
    main: &Package,
    requirements: &BuildRequirements,
) -> Result<String> {
    let bins = workspace_bins(output)?;

    let crate_name = normalize_name(&main.base.identity.name);
    let summary =
        if main.base.description.description.is_some() || main.base.description.summary.is_some() {
            package_summary(main)
        } else {
            format!("Rust application \"{}\"", main.base.identity.name)
        };
    let license = main
        .base
        .description
        .license
        .clone()
        .unwrap_or_else(|| "FIXME".to_owned());
    let url = main
        .base
        .description
        .url
        .clone()
        .unwrap_or_else(|| "FIXME".to_owned());
    let description = main
        .base
        .description
        .description
        .as_deref()
        .or(main.base.description.summary.as_deref())
        .unwrap_or("%{summary}")
        .trim();

    let mut spec = String::new();
    spec.push_str(SPDX_HEADER);
    writeln!(spec).unwrap();
    writeln!(spec, "Name:           {crate_name}").unwrap();
    let version = main
        .base
        .identity
        .version
        .as_semver()
        .expect("Rust package version must be SemVer");
    writeln!(spec, "Version:        {}", rpm_version(version)).unwrap();
    writeln!(spec, "Release:        %autorelease").unwrap();
    writeln!(spec, "Summary:        {summary}").unwrap();
    writeln!(spec, "License:        {license}").unwrap();
    writeln!(spec, "URL:            {url}").unwrap();
    if let Some(repository) = &main.base.description.vcs {
        let repository = repository
            .strip_prefix("git+")
            .or_else(|| repository.strip_prefix("git:"))
            .unwrap_or(repository);
        writeln!(spec, "VCS:            git:{repository}").unwrap();
    }
    writeln!(
        spec,
        "#!RemoteAsset:  sha256:{}",
        output.source.checksum.as_deref().unwrap_or("FIXME")
    )
    .unwrap();
    writeln!(spec, "{}", source_line(output)).unwrap();
    writeln!(spec, "BuildSystem:    rust").unwrap();
    writeln!(spec).unwrap();
    writeln!(spec, "BuildRequires:  rust-rpm-macros").unwrap();
    match workspace_rust_version(output) {
        Some(version) => {
            writeln!(spec, "BuildRequires:  rust >= {version}").unwrap();
            writeln!(spec, "BuildRequires:  cargo >= {version}").unwrap();
        }
        None => {
            writeln!(spec, "BuildRequires:  rust").unwrap();
            writeln!(spec, "BuildRequires:  cargo").unwrap();
        }
    }
    for comment in &requirements.comments {
        writeln!(spec, "{comment}").unwrap();
    }
    for requirement in &requirements.requires {
        writeln!(spec, "BuildRequires:  {requirement}").unwrap();
    }
    writeln!(spec).unwrap();
    writeln!(spec, "%description").unwrap();
    writeln!(spec, "{description}").unwrap();

    writeln!(spec).unwrap();
    writeln!(spec, "%build -p").unwrap();

    writeln!(spec).unwrap();
    writeln!(spec, "%install").unwrap();
    for bin in &bins {
        writeln!(
            spec,
            "install -Dm0755 target/release/{bin} %{{buildroot}}%{{_bindir}}/{bin}"
        )
        .unwrap();
    }

    writeln!(spec).unwrap();
    writeln!(spec, "%files").unwrap();
    if let Some(readme) = &main.base.readme {
        writeln!(spec, "%doc {}", readme.display()).unwrap();
    }
    if let Some(license_file) = &main.base.license_file {
        writeln!(spec, "%license {}", license_file.display()).unwrap();
    }
    for bin in &bins {
        writeln!(spec, "%{{_bindir}}/{bin}").unwrap();
    }

    writeln!(spec).unwrap();
    writeln!(spec, "%changelog").unwrap();
    writeln!(spec, "%autochangelog").unwrap();

    Ok(spec)
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use semver::VersionReq;
    use takopack_rust::cargo::{
        Dependency, DependencyKind, DependencySource, Ecosystem, Feature, Output, Package,
        PackageBase, PackageDescription, PackageIdentity, PackageVersion, RustPackage,
        SourceArtifact, Target, TargetKind, VersionRequirement,
    };

    use super::*;

    fn package(name: &str, bins: &[&str]) -> Package {
        Package {
            base: PackageBase {
                identity: PackageIdentity {
                    name: name.to_owned(),
                    version: PackageVersion::Semver(Version::parse("1.2.3").unwrap()),
                },
                description: PackageDescription {
                    summary: None,
                    license: Some("MIT".to_owned()),
                    url: Some("https://example.com/app".to_owned()),
                    vcs: Some("https://example.com/app.git".to_owned()),
                    description: Some("Blazing fast terminal file manager".to_owned()),
                },
                targets: bins
                    .iter()
                    .map(|bin| Target {
                        name: (*bin).to_owned(),
                        kind: TargetKind::Binary,
                        path: None,
                    })
                    .collect(),
                dependencies: Vec::new(),
                features: Vec::<Feature>::new(),
                readme: Some(PathBuf::from("README.md")),
                license_file: None,
            },
            ecosystem: Ecosystem::Rust(RustPackage {
                rust_version: None,
                links: None,
            }),
        }
    }

    fn dependency(name: &str, source: DependencySource) -> Dependency {
        Dependency {
            package_name: name.to_owned(),
            features: Vec::new(),
            default_features: false,
            requirement: VersionRequirement::Semver(VersionReq::parse("*").unwrap()),
            lower_bound: Some(Version::parse("1.0.0").unwrap()),
            kind: DependencyKind::Normal,
            source,
        }
    }

    fn output() -> Output {
        Output {
            source: SourceArtifact {
                path: PathBuf::from("/tmp/source.tar.gz"),
                filename: Some("app-1.2.3.tar.gz".to_owned()),
                checksum: Some("deadbeef".to_owned()),
                url: Some("https://example.com/app-1.2.3.tar.gz".to_owned()),
            },
            root: PathBuf::from("/tmp/app"),
            packages: vec![package("yazi", &["yazi", "ya"])],
        }
    }

    #[test]
    fn renders_binary_spec_sections() {
        let output = output();
        let spec = render_binary_spec(&output, &output.packages[0], &BuildRequirements::default())
            .unwrap();

        assert!(spec.contains("Name:           yazi"));
        assert!(spec.contains("Version:        1.2.3"));
        assert!(spec.contains("BuildSystem:    rust"));
        assert!(spec.contains("Source:         https://example.com/app-1.2.3.tar.gz"));
        assert!(spec.contains("BuildRequires:  rust-rpm-macros"));
        assert!(spec.contains("install -Dm0755 target/release/yazi"));
        assert!(spec.contains("install -Dm0755 target/release/ya"));
        assert!(spec.contains("%{_bindir}/yazi"));
        assert!(spec.contains("%{_bindir}/ya"));
        assert!(
            !spec
                .lines()
                .any(|line| line.starts_with("BuildRequires:") && line.contains("crate("))
        );
        assert!(!spec.contains("cargo/registry"));
        assert!(spec.contains("%changelog"));
    }

    #[test]
    fn generates_crates_io_build_requires() {
        let version = Version::parse("1.0.0").unwrap();
        let requirements = requirements_from_packages(
            [(
                "serde_core",
                &version,
                Some("registry+https://github.com/rust-lang/crates.io-index"),
            )]
            .into_iter(),
        )
        .unwrap();

        assert_eq!(
            requirements,
            vec!["crate(serde-core-1) >= 1.0.0".to_owned()]
        );
    }

    #[test]
    fn comments_on_git_and_foreign_registry_dependencies() {
        let mut output = output();
        output.packages[0].base.dependencies = vec![dependency("git-dep", DependencySource::Git)];
        let (requires, comments) = direct_requirements(&output);
        assert!(requires.is_empty());
        assert!(
            comments
                .iter()
                .any(|comment| comment.contains("git-dep") && comment.contains("git"))
        );

        output.packages[0].base.dependencies = vec![dependency(
            "custom-registry-dep",
            DependencySource::Registry {
                url: "https://example.com/index".to_owned(),
            },
        )];
        let (requires, comments) = direct_requirements(&output);
        assert!(requires.is_empty());
        assert!(
            comments
                .iter()
                .any(|comment| comment.contains("custom-registry-dep"))
        );
    }

    #[test]
    fn fallback_wraps_crates_io_capabilities() {
        let mut output = output();
        output.packages[0].base.dependencies =
            vec![dependency("serde_core", DependencySource::CratesIo)];

        let (requires, comments) = direct_requirements(&output);
        assert_eq!(requires, vec!["crate(serde-core-1) >= 1.0.0".to_owned()]);
        assert!(comments.is_empty());
    }

    #[test]
    fn ignores_internal_path_dependencies() {
        let mut output = output();
        output.packages[0].base.dependencies = vec![dependency("internal", DependencySource::Path)];

        let spec = render_binary_spec(&output, &output.packages[0], &BuildRequirements::default())
            .unwrap();
        assert!(!spec.contains("crate(internal-1)"));
    }

    #[test]
    fn comments_on_git_packages_from_the_lockfile() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(
            dir.path().join("Cargo.lock"),
            r#"
version = 4

[[package]]
name = "git-dep"
version = "0.1.0"
source = "git+https://example.com/git-dep#abc"
"#,
        )
        .unwrap();

        let output = Output {
            root: dir.path().to_path_buf(),
            ..output()
        };
        let comments = lock_source_comments(&output).unwrap();
        assert!(comments.iter().any(|comment| comment.contains("git-dep")));
    }

    #[test]
    fn renders_vendor_comments_in_the_spec() {
        let mut output = output();
        output.packages[0].base.dependencies = vec![dependency("git-dep", DependencySource::Git)];

        let requirements = build_requires(&output).unwrap();
        let spec = render_binary_spec(&output, &output.packages[0], &requirements).unwrap();

        assert!(spec.contains("# FIXME: dependency \"git-dep\" comes from git"));
        assert!(!spec.contains("BuildRequires:  crate(git-dep"));
    }

    #[test]
    fn uses_the_highest_workspace_rust_version() {
        let mut output = output();
        let Ecosystem::Rust(rust) = &mut output.packages[0].ecosystem else {
            panic!("expected Rust package");
        };
        rust.rust_version = Some(Version::parse("1.80.0").unwrap());
        let mut second = package("tool", &["tool"]);
        let Ecosystem::Rust(rust) = &mut second.ecosystem else {
            panic!("expected Rust package");
        };
        rust.rust_version = Some(Version::parse("1.90.0").unwrap());
        output.packages.push(second);

        let spec = render_binary_spec(&output, &output.packages[0], &BuildRequirements::default())
            .unwrap();
        assert!(spec.contains("BuildRequires:  rust >= 1.90.0"));
        assert!(spec.contains("BuildRequires:  cargo >= 1.90.0"));
    }

    #[test]
    fn rejects_workspace_without_bins() {
        let output = Output {
            packages: vec![package("library-only", &[])],
            ..output()
        };

        assert!(select_main(&output, None).is_err());
        assert!(
            render_binary_spec(&output, &output.packages[0], &BuildRequirements::default())
                .is_err()
        );
    }

    #[test]
    fn selected_package_controls_spec_identity() {
        let output = Output {
            packages: vec![
                package("first", &["first-bin"]),
                package("second", &["second-bin"]),
            ],
            ..output()
        };
        let selected = select_main(&output, Some("second")).unwrap();
        let spec = render_binary_spec(&output, selected, &BuildRequirements::default()).unwrap();

        assert!(spec.contains("Name:           second"));
        assert!(spec.contains("target/release/first-bin"));
        assert!(spec.contains("target/release/second-bin"));
    }
}
