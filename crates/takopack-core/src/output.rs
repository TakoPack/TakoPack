//! Canonical output boundary for every language frontend.
//!
//! The language crates parse their ecosystem and return these types.  The
//! packaging layer (`takopack`) consumes them and applies RPM policy.  Nothing
//! in this module knows about spec files, RPM capabilities or `%files`.
//!
//! A package is split into language-neutral [`PackageBase`] data and an
//! [`Ecosystem`] extension.  This keeps common fields shared without forcing
//! Rust-only or Python-only concepts into the base type.

use std::path::PathBuf;

use semver::{Version, VersionReq};

use crate::package::{PackageDescription, PackageIdentity, SourceArtifact};

/// Canonical output of one language frontend.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Output {
    /// Source artifact the output was loaded from.
    pub source: SourceArtifact,
    /// Root directory of the loaded workspace/package.
    pub root: PathBuf,
    /// Packages in the output. A Python sdist usually has exactly one.
    pub packages: Vec<Package>,
}

/// Canonical package data.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Package {
    /// Language-neutral package data.
    pub base: PackageBase,
    /// Ecosystem-specific extension.
    pub ecosystem: Ecosystem,
}

/// Language-neutral package data.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PackageBase {
    /// Package identity.
    pub identity: PackageIdentity,
    /// Human-facing metadata.
    pub description: PackageDescription,
    /// Build targets exposed by the package.
    ///
    /// Rust libraries/binaries/proc-macros are represented here. Python source
    /// distributions currently have no build-target entries.
    pub targets: Vec<Target>,
    /// Dependencies needed by the base package.
    pub dependencies: Vec<Dependency>,
    /// Features/extras exposed by the package.
    pub features: Vec<Feature>,
    /// Readme path relative to the package root.
    pub readme: Option<PathBuf>,
    /// License file path relative to the package root.
    pub license_file: Option<PathBuf>,
}

/// Ecosystem-specific package data.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Ecosystem {
    /// Rust/Cargo package.
    Rust(RustPackage),
    /// Python/PyPI package.
    Python(PythonPackage),
}

/// Rust-specific package data.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RustPackage {
    /// Minimum supported Rust version, when declared.
    pub rust_version: Option<Version>,
    /// Native library linked by the package, when declared.
    pub links: Option<String>,
}

/// Python-specific package data.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PythonPackage {
    /// Distribution name on PyPI, when it differs from the package name.
    pub pypi_name: Option<String>,
}

/// One build target of a package.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Target {
    /// Target name.
    pub name: String,
    /// Target kind.
    pub kind: TargetKind,
    /// Source path, when the language frontend exposes one.
    pub path: Option<PathBuf>,
}

/// Kind of a build target.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum TargetKind {
    /// Library target.
    Library,
    /// Executable target.
    Binary,
    /// Procedural macro target.
    ProcMacro,
}

/// A dependency of a package or feature.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Dependency {
    /// Package name of the dependency.
    pub package_name: String,
    /// Features requested from the dependency.
    pub features: Vec<String>,
    /// Whether the dependency's default features are enabled.
    pub default_features: bool,
    /// Version requirement in the dependency's native syntax.
    pub requirement: VersionRequirement,
    /// Approximate lower bound of the version requirement.
    pub lower_bound: Option<Version>,
    /// Dependency kind.
    pub kind: DependencyKind,
    /// Where the dependency comes from.
    pub source: DependencySource,
}

/// A version requirement expressed in the language's native syntax.
///
/// `Raw` keeps the door open for PEP 440 and other non-SemVer syntaxes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum VersionRequirement {
    /// SemVer requirement, as used by Cargo.
    Semver(VersionReq),
    /// Raw requirement for ecosystems that do not use SemVer.
    Raw(String),
}

/// Dependency kind.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum DependencyKind {
    /// Regular/runtime dependency.
    Normal,
    /// Build-time dependency.
    Build,
    /// Development-only dependency.
    Dev,
}

/// Where a dependency comes from.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum DependencySource {
    /// The crates.io registry.
    CratesIo,
    /// PyPI.
    PyPI,
    /// Another package registry.
    Registry {
        /// Registry URL as reported by the language frontend.
        url: String,
    },
    /// A path dependency.
    Path,
    /// A git dependency.
    Git,
    /// Any other source.
    Other,
}

/// One feature or extra of a package.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Feature {
    /// Feature name.
    pub name: String,
    /// Other features reachable from this feature.
    pub features: Vec<String>,
    /// External dependencies activated by this feature.
    pub dependencies: Vec<Dependency>,
}

#[cfg(test)]
mod tests {
    use crate::package::PackageVersion;

    use super::*;

    fn source() -> SourceArtifact {
        SourceArtifact {
            path: PathBuf::from("/tmp/source.tar.gz"),
            filename: Some("demo-1.2.3.tar.gz".to_owned()),
            checksum: Some("a".repeat(64)),
            url: Some("https://example.com/demo-1.2.3.tar.gz".to_owned()),
        }
    }

    fn dependency() -> Dependency {
        Dependency {
            package_name: "serde".to_owned(),
            features: vec!["derive".to_owned()],
            default_features: true,
            requirement: VersionRequirement::Semver(VersionReq::parse("^1").unwrap()),
            lower_bound: Some(Version::parse("1.0.0").unwrap()),
            kind: DependencyKind::Normal,
            source: DependencySource::CratesIo,
        }
    }

    #[test]
    fn rust_package_uses_base_and_rust_extension() {
        let package = Package {
            base: PackageBase {
                identity: PackageIdentity {
                    name: "demo".to_owned(),
                    version: PackageVersion::Semver(Version::parse("1.2.3").unwrap()),
                },
                description: PackageDescription {
                    summary: Some("A demo".to_owned()),
                    ..PackageDescription::default()
                },
                targets: vec![Target {
                    name: "demo".to_owned(),
                    kind: TargetKind::Binary,
                    path: Some(PathBuf::from("src/main.rs")),
                }],
                dependencies: vec![dependency()],
                features: vec![Feature {
                    name: "default".to_owned(),
                    features: vec!["extra".to_owned()],
                    dependencies: Vec::new(),
                }],
                readme: Some(PathBuf::from("README.md")),
                license_file: None,
            },
            ecosystem: Ecosystem::Rust(RustPackage {
                rust_version: Some(Version::parse("1.80.0").unwrap()),
                links: None,
            }),
        };

        assert!(matches!(package.ecosystem, Ecosystem::Rust(_)));
        assert_eq!(package.base.targets[0].kind, TargetKind::Binary);
        assert_eq!(
            package.base.dependencies[0].source,
            DependencySource::CratesIo
        );
    }

    #[test]
    fn python_package_uses_base_and_python_extension() {
        let package = Package {
            base: PackageBase {
                identity: PackageIdentity {
                    name: "demo".to_owned(),
                    version: PackageVersion::Semver(Version::parse("1.2.3").unwrap()),
                },
                description: PackageDescription {
                    summary: Some("A demo".to_owned()),
                    ..PackageDescription::default()
                },
                targets: Vec::new(),
                dependencies: Vec::new(),
                features: Vec::new(),
                readme: None,
                license_file: None,
            },
            ecosystem: Ecosystem::Python(PythonPackage {
                pypi_name: Some("demo-dist".to_owned()),
            }),
        };

        let output = Output {
            source: source(),
            root: PathBuf::from("/tmp/demo"),
            packages: vec![package],
        };

        assert_eq!(output.packages.len(), 1);
        assert!(matches!(output.packages[0].ecosystem, Ecosystem::Python(_)));
        let Ecosystem::Python(python) = &output.packages[0].ecosystem else {
            panic!("expected Python ecosystem");
        };
        assert_eq!(python.pypi_name.as_deref(), Some("demo-dist"));
    }

    #[test]
    fn raw_python_requirements_are_representable() {
        let requirement = VersionRequirement::Raw(">=3.9,<4".to_owned());
        assert_eq!(requirement, VersionRequirement::Raw(">=3.9,<4".to_owned()));
    }
}

/// Fully resolved dependency data for Rust packaging.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Resolution {
    /// Registry dependencies with resolved versions.
    pub dependencies: Vec<ResolvedDependency>,
    /// Dependencies that need manual vendoring.
    pub unsupported: Vec<UnsupportedDependency>,
    /// A note when the resolution could only be produced partially.
    pub note: Option<String>,
}

/// One resolved registry dependency.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ResolvedDependency {
    /// Package name.
    pub name: String,
    /// Resolved version.
    pub version: Version,
    /// Dependency source.
    pub source: DependencySource,
}

/// One dependency that cannot be represented by a normal registry BuildRequires.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UnsupportedDependency {
    /// Package name.
    pub name: String,
    /// Dependency source.
    pub source: DependencySource,
}
