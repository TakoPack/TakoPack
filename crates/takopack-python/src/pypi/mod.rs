mod output;
mod package;
mod process;

use std::{
    fs,
    path::{Path, PathBuf},
};

use package::PypiPackage;
use takopack_core::tarball::extract_tar_gz;
use tempfile::TempDir;

use crate::pypi::package::{PypiInfo, PypiReleaseFile};

pub use package::PypiReleasesError;
pub use process::{FetchPypiError, ReleaseFileDownloadError, VerifyError};

pub struct PypiFetcher<'a> {
    name: &'a str,
    version: Option<&'a str>,
    // options:
    temp_root: Option<&'a str>,
}

impl<'a> PypiFetcher<'a> {
    pub fn new(name: &'a str, version: Option<&'a str>) -> Self {
        Self {
            name,
            version,
            temp_root: None,
        }
    }

    // Fetch from PyPI, validate and download the source tarball picked by version.
    pub fn fetch(&self) -> Result<Pypi<'a>, Error> {
        let pypi_package: PypiPackage =
            process::fetch_from_pypi(self.name).map_err(Error::FetchPypi)?;

        // Validate the version.
        let version = match self.version {
            Some(version) => version,
            None => &pypi_package.info.version,
        };

        let files = pypi_package
            .releases
            .get_files(version)
            .map_err(Error::GetVersion)?;
        let release_file = process::pick_release_file(files)
            .ok_or_else(|| Error::PickFile(PypiReleasesError::NoFilePicked))?;

        let temp_dir = tempfile::Builder::new()
            .prefix("takopack-py-")
            .tempdir_in(self.temp_root.unwrap_or("."))
            .map_err(Error::CreateTempDir)?;

        let archive_path = temp_dir.path().join(&release_file.filename);

        // Validate release_file checksum.
        process::download_pypi_release_file(&archive_path, &release_file)
            .map_err(Error::DownloadReleaseFile)?;
        process::verify_release_file_sha256(&archive_path, &release_file)
            .map_err(Error::Sha256Check)?;

        Ok(Pypi {
            name: self.name,
            version: version.to_string(),
            info: pypi_package.info,
            release_file,
            temp_resource: TempResource {
                root_dir: temp_dir,
                tarball_path: archive_path,
            },
        })
    }
}

/// Failure while fetching, verifying, extracting or projecting a PyPI package.
#[derive(Debug)]
pub enum Error {
    /// Package metadata could not be fetched from PyPI.
    FetchPypi(FetchPypiError),
    /// Release files for the requested version could not be selected.
    GetVersion(PypiReleasesError),
    /// No usable source distribution was available.
    PickFile(PypiReleasesError),
    /// The temporary resource directory could not be created.
    CreateTempDir(std::io::Error),
    /// The release archive could not be downloaded.
    DownloadReleaseFile(ReleaseFileDownloadError),
    /// The release archive checksum could not be verified.
    Sha256Check(VerifyError),
    /// The release archive could not be extracted or read.
    Extract(takopack_core::error::Error),
}

impl std::fmt::Display for Error {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::FetchPypi(error) => {
                write!(formatter, "failed to fetch package metadata: {error}")
            }
            Self::GetVersion(error) => write!(formatter, "failed to select release files: {error}"),
            Self::PickFile(error) => {
                write!(formatter, "failed to pick a source distribution: {error}")
            }
            Self::CreateTempDir(error) => {
                write!(formatter, "failed to create temporary directory: {error}")
            }
            Self::DownloadReleaseFile(error) => {
                write!(formatter, "failed to download release archive: {error}")
            }
            Self::Sha256Check(error) => {
                write!(formatter, "failed to verify release archive: {error}")
            }
            Self::Extract(error) => write!(formatter, "failed to extract release archive: {error}"),
        }
    }
}

impl std::error::Error for Error {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::FetchPypi(error) => Some(error),
            Self::GetVersion(error) | Self::PickFile(error) => Some(error),
            Self::CreateTempDir(error) => Some(error),
            Self::DownloadReleaseFile(error) => Some(error),
            Self::Sha256Check(error) => Some(error),
            Self::Extract(error) => Some(error),
        }
    }
}

impl From<takopack_core::error::Error> for Error {
    fn from(error: takopack_core::error::Error) -> Self {
        Self::Extract(error)
    }
}

impl From<std::io::Error> for Error {
    fn from(error: std::io::Error) -> Self {
        Self::Extract(takopack_core::error::Error::Io(error))
    }
}

#[derive(Debug)]
pub struct Pypi<'a> {
    name: &'a str,
    version: String,
    info: PypiInfo,
    release_file: PypiReleaseFile,
    temp_resource: TempResource,
}

#[derive(Debug)]
pub(crate) struct TempResource {
    pub(crate) root_dir: TempDir,
    pub(crate) tarball_path: PathBuf,
}

impl<'a> Pypi<'a> {
    pub fn name(&self) -> &'a str {
        self.name
    }

    pub fn version(&self) -> &str {
        &self.version
    }

    pub(crate) fn info(&self) -> &PypiInfo {
        &self.info
    }

    pub(crate) fn release_file(&self) -> &PypiReleaseFile {
        &self.release_file
    }

    pub(crate) fn temp_dir(&self) -> &std::path::Path {
        self.temp_resource.root_dir.path()
    }

    pub(crate) fn src_archive(&self) -> &std::path::Path {
        &self.temp_resource.tarball_path
    }

    pub(crate) fn extract(&self) -> Result<PathBuf, Error> {
        fn detect_extract_root(extract_dir: &Path) -> Result<PathBuf, std::io::Error> {
            let entries = fs::read_dir(extract_dir)?;
            let mut dirs = Vec::new();
            for entry in entries {
                let path = entry?.path();
                if path.is_dir() {
                    dirs.push(path);
                }
            }
            if dirs.len() == 1 {
                Ok(dirs.remove(0))
            } else {
                Ok(extract_dir.to_path_buf())
            }
        }

        let extract_dir = self.temp_dir().join("extract");
        fs::create_dir_all(&extract_dir)?;
        extract_tar_gz(self.src_archive(), &extract_dir)?;

        let ret = detect_extract_root(&extract_dir)?;
        Ok(ret)
    }
}
