# QRUSH IDE

IDE Rust-first que corre en una tablet Android (objetivo: Helio G99, 8 GB RAM).
UI nativa con **NSH 0.8.1 (Rust puro, sin QuickJS)**, contenedor Linux
rootless para compilar, Git, LSP y auto-actualización desde GitHub Releases.

Anteproyecto y fases: `QRUSH_IDE_ANTEPROYECTO.md`.

## Estructura (arquitectura limpia)

```
crates/
├─ qrush-core/    # DOMINIO: DomainEvent, puertos (traits), PathMapper.
│                 # Rust puro: sin NSH, sin IO. Tests con mocks.
├─ qrush-infra/   # ADAPTADORES: store (rusqlite) en F0; uproot/pty/fs/git/lsp después.
└─ qrush-app/     # COMPOSITION ROOT: UI NSH + bridge tokio↔engine.
   ├─ src/bridge.rs    # Spike F0: canal bounded + drenador en engine thread.
   ├─ src/state.rs     # Señales de UI + sesión (StorePort).
   ├─ src/ui/          # Capa estilizada: tokens, iconos SVG, chrome.
   ├─ src/features/    # ActivityBar, SideBar, EditorPane, Terminal, StatusBar, Palette.
   └─ assets/fonts/    # JetBrains Mono embarcada (OFL).
```

Regla de dependencias (hacia adentro): `app → core ← infra`.
El dominio no sabe que existe NSH ni Android.

## Desarrollo

Loop rápido (ver también `QWEN.md`):

```bash
cargo check -p <crate>             # feedback inmediato
bash scripts/validate-fast.sh     # gate antes de push: check --workspace --all-targets + tests de legos
bash scripts/validate-fast.sh --android   # + check arm64 local (requiere ANDROID_NDK_HOME)
nsh run                            # desktop (Linux/GTK); nsh test / nsh package: pesados, usar con criterio
nsh run --target android           # emulador/dispositivo Android
```

## CI / Release

`.github/workflows/build-android.yml`: un solo job `build` que compila y
empaqueta el APK arm64 con uProot **firmado** (secrets `KEYSTORE_BASE64`,
`KEYSTORE_PASS`, `KEY_ALIAS`), artifact `qrush-apk-arm64-v8a` → en tags `v*`,
release con APK + `latest.json` para el updater. No hay job de validación: la
validación es local (`bash scripts/validate-fast.sh`) antes de cada push. Tras
un push a `main`, el APK se instala desde el run de Actions correspondiente.

El keystore local (`release.jks`) y sus credenciales
(`.qrush-keystore-credentials.txt`) están gitignorados: no se commitean.
