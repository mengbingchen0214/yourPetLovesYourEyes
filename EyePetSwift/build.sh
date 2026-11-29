#!/bin/bash
# Build EyePetSwift into a real .app bundle. No Xcode project file needed:
# swiftc compiles the sources, and we assemble the bundle layout ourselves.
#
# Every invocation MUST produce a concrete -target (Swift rejects a target
# with no deployment version).
#
# Usage:
#   bash build.sh intel          # x86_64,  target x86_64-apple-macosx15.0
#   bash build.sh intel 14.5     # x86_64,  override min OS
#   bash build.sh arm64          # aarch64, target aarch64-apple-macosx26.0
#   bash build.sh arm64 25.0     # aarch64, override min OS
#   bash build.sh auto           # default host arch + runner/Swift-implied OS

set -euo pipefail

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
SRC="$ROOT/EyePetSwift/Sources"
OUT="$ROOT/EyePetSwift/build/EyePetSwift.app"
ASSETS="$ROOT/assets"

ARCH_ARG="${1:-auto}"
MIN_OS_ARG="${2:-}"

# ── Version from env or git (falls back to 4.0.0) ────────────────────
# CI can override via GITHUB_REF_NAME when this is a tag push, e.g. "v4.0.4".
FULL_VERSION="${EYEPET_VERSION:-}"
if [ -z "$FULL_VERSION" ] && [ -n "${GITHUB_REF_NAME:-}" ]; then
  FULL_VERSION="$GITHUB_REF_NAME"
fi
if [ -z "$FULL_VERSION" ] && command -v git >/dev/null 2>&1; then
  FULL_VERSION="$(git describe --tags --always 2>/dev/null || echo unknown)"
fi
# Strip leading "v" from git tags.
APP_VERSION="${FULL_VERSION#v}"
if [ "$APP_VERSION" = "unknown" ] || [ -z "$APP_VERSION" ]; then
  APP_VERSION="4.0.0"
fi

# ── Resolve arch + default min OS ─────────────────────────────────────
case "$ARCH_ARG" in
  intel|x86_64)
    ARCH="x86_64"
    DEFAULT_MIN_OS="15.0"
    ;;
  arm64|aarch64|apple-silicon)
    ARCH="aarch64"
    # arm64 built on macos-latest runner — target macOS 26 per user spec.
    DEFAULT_MIN_OS="26.0"
    ;;
  auto|"")
    ARCH="$(uname -m | sed 's/x86_64/x86_64/; s/arm64/aarch64/')"
    # Swift's own default for the host SDK.
    DEFAULT_MIN_OS="$(swiftc -target "$ARCH-apple-macosx" -version 2>&1 | sed -n 's/.*Target: .*macosx\([0-9.]*\).*/\1/p')"
    ;;
  *)
    echo "Unknown arch: $ARCH_ARG  (use: intel | arm64 | auto)" >&2
    exit 2
    ;;
esac

MIN_OS="${MIN_OS_ARG:-$DEFAULT_MIN_OS}"
TARGET="${ARCH}-apple-macosx${MIN_OS}"

echo "==> arch=$ARCH  min-macOS=$MIN_OS  target=$TARGET"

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
    <key>CFBundlePackageType</key><string>APPL</string>
    <key>LSUIElement</key><true/>
    <key>LSMinimumSystemVersion</key><string>${MIN_OS}</string>
</dict>
</plist>
PLIST

# ── Ad-hoc sign ────────────────────────────────────────────────────────
echo "==> ad-hoc signing"
codesign --force --deep --sign - "$OUT" 2>/dev/null || echo "(signing skipped)"

echo "==> built: $OUT"
echo "    target=$TARGET  LSMinimumSystemVersion=$MIN_OS"
