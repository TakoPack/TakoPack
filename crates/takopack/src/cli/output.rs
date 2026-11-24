//! Terminal rendering for the canonical Output.

use std::fmt::Write as _;
use std::io::{self, IsTerminal};

use anyhow::Result;
use nu_ansi_term::Color;
use takopack_core::{Dependency, Ecosystem, Output, Package, TargetKind};
use takopack_rust::cargo::Process;
use takopack_rust::cargo::source::CargoSource;
use tempfile::TempDir;

use crate::rpm::dependencies::dependency_requirements;

/// Load `source` and print the formatted canonical output.
pub(crate) fn run<S>(source: S) -> Result<()>
where
    S: CargoSource,
{
    let tempdir = TempDir::with_prefix("takopack-output-")?;

    let mut process = Process::from(source, tempdir.path());
    process.load()?;
    print_output(process.output()?);
    Ok(())
}

/// Print an already-produced canonical output.
pub(crate) fn print_output(output: &Output) {
    let color = io::stdout().is_terminal() && std::env::var_os("NO_COLOR").is_none();
    print!("{}", OutputView::new(color).render(output));
}

/// Render a canonical output as terminal text.
#[cfg(test)]
fn render(output: &Output, color: bool) -> String {
    OutputView::new(color).render(output)
}

struct OutputView {
    out: String,
    color: bool,
}

impl OutputView {
    fn new(color: bool) -> Self {
        Self {
            out: String::new(),
            color,
        }
    }

    fn render(mut self, output: &Output) -> String {
        writeln!(self.out, "{}", self.bold("TakoPack Output", Color::Cyan)).unwrap();
        writeln!(self.out, "{}", self.paint(&"═".repeat(56), Color::DarkGray)).unwrap();
        writeln!(self.out).unwrap();

        writeln!(self.out, "{}", self.bold("SOURCE", Color::Cyan)).unwrap();
        self.source_field("archive", &output.source.path.display().to_string());
        self.source_field(
            "sha256",
            output.source.checksum.as_deref().unwrap_or("(none)"),
        );
        self.source_field("url", output.source.url.as_deref().unwrap_or("(none)"));
        self.source_field("root", &output.root.display().to_string());
        writeln!(self.out).unwrap();

        writeln!(
            self.out,
            "{}  {}",
            self.bold("PACKAGES", Color::Cyan),
            self.paint(&output.packages.len().to_string(), Color::Yellow)
        )
        .unwrap();

        for package in &output.packages {
            writeln!(self.out).unwrap();
            self.package(package);
        }

        writeln!(self.out).unwrap();
        writeln!(
            self.out,
            "{}",
            self.paint(
                "legend  (feature) = Cargo feature   -> = relationship   pkg-1/feat = RPM capability",
                Color::DarkGray
            )
        )
        .unwrap();

        self.out
    }

    fn package(&mut self, package: &Package) {
        let mut header = format!(
            "  {} {}",
            self.bold(&package.base.identity.name, Color::Cyan),
            self.paint(&package.base.identity.version.to_string(), Color::Yellow)
        );
        let badges = self.badges(package);
        if !badges.is_empty() {
            header.push_str("  ");
            header.push_str(&badges);
        }
        writeln!(self.out, "{header}").unwrap();

        if let Some(description) = package.base.description.description.as_deref().or(package
            .base
            .description
            .summary
            .as_deref())
        {
            writeln!(
                self.out,
                "    {}",
                self.paint(&description.replace('\n', " "), Color::DarkGray)
            )
            .unwrap();
        }

        if let Ecosystem::Rust(rust) = &package.ecosystem
            && let Some(rust_version) = &rust.rust_version
        {
            self.package_field("rust-version", &rust_version.to_string());
        }
        match &package.base.description.license {
            Some(license) => self.package_field("license", license),
            None => self.package_field("license", &self.missing()),
        }
        if let Some(url) = &package.base.description.url {
            self.package_field("url", url);
        }
        if let Some(vcs) = &package.base.description.vcs {
            self.package_field("vcs", vcs);
        }
        if let Some(readme) = &package.base.readme {
            self.package_field("readme", &readme.display().to_string());
        }
        if let Some(license_file) = &package.base.license_file {
            self.package_field("license-file", &license_file.display().to_string());
        }
        if let Ecosystem::Rust(rust) = &package.ecosystem
            && let Some(links) = &rust.links
        {
            self.package_field("links", links);
        }
        let bins = self.package_bins(package);
        let bins = if bins.is_empty() {
            self.missing()
        } else {
            self.paint(&bins.join(", "), Color::Green)
        };
        self.package_field("binaries", &bins);

        writeln!(self.out).unwrap();
        writeln!(self.out, "    {}", self.bold("GRAPH", Color::Cyan)).unwrap();
        self.node("base", &[], &package.base.dependencies);
        for feature in &package.base.features {
            let requires: Vec<String> = feature
                .features
                .iter()
                .filter(|name| !name.is_empty() && name.as_str() != feature.name)
                .cloned()
                .collect();
            self.node(&feature.name, &requires, &feature.dependencies);
        }
        if !package.base.features.is_empty() {
            writeln!(
                self.out,
                "      {}",
                self.paint("every feature also requires (base)", Color::DarkGray)
            )
            .unwrap();
        }
    }

    fn node(&mut self, name: &str, requires: &[String], dependencies: &[Dependency]) {
        let mut header = format!("      {}", self.feature_label(name));
        if !requires.is_empty() {
            header.push(' ');
            header.push_str(&self.paint("->", Color::Blue));
            header.push(' ');
            let requires: Vec<String> = requires
                .iter()
                .map(|required| self.feature_label(required))
                .collect();
            header.push_str(&requires.join(&self.paint(", ", Color::DarkGray)));
        }
        writeln!(self.out, "{header}").unwrap();

        if requires.is_empty() && dependencies.is_empty() && name != "base" {
            writeln!(
                self.out,
                "        {}",
                self.paint("(no extra dependencies)", Color::DarkGray)
            )
            .unwrap();
        }

        for dependency in dependencies {
            for capability in dependency_requirements(dependency) {
                writeln!(
                    self.out,
                    "        {} {}",
                    self.paint("->", Color::Blue),
                    self.paint(&capability, Color::Green)
                )
                .unwrap();
            }
        }
    }

    fn source_field(&mut self, label: &str, value: &str) {
        writeln!(
            self.out,
            "  {}  {}",
            self.paint(&format!("{label:<10}"), Color::DarkGray),
            value
        )
        .unwrap();
    }

    fn package_field(&mut self, label: &str, value: &str) {
        writeln!(
            self.out,
            "    {}  {}",
            self.paint(&format!("{label:<12}"), Color::DarkGray),
            value
        )
        .unwrap();
    }

    fn package_bins(&self, package: &Package) -> Vec<String> {
        package
            .base
            .targets
            .iter()
            .filter(|target| target.kind == TargetKind::Binary)
            .map(|target| target.name.clone())
            .collect()
    }

    fn badges(&self, package: &Package) -> String {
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
        let bins = self.package_bins(package);
        if !bins.is_empty() {
            badges.push(format!("[bins: {}]", bins.join(", ")));
        }
        if badges.is_empty() {
            return self.paint("[no targets]", Color::DarkGray);
        }
        self.paint(&badges.join(" "), Color::Green)
    }

    fn feature_label(&self, name: &str) -> String {
        let label = format!("({name})");
        match name {
            "base" => self.bold(&label, Color::Yellow),
            "default" => self.bold(&label, Color::Purple),
            _ => self.paint(&label, Color::Purple),
        }
    }

    fn missing(&self) -> String {
        self.paint("(none)", Color::DarkGray)
    }

    fn paint(&self, text: &str, color: Color) -> String {
        if self.color {
            color.paint(text).to_string()
        } else {
            text.to_owned()
        }
    }

    fn bold(&self, text: &str, color: Color) -> String {
        if self.color {
            color.bold().paint(text).to_string()
        } else {
            text.to_owned()
        }
    }
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use semver::{Version, VersionReq};
    use takopack_core::{
        Dependency, DependencyKind, DependencySource, Ecosystem, Feature, Output, Package,
        PackageBase, PackageDescription, PackageIdentity, PackageVersion, RustPackage,
        SourceArtifact, Target, TargetKind, VersionRequirement,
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
        let rendered = render(&output(), false);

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
