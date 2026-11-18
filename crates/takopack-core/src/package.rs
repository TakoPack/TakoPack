//! Language-neutral package data shared across the ecosystem crates.
//!
//! These types are the data boundary between the language-specific parsers
//! (`takopack-rust`, `takopack-python`) and the packaging layer (`takopack`).
//! They deliberately contain no RPM policy, spec text or Cargo/PyPI details.
//!
//! Optional string fields are optional because the same boundary is filled by
//! different ecosystems: a local archive may have no URL, and a package may
//! not publish a summary or a VCS URL.

use std::path::PathBuf;

use semver::Version;

/// The identity of one package.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PackageIdentity {
    /// Package name as published by the ecosystem.
    pub name: String,
    /// Package version.
    pub version: Version,
}

/// The source artifact a package was read from.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SourceArtifact {
    /// Local path of the fetched/extracted artifact.
    pub path: PathBuf,
    /// Original archive filename, when known.
    pub filename: Option<String>,
    /// SHA-256 checksum in lowercase hexadecimal, when known.
    pub checksum: Option<String>,
    /// Source URL, when the artifact has one.
    pub url: Option<String>,
}

/// Human-facing metadata used to render a package description.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PackageDescription {
    /// One-line summary.
    pub summary: Option<String>,
    /// License expression or raw license text.
    pub license: Option<String>,
    /// Project URL.
    pub url: Option<String>,
    /// Version-control URL.
    pub vcs: Option<String>,
    /// Long description.
    pub description: Option<String>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn description_fields_can_be_absent() {
        let description = PackageDescription::default();
        assert_eq!(description.summary, None);
        assert_eq!(description.license, None);
        assert_eq!(description.url, None);
        assert_eq!(description.vcs, None);
        assert_eq!(description.description, None);
    }

    #[test]
    fn source_artifact_allows_missing_optional_strings() {
        let artifact = SourceArtifact {
            path: PathBuf::from("/tmp/source.tar.gz"),
            filename: None,
            checksum: None,
            url: None,
        };
        assert_eq!(artifact.filename, None);
        assert_eq!(artifact.checksum, None);
        assert_eq!(artifact.url, None);
    }

    #[test]
    fn identity_keeps_name_and_version() {
        let identity = PackageIdentity {
            name: "demo".to_owned(),
            version: Version::parse("1.2.3").unwrap(),
        };
        assert_eq!(identity.name, "demo");
        assert_eq!(identity.version.to_string(), "1.2.3");
    }
}
