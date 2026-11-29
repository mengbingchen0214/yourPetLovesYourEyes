#!/bin/bash
# Build EyePetSwift into a real .app bundle. No Xcode project file needed:
# swiftc compiles the sources, and we assemble the bundle layout ourselves.
#
# Usage:
#   bash build.sh            # auto-detect host arch + OS (for local testing)
#   bash build.sh intel      # x86_64, macOS 14 minimum  (used by CI)
#   bash build.sh arm64      # aarch64, macOS 14 minimum  (used by CI)
#   bash build.sh arm64 15.0 # aarch64, macOS 15 minimum  (override min OS)
#
# The min-OS argument sets both the swiftc deployment target AND the
# bundle's LSMinimumSystemVersion. It's not a suggestion -- swiftc will
# refuse to link APIs that are newer than the target.

set -euo pipefail

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
SRC="$ROOT/EyePetSwift/Sources"
OUT="$ROOT/EyePetSwift/build/EyePetSwift.app"
ASSETS="$ROOT/assets"

ARCH_ARG="${1:-auto}"
MIN_OS="${2:-}"

# ── Resolve arch + min OS ──────────────────────────────────────────────
case "$ARCH_ARG" in
  intel|x86_64)
    ARCH="x86_64"
    MIN_OS="${MIN_OS:-15.0}"   # Intel floor: Sequoia 15+
    ;;
  arm64|aarch64|apple-silicon)
    ARCH="aarch64"
    # No floor for arm64 -- compiled on macos-latest, target whatever
    # SDK the runner ships.  The runner always has the most recent OS.
    MIN_OS="${MIN_OS:-0}"
    ;;
  auto|"")
    ARCH="$(uname -m | sed 's/x86_64/x86_64/; s/arm64/aarch64/')"
    MIN_OS="$(swiftc -target "$ARCH-apple-macosx" -version 2>&1 | sed -n 's/.*Target: .*macosx\([0-9.]*\).*/\1/p')"
    ;;
  *)
    echo "Unknown arch: $ARCH_ARG  (use: intel | arm64)" >&2
    exit 2
    ;;
esac

# MIN_OS=0 means "no floor" -- let swiftc pick the runner's own SDK version.
if [ "$MIN_OS" = "0" ]; then
  TARGET="${ARCH}-apple-macosx"
else
  TARGET="${ARCH}-apple-macosx${MIN_OS}"
fi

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

# ── Info.plist (min OS driven by the -target we compiled for) ──────────
# Info.plist — LSMinimumSystemVersion is set only for architectures with
# an explicit floor.  arm64 on macos-latest has no floor, so we omit it
# entirely and macOS defaults it to whatever SDK the binary was built with.
if [ "$MIN_OS" = "0" ]; then
  MIN_OS_PLIST_ENTRY=""
else
  MIN_OS_PLIST_ENTRY="    <key>LSMinimumSystemVersion</key><string>${MIN_OS}</string>"
fi

cat > "$OUT/Contents/Info.plist" <<PLIST
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
    <key>CFBundleName</key><string>EyePet</string>
    <key>CFBundleDisplayName</key><string>护眼Pet</string>
    <key>CFBundleIdentifier</key><string>com.eyepet.swift</string>
    <key>CFBundleShortVersionString</key><string>4.0.0</string>
    <key>CFBundleVersion</key><string>4.0.0</string>
    <key>CFBundleExecutable</key><string>EyePetSwift</string>
    <key>CFBundlePackageType</key><string>APPL</string>
    <key>LSUIElement</key><true/>
${MIN_OS_PLIST_ENTRY}
</dict>
</plist>
PLIST

# ── Ad-hoc sign ────────────────────────────────────────────────────────
echo "==> ad-hoc signing"
codesign --force --deep --sign - "$OUT" 2>/dev/null || echo "(signing skipped)"

echo "==> built: $OUT"
echo "    target=$TARGET  LSMinimumSystemVersion=$MIN_OS"
