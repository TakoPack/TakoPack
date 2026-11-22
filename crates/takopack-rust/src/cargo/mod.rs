//! Cargo-based metadata.
//!
//! [`Output`] is the downstream-facing result of the pipeline. Metadata
//! parsing lives in the crate-private `metadata` module; acquisition lives in
//! [`source`] and [`process`].

pub mod cargo_dir;
pub(crate) mod metadata;
pub mod output;
pub mod process;
mod resolution;
pub mod source;

pub use process::Process;
pub use takopack_core::{
    Dependency, DependencyKind, DependencySource, Ecosystem, Feature, Output, Package, PackageBase,
    PackageDescription, PackageIdentity, PackageVersion, PythonPackage, Resolution,
    ResolvedDependency, RustPackage, SourceArtifact, Target, TargetKind, UnsupportedDependency,
    VersionRequirement,
};
