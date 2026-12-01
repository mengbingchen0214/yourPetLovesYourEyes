#!/bin/bash
# Build EyePetSwift into a real .app bundle. No Xcode project file needed:
# swiftc compiles the sources, and we assemble the bundle layout ourselves.
#
# Every invocation MUST produce a concrete -target (Swift rejects a target
# with no deployment version).
#
# TWO version numbers, both required:
#
#   COMPILE_TARGET   ← swiftc -target (runner's SDK must support this)
#   PLIST_MIN_OS     ← Info.plist LSMinimumSystemVersion (what we gate on)
#
# On Intel we have a macos-13 runner but want to gate on macOS 15+.  So we
# COMPILE_TARGET=13.0 (runner can do this) but PLIST_MIN_OS=15.0 (old
# machines refuse to launch the .app even though the binary would run).
# This is the standard Apple trick for "compiler floor ≠ runtime floor".
#
# Usage:
#   bash build.sh intel            # compile target 13.0, plist gate 15.0
#   bash build.sh arm64            # compile target 26.0, plist gate 26.0
#   bash build.sh auto             # host arch, SDK default
#
# Override:
#   bash build.sh intel 13.0 15.0  # intel, compile 13, gate 15

set -euo pipefail

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
SRC="$ROOT/EyePetSwift/Sources"
OUT="$ROOT/EyePetSwift/build/EyePetSwift.app"
ASSETS="$ROOT/assets"

ARCH_ARG="${1:-auto}"
COMPILE_TARGET_OS="${2:-}"
PLIST_MIN_OS_OVERRIDE="${3:-}"

# ── Version resolution ─────────────────────────────────────────────────
# Precedence: env > GitHub tag > git describe (tagged only) > fallback.
# We deliberately DO NOT fall back to `git describe --tags --always` on
# a non-tag commit — that produces "4.0.5-15-g19aa7e51" noise strings
# that break semver comparison in the updater. Untagged commits on the
# main branch just get the hardcoded CURRENT_VERSION below.
CURRENT_VERSION="4.1.0"

FULL_VERSION="${EYEPET_VERSION:-}"
if [ -z "$FULL_VERSION" ] && [ -n "${GITHUB_REF_NAME:-}" ]; then
  FULL_VERSION="$GITHUB_REF_NAME"
fi
if [ -z "$FULL_VERSION" ] && command -v git >/dev/null 2>&1; then
  # Only use git describe when HEAD actually has a tag (clean output).
  if git describe --tags --exact-match >/dev/null 2>&1; then
    FULL_VERSION="$(git describe --tags --exact-match)"
  fi
fi
APP_VERSION="${FULL_VERSION#v}"
if [ -z "$APP_VERSION" ]; then
  APP_VERSION="$CURRENT_VERSION"
fi

# ── Resolve arch + defaults ────────────────────────────────────────────
case "$ARCH_ARG" in
  intel|x86_64)
    ARCH="x86_64"
    # macos-13 runner (last Intel) has macOS 13 SDK.  We need runtime gate 15+.
    DEFAULT_COMPILE="13.0"
    DEFAULT_PLIST="15.0"
    ;;
  arm64|aarch64|apple-silicon)
    ARCH="aarch64"
    # macos-latest runner (currently macOS 26).  Both target and gate = 26.
    DEFAULT_COMPILE="26.0"
    DEFAULT_PLIST="26.0"
    ;;
  auto|"")
    ARCH="$(uname -m | sed 's/x86_64/x86_64/; s/arm64/aarch64/')"
    DEFAULT_COMPILE="$(swiftc -target "$ARCH-apple-macosx" -version 2>&1 | sed -n 's/.*Target: .*macosx\([0-9.]*\).*/\1/p')"
    DEFAULT_PLIST="$DEFAULT_COMPILE"
    ;;
  *)
    echo "Unknown arch: $ARCH_ARG  (use: intel | arm64 | auto)" >&2
    exit 2
    ;;
esac

COMPILE_OS="${COMPILE_TARGET_OS:-$DEFAULT_COMPILE}"
PLIST_OS="${PLIST_MIN_OS_OVERRIDE:-$DEFAULT_PLIST}"
TARGET="${ARCH}-apple-macosx${COMPILE_OS}"

echo "==> arch=$ARCH  compile-target=$COMPILE_OS  plist-min=$PLIST_OS"
echo "==> swiftc -target $TARGET  (compile floor ≤ runner SDK;  plist gate = user requirement)"

rm -rf "$ROOT/EyePetSwift/build"
mkdir -p "$OUT/Contents/MacOS" "$OUT/Contents/Resources"

# ── Compile ────────────────────────────────────────────────────────────
echo "==> compiling Swift sources"
swiftc -O \
    -target "$TARGET" \
    "$SRC"/*.swift \
    -o "$OUT/Contents/MacOS/EyePetSwift"

# ── Resources ──────────────────────────────────────────────────────────
echo "==> copying resources"
for f in angel.png angel-wakeup.png angelicon.PNG donation-qrcode.jpeg icon.png; do
    [ -f "$ASSETS/$f" ] && cp "$ASSETS/$f" "$OUT/Contents/Resources/" || true
done
# App icon (from Rust-era .icns in build/, covers all Launchpad/Finder sizes)
BUILD_DIR="$ROOT/build"
[ -f "$BUILD_DIR/icon.icns" ] && cp "$BUILD_DIR/icon.icns" "$OUT/Contents/Resources/icon.icns" || \
    echo "(warning: icon.icns not found at $BUILD_DIR/icon.icns — Finder/Launchpad will show default icon)"

# ── Info.plist ─────────────────────────────────────────────────────────
cat > "$OUT/Contents/Info.plist" <<PLIST
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
    <key>CFBundleName</key><string>EyePet</string>
    <key>CFBundleDisplayName</key><string>护眼Pet</string>
    <key>CFBundleIdentifier</key><string>com.eyepet.swift</string>
    <key>CFBundleShortVersionString</key><string>${APP_VERSION}</string>
    <key>CFBundleVersion</key><string>${APP_VERSION}</string>
    <key>CFBundleExecutable</key><string>EyePetSwift</string>
    <key>CFBundleIconFile</key><string>icon.icns</string>
    <key>CFBundlePackageType</key><string>APPL</string>
    <key>LSUIElement</key><true/>
    <key>LSMinimumSystemVersion</key><string>${PLIST_OS}</string>
</dict>
</plist>
PLIST

# ── Ad-hoc sign ────────────────────────────────────────────────────────
echo "==> ad-hoc signing"
codesign --force --deep --sign - "$OUT" 2>/dev/null || echo "(signing skipped)"

echo "==> built: $OUT"
echo "    swiftc -target $TARGET"
echo "    Info.plist LSMinimumSystemVersion=$PLIST_OS"
