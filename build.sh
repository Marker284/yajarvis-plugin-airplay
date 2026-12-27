#!/bin/bash
# Собирает dist/jarvis-plugin-{arm64,armv7,android-arm64}.zip. Для musl нужны цели rustup,
# для android-arm64 — Android NDK r25+ и цель aarch64-linux-android.
set -eu
cd "$(dirname "$0")"
arches=${1:-arm64 armv7 android-arm64}
if [ "${arches#*android-arm64}" != "$arches" ]; then
  : "${ANDROID_NDK_HOME:=${ANDROID_NDK_ROOT:-${ANDROID_NDK_LATEST_HOME:-}}}"
  if [ -z "${ANDROID_NDK_HOME:-}" ]; then
    ANDROID_NDK_HOME=$(ls -d /opt/android-ndk-* /usr/local/lib/android/sdk/ndk/* "$HOME"/Android/Sdk/ndk/* 2>/dev/null | sort -V | tail -n 1 || true)
  fi
  test -n "${ANDROID_NDK_HOME:-}" || { echo "android-arm64 требует ANDROID_NDK_HOME (NDK r25+)" >&2; exit 1; }
  ndk_bin=$(ls -d "$ANDROID_NDK_HOME"/toolchains/llvm/prebuilt/*/bin 2>/dev/null | head -n 1)
  test -x "$ndk_bin/aarch64-linux-android23-clang" || { echo "NDK clang не найден в $ANDROID_NDK_HOME" >&2; exit 1; }
fi
target_dir=${CARGO_TARGET_DIR:-target}
for arch in $arches; do
  case $arch in
    arm64) t=aarch64-unknown-linux-musl;;
    armv7) t=armv7-unknown-linux-musleabihf;;
    android-arm64)
      t=aarch64-linux-android
      rustup target list --installed | grep -qx "$t" || rustup target add "$t"
      export CC_aarch64_linux_android="$ndk_bin/aarch64-linux-android23-clang"
      export AR_aarch64_linux_android="$ndk_bin/llvm-ar"
      export CARGO_TARGET_AARCH64_LINUX_ANDROID_LINKER="$ndk_bin/aarch64-linux-android23-clang"
      ;;
    *) echo "Unknown architecture: $arch" >&2; exit 1;;
  esac
  cargo build --locked --release --target "$t"
  d=dist/$arch; mkdir -p "$d"
  cp "$target_dir/$t/release/airplay" icon.svg "$d/"
  sed "s/\"arch\": \"[a-z0-9-]*\"/\"arch\": \"$arch\"/" plugin.json > "$d/plugin.json"
  (cd "$d" && rm -f "../jarvis-plugin-$arch.zip" && zip -q "../jarvis-plugin-$arch.zip" plugin.json airplay icon.svg)
  ls -l "dist/jarvis-plugin-$arch.zip"
done
