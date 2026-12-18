#!/usr/bin/env bash
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
APPLE_DIR="$(cd "$SCRIPT_DIR/.." && pwd)"
ROOT="$(cd "$APPLE_DIR/.." && pwd)"
PROFILE="${PROFILE:-release}"
OUT="$ROOT/target/apple"
TARGETS=(aarch64-apple-darwin x86_64-apple-darwin aarch64-apple-ios aarch64-apple-ios-sim x86_64-apple-ios)

command -v cargo >/dev/null || { echo "Install Rust from https://rustup.rs first." >&2; exit 1; }
command -v xcodebuild >/dev/null || { echo "Install Xcode first." >&2; exit 1; }

rustup target add "${TARGETS[@]}"

cd "$ROOT"
for target in "${TARGETS[@]}"; do
  echo "Building fastsearch for $target..."
  case "$target" in
    *-darwin) MACOSX_DEPLOYMENT_TARGET=13.0 cargo build --locked --profile "$PROFILE" -p fastsearch-ffi --lib --target "$target" ;;
    *) IPHONEOS_DEPLOYMENT_TARGET=16.0 cargo build --locked --profile "$PROFILE" -p fastsearch-ffi --lib --target "$target" ;;
  esac
done

[ "$PROFILE" = dev ] && PROFILE_DIR=debug || PROFILE_DIR="$PROFILE"
lib() { echo "$ROOT/target/$1/$PROFILE_DIR/libfastsearch_ffi.$2"; }

rm -rf "$OUT"
mkdir -p "$OUT/macos" "$OUT/ios-simulator" "$OUT/headers" "$OUT/gen"
lipo -create "$(lib aarch64-apple-darwin a)" "$(lib x86_64-apple-darwin a)" -output "$OUT/macos/libfastsearch_ffi.a"
lipo -create "$(lib aarch64-apple-ios-sim a)" "$(lib x86_64-apple-ios a)" -output "$OUT/ios-simulator/libfastsearch_ffi.a"

echo "Generating the Swift bindings..."
cargo run --locked --profile "$PROFILE" -p fastsearch-ffi --bin uniffi-bindgen -- \
  generate --library "$(lib aarch64-apple-darwin dylib)" --language swift --out-dir "$OUT/gen"
cp "$OUT/gen/FastSearchFFI.h" "$OUT/headers/"
printf 'module FastSearchFFI {\n  header "FastSearchFFI.h"\n  export *\n}\n' > "$OUT/headers/module.modulemap"

echo "Creating the XCFramework..."
rm -rf "$APPLE_DIR/FastSearchFFI.xcframework"
xcodebuild -create-xcframework \
  -library "$OUT/macos/libfastsearch_ffi.a" -headers "$OUT/headers" \
  -library "$(lib aarch64-apple-ios a)" -headers "$OUT/headers" \
  -library "$OUT/ios-simulator/libfastsearch_ffi.a" -headers "$OUT/headers" \
  -output "$APPLE_DIR/FastSearchFFI.xcframework"

SWIFT_FILE="$APPLE_DIR/Sources/FastSearch/FastSearch.swift"
if ! cmp -s "$OUT/gen/FastSearch.swift" "$SWIFT_FILE"; then
  cp "$OUT/gen/FastSearch.swift" "$SWIFT_FILE"
  echo "The Swift bindings changed. Commit apple/Sources/FastSearch/FastSearch.swift with the Rust change."
fi

echo "Done. Run 'swift test' from the repository root."
