//! RPM version/capability helpers.

use semver::Version;

/// Calculate the openRuyi compatibility branch for a SemVer version.
pub(crate) fn calculate_compat_version(version: &Version) -> String {
    if !version.pre.is_empty() {
        format!(
            "{}.{}.{}-{}",
            version.major, version.minor, version.patch, version.pre
        )
    } else if version.major > 0 {
        version.major.to_string()
    } else if version.minor > 0 {
        format!("0.{}", version.minor)
    } else {
        format!("0.0.{}", version.patch)
    }
}
