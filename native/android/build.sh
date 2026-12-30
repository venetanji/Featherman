#!/usr/bin/env bash
# Linux host. Build the actual game before packaging uses any signing credentials.
set -euo pipefail
cd "$(dirname "$0")/.."
tools="${ANDROID_HOME:?Set ANDROID_HOME}/ndk/28.2.13676358/toolchains/llvm/prebuilt/linux-x86_64/bin"
export CC_aarch64_linux_android="$tools/aarch64-linux-android24-clang"
export CXX_aarch64_linux_android="$tools/aarch64-linux-android24-clang++"
export AR_aarch64_linux_android="$tools/llvm-ar"
export CARGO_TARGET_AARCH64_LINUX_ANDROID_LINKER="$CC_aarch64_linux_android"
# Oboe links libc++ statically. Fail the build on unresolved imports, before
# Android's loader discovers them. Support 16 KiB page devices.
export CARGO_TARGET_AARCH64_LINUX_ANDROID_RUSTFLAGS='-C link-arg=-Wl,-z,defs,-z,max-page-size=16384 -C link-arg=-lc++abi'
cargo build --release --locked --lib --target aarch64-linux-android --target-dir target
stage=target/android-stage
install -Dm644 target/aarch64-linux-android/release/libfeatherman.so "$stage/jniLibs/arm64-v8a/libfeatherman.so"
install -Dm644 -t "$stage/assets" ../fonts/{OFL,Vanilla}.txt
install -Dm644 steam/icon.png "$stage/res/drawable-nodpi/icon.png"
cp PLAY.txt "$stage/assets/"
version=$(sed -n 's/^version="\(.*\)"/\1/p' Cargo.toml)
export PATH="$ANDROID_HOME/build-tools/36.0.0:$PATH"
aapt2 compile --dir "$stage/res" -o "$stage/resources.zip"
aapt2 link -o "$stage/game.apk" -I "$ANDROID_HOME/platforms/android-36/android.jar" \
    --manifest android/AndroidManifest.xml --version-code "${GITHUB_RUN_NUMBER:-1}" \
    --version-name "$version" -A "$stage/assets" "$stage/resources.zip"
cd "$stage"
install -Dm644 jniLibs/arm64-v8a/libfeatherman.so lib/arm64-v8a/libfeatherman.so
"$tools/llvm-strip" --strip-unneeded lib/arm64-v8a/libfeatherman.so
"$tools/llvm-nm" -D --defined-only lib/arm64-v8a/libfeatherman.so > exports.txt
grep -w ANativeActivity_onCreate exports.txt
zip -0 -q game.apk lib/arm64-v8a/libfeatherman.so
zipalign -P 16 -f 4 game.apk aligned.apk
