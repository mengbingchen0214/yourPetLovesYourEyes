#!/bin/bash
# Headless Swift tests. No app launch, no window, no synthetic input.
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
BIN="/tmp/eyepet-swift-tests"
swiftc -O \
    -target arm64-apple-macosx13.0 \
    "$ROOT/EyePetSwift/Sources/CountdownText.swift" \
    "$ROOT/EyePetSwift/Sources/DonationContent.swift" \
    "$ROOT/EyePetSwift/Sources/PetConfig.swift" \
    "$ROOT/EyePetSwift/Sources/Shortcut.swift" \
    "$ROOT/EyePetSwift/Tests/main.swift" \
    -o "$BIN"
"$BIN"
