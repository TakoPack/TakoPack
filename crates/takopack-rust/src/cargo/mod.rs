//! Cargo-based metadata.
//!
//! `Output` is the downstream-facing result of the pipeline. Metadata
//! parsing lives in the crate-private `metadata` module; acquisition lives in
//! [`source`] and [`process`].
//!
//! The optional `resolution` feature exposes the resolved Cargo dependency
//! graph (`Resolution`) used by binary/workspace packaging. It is enabled by
//! `full`, the default feature set.

mod cargo_dir;
pub(crate) mod metadata;
mod output;
pub mod process;
#[cfg(feature = "resolution")]
mod resolution;
pub mod source;

pub use cargo_dir::Error as CargoDirError;
pub use metadata::Error as MetadataError;
pub use process::Process;
#[cfg(feature = "resolution")]
pub use resolution::{
    Error as ResolutionError, Resolution, ResolvedDependency, UnsupportedDependency,
};

#[cfg(feature = "core-reexport")]
pub use takopack_core::{
    Dependency, DependencyKind, DependencySource, Ecosystem, Feature, Output, Package, PackageBase,
    PackageDescription, PackageIdentity, PackageVersion, PythonPackage, RustPackage,
    SourceArtifact, Target, TargetKind, VersionRequirement,
};
