//! Fetch, download and verify PyPI source distributions.

use std::{
    fs::File,
    io::{Read as _, Write as _},
    path::Path,
};

use serde_path_to_error::Error as PathError;
use sha2::{Digest as _, Sha256};

use crate::pypi::package::PypiReleaseFile;

use super::package::PypiPackage;

/// Fetch a JSON from "https://pypi.org/pypi/{package_name}/json", and deserialize it.
pub(crate) fn fetch_from_pypi(package_name: &str) -> Result<PypiPackage, FetchPypiError> {
    let url = format!("https://pypi.org/pypi/{}/json", package_name);
    let response = ureq::get(&url)
        .call()
        .map_err(|error| FetchPypiError::Request(Box::new(error)))?
        .into_string()
        .map_err(FetchPypiError::ReadResponse)?;

    let de = &mut serde_json::Deserializer::from_slice(response.as_bytes());
    let result: Result<PypiPackage, _> = serde_path_to_error::deserialize(de);

    result.map_err(FetchPypiError::ParseJson)
}

/// Failure while fetching or deserializing package metadata from PyPI.
#[derive(Debug)]
pub enum FetchPypiError {
    /// The response body was not valid PyPI JSON.
    ParseJson(PathError<serde_json::Error>),
    /// The HTTP request failed.
    Request(Box<ureq::Error>),
    /// The response body could not be read.
    ReadResponse(std::io::Error),
}

impl std::fmt::Display for FetchPypiError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::ParseJson(error) => write!(formatter, "failed to parse PyPI metadata: {error}"),
            Self::Request(error) => write!(formatter, "PyPI request failed: {error}"),
            Self::ReadResponse(error) => write!(formatter, "failed to read PyPI response: {error}"),
        }
    }
}

impl std::error::Error for FetchPypiError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::ParseJson(error) => Some(error),
            Self::Request(error) => Some(error.as_ref()),
            Self::ReadResponse(error) => Some(error),
        }
    }
}

pub(crate) fn pick_release_file(files: Vec<PypiReleaseFile>) -> Option<PypiReleaseFile> {
    // Prefer .tar.gz over .tgz and, for equal formats, pick the latest upload.
    let mut files_filtered = files
        .into_iter()
        .filter(|file| file.packagetype == "sdist")
        .filter(|file| !file.yanked)
        .collect::<Vec<PypiReleaseFile>>();

    files_filtered.sort_unstable();
    files_filtered.reverse();
    files_filtered.pop()
}

#[inline]
pub(super) fn download_pypi_release_file(
    destination: &Path,
    file: &PypiReleaseFile,
) -> Result<(), ReleaseFileDownloadError> {
    let response = ureq::get(&file.url)
        .call()
        .map_err(|error| ReleaseFileDownloadError::Request(Box::new(error)))?;
    let mut reader = response.into_reader();

    let mut file = File::create(destination).map_err(ReleaseFileDownloadError::CreateFile)?;

    std::io::copy(&mut reader, &mut file).map_err(ReleaseFileDownloadError::ReadResponse)?;
    file.flush().map_err(ReleaseFileDownloadError::Flush)?;

    Ok(())
}

/// Failure while downloading or storing a release archive.
#[derive(Debug)]
pub enum ReleaseFileDownloadError {
    /// The HTTP request failed.
    Request(Box<ureq::Error>),
    /// The destination file could not be created.
    CreateFile(std::io::Error),
    /// The response body could not be copied to disk.
    ReadResponse(std::io::Error),
    /// The destination file could not be flushed.
    Flush(std::io::Error),
}

impl std::fmt::Display for ReleaseFileDownloadError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Request(error) => write!(formatter, "release download request failed: {error}"),
            Self::CreateFile(error) => {
                write!(formatter, "failed to create destination file: {error}")
            }
            Self::ReadResponse(error) => {
                write!(formatter, "failed to read release response: {error}")
            }
            Self::Flush(error) => write!(formatter, "failed to flush downloaded file: {error}"),
        }
    }
}

impl std::error::Error for ReleaseFileDownloadError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Request(error) => Some(error.as_ref()),
            Self::CreateFile(error) | Self::ReadResponse(error) | Self::Flush(error) => Some(error),
        }
    }
}

#[inline]
pub(super) fn verify_release_file_sha256(
    path: &Path,
    file: &PypiReleaseFile,
) -> Result<(), VerifyError> {
    let trimed = file.digests.sha256.trim();
    let expected_sha256 = if trimed.is_empty() {
        return Err(VerifyError::EmptySha256);
    } else {
        trimed
    };

    let mut file = File::open(path).map_err(VerifyError::Io)?;
    let mut hasher = Sha256::new();
    let mut buf = [0u8; 8192];
    loop {
        let n = file.read(&mut buf).map_err(VerifyError::Io)?;
        if n == 0 {
            break;
        }
        hasher.update(&buf[..n]);
    }

    let actual = format!("{:x}", hasher.finalize());
    if actual != expected_sha256.to_ascii_lowercase() {
        return Err(VerifyError::Mismatch {
            expected: expected_sha256.to_owned(),
            actual,
        });
    }

    Ok(())
}

/// Failure while verifying the downloaded archive.
#[derive(Debug)]
pub enum VerifyError {
    /// The release metadata does not contain a SHA-256 digest.
    EmptySha256,
    /// The computed digest does not match the published digest.
    Mismatch {
        /// Digest published by PyPI.
        expected: String,
        /// Digest computed from the downloaded archive.
        actual: String,
    },
    /// The downloaded archive could not be read.
    Io(std::io::Error),
}

impl std::fmt::Display for VerifyError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::EmptySha256 => formatter.write_str("release archive has no SHA-256 checksum"),
            Self::Mismatch { expected, actual } => {
                write!(
                    formatter,
                    "sha256 mismatch: expected {expected}, got {actual}"
                )
            }
            Self::Io(error) => {
                write!(
                    formatter,
                    "failed to read file for checksum verification: {error}"
                )
            }
        }
    }
}

impl std::error::Error for VerifyError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::EmptySha256 | Self::Mismatch { .. } => None,
            Self::Io(error) => Some(error),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn checksum_mismatch_displays_expected_and_actual() {
        let error = VerifyError::Mismatch {
            expected: "abc".to_owned(),
            actual: "def".to_owned(),
        };

        assert_eq!(error.to_string(), "sha256 mismatch: expected abc, got def");
        assert!(std::error::Error::source(&error).is_none());
    }
}
