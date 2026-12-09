use std::cell::Cell;

use qrush_infra_distro::{UbuntuArch, ensure_ubuntu_rootfs};

#[test]
#[ignore = "downloads the real ~29 MiB Ubuntu Base amd64 archive"]
fn downloads_and_caches_real_ubuntu_amd64_rootfs() {
    let temp = tempfile::tempdir().unwrap();
    let target = temp.path().join("ubuntu-amd64");
    let downloaded = Cell::new(0_u64);
    let reported_total = Cell::new(None);

    let rootfs = ensure_ubuntu_rootfs(&target, UbuntuArch::Amd64, |bytes, total| {
        downloaded.set(bytes);
        reported_total.set(total);
    })
    .unwrap();

    assert!(rootfs.join("bin/bash").is_file());
    assert!(rootfs.join(".qrush-ubuntu-ready").is_file());
    assert!(downloaded.get() > 1_000_000);
    if let Some(total) = reported_total.get() {
        assert_eq!(downloaded.get(), total);
    }
    eprintln!(
        "Ubuntu Base amd64 downloaded: {} bytes; Content-Length: {:?}",
        downloaded.get(),
        reported_total.get()
    );

    let cached = ensure_ubuntu_rootfs(&target, UbuntuArch::Amd64, |_, _| {
        panic!("a cached rootfs must not download or report progress")
    })
    .unwrap();
    assert_eq!(cached, rootfs);
}
