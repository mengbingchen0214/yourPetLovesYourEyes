#!/bin/bash
# Build EyePetSwift into a real .app bundle. No Xcode project file needed:
# swiftc compiles the sources, and we assemble the bundle layout ourselves.
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
SRC="$ROOT/EyePetSwift/Sources"
OUT="$ROOT/EyePetSwift/build/EyePetSwift.app"
ASSETS="$ROOT/assets"

rm -rf "$ROOT/EyePetSwift/build"
mkdir -p "$OUT/Contents/MacOS" "$OUT/Contents/Resources"

echo "==> compiling Swift sources"
swiftc -O \
    -target arm64-apple-macosx13.0 \
    "$SRC"/*.swift \
    -o "$OUT/Contents/MacOS/EyePetSwift"

echo "==> copying resources"
for f in angel.png angel-wakeup.png angelicon.PNG donation-qrcode.jpeg icon.png; do
    [ -f "$ASSETS/$f" ] && cp "$ASSETS/$f" "$OUT/Contents/Resources/" || true
done

cat > "$OUT/Contents/Info.plist" <<'PLIST'
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
    <key>CFBundleName</key><string>EyePet</string>
    <key>CFBundleDisplayName</key><string>护眼Pet</string>
    <key>CFBundleIdentifier</key><string>com.eyepet.swift</string>
    <key>CFBundleShortVersionString</key><string>0.1.0</string>
    <key>CFBundleVersion</key><string>0.1.0</string>
    <key>CFBundleExecutable</key><string>EyePetSwift</string>
    <key>CFBundlePackageType</key><string>APPL</string>
    <key>LSUIElement</key><true/>
    <key>LSMinimumSystemVersion</key><string>13.0</string>
</dict>
</plist>
PLIST

echo "==> ad-hoc signing"
codesign --force --deep --sign - "$OUT" 2>/dev/null || echo "(signing skipped)"

echo "==> built: $OUT"
