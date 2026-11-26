//! CLI output handling for Python/PyPI specs.

use std::fs;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result};
use takopack_core::Output;

/// Render the Python spec and write it below `package_dir`.
pub(crate) fn write(output: &Output, package_dir: &Path) -> Result<PathBuf> {
    let package = output
        .packages
        .first()
        .context("Python output has no package")?;
    let srcname = &package.base.identity.name;
    let path = package_dir.join(format!("python-{srcname}.spec"));

    fs::create_dir_all(package_dir)
        .with_context(|| format!("failed to create {}", package_dir.display()))?;
    fs::write(&path, crate::rpm::python::render(output)?)
        .with_context(|| format!("failed to write {}", path.display()))?;

    Ok(path)
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use takopack_core::{
        Ecosystem, Output, Package, PackageBase, PackageDescription, PackageIdentity,
        PackageVersion, PythonPackage, SourceArtifact,
    };
    use tempfile::tempdir;

    use super::*;

    fn output() -> Output {
        Output {
            source: SourceArtifact {
                path: PathBuf::from("/tmp/demo-1.0.0.tar.gz"),
                filename: Some("demo-1.0.0.tar.gz".to_owned()),
                checksum: Some("a".repeat(64)),
                url: Some("https://files.pythonhosted.org/demo-1.0.0.tar.gz".to_owned()),
            },
            root: PathBuf::from("/tmp/demo-1.0.0"),
            packages: vec![Package {
                base: PackageBase {
                    identity: PackageIdentity {
                        name: "demo".to_owned(),
                        version: PackageVersion::Raw("1.0.0".to_owned()),
                    },
                    description: PackageDescription {
                        summary: Some("A demo".to_owned()),
                        license: Some("MIT".to_owned()),
                        url: Some("https://example.com".to_owned()),
                        vcs: None,
                        description: Some("A longer demo description.".to_owned()),
                    },
                    targets: Vec::new(),
                    dependencies: Vec::new(),
                    features: Vec::new(),
                    readme: None,
                    license_file: None,
                },
                ecosystem: Ecosystem::Python(PythonPackage { pypi_name: None }),
            }],
        }
    }

    #[test]
    fn writes_python_spec_to_the_target_directory() {
        let dir = tempdir().unwrap();
        let path = write(&output(), dir.path()).unwrap();

        assert_eq!(
            path.file_name().and_then(|name| name.to_str()),
            Some("python-demo.spec")
        );
        let spec = fs::read_to_string(&path).unwrap();
        assert!(spec.contains("Name:           python-%{srcname}"));
        assert!(spec.contains("Source0:        https://files.pythonhosted.org/"));
    }
}
