#!/usr/bin/env bash
# Validación rápida (sin runner headless ni empaquetado): check workspace,
# tests unitarios de los legos, y check de compilación para Android.
# Úsala antes de push. El build pesado (`nsh test` + `nsh package`) va aparte.
set -euo pipefail

echo "== cargo check --workspace =="
cargo check --workspace

echo "== tests unitarios de los legos =="
cargo test -p qrush-core -p qrush-infra-store -p qrush-infra-pty -p qrush-infra-distro -p qrush-ui

# NDK para el check de Android (en CI ya está; en local se deriva del path).
NDK="${ANDROID_NDK_HOME:-/home/jcode/android-sdk/ndk/28.2.13676358}"
if [ -d "$NDK" ]; then
  export ANDROID_NDK_HOME="$NDK"
  BIN="$NDK/toolchains/llvm/prebuilt/linux-x86_64/bin"
  export TARGET_CC="$BIN/aarch64-linux-android24-clang"
  export TARGET_AR="$BIN/llvm-ar"
  export TARGET_CFLAGS="--sysroot=$NDK/toolchains/llvm/prebuilt/linux-x86_64/sysroot"
fi

echo "== cargo check -p qrush-app --target aarch64-linux-android =="
cargo check -p qrush-app --target aarch64-linux-android

echo "OK: validación rápida completa."
