# qrush-infra-distro

Prepara bajo demanda un rootfs de **Ubuntu Base 24.04.5 LTS** para QRUSH IDE.
El archivo no se empaqueta en el APK: se descarga en segundo plano, se verifica y
se extrae en el directorio privado que indique el consumidor.

## Origen y hashes verificados

Datos obtenidos el **2026-12-09** de
[`SHA256SUMS`](https://cdimage.ubuntu.com/ubuntu-base/releases/24.04/release/SHA256SUMS)
en el directorio oficial de Ubuntu Base.

| Arquitectura Rust | URL oficial | SHA256 exacto |
| --- | --- | --- |
| `x86_64` (`amd64`) | `https://cdimage.ubuntu.com/ubuntu-base/releases/24.04/release/ubuntu-base-24.04.5-base-amd64.tar.gz` | `e77b6f10c2590cef872b33ee9f635a0e3fd1f57fb074c0e52b5c7f56147a0c86` |
| `aarch64` (`arm64`) | `https://cdimage.ubuntu.com/ubuntu-base/releases/24.04/release/ubuntu-base-24.04.5-base-arm64.tar.gz` | `a91d5a93010193712d346d761372b7c9db6dfcf093893161c64ca107f05914f2` |

Los mismos valores son constantes públicas en `src/lib.rs`. Ninguna descarga se
extrae antes de que su SHA256 coincida con el valor oficial.

## API

```rust,no_run
use qrush_infra_distro::{UbuntuArch, ensure_ubuntu_rootfs};

# fn example(files_dir: &std::path::Path) -> qrush_core::error::CoreResult<()> {
let arch = UbuntuArch::current()?;
let rootfs = ensure_ubuntu_rootfs(
    files_dir.join(format!("ubuntu-24.04.5-{}", arch.as_str())),
    arch,
    |downloaded, total| {
        // Emitir progreso por el bridge; no ejecutar esto en el engine thread.
        let _ = (downloaded, total);
    },
)?;
assert!(rootfs.join("bin/bash").is_file());
# Ok(())
# }
```

`target_dir` es el rootfs mismo y debe ser distinto para cada arquitectura. Si
`bin/bash` ya existe, se devuelve inmediatamente sin red. En caso contrario se
descarga a un `.part` temporal, se verifica SHA256, se extrae con `tar` +
`flate2` preservando symlinks y modos normales, y finalmente se escribe
`.qrush-ubuntu-ready`. No se preservan owners ni bits suid/sgid porque el
contenedor se ejecuta sin privilegios en Android.

## HTTP y TLS

Se eligió **`ureq` 3.5.2**, bloqueante y sin Tokio, con `default-features =
false` y la feature `rustls`. En esta versión esa feature activa explícitamente
`rustls-webpki-roots` y `ring`: no usa OpenSSL, `curl` ni TLS del sistema. Es
suficiente para streaming por chunks y resulta más liviano que `reqwest` para
este adaptador síncrono de host/Android. La descarga debe ejecutarse en un hilo
de infraestructura, nunca en el engine thread.

## Pruebas

```text
cargo test -p qrush-infra-distro
cargo test -p qrush-infra-distro --test ubuntu_amd64 -- --ignored --nocapture
```

Las pruebas normales usan un rootfs y un tar ficticios, sin red. La segunda
orden ejecuta la integración real de `amd64` (aprox. 29 MiB), comprueba
`bin/bash`, informa los bytes descargados y verifica el camino de cache.
