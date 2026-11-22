//! CLI entry point for binary/workspace Rust specs.

use std::collections::BTreeSet;
use std::path::PathBuf;

use crate::rpm::version::calculate_compat_version;
use anyhow::{Result, anyhow, bail};
use takopack_core::Resolution;
use takopack_rust::cargo::source::{CargoSource, FromLocalArchive, remote::FromRemoteBuilder};
use takopack_rust::cargo::{DependencySource, Output, Package, Process, TargetKind};
use tempfile::TempDir;

use crate::rpm::binary::{BuildRequirements, render};
use crate::rpm::dependencies::normalize_name;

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
    let resolution = process.resolve()?.clone();
    let output = process.output()?;
    let main = select_main(output, package)?;
    let requirements = build_requirements(&resolution);

    print!("{}", render(output, main, &requirements)?);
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

fn build_requirements(resolution: &Resolution) -> BuildRequirements {
    let mut requires = BTreeSet::new();
    let mut comments = BTreeSet::new();

    for dependency in &resolution.dependencies {
        if dependency.source != DependencySource::CratesIo {
            continue;
        }
        let capability = format!(
            "crate({}-{})",
            normalize_name(&dependency.name),
            calculate_compat_version(&dependency.version)
        );
        requires.insert(format!("{capability} >= {}", dependency.version));
    }

    for dependency in &resolution.unsupported {
        let message = match &dependency.source {
            DependencySource::Git => format!(
                "dependency {:?} comes from git; vendor it and add the required BuildRequires.",
                dependency.name
            ),
            DependencySource::Registry { url } => format!(
                "dependency {:?} uses non-crates.io registry {url}; vendor it and add the required BuildRequires.",
                dependency.name
            ),
            DependencySource::PyPI => format!(
                "dependency {:?} comes from PyPI; add the required BuildRequires.",
                dependency.name
            ),
            _ => format!(
                "dependency {:?} has an unsupported source; vendor it and add the required BuildRequires.",
                dependency.name
            ),
        };
        comments.insert(fixme(message));
    }
    if let Some(note) = &resolution.note {
        comments.insert(fixme(note));
    }

    BuildRequirements {
        requires: requires.into_iter().collect(),
        comments: comments.into_iter().collect(),
    }
}

fn fixme(message: impl AsRef<str>) -> String {
    format!("# FIXME: {}", message.as_ref().replace('\n', " "))
}

#[cfg(test)]
mod tests {
    use semver::Version;
    use takopack_core::{ResolvedDependency, UnsupportedDependency};
    use takopack_rust::cargo::{
        Ecosystem, PackageBase, PackageDescription, PackageIdentity, PackageVersion, RustPackage,
        SourceArtifact, Target,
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
                features: Vec::new(),
                readme: Some(PathBuf::from("README.md")),
                license_file: None,
            },
            ecosystem: Ecosystem::Rust(RustPackage {
                rust_version: None,
                links: None,
            }),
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

    fn resolution() -> Resolution {
        Resolution {
            dependencies: vec![ResolvedDependency {
                name: "serde_core".to_owned(),
                version: Version::parse("1.0.229").unwrap(),
                source: DependencySource::CratesIo,
            }],
            unsupported: vec![UnsupportedDependency {
                name: "git-dep".to_owned(),
                source: DependencySource::Git,
            }],
            note: None,
        }
    }

    #[test]
    fn renders_binary_spec_sections() {
        let output = output();
        let requirements = build_requirements(&resolution());
        let spec = render(&output, &output.packages[0], &requirements).unwrap();

        assert!(spec.contains("Name:           yazi"));
        assert!(spec.contains("Version:        1.2.3"));
        assert!(spec.contains("BuildSystem:    rust"));
        assert!(spec.contains("Source:         https://example.com/app-1.2.3.tar.gz"));
        assert!(spec.contains("BuildRequires:  rust-rpm-macros"));
        assert!(spec.contains("install -Dm0755 target/release/yazi"));
        assert!(spec.contains("install -Dm0755 target/release/ya"));
        assert!(spec.contains("%{_bindir}/yazi"));
        assert!(spec.contains("%{_bindir}/ya"));
        assert!(spec.contains("BuildRequires:  crate(serde-core-1) >= 1.0.229"));
        assert!(spec.contains("# FIXME: dependency \"git-dep\" comes from git"));
        assert!(!spec.contains("cargo/registry"));
        assert!(spec.contains("%changelog"));
    }

    #[test]
    fn comments_unsupported_sources_and_notes() {
        let mut resolution = resolution();
        resolution.unsupported[0].source = DependencySource::Registry {
            url: "https://example.com/index".to_owned(),
        };
        resolution.note = Some("partial resolution".to_owned());
        let requirements = build_requirements(&resolution);

        assert!(
            requirements
                .comments
                .iter()
                .any(|line| line.contains("non-crates.io registry"))
        );
        assert!(
            requirements
                .comments
                .iter()
                .any(|line| line.contains("partial resolution"))
        );
    }

    #[test]
    fn fallback_wraps_crates_io_capabilities() {
        let requirements = build_requirements(&resolution());
        assert_eq!(
            requirements.requires,
            vec!["crate(serde-core-1) >= 1.0.229".to_owned()]
        );
    }

    #[test]
    fn rejects_workspace_without_bins() {
        let output = Output {
            packages: vec![package("library-only", &[])],
            ..output()
        };

        assert!(select_main(&output, None).is_err());
        assert!(render(&output, &output.packages[0], &BuildRequirements::default()).is_err());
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
        let spec = render(&output, selected, &BuildRequirements::default()).unwrap();

        assert!(spec.contains("Name:           second"));
        assert!(spec.contains("target/release/first-bin"));
        assert!(spec.contains("target/release/second-bin"));
    }
}
