//! RPM capability formatting shared by registry/binary spec renderers.

use crate::rpm::version::calculate_compat_version;
use semver::Version;
use takopack_rust::cargo::{Dependency, DependencyKind};

pub(crate) fn normalize_name(name: &str) -> String {
    name.replace('_', "-").to_lowercase()
}

pub(crate) fn normalize_feature_name(feature: &str) -> String {
    feature
        .replace('_', "-")
        .to_lowercase()
        .trim_start_matches('-')
        .to_owned()
}

/// Capabilities required by one dependency, without the version constraint.
pub(crate) fn dependency_capabilities(dependency: &Dependency) -> Vec<String> {
    let base = capability_name(dependency);
    dependency_features(dependency)
        .into_iter()
        .map(|feature| match feature {
            Some(feature) => format!("{base}/{feature}"),
            None => base.clone(),
        })
        .collect()
}

/// Capabilities required by one dependency, including the version constraint.
pub(crate) fn dependency_requirements(dependency: &Dependency) -> Vec<String> {
    let version = dependency
        .lower_bound
        .as_ref()
        .map(|version| format!(" >= {version}"))
        .unwrap_or_default();

    dependency_capabilities(dependency)
        .into_iter()
        .map(|capability| format!("{capability}{version}"))
        .collect()
}

fn capability_name(dependency: &Dependency) -> String {
    let base = normalize_name(&dependency.package_name);
    match dependency.lower_bound.as_ref() {
        Some(version) => format!("{base}-{}", capability_suffix(version)),
        None => base,
    }
}

fn capability_suffix(version: &Version) -> String {
    if version.pre.is_empty() {
        calculate_compat_version(version)
    } else {
        format!(
            "{}.{}.{}-{}",
            version.major, version.minor, version.patch, version.pre
        )
    }
}

fn dependency_features(dependency: &Dependency) -> Vec<Option<String>> {
    let mut features = Vec::new();

    if dependency.kind == DependencyKind::Build {
        features.push(None);
        features.extend(
            dependency
                .features
                .iter()
                .map(|feature| Some(normalize_feature_name(feature))),
        );
    } else {
        if dependency.default_features {
            features.push(Some("default".to_owned()));
        }
        features.extend(
            dependency
                .features
                .iter()
                .map(|feature| Some(normalize_feature_name(feature))),
        );
        if features.is_empty() {
            features.push(None);
        }
    }

    features.sort();
    features.dedup();
    features
}
