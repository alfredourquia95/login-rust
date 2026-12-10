# QWEN.md — Guía para agentes en este repo

## Qué es esto

QRUSH IDE: IDE Rust-first para tablet Android (Helio G99, 8 GB). **NSH 0.8.1
en modo Rust** (`nsh.json`: `"rust": ["crates/qrush-app"]`, `"root": "App"`).
Workspace Cargo con arquitectura hexagonal: `app → features/ui/bridge → core ← infra`.
`qrush-core` es Rust puro (sin NSH, sin IO, sin Android). NSH está **pineado a
0.8.1** — no subir de versión sin pedido explícito.

## Loop de iteración (rápido)

1. Edita el crate.
2. Feedback inmediato: `cargo check -p <crate>` (segundos tras la primera build).
3. Gate antes de commit/push: `bash scripts/validate-fast.sh`
   - `cargo check --workspace --all-targets` (todo compila, incl. tests)
   - tests unitarios de los legos sin deps NSH (qrush-core, infra-store/pty/distro)
   - `--ui-tests` añade los tests de qrush-ui (compila nsh-base; en frío es lento).
     CI lo activa junto con `--android`.
4. Push a `main` (o tag `v*`): GitHub Actions compila arm64 y genera el APK.
   El usuario instala el APK desde el artifact `qrush-apk-arm64-v8a` del run
   (job `build`). **No compilar el APK en local.**
   Verificar el run: `gh run list --workflow build-android.yml` /
   `gh run watch <id>` (requiere `gh auth login`).

## Qué NO hacer en el loop de edición

- **No** correr `nsh run`, `nsh test`, `nsh package`: compilan todo el stack
  gráfico (gtk4/wgpu) y el glue en `.nsh/`. Reservarlos a petición explícita
  o al gate de release (CI, tags `v*`).
- **No** hacer check arm64 en local por defecto; eso es trabajo del job
  `checks` en CI. Solo puntualmente: `bash scripts/validate-fast.sh --android`
  (requiere `ANDROID_NDK_HOME` con NDK r27+).
- **No** añadir dependencias a `qrush-core` ni romper la regla de dependencias
  (`app → core ← infra`; features/ui no importan infra directamente).
- **No** commitear `release.jks` ni `.qrush-keystore-credentials.txt`
  (gitignorados; el CI los sustituye por secrets).

## CI (`.github/workflows/build-android.yml`)

- No hay job de validación en CI: la validación es local (`validate-fast.sh`,
  más `--android` / `--ui-tests` si toca) antes de cada push.
- `build` (push a `main` / tags / manual): APK arm64 con uProot inyectado,
  firmado si hay secrets (`KEYSTORE_BASE64`, `KEYSTORE_PASS`, `KEY_ALIAS`).
  Artifact: `qrush-apk-arm64-v8a`. Cachea el target de NSH (`.nsh/rust/target`).
- `release-checks` (solo tags `v*`): `nsh test` headless + audit RustSec +
  verificación de firma; crea GitHub Release + `latest.json` (updater).

## Para preguntas/implementación de NSH

Usar el skill `nsh` (y `nsh-design-guides` para UI). No inventar APIs:
verificar contra `.nsh/types`, el fuente del crate en `~/.cargo`, o
https://nsh.dev. NSH 0.8.1 ≠ última versión del sitio.

## Contexto del dominio

`QRUSH_IDE_ANTEPROYECTO.md` (visión, restricciones duras, fases),
`docs/` (arquitectura LEGO, trazabilidad, uproot), `idea_ui_ux_qrush_ide.txt`
(diseño). `target/` pesa ~4 GB: usar `cargo clean` solo si hace falta espacio.
