pub mod pypi;

#[cfg(feature = "core-reexport")]
pub use takopack_core::{
    Dependency, DependencyKind, DependencySource, Ecosystem, Feature, Output, Package, PackageBase,
    PackageDescription, PackageIdentity, PackageVersion, PythonPackage, SourceArtifact, Target,
    TargetKind, VersionRequirement,
};
