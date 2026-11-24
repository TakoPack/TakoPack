//! Python/PyPI RPM spec rendering.

use std::fs;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result};
use takopack_core::{Ecosystem, Output};

use super::writer::SpecWriter;

/// Render the Python RPM spec for a canonical output.
pub(crate) fn render(output: &Output) -> Result<String> {
    let package = output
        .packages
        .first()
        .context("Python output has no package")?;
    let srcname = &package.base.identity.name;
    let version = package.base.identity.version.to_string();
    let pypi_name = match &package.ecosystem {
        Ecosystem::Python(python) => python.pypi_name.as_deref().unwrap_or(srcname),
        _ => srcname,
    };
    let description = &package.base.description;
    let summary = description.summary.as_deref().unwrap_or_default();
    let license = description.license.as_deref().unwrap_or("FIXME");
    let url = description.url.as_deref().unwrap_or("FIXME");
    let vcs = description.vcs.as_deref().unwrap_or_default();
    let long_description = description.description.as_deref().unwrap_or(summary);
    let filename = output.source.filename.as_deref().unwrap_or_default();
    let sha256 = output.source.checksum.as_deref().unwrap_or("FIXME");

    let mut spec = SpecWriter::new();
    let needs_pypi_name_global = pypi_name.to_lowercase() != *srcname;
    let source_ext = if let Some(ext) = filename.strip_prefix(&format!("{}-{}", pypi_name, version))
    {
        ext.to_string()
    } else if let Some(ext) = filename.strip_prefix(&format!("{}-{}", srcname, version)) {
        ext.to_string()
    } else if filename.ends_with(".tgz") {
        ".tgz".to_string()
    } else {
        ".tar.gz".to_string()
    };
    let source_stem = if needs_pypi_name_global {
        "%{pypi_name}"
    } else {
        "%{srcname}"
    };
    let source0 = format!(
        "https://files.pythonhosted.org/packages/source/{}/%{{srcname}}/{}-%{{version}}{}",
        srcname.chars().next().unwrap_or('p'),
        source_stem,
        source_ext
    );

    spec.line(format!("%global srcname {srcname}"));
    if needs_pypi_name_global {
        spec.line(format!("%global pypi_name {pypi_name}"));
    }
    spec.blank();

    spec.field("Name:", "python-%{srcname}");
    spec.field("Version:", version);
    spec.field("Release:", "%autorelease");
    spec.field("Summary:", summary);
    spec.field("License:", license);
    spec.field("URL:", url);
    if !vcs.is_empty() {
        spec.field("VCS:", vcs);
    }
    spec.line(format!("#!RemoteAsset:  sha256:{sha256}"));
    spec.field("Source0:", source0);
    spec.field("BuildArch:", "noarch");
    spec.field("BuildSystem:", "pyproject");
    spec.blank();
    if needs_pypi_name_global {
        spec.line("BuildOption(install):  -l %{pypi_name}");
    } else {
        spec.line("BuildOption(install):  -l %{srcname}");
    }
    spec.blank();
    spec.field("BuildRequires:", "pyproject-rpm-macros");
    spec.field("BuildRequires:", "pkgconfig(python3)");
    spec.blank();
    spec.field("Provides:", "python3-%{srcname} = %{version}-%{release}");
    spec.line("%python_provide python3-%{srcname}");
    spec.blank();
    spec.line("%description");
    spec.line(long_description);
    spec.blank();
    spec.line("%generate_buildrequires");
    spec.line("%pyproject_buildrequires");
    spec.blank();
    spec.line("%files -f %{pyproject_files}");
    spec.blank();
    spec.line("%changelog");
    spec.line("%autochangelog");
    Ok(spec.finish())
}

/// Render and write the Python spec below `package_dir`.
pub(crate) fn write(output: &Output, package_dir: &Path) -> Result<PathBuf> {
    let package = output
        .packages
        .first()
        .context("Python output has no package")?;
    let srcname = &package.base.identity.name;
    let path = package_dir.join(format!("python-{srcname}.spec"));
    fs::create_dir_all(package_dir)
        .with_context(|| format!("failed to create {}", package_dir.display()))?;
    fs::write(&path, render(output)?)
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

    use super::*;

    fn output() -> Output {
        Output {
            source: SourceArtifact {
                path: PathBuf::from("/tmp/demo_dist-1.0.0.tar.gz"),
                filename: Some("demo_dist-1.0.0.tar.gz".to_owned()),
                checksum: Some("a".repeat(64)),
                url: Some("https://files.pythonhosted.org/demo_dist-1.0.0.tar.gz".to_owned()),
            },
            root: PathBuf::from("/tmp/demo-1.0.0"),
            packages: vec![Package {
                base: PackageBase {
                    identity: PackageIdentity {
                        name: "demo-dist".to_owned(),
                        version: PackageVersion::Raw("1.0.0".to_owned()),
                    },
                    description: PackageDescription {
                        summary: Some("A demo".to_owned()),
                        license: Some("MIT".to_owned()),
                        url: Some("https://example.com".to_owned()),
                        vcs: Some("https://github.com/example/demo".to_owned()),
                        description: Some("A longer demo description.".to_owned()),
                    },
                    targets: Vec::new(),
                    dependencies: Vec::new(),
                    features: Vec::new(),
                    readme: None,
                    license_file: None,
                },
                ecosystem: Ecosystem::Python(PythonPackage {
                    pypi_name: Some("demo_dist".to_owned()),
                }),
            }],
        }
    }

    #[test]
    fn renders_a_python_spec_from_canonical_output() {
        let spec = render(&output()).unwrap();

        assert!(spec.contains("%global srcname demo-dist"));
        assert!(spec.contains("%global pypi_name demo_dist"));
        assert!(spec.contains("Name:           python-%{srcname}"));
        assert!(spec.contains("Version:        1.0.0"));
        assert!(spec.contains("Summary:        A demo"));
        assert!(spec.contains("License:        MIT"));
        assert!(spec.contains("URL:            https://example.com"));
        assert!(spec.contains("VCS:            https://github.com/example/demo"));
        assert!(spec.contains(&format!("#!RemoteAsset:  sha256:{}", "a".repeat(64))));
        assert!(spec.contains("BuildOption(install):  -l %{pypi_name}"));
        assert!(spec.contains("%pyproject_buildrequires"));
        assert!(spec.contains("%files -f %{pyproject_files}"));
        assert!(spec.contains("A longer demo description."));
    }
}
