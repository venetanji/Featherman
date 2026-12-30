#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
case "$1" in
  device) target=aarch64-apple-ios; sdk=iphoneos; platform=iOS ;;
  simulator) target=aarch64-apple-ios-sim; sdk=iphonesimulator; platform="iOS Simulator" ;;
  *) exit 2 ;;
esac
out="${RUNNER_TEMP:-$PWD/target}/ios-$1"
mkdir -p "$out"
export IPHONEOS_DEPLOYMENT_TARGET=15.0
rustup target add "$target"
# Xcode links the UIKit callbacks in main.m. Only Android needs a cdylib.
cargo rustc --release --locked --lib --crate-type staticlib --target "$target" --target-dir target
cp "target/$target/release/libfeatherman.a" ios/{main.m,project.yml} "$out"
python3 ios/resources.py "$out"
version=$(sed -n 's/^version="\(.*\)"/\1/p' Cargo.toml)
cd "$out"
xcodegen generate --spec project.yml
args=(-project Featherman.xcodeproj -scheme Featherman -configuration Release
      -sdk "$sdk" -destination "generic/platform=$platform" -derivedDataPath "$out/DerivedData"
      ARCHS=arm64 MARKETING_VERSION="$version" CURRENT_PROJECT_VERSION="${GITHUB_RUN_NUMBER:-1}")
if [[ $1 == device ]]; then
    args+=(CODE_SIGNING_ALLOWED=NO CODE_SIGNING_REQUIRED=NO)
fi
xcodebuild build "${args[@]}" CONFIGURATION_BUILD_DIR="$out/products"
app="$out/products/Featherman.app"
test -x "$app/Featherman"
test -s "$app/Assets.car"
plutil -lint "$app/PrivacyInfo.xcprivacy"
packaged=$(plutil -extract DTSDKName raw "$app/Info.plist")
echo "Packaged SDK $packaged"
[[ "$packaged" == "$sdk"* ]]
version="${packaged#"$sdk"}"
[[ "${version%%.*}" -ge 27 ]]
scene=UIApplicationSceneManifest.UISceneConfigurations.UIWindowSceneSessionRoleApplication.0
test "$(plutil -extract "$scene.UISceneDelegateClassName" raw "$app/Info.plist")" = FeathermanSceneDelegate
xcrun lipo "$app/Featherman" -verify_arch arm64
cd "$out/products"
ditto -c -k --keepParent Featherman.app "Featherman-iOS-$1.zip"
