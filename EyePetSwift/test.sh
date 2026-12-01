#!/bin/bash
# Headless Swift tests. No app launch, no window, no synthetic input.
# Run on GitHub Actions macOS runners too (uses Foundation only).
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
BIN="/tmp/eyepet-swift-tests"

# Every source here is pure logic (Foundation only, no AppKit).
# CycleController imports Foundation and exposes advance(seconds:) so we
# can exercise phase flips without a run loop.
swiftc -O \
    -target arm64-apple-macosx13.0 \
    "$ROOT/EyePetSwift/Sources/CountdownText.swift" \
    "$ROOT/EyePetSwift/Sources/DonationContent.swift" \
    "$ROOT/EyePetSwift/Sources/PetConfig.swift" \
    "$ROOT/EyePetSwift/Sources/Shortcut.swift" \
    "$ROOT/EyePetSwift/Sources/CycleController.swift" \
    "$ROOT/EyePetSwift/Sources/OverlayOpacityConfig.swift" \
    "$ROOT/EyePetSwift/Sources/IntervalConfig.swift" \
    "$ROOT/EyePetSwift/Sources/UpdateConfig.swift" \
    "$ROOT/EyePetSwift/Tests/main.swift" \
    -o "$BIN"

"$BIN"
