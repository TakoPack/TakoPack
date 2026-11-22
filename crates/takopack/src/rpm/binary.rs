//! Binary/workspace RPM spec rendering.

use std::fmt::Write as _;

use anyhow::{Result, bail};
use semver::Version;
use takopack_rust::cargo::{Ecosystem, Output, Package, TargetKind};

use super::dependencies::normalize_name;
use super::registry::{package_summary, rpm_version};

const SPDX_HEADER: &str = "\
# SPDX-FileCopyrightText: (C) 2026 Institute of Software, Chinese Academy of Sciences (ISCAS)
# SPDX-FileCopyrightText: (C) 2026 openRuyi Project Contributors
#
# SPDX-License-Identifier: MulanPSL-2.0
";

/// BuildRequires and vendor comments produced by the CLI's Cargo resolution.
#[derive(Default)]
pub(crate) struct BuildRequirements {
    pub(crate) requires: Vec<String>,
    pub(crate) comments: Vec<String>,
}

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
    writeln!(
        spec,
        "Source:         {}",
        output.source.url.as_deref().unwrap_or("FIXME")
    )
    .unwrap();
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
