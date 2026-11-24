//! Binary/workspace RPM spec rendering.

use anyhow::{Result, bail};
use semver::Version;
use takopack_core::{Ecosystem, Output, Package, TargetKind};

use super::common::{SPDX_HEADER, package_summary, rpm_version};
use super::dependencies::{BuildRequirements, RequirementLine, normalize_name};
use super::writer::SpecWriter;

pub(crate) fn render(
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

    let mut spec = SpecWriter::new();
    spec.line(SPDX_HEADER);
    spec.blank();
    spec.field("Name:", &crate_name);
    let version = main
        .base
        .identity
        .version
        .as_semver()
        .expect("Rust package version must be SemVer");
    spec.field("Version:", rpm_version(version));
    spec.field("Release:", "%autorelease");
    spec.field("Summary:", &summary);
    spec.field("License:", &license);
    spec.field("URL:", &url);
    if let Some(repository) = &main.base.description.vcs {
        let repository = repository
            .strip_prefix("git+")
            .or_else(|| repository.strip_prefix("git:"))
            .unwrap_or(repository);
        spec.field("VCS:", format!("git:{repository}"));
    }
    spec.line(format!(
        "#!RemoteAsset:  sha256:{}",
        output.source.checksum.as_deref().unwrap_or("FIXME")
    ));
    spec.field("Source:", output.source.url.as_deref().unwrap_or("FIXME"));
    spec.field("BuildSystem:", "rust");
    spec.blank();
    spec.field("BuildRequires:", "rust-rpm-macros");
    match workspace_rust_version(output) {
        Some(version) => {
            spec.field("BuildRequires:", format!("rust >= {version}"));
            spec.field("BuildRequires:", format!("cargo >= {version}"));
        }
        None => {
            spec.field("BuildRequires:", "rust");
            spec.field("BuildRequires:", "cargo");
        }
    }
    for line in requirements.lines() {
        match line {
            RequirementLine::Comment(comment) => spec.line(comment),
            RequirementLine::BuildRequires(requirement) => {
                spec.field("BuildRequires:", requirement);
            }
        }
    }
    spec.blank();
    spec.line("%description");
    spec.line(description);

    spec.blank();
    spec.line("%build -p");

    spec.blank();
    spec.line("%install");
    for bin in &bins {
        spec.line(format!(
            "install -Dm0755 target/release/{bin} %{{buildroot}}%{{_bindir}}/{bin}"
        ));
    }

    spec.blank();
    spec.line("%files");
    if let Some(readme) = &main.base.readme {
        spec.line(format!("%doc {}", readme.display()));
    }
    if let Some(license_file) = &main.base.license_file {
        spec.line(format!("%license {}", license_file.display()));
    }
    for bin in &bins {
        spec.line(format!("%{{_bindir}}/{bin}"));
    }

    spec.blank();
    spec.line("%changelog");
    spec.line("%autochangelog");

    Ok(spec.finish())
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
