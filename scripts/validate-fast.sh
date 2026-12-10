#!/usr/bin/env bash
# Validación antes de push.
#   (sin args)   solo host: demuestra que todo el workspace compila (incl. tests)
#                + tests unitarios de los legos sin deps NSH. La primera build
#                tarda unos minutos; tras ella, segundos.
#   --ui-tests   incluye los tests de qrush-ui (compila nsh-base/nsh-core con
#                codegen; lento la primera vez). En CI va activado.
#   --android    además, check de qrush-app para aarch64-linux-android.
#                Requiere ANDROID_NDK_HOME (NDK r27+). En CI lo hace el job `checks`.
# El APK arm64 firmado lo compila GitHub Actions en cada push; no hace falta local.
set -euo pipefail

ANDROID=0
UI_TESTS=0
for arg in "$@"; do
  case "$arg" in
    --android) ANDROID=1 ;;
    --ui-tests) UI_TESTS=1 ;;
    *) echo "uso: $0 [--android] [--ui-tests]" >&2; exit 2 ;;
  esac
done

echo "== cargo check --workspace --all-targets =="
cargo check --workspace --all-targets

PKGS=(qrush-core qrush-infra-store qrush-infra-pty qrush-infra-distro)
if [ "$UI_TESTS" = "1" ]; then
  PKGS+=(qrush-ui)
fi
echo "== tests unitarios de los legos (${PKGS[*]}) =="
ARGS=()
for p in "${PKGS[@]}"; do ARGS+=(-p "$p"); done
cargo test "${ARGS[@]}"

if [ "$ANDROID" = "1" ]; then
  NDK="${ANDROID_NDK_HOME:-}"
  if [ -z "$NDK" ] || [ ! -d "$NDK" ]; then
    echo "error: --android requiere ANDROID_NDK_HOME apuntando al NDK" >&2
    echo "       (p.ej. \$ANDROID_HOME/ndk/27.3.13750724)" >&2
    exit 1
  fi
  export ANDROID_NDK_HOME="$NDK"
  BIN="$NDK/toolchains/llvm/prebuilt/linux-x86_64/bin"
  export TARGET_CC="$BIN/aarch64-linux-android24-clang"
  export TARGET_AR="$BIN/llvm-ar"
  export TARGET_CFLAGS="--sysroot=$NDK/toolchains/llvm/prebuilt/linux-x86_64/sysroot"
  echo "== cargo check -p qrush-app --target aarch64-linux-android =="
  cargo check -p qrush-app --target aarch64-linux-android
fi

echo "OK: validación completa."
