//! On-demand Ubuntu Base 24.04.5 LTS rootfs bootstrap.
//!
//! Nothing is embedded in the application package. A rootfs is downloaded on
//! a caller-managed background thread, verified against Ubuntu's published
//! SHA-256 digest, and extracted with its symlinks intact.

use std::fs::{File, OpenOptions};
use std::io::{BufReader, BufWriter, Read, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use flate2::read::GzDecoder;
use qrush_core::error::{CoreError, CoreResult};
use sha2::{Digest, Sha256};

pub const UBUNTU_BASE_VERSION: &str = "24.04.5";
pub const UBUNTU_BASE_AMD64_URL: &str = "https://cdimage.ubuntu.com/ubuntu-base/releases/24.04/release/ubuntu-base-24.04.5-base-amd64.tar.gz";
pub const UBUNTU_BASE_ARM64_URL: &str = "https://cdimage.ubuntu.com/ubuntu-base/releases/24.04/release/ubuntu-base-24.04.5-base-arm64.tar.gz";
pub const UBUNTU_BASE_AMD64_SHA256: &str =
    "e77b6f10c2590cef872b33ee9f635a0e3fd1f57fb074c0e52b5c7f56147a0c86";
pub const UBUNTU_BASE_ARM64_SHA256: &str =
    "a91d5a93010193712d346d761372b7c9db6dfcf093893161c64ca107f05914f2";
pub const UBUNTU_READY_MARKER: &str = ".qrush-ubuntu-ready";

static TEMP_FILE_COUNTER: AtomicU64 = AtomicU64::new(0);

/// Architectures for which Ubuntu publishes the two rootfs images used by QRUSH.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UbuntuArch {
    /// Ubuntu's `amd64` image, for x86_64 hosts.
    Amd64,
    /// Ubuntu's `arm64` image, for aarch64 Android devices and hosts.
    Arm64,
}

impl UbuntuArch {
    /// Selects the image matching the Rust compilation target.
    pub fn current() -> CoreResult<Self> {
        match std::env::consts::ARCH {
            "x86_64" => Ok(Self::Amd64),
            "aarch64" => Ok(Self::Arm64),
            _ => Err(CoreError::Unsupported(
                "Ubuntu Base rootfs is available only for x86_64 and aarch64",
            )),
        }
    }

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Amd64 => "amd64",
            Self::Arm64 => "arm64",
        }
    }

    pub const fn tarball_url(self) -> &'static str {
        match self {
            Self::Amd64 => UBUNTU_BASE_AMD64_URL,
            Self::Arm64 => UBUNTU_BASE_ARM64_URL,
        }
    }

    pub const fn tarball_sha256(self) -> &'static str {
        match self {
            Self::Amd64 => UBUNTU_BASE_AMD64_SHA256,
            Self::Arm64 => UBUNTU_BASE_ARM64_SHA256,
        }
    }
}

/// Ensures that `target_dir` contains an Ubuntu Base 24.04.5 rootfs.
///
/// The presence of `bin/bash` is the cache fast path: an existing rootfs is
/// returned immediately without network access or progress callbacks. Otherwise
/// the official archive is streamed to a temporary file in `target_dir`, its
/// SHA-256 is checked before extraction, and `.qrush-ubuntu-ready` is written
/// only after a successful unpack. Calling this again is idempotent.
///
/// `progress` receives `(bytes_downloaded, content_length)`; the total is
/// `None` when the server does not provide it. This function blocks and must
/// not run on the NSH engine thread. Use a separate target directory per arch.
pub fn ensure_ubuntu_rootfs(
    target_dir: impl AsRef<Path>,
    arch: UbuntuArch,
    progress: impl Fn(u64, Option<u64>),
) -> CoreResult<PathBuf> {
    let target_dir = target_dir.as_ref();
    if target_dir.join("bin/bash").is_file() {
        return Ok(target_dir.to_path_buf());
    }

    std::fs::create_dir_all(target_dir).map_err(|error| {
        io_error(
            format!("cannot create rootfs directory {}", target_dir.display()),
            error,
        )
    })?;

    let temporary_archive = temporary_archive_path(target_dir, arch);
    let result = download_verify_and_extract(arch, &temporary_archive, target_dir, &progress);
    // Best-effort cleanup on both success and failure. The verified rootfs is
    // usable even if the OS refuses to remove this temporary download.
    let _ = std::fs::remove_file(&temporary_archive);
    result?;

    let marker = format!(
        "version={}\narch={}\nsha256={}\n",
        UBUNTU_BASE_VERSION,
        arch.as_str(),
        arch.tarball_sha256()
    );
    std::fs::write(target_dir.join(UBUNTU_READY_MARKER), marker).map_err(|error| {
        io_error(
            format!("cannot write ready marker in {}", target_dir.display()),
            error,
        )
    })?;

    Ok(target_dir.to_path_buf())
}

fn download_verify_and_extract(
    arch: UbuntuArch,
    temporary_archive: &Path,
    target_dir: &Path,
    progress: &impl Fn(u64, Option<u64>),
) -> CoreResult<()> {
    let url = arch.tarball_url();
    let mut response = ureq::get(url)
        .call()
        .map_err(|error| CoreError::Io(format!("cannot download {url}: {error}")))?;
    let total = response.body().content_length();
    progress(0, total);

    let file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(temporary_archive)
        .map_err(|error| {
            io_error(
                format!("cannot create {}", temporary_archive.display()),
                error,
            )
        })?;
    let mut output = BufWriter::new(file);
    let mut reader = response.body_mut().as_reader();
    let mut hasher = Sha256::new();
    let mut downloaded = 0_u64;
    let mut buffer = [0_u8; 64 * 1024];

    loop {
        let count = reader
            .read(&mut buffer)
            .map_err(|error| io_error(format!("failed while downloading {url}"), error))?;
        if count == 0 {
            break;
        }
        output.write_all(&buffer[..count]).map_err(|error| {
            io_error(
                format!("cannot write {}", temporary_archive.display()),
                error,
            )
        })?;
        hasher.update(&buffer[..count]);
        downloaded += count as u64;
        progress(downloaded, total);
    }
    output.flush().map_err(|error| {
        io_error(
            format!("cannot flush {}", temporary_archive.display()),
            error,
        )
    })?;
    drop(output);

    match total {
        Some(expected) if expected != downloaded => {
            return Err(CoreError::Io(format!(
                "incomplete download from {url}: expected {expected} bytes, received {downloaded}"
            )));
        }
        _ => {}
    }

    let actual_sha256 = format!("{:x}", hasher.finalize());
    if actual_sha256 != arch.tarball_sha256() {
        return Err(CoreError::Io(format!(
            "SHA256 mismatch for {url}: expected {}, got {actual_sha256}",
            arch.tarball_sha256()
        )));
    }

    extract_archive(temporary_archive, target_dir)
}

fn extract_archive(archive_path: &Path, target_dir: &Path) -> CoreResult<()> {
    let file = File::open(archive_path).map_err(|error| {
        io_error(
            format!("cannot open verified archive {}", archive_path.display()),
            error,
        )
    })?;
    let decoder = GzDecoder::new(BufReader::new(file));
    let mut archive = tar::Archive::new(decoder);
    // tar::Archive::unpack preserves regular file modes and symbolic links.
    // Ownership and suid/sgid bits are deliberately not preserved: QRUSH runs
    // unprivileged on Android.
    archive.unpack(target_dir).map_err(|error| {
        io_error(
            format!("cannot extract rootfs into {}", target_dir.display()),
            error,
        )
    })
}

fn temporary_archive_path(target_dir: &Path, arch: UbuntuArch) -> PathBuf {
    let sequence = TEMP_FILE_COUNTER.fetch_add(1, Ordering::Relaxed);
    target_dir.join(format!(
        ".qrush-ubuntu-base-{}-{}-{}.tar.gz.part",
        arch.as_str(),
        std::process::id(),
        sequence
    ))
}

fn io_error(context: String, error: std::io::Error) -> CoreError {
    CoreError::Io(format!("{context}: {error}"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;

    #[test]
    fn cached_fake_rootfs_skips_network_and_is_idempotent() {
        let temp = tempfile::tempdir().unwrap();
        let rootfs = temp.path().join("ubuntu");
        std::fs::create_dir_all(rootfs.join("bin")).unwrap();
        std::fs::write(rootfs.join("bin/bash"), b"fake rootfs").unwrap();

        let progress_calls = Cell::new(0);
        for _ in 0..2 {
            let result = ensure_ubuntu_rootfs(&rootfs, UbuntuArch::Amd64, |_, _| {
                progress_calls.set(progress_calls.get() + 1);
            })
            .unwrap();
            assert_eq!(result, rootfs);
        }

        assert_eq!(progress_calls.get(), 0);
        assert_eq!(
            std::fs::read(rootfs.join("bin/bash")).unwrap(),
            b"fake rootfs"
        );
    }

    #[cfg(unix)]
    #[test]
    fn extraction_preserves_symlinks() {
        use flate2::Compression;
        use flate2::write::GzEncoder;
        use tar::{Builder, EntryType, Header};

        let temp = tempfile::tempdir().unwrap();
        let archive_path = temp.path().join("fake.tar.gz");
        let rootfs = temp.path().join("rootfs");
        std::fs::create_dir(&rootfs).unwrap();

        let encoder = GzEncoder::new(File::create(&archive_path).unwrap(), Compression::default());
        let mut builder = Builder::new(encoder);

        let mut bash = Header::new_gnu();
        bash.set_path("bin/bash").unwrap();
        bash.set_entry_type(EntryType::Regular);
        bash.set_size(4);
        bash.set_mode(0o755);
        bash.set_cksum();
        builder.append(&bash, &b"bash"[..]).unwrap();

        let mut sh = Header::new_gnu();
        sh.set_path("bin/sh").unwrap();
        sh.set_entry_type(EntryType::Symlink);
        sh.set_size(0);
        sh.set_mode(0o777);
        sh.set_link_name("bash").unwrap();
        sh.set_cksum();
        builder.append(&sh, std::io::empty()).unwrap();

        let encoder = builder.into_inner().unwrap();
        encoder.finish().unwrap();
        extract_archive(&archive_path, &rootfs).unwrap();

        assert_eq!(std::fs::read(rootfs.join("bin/bash")).unwrap(), b"bash");
        assert_eq!(
            std::fs::read_link(rootfs.join("bin/sh")).unwrap(),
            PathBuf::from("bash")
        );
    }
}
