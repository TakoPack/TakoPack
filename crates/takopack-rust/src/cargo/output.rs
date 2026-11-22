//! Projection from parsed Cargo metadata to the canonical output boundary.

use takopack_core::{
    Dependency, DependencyKind, DependencySource, Ecosystem, Feature, Output, Package, PackageBase,
    PackageDescription, PackageIdentity, PackageVersion, RustPackage, SourceArtifact, Target,
    TargetKind, VersionRequirement,
};

use crate::cargo::{
    metadata::{
        Dependency as MetadataDependency, DependencyKind as MetadataDependencyKind, FeatureClosure,
        PackageMetadata, WorkspaceMetadata, target::Target as MetadataTarget,
    },
    source::ArchiveMetadata,
};

/// Build canonical output from parsed metadata and its source archive.
pub(crate) fn from_metadata(metadata: WorkspaceMetadata, source: &ArchiveMetadata) -> Output {
    Output {
        source: source_artifact(source),
        root: metadata.workspace_root,
        packages: metadata
            .packages
            .iter()
            .map(Package::from_metadata)
            .collect(),
    }
}

trait FromMetadata {
    fn from_metadata(package: &PackageMetadata) -> Self;
}

impl FromMetadata for Package {
    fn from_metadata(package: &PackageMetadata) -> Self {
        let base = PackageBase {
            identity: PackageIdentity {
                name: package.name.clone(),
                version: PackageVersion::Semver(package.version.clone()),
            },
            description: PackageDescription {
                summary: None,
                license: package.license.clone(),
                url: package
                    .homepage
                    .clone()
                    .or_else(|| package.repository.clone()),
                vcs: package.repository.clone(),
                description: package.description.clone(),
            },
            targets: package.targets.iter().filter_map(output_target).collect(),
            dependencies: base_dependencies(package),
            features: package
                .features
                .iter()
                .filter(|(name, _)| !name.is_empty())
                .map(|(name, _)| output_feature(package, name))
                .collect(),
            readme: package.readme.clone(),
            license_file: package.license_file.clone(),
        };

        Self {
            base,
            ecosystem: Ecosystem::Rust(RustPackage {
                rust_version: package.rust_version.clone(),
                links: package.links.clone(),
            }),
        }
    }
}

fn source_artifact(source: &ArchiveMetadata) -> SourceArtifact {
    SourceArtifact {
        path: source.path.clone(),
        filename: source
            .path
            .file_name()
            .map(|name| name.to_string_lossy().into_owned()),
        checksum: Some(source.checksum.clone()),
        url: source.url.clone(),
    }
}

fn output_target(target: &MetadataTarget) -> Option<Target> {
    let kind = if target.is_proc_macro() {
        TargetKind::ProcMacro
    } else if target.is_library() {
        TargetKind::Library
    } else if target.is_binary() {
        TargetKind::Binary
    } else {
        return None;
    };

    Some(Target {
        name: target.name.clone(),
        kind,
        path: Some(target.src_path.clone()),
    })
}

fn base_dependencies(package: &PackageMetadata) -> Vec<Dependency> {
    let base: Vec<&MetadataDependency> = package
        .base_dependencies()
        .filter(|dependency| !is_ignored(dependency))
        .collect();

    normalize(
        base.iter()
            .map(|dependency| output_dependency(dependency, None))
            .collect(),
    )
}

fn output_feature(package: &PackageMetadata, name: &str) -> Feature {
    let closure = package.feature_closure(name);
    Feature {
        name: name.to_owned(),
        features: closure
            .as_ref()
            .map(|closure| {
                closure
                    .features
                    .iter()
                    .filter(|candidate| *candidate != name)
                    .cloned()
                    .collect()
            })
            .unwrap_or_default(),
        dependencies: closure
            .as_ref()
            .map(|closure| feature_dependencies(closure, package))
            .unwrap_or_default(),
    }
}

fn feature_dependencies(
    closure: &FeatureClosure<'_>,
    package: &PackageMetadata,
) -> Vec<Dependency> {
    let base: Vec<&MetadataDependency> = package
        .base_dependencies()
        .filter(|dependency| !is_ignored(dependency))
        .collect();

    let dependencies = closure
        .dependencies
        .iter()
        .filter(|resolved| {
            let dependency = resolved.dependency;
            !is_ignored(dependency)
                && !covered_by_base(dependency, resolved.feature.as_deref(), &base)
        })
        .map(|resolved| output_dependency(resolved.dependency, resolved.feature.as_deref()))
        .collect();

    normalize(dependencies)
}

fn covered_by_base(
    dependency: &MetadataDependency,
    requested_feature: Option<&str>,
    base: &[&MetadataDependency],
) -> bool {
    base.iter().any(|base_dependency| {
        base_dependency.toml_name == dependency.toml_name
            && base_dependency.kind == dependency.kind
            && base_dependency.platform == dependency.platform
            && requested_feature.is_none_or(|feature| {
                base_dependency
                    .features
                    .iter()
                    .any(|base_feature| base_feature == feature)
            })
    })
}

fn output_dependency(
    dependency: &MetadataDependency,
    requested_feature: Option<&str>,
) -> Dependency {
    let mut features = dependency.features.clone();
    if let Some(feature) = requested_feature {
        features.push(feature.to_owned());
    }
    features.sort();
    features.dedup();

    Dependency {
        package_name: dependency.package_name.clone(),
        features,
        default_features: dependency.default_features,
        requirement: VersionRequirement::Semver(dependency.requirement.clone()),
        lower_bound: dependency.lower_bound.clone(),
        kind: dependency_kind(dependency.kind),
        source: dependency_source(dependency),
    }
}

fn dependency_kind(kind: MetadataDependencyKind) -> DependencyKind {
    match kind {
        MetadataDependencyKind::Normal => DependencyKind::Normal,
        MetadataDependencyKind::Build => DependencyKind::Build,
        MetadataDependencyKind::Dev => DependencyKind::Dev,
    }
}

fn dependency_source(dependency: &MetadataDependency) -> DependencySource {
    if dependency.path.is_some() {
        return DependencySource::Path;
    }

    match dependency.source.as_deref() {
        Some(source) if source.starts_with("registry+") || source.starts_with("sparse+") => {
            let url = source.split_once('+').map(|(_, url)| url).unwrap_or(source);
            if url.contains("crates.io") {
                DependencySource::CratesIo
            } else {
                DependencySource::Registry {
                    url: url.to_owned(),
                }
            }
        }
        Some(source) if source.starts_with("git+") => DependencySource::Git,
        Some(_) => DependencySource::Other,
        None => DependencySource::Other,
    }
}

fn is_ignored(dependency: &MetadataDependency) -> bool {
    !dependency.enabled
        || dependency.kind == MetadataDependencyKind::Dev
        || is_special_crate(&dependency.package_name)
}

fn is_special_crate(package_name: &str) -> bool {
    matches!(
        package_name.replace('_', "-").as_str(),
        "rustc-std-workspace-core" | "rustc-std-workspace-alloc" | "rustc-std-workspace-std"
    )
}

fn normalize(mut dependencies: Vec<Dependency>) -> Vec<Dependency> {
    for dependency in &mut dependencies {
        dependency.features.sort();
        dependency.features.dedup();
    }

    dependencies.sort_by(|left, right| {
        left.package_name
            .cmp(&right.package_name)
            .then_with(|| left.kind.cmp(&right.kind))
            .then_with(|| left.source.cmp(&right.source))
            .then_with(|| left.lower_bound.cmp(&right.lower_bound))
            .then_with(|| left.features.cmp(&right.features))
    });
    dependencies.dedup();
    dependencies
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use crate::cargo::{metadata::from_metadata, source::ArchiveMetadata};

    use super::*;

    fn metadata() -> WorkspaceMetadata {
        let target = |name: &str, kinds: &[&str]| {
            json!({
                "kind": kinds,
                "crate_types": kinds,
                "name": name,
                "src_path": format!("/ws/demo/{name}.rs"),
                "edition": "2021",
                "doc": true,
                "doctest": true,
                "test": true
            })
        };
        let package = json!({
            "name": "demo",
            "version": "1.2.3",
            "id": "path+file:///ws/demo/Cargo.toml#1.2.3",
            "source": null,
            "description": "A demo package.",
            "dependencies": [{
                "name": "serde",
                "source": "registry+https://github.com/rust-lang/crates.io-index",
                "req": "^2",
                "kind": null,
                "optional": false,
                "uses_default_features": true,
                "features": ["derive"],
                "target": null,
                "rename": null,
                "registry": null,
                "path": null
            }],
            "license": "MIT",
            "license_file": "LICENSE",
            "targets": [
                target("demo", &["lib"]),
                target("demo-cli", &["bin"]),
                target("demo-macro", &["proc-macro"])
            ],
            "features": {
                "default": ["extra"],
                "extra": []
            },
            "manifest_path": "/ws/demo/Cargo.toml",
            "metadata": null,
            "publish": null,
            "authors": [],
            "categories": [],
            "keywords": [],
            "readme": "README.md",
            "repository": "https://example.com/demo",
            "homepage": "https://example.com",
            "documentation": null,
            "edition": "2021",
            "links": "demo-native",
            "default_run": null,
            "rust_version": "1.80"
        });
        let metadata = json!({
            "packages": [package],
            "workspace_members": ["path+file:///ws/demo/Cargo.toml#1.2.3"],
            "workspace_default_members": ["path+file:///ws/demo/Cargo.toml#1.2.3"],
            "resolve": null,
            "workspace_root": "/ws",
            "target_directory": "/ws/target",
            "build_directory": null,
            "version": 1,
            "metadata": null
        });

        from_metadata(&serde_json::from_value(metadata).unwrap()).unwrap()
    }

    fn source() -> ArchiveMetadata {
        ArchiveMetadata {
            path: std::path::PathBuf::from("/ws/demo-1.2.3.crate"),
            checksum: "a".repeat(64),
            url: Some("https://example.com/demo-1.2.3.crate".to_owned()),
        }
    }

    #[test]
    fn projects_metadata_into_the_canonical_boundary() {
        let output = super::from_metadata(metadata(), &source());
        let package = &output.packages[0];

        assert_eq!(output.root, std::path::PathBuf::from("/ws"));
        assert_eq!(
            output.source.checksum.as_deref(),
            Some("a".repeat(64).as_str())
        );
        assert_eq!(package.base.identity.name, "demo");
        assert_eq!(package.base.identity.version.to_string(), "1.2.3");
        assert_eq!(package.base.description.license.as_deref(), Some("MIT"));
        assert_eq!(
            package.base.description.url.as_deref(),
            Some("https://example.com")
        );
        assert_eq!(
            package.base.description.vcs.as_deref(),
            Some("https://example.com/demo")
        );
        assert_eq!(
            package.base.description.description.as_deref(),
            Some("A demo package.")
        );
        assert_eq!(
            package.base.readme.as_deref(),
            Some(std::path::Path::new("README.md"))
        );
        assert_eq!(
            package.base.license_file.as_deref(),
            Some(std::path::Path::new("LICENSE"))
        );

        assert_eq!(package.base.targets.len(), 3);
        assert!(
            package
                .base
                .targets
                .iter()
                .any(|target| target.kind == TargetKind::Library)
        );
        assert!(
            package
                .base
                .targets
                .iter()
                .any(|target| target.kind == TargetKind::Binary)
        );
        assert!(
            package
                .base
                .targets
                .iter()
                .any(|target| target.kind == TargetKind::ProcMacro)
        );

        assert_eq!(package.base.dependencies[0].package_name, "serde");
        assert_eq!(
            package.base.dependencies[0].source,
            DependencySource::CratesIo
        );
        assert_eq!(
            package.base.dependencies[0].requirement,
            VersionRequirement::Semver(semver::VersionReq::parse("^2").unwrap())
        );

        let Ecosystem::Rust(rust) = &package.ecosystem else {
            panic!("expected Rust package");
        };
        assert_eq!(
            rust.rust_version,
            Some(semver::Version::parse("1.80.0").unwrap())
        );
        assert_eq!(rust.links.as_deref(), Some("demo-native"));
    }
}
