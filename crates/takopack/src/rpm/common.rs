//! Shared RPM formatting helpers.

use semver::Version;
use takopack_core::Package;

pub(crate) const SPDX_HEADER: &str = "\
# SPDX-FileCopyrightText: (C) 2026 Institute of Software, Chinese Academy of Sciences (ISCAS)
# SPDX-FileCopyrightText: (C) 2026 openRuyi Project Contributors
#
# SPDX-License-Identifier: MulanPSL-2.0
";

pub(crate) fn fixme(message: impl AsRef<str>) -> String {
    format!("# FIXME: {}", message.as_ref().replace('\n', " "))
}

/// Derive a single-line summary from the package description.
pub(crate) fn package_summary(package: &Package) -> String {
    let Some(description) = package.base.description.description.as_deref().or(package
        .base
        .description
        .summary
        .as_deref())
    else {
        return format!("Rust crate \"{}\"", package.base.identity.name);
    };

    let mut text = description
        .replace("\n\n", "\r")
        .replace('\n', " ")
        .replace('\r', "\n")
        .trim()
        .to_owned();
    for article in ["a ", "an ", "the "] {
        if text
            .get(..article.len())
            .is_some_and(|prefix| prefix.eq_ignore_ascii_case(article))
        {
            text = text[article.len()..].to_owned();
            break;
        }
    }

    let end = text.find('\n').into_iter().chain(text.find(". ")).min();
    if let Some(end) = end {
        text.truncate(end);
    }
    let summary = text.trim_end_matches('.').trim();
    if summary.is_empty() {
        return format!("Rust crate \"{}\"", package.base.identity.name);
    }

    let mut chars = summary.chars();
    match chars.next() {
        Some(first) => first.to_uppercase().chain(chars).collect(),
        None => format!("Rust crate \"{}\"", package.base.identity.name),
    }
}

pub(crate) fn rpm_version(version: &Version) -> String {
    let mut result = format!("{}.{}.{}", version.major, version.minor, version.patch);
    if !version.pre.is_empty() {
        result.push('-');
        result.push_str(version.pre.as_str());
    }
    result
}
