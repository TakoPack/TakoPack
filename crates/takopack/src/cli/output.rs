//! Terminal formatting and printing for `takopack_rust::cargo::Output`.
//!
//! [`super::spec`] renders RPM specs. This module renders the curated
//! [`Output`] itself for humans: sections, aligned fields, feature graphs with
//! `->` relations and colored labels.

use std::fmt::Write as _;
use std::io::{self, IsTerminal};

use nu_ansi_term::Color;
use semver::Version;
use takopack_core::errors::Result;
use takopack_core::util::calculate_compat_version;
use takopack_rust::cargo::source::CargoSource;
use takopack_rust::cargo::{
    Dependency, DependencyKind, Ecosystem, Output, Package, Process, TargetKind,
};
use tempfile::TempDir;

/// Load `source` and print the formatted [`Output`](takopack_rust::cargo::Output).
pub fn run<S>(source: S) -> Result<()>
where
    S: CargoSource,
{
    let tempdir = TempDir::with_prefix("takopack-output-")?;

    let mut process = Process::from(source, tempdir.path());
    process.load()?;
    print(process.output()?);
    Ok(())
}

fn print(output: &Output) {
    let color = io::stdout().is_terminal() && std::env::var_os("NO_COLOR").is_none();
    print!("{}", render(output, color));
}

fn render(output: &Output, color: bool) -> String {
    let mut out = String::new();

    writeln!(out, "{}", bold("TakoPack Output", Color::Cyan, color)).unwrap();
    writeln!(out, "{}", paint(&"═".repeat(56), Color::DarkGray, color)).unwrap();
    writeln!(out).unwrap();

    writeln!(out, "{}", bold("SOURCE", Color::Cyan, color)).unwrap();
    source_field(
        &mut out,
        color,
        "archive",
        &output.source.path.display().to_string(),
    );
    source_field(
        &mut out,
        color,
        "sha256",
        output.source.checksum.as_deref().unwrap_or("(none)"),
    );
    source_field(
        &mut out,
        color,
        "url",
        output.source.url.as_deref().unwrap_or("(none)"),
    );
    source_field(&mut out, color, "root", &output.root.display().to_string());
    writeln!(out).unwrap();

    writeln!(
        out,
        "{}  {}",
        bold("PACKAGES", Color::Cyan, color),
        paint(&output.packages.len().to_string(), Color::Yellow, color)
    )
    .unwrap();

    for package in &output.packages {
        writeln!(out).unwrap();
        render_package(&mut out, color, package);
    }

    writeln!(out).unwrap();
    writeln!(
        out,
        "{}",
        paint(
            "legend  (feature) = Cargo feature   -> = relationship   pkg-1/feat = RPM capability",
            Color::DarkGray,
            color
        )
    )
    .unwrap();

    out
}

fn render_package(out: &mut String, color: bool, package: &Package) {
    let mut header = format!(
        "  {} {}",
        bold(&package.base.identity.name, Color::Cyan, color),
        paint(
            &package.base.identity.version.to_string(),
            Color::Yellow,
            color
        )
    );
    let badges = badges(color, package);
    if !badges.is_empty() {
        header.push_str("  ");
        header.push_str(&badges);
    }
    writeln!(out, "{header}").unwrap();

    if let Some(description) = package.base.description.description.as_deref().or(package
        .base
        .description
        .summary
        .as_deref())
    {
        writeln!(
            out,
            "    {}",
            paint(&description.replace('\n', " "), Color::DarkGray, color)
        )
        .unwrap();
    }

    if let Ecosystem::Rust(rust) = &package.ecosystem
        && let Some(rust_version) = &rust.rust_version
    {
        package_field(out, color, "rust-version", &rust_version.to_string());
    }
    match &package.base.description.license {
        Some(license) => package_field(out, color, "license", license),
        None => package_field(out, color, "license", &missing(color)),
    }
    if let Some(url) = &package.base.description.url {
        package_field(out, color, "url", url);
    }
    if let Some(vcs) = &package.base.description.vcs {
        package_field(out, color, "vcs", vcs);
    }
    if let Some(readme) = &package.base.readme {
        package_field(out, color, "readme", &readme.display().to_string());
    }
    if let Some(license_file) = &package.base.license_file {
        package_field(
            out,
            color,
            "license-file",
            &license_file.display().to_string(),
        );
    }
    if let Ecosystem::Rust(rust) = &package.ecosystem
        && let Some(links) = &rust.links
    {
        package_field(out, color, "links", links);
    }
    let bins = package_bins(package);
    let bins = if bins.is_empty() {
        missing(color)
    } else {
        paint(&bins.join(", "), Color::Green, color)
    };
    package_field(out, color, "binaries", &bins);

    writeln!(out).unwrap();
    writeln!(out, "    {}", bold("GRAPH", Color::Cyan, color)).unwrap();
    render_node(out, color, "base", &[], &package.base.dependencies);
    for feature in &package.base.features {
        let requires: Vec<String> = feature
            .features
            .iter()
            .filter(|name| !name.is_empty() && name.as_str() != feature.name)
            .cloned()
            .collect();
        render_node(out, color, &feature.name, &requires, &feature.dependencies);
    }
    if !package.base.features.is_empty() {
        writeln!(
            out,
            "      {}",
            paint("every feature also requires (base)", Color::DarkGray, color)
        )
        .unwrap();
    }
}

fn render_node(
    out: &mut String,
    color: bool,
    name: &str,
    requires: &[String],
    dependencies: &[Dependency],
) {
    let mut header = format!("      {}", feature_label(color, name));
    if !requires.is_empty() {
        header.push(' ');
        header.push_str(&paint("->", Color::Blue, color));
        header.push(' ');
        let requires: Vec<String> = requires
            .iter()
            .map(|required| feature_label(color, required))
            .collect();
        header.push_str(&requires.join(&paint(", ", Color::DarkGray, color)));
    }
    writeln!(out, "{header}").unwrap();

    if requires.is_empty() && dependencies.is_empty() && name != "base" {
        writeln!(
            out,
            "        {}",
            paint("(no extra dependencies)", Color::DarkGray, color)
        )
        .unwrap();
    }

    for dependency in dependencies {
        for capability in dependency_requirements(dependency) {
            writeln!(
                out,
                "        {} {}",
                paint("->", Color::Blue, color),
                paint(&capability, Color::Green, color)
            )
            .unwrap();
        }
    }
}

fn source_field(out: &mut String, color: bool, label: &str, value: &str) {
    writeln!(
        out,
        "  {}  {}",
        paint(&format!("{label:<10}"), Color::DarkGray, color),
        value
    )
    .unwrap();
}

fn package_field(out: &mut String, color: bool, label: &str, value: &str) {
    writeln!(
        out,
        "    {}  {}",
        paint(&format!("{label:<12}"), Color::DarkGray, color),
        value
    )
    .unwrap();
}

fn package_bins(package: &Package) -> Vec<String> {
    package
        .base
        .targets
        .iter()
        .filter(|target| target.kind == TargetKind::Binary)
        .map(|target| target.name.clone())
        .collect()
}

fn badges(color: bool, package: &Package) -> String {
    let mut badges = Vec::new();
    if package
        .base
        .targets
        .iter()
        .any(|target| target.kind == TargetKind::Library)
    {
        badges.push("[lib]".to_owned());
    }
    if package
        .base
        .targets
        .iter()
        .any(|target| target.kind == TargetKind::ProcMacro)
    {
        badges.push("[proc-macro]".to_owned());
    }
    let bins = package_bins(package);
    if !bins.is_empty() {
        badges.push(format!("[bins: {}]", bins.join(", ")));
    }
    if badges.is_empty() {
        return paint("[no targets]", Color::DarkGray, color);
    }
    paint(&badges.join(" "), Color::Green, color)
}

fn feature_label(color: bool, name: &str) -> String {
    let label = format!("({name})");
    match name {
        "base" => bold(&label, Color::Yellow, color),
        "default" => bold(&label, Color::Purple, color),
        _ => paint(&label, Color::Purple, color),
    }
}

fn missing(color: bool) -> String {
    paint("(none)", Color::DarkGray, color)
}

fn paint(text: &str, color: Color, enabled: bool) -> String {
    if enabled {
        color.paint(text).to_string()
    } else {
        text.to_owned()
    }
}

fn bold(text: &str, color: Color, enabled: bool) -> String {
    if enabled {
        color.bold().paint(text).to_string()
    } else {
        text.to_owned()
    }
}

// ---------------------------------------------------------------------------
// Shared Output -> RPM capability formatting (also used by `spec.rs`).
// ---------------------------------------------------------------------------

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
fn dependency_requirements(dependency: &Dependency) -> Vec<String> {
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

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use semver::VersionReq;
    use takopack_rust::cargo::{
        Dependency, DependencySource, Ecosystem, Feature, Output, Package, PackageBase,
        PackageDescription, PackageIdentity, PackageVersion, RustPackage, SourceArtifact, Target,
        TargetKind, VersionRequirement,
    };

    use super::*;

    fn version(value: &str) -> Version {
        Version::parse(value).unwrap()
    }

    fn dependency(
        package_name: &str,
        features: &[&str],
        default_features: bool,
        lower_bound: &str,
    ) -> Dependency {
        Dependency {
            package_name: package_name.to_owned(),
            features: features
                .iter()
                .map(|feature| (*feature).to_owned())
                .collect(),
            default_features,
            requirement: VersionRequirement::Semver(VersionReq::parse("*").unwrap()),
            lower_bound: Some(version(lower_bound)),
            kind: DependencyKind::Normal,
            source: DependencySource::CratesIo,
        }
    }

    fn feature(name: &str, features: &[&str], dependencies: Vec<Dependency>) -> Feature {
        Feature {
            name: name.to_owned(),
            features: features
                .iter()
                .map(|feature| (*feature).to_owned())
                .collect(),
            dependencies,
        }
    }

    fn output() -> Output {
        let package = Package {
            base: PackageBase {
                identity: PackageIdentity {
                    name: "serde".to_owned(),
                    version: PackageVersion::Semver(version("1.0.229")),
                },
                description: PackageDescription {
                    summary: None,
                    license: Some("MIT OR Apache-2.0".to_owned()),
                    url: Some("https://serde.rs".to_owned()),
                    vcs: Some("https://github.com/serde-rs/serde".to_owned()),
                    description: Some(
                        "A generic serialization/deserialization framework".to_owned(),
                    ),
                },
                targets: vec![Target {
                    name: "serde".to_owned(),
                    kind: TargetKind::Library,
                    path: None,
                }],
                dependencies: vec![dependency("serde_core", &["result"], false, "1.0.229")],
                features: vec![
                    feature(
                        "default",
                        &["", "std"],
                        vec![dependency(
                            "serde_core",
                            &["result", "std"],
                            false,
                            "1.0.229",
                        )],
                    ),
                    feature(
                        "derive",
                        &["", "serde_derive"],
                        vec![dependency("serde_derive", &[], true, "1.0.0")],
                    ),
                    feature(
                        "std",
                        &[""],
                        vec![dependency(
                            "serde_core",
                            &["result", "std"],
                            false,
                            "1.0.229",
                        )],
                    ),
                ],
                readme: Some(PathBuf::from("crates-io.md")),
                license_file: None,
            },
            ecosystem: Ecosystem::Rust(RustPackage {
                rust_version: Some(version("1.56.0")),
                links: None,
            }),
        };

        Output {
            source: SourceArtifact {
                path: PathBuf::from("/tmp/serde-1.0.229.crate"),
                filename: Some("serde-1.0.229.crate".to_owned()),
                checksum: Some("deadbeef".to_owned()),
                url: Some("https://static.crates.io/crates/serde/serde-1.0.229.crate".to_owned()),
            },
            root: PathBuf::from("/tmp/serde-1.0.229"),
            packages: vec![package],
        }
    }

    #[test]
    fn renders_sections_and_graph_without_color() {
        let output = output();
        let rendered = render(&output, false);

        assert!(rendered.contains("TakoPack Output"));
        assert!(rendered.contains("SOURCE"));
        assert!(rendered.contains("archive"));
        assert!(rendered.contains("serde-1.0.229"));
        assert!(rendered.contains("serde 1.0.229"));
        assert!(rendered.contains("[lib]"));
        assert!(rendered.contains("(base)"));
        assert!(rendered.contains("-> serde-core-1/result >= 1.0.229"));
        assert!(rendered.contains("(default) -> (std)"));
        assert!(rendered.contains("(derive) -> (serde_derive)"));
        assert!(rendered.contains("every feature also requires (base)"));
        assert!(rendered.contains("-> serde-derive-1/default >= 1.0.0"));
        assert!(!rendered.contains('\u{1b}'));
    }

    #[test]
    fn color_output_contains_ansi_escapes() {
        let rendered = render(&output(), true);
        assert!(rendered.contains('\u{1b}'));
    }
}
