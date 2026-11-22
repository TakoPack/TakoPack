//! Resolve the full Cargo dependency graph into language-neutral data.

use std::path::Path;

use anyhow::{Context, Result};
use cargo_metadata::MetadataCommand;
use semver::Version;
use takopack_core::{
    DependencySource, Output, Resolution, ResolvedDependency, UnsupportedDependency,
};

pub(crate) fn resolve(root: &Path, output: &Output) -> Result<Resolution> {
    let mut unsupported = direct_unsupported(output);
    let mut note = None;

    if let Some(lock) = read_lock(root)? {
        let mut dependencies = Vec::new();
        for package in lock {
            match package.source {
                Some(source) if is_crates_io(&source) => {
                    if let Ok(version) = Version::parse(&package.version) {
                        dependencies.push(ResolvedDependency {
                            name: package.name,
                            version,
                            source: DependencySource::CratesIo,
                        });
                    } else {
                        note = Some(format!(
                            "could not parse locked version for dependency {:?}",
                            package.name
                        ));
                    }
                }
                Some(source) => unsupported.push(UnsupportedDependency {
                    name: package.name,
                    source: classify_source(&source),
                }),
                None => {}
            }
        }
        return Ok(finish(dependencies, unsupported, note));
    }

    match full_metadata(root) {
        Ok((dependencies, mut metadata_unsupported)) => {
            unsupported.append(&mut metadata_unsupported);
            Ok(finish(dependencies, unsupported, note))
        }
        Err(error) => {
            note = Some(format!(
                "full dependency graph could not be resolved ({error}); BuildRequires are based on direct dependencies"
            ));
            let (dependencies, mut direct_unsupported) = direct_resolution(output);
            unsupported.append(&mut direct_unsupported);
            Ok(finish(dependencies, unsupported, note))
        }
    }
}

struct LockPackage {
    name: String,
    version: String,
    source: Option<String>,
}

fn read_lock(root: &Path) -> Result<Option<Vec<LockPackage>>> {
    let path = root.join("Cargo.lock");
    let lock = match std::fs::read_to_string(&path) {
        Ok(lock) => lock,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(error) => return Err(error).context("failed to read Cargo.lock"),
    };
    let lock: toml::Value = toml::from_str(&lock).context("failed to parse Cargo.lock")?;
    let Some(packages) = lock.get("package").and_then(toml::Value::as_array) else {
        return Ok(Some(Vec::new()));
    };

    Ok(Some(
        packages
            .iter()
            .filter_map(|package| {
                Some(LockPackage {
                    name: package.get("name")?.as_str()?.to_owned(),
                    version: package.get("version")?.as_str()?.to_owned(),
                    source: package
                        .get("source")
                        .and_then(toml::Value::as_str)
                        .map(str::to_owned),
                })
            })
            .collect(),
    ))
}

fn full_metadata(root: &Path) -> Result<(Vec<ResolvedDependency>, Vec<UnsupportedDependency>)> {
    let mut command = MetadataCommand::new();
    command
        .manifest_path(root.join("Cargo.toml"))
        .current_dir(root);
    let metadata = command.exec().context("failed to run cargo metadata")?;

    let mut dependencies = Vec::new();
    let mut unsupported = Vec::new();
    for package in metadata.packages {
        let Some(source) = package.source.as_ref() else {
            continue;
        };
        let repr = source.repr.as_str();
        if is_crates_io(repr) {
            dependencies.push(ResolvedDependency {
                name: package.name.to_string(),
                version: package.version.clone(),
                source: DependencySource::CratesIo,
            });
        } else {
            unsupported.push(UnsupportedDependency {
                name: package.name.to_string(),
                source: classify_source(repr),
            });
        }
    }
    Ok((dependencies, unsupported))
}

fn direct_resolution(output: &Output) -> (Vec<ResolvedDependency>, Vec<UnsupportedDependency>) {
    let mut dependencies = Vec::new();
    let mut unsupported = Vec::new();
    for dependency in direct_dependencies(output) {
        match &dependency.source {
            DependencySource::CratesIo => {
                if let Some(version) = &dependency.lower_bound {
                    dependencies.push(ResolvedDependency {
                        name: dependency.package_name.clone(),
                        version: version.clone(),
                        source: DependencySource::CratesIo,
                    });
                }
            }
            DependencySource::Path => {}
            source => unsupported.push(UnsupportedDependency {
                name: dependency.package_name.clone(),
                source: source.clone(),
            }),
        }
    }
    (dependencies, unsupported)
}

fn direct_unsupported(output: &Output) -> Vec<UnsupportedDependency> {
    direct_dependencies(output)
        .filter_map(|dependency| match &dependency.source {
            DependencySource::Path | DependencySource::CratesIo => None,
            source => Some(UnsupportedDependency {
                name: dependency.package_name.clone(),
                source: source.clone(),
            }),
        })
        .collect()
}

fn direct_dependencies<'a>(
    output: &'a Output,
) -> impl Iterator<Item = &'a takopack_core::Dependency> + 'a {
    output.packages.iter().flat_map(|package| {
        package.base.dependencies.iter().chain(
            package
                .base
                .features
                .iter()
                .flat_map(|feature| &feature.dependencies),
        )
    })
}

fn finish(
    mut dependencies: Vec<ResolvedDependency>,
    mut unsupported: Vec<UnsupportedDependency>,
    note: Option<String>,
) -> Resolution {
    dependencies.sort_by(|left, right| {
        left.name
            .cmp(&right.name)
            .then_with(|| left.version.cmp(&right.version))
            .then_with(|| left.source.cmp(&right.source))
    });
    dependencies.dedup();
    unsupported.sort_by(|left, right| {
        left.name
            .cmp(&right.name)
            .then_with(|| left.source.cmp(&right.source))
    });
    unsupported.dedup();

    Resolution {
        dependencies,
        unsupported,
        note,
    }
}

fn is_crates_io(source: &str) -> bool {
    source.contains("crates.io")
}

fn classify_source(source: &str) -> DependencySource {
    if source.starts_with("git+") {
        DependencySource::Git
    } else if source.starts_with("registry+") || source.starts_with("sparse+") {
        DependencySource::Registry {
            url: source
                .split_once('+')
                .map(|(_, url)| url)
                .unwrap_or(source)
                .to_owned(),
        }
    } else {
        DependencySource::Other
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn classifies_sources() {
        assert!(is_crates_io(
            "registry+https://github.com/rust-lang/crates.io-index"
        ));
        assert_eq!(
            classify_source("git+https://example.com/repo#abc"),
            DependencySource::Git
        );
        assert!(matches!(
            classify_source("registry+https://example.com/index"),
            DependencySource::Registry { .. }
        ));
    }
}
