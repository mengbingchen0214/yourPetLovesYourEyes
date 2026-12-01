// Headless tests for the tray countdown text. No AppKit, no window, no input injection.
// Run with: bash EyePetSwift/test.sh
import Foundation

func expect(_ actual: String, _ expected: String, _ label: String) {
    if actual == expected {
        print("PASS \(label): \(actual)")
    } else {
        print("FAIL \(label): got '\(actual)' expected '\(expected)'")
        failures += 1
    }
}

func expectBool(_ actual: Bool, _ expected: Bool, _ label: String) {
    if actual == expected {
        print("PASS \(label): \(actual)")
    } else {
        print("FAIL \(label): got \(actual) expected \(expected)")
        failures += 1
    }
}

var failures = 0

// format mirrors Electron tray-manager.js:23-28 formatRemaining
expect(CountdownText.format(1200), "20:00", "format 20 min")
expect(CountdownText.format(1199), "19:59", "format just under 20 min")
expect(CountdownText.format(125), "02:05", "format 2 min 5 s")
expect(CountdownText.format(60), "01:00", "format 1 min")
expect(CountdownText.format(20), "00:20", "format rest 20 s")
expect(CountdownText.format(0), "00:00", "format zero")
expect(CountdownText.format(-5), "00:00", "format negative clamps")

// compact mirrors Electron getCountdownText/getCountdownCompactText:44-53
expect(CountdownText.compact(phase: .work, isPaused: false, remaining: 1200), "20:00", "compact work")
expect(CountdownText.compact(phase: .rest, isPaused: false, remaining: 20), "00:20", "compact rest")
expect(CountdownText.compact(phase: .work, isPaused: true, remaining: 600), "", "compact paused is empty")
expect(CountdownText.compact(phase: .rest, isPaused: true, remaining: 10), "", "compact paused rest empty")

// tooltip mirrors Electron getCountdownText + setToolTip:59
expect(CountdownText.tooltip(phase: .work, isPaused: false, remaining: 1200), "护眼Pet  倒计时: 20:00", "tooltip work")
expect(CountdownText.tooltip(phase: .rest, isPaused: false, remaining: 20), "护眼Pet  倒计时: 00:20", "tooltip rest")
expect(CountdownText.tooltip(phase: .work, isPaused: true, remaining: 600), "护眼Pet  倒计时: 已暂停", "tooltip paused")
expect(CountdownText.tooltip(phase: .rest, isPaused: true, remaining: 10), "护眼Pet  倒计时: 已暂停", "tooltip paused rest")

// Donation dialog content mirrors Electron main.js:267-275
expect(DonationContent.title, "☕ 请作者喝杯咖啡", "donation title")
expect(DonationContent.amount, "¥2.88", "donation amount")
expect(DonationContent.imageName, "donation-qrcode", "donation image resource name")
expect(DonationContent.extension, "jpeg", "donation image extension")

// PetConfig: Apple-convention storage + personalization (headless logic)
expect(PetConfig.defaultGreeting, "我是安球，阿弥陀佛。", "default greeting")
expect(PetConfig.imageFileName(for: "sleepImage", extension: "png"), "sleepImage.png", "image file name")
expect(PetConfig.imageFileName(for: "restImage", extension: "jpg"), "restImage.jpg", "rest image file name")
expect(PetConfig.greetingKey, "EyePet.greetingText", "greeting defaults key")
expect(PetConfig.truncateGreeting("hello\nworld", limit: 7), "hello w", "greeting strips newline and truncates")
expect(PetConfig.truncateGreeting("  padded  ", limit: 20), "padded", "greeting trims whitespace")
expect(PetConfig.truncateGreeting("短句", limit: 20), "短句", "short greeting unchanged")

// Keyboard shortcut: Command+Shift+E hides/shows the pet (Electron main.js:425-433)
expectBool(Shortcut.isTogglePet(keyCode: 14, command: true, shift: true, control: false, option: false), true, "cmd+shift+E matches")
expectBool(Shortcut.isTogglePet(keyCode: 14, command: true, shift: false, control: false, option: false), false, "cmd+E no match")
expectBool(Shortcut.isTogglePet(keyCode: 14, command: false, shift: true, control: true, option: false), false, "ctrl+shift+E no match")

// OverlayOpacityConfig — GDLTDD empty-shape bindings first (signatures are locked in)
let _: () -> Double = OverlayOpacityConfig.loadAlpha
let _: (Int) -> Void = OverlayOpacityConfig.saveIndex
let _: () -> Int = OverlayOpacityConfig.currentIndex

// Preset constants (pure static let, no func body needed)
expectBool(OverlayOpacityConfig.presets.count == 2, true, "opacity has 2 presets")
expectBool(OverlayOpacityConfig.labels.count == 2, true, "opacity has 2 labels")
expect(OverlayOpacityConfig.labels[0], "半透明", "first label is translucent")
expect(OverlayOpacityConfig.labels[1], "不透明", "second label is opaque")
expectBool(OverlayOpacityConfig.defaultIndex == 1, true, "default is opaque (preserve existing behaviour)")
expectBool(OverlayOpacityConfig.presets[0] == 0.55, true, "preset[0] = 0.55")
expectBool(OverlayOpacityConfig.presets[1] == 1.0, true, "preset[1] = 1.0")

// Func round-trip tests — clean UserDefaults key first
let ud = UserDefaults.standard
ud.removeObject(forKey: OverlayOpacityConfig.defaultsKey)

// Fresh state → default (opaque, preserve existing behaviour)
expectBool(OverlayOpacityConfig.currentIndex() == 1, true, "fresh → defaultIndex=1")
expectBool(OverlayOpacityConfig.loadAlpha() == 1.0, true, "fresh → alpha=1.0")

// Save translucent → load back
OverlayOpacityConfig.saveIndex(0)
expectBool(OverlayOpacityConfig.currentIndex() == 0, true, "save 0 → load 0")
expectBool(OverlayOpacityConfig.loadAlpha() == 0.55, true, "save 0 → alpha=0.55")

// Out-of-range → no-op, keeps previous
OverlayOpacityConfig.saveIndex(99)
expectBool(OverlayOpacityConfig.currentIndex() == 0, true, "out-of-range rejected, keeps 0")
OverlayOpacityConfig.saveIndex(-1)
expectBool(OverlayOpacityConfig.currentIndex() == 0, true, "negative rejected, keeps 0")

// Reset to opaque for subsequent tests
OverlayOpacityConfig.saveIndex(1)
expectBool(OverlayOpacityConfig.currentIndex() == 1, true, "save 1 → load 1")

// IntervalConfig — GDLTDD empty-shape bindings first
let _: () -> Int = IntervalConfig.loadMinutes
let _: (Int) -> Int = IntervalConfig.toSeconds
let _: (Int) -> Void = IntervalConfig.saveMinutes
let _: () -> Int = IntervalConfig.currentIndex

// Preset constants
expectBool(IntervalConfig.validMinutes.count == 4, true, "4 valid presets")
expectBool(IntervalConfig.validMinutes == [20, 40, 60, 120], true, "preset order")
expectBool(IntervalConfig.defaultMinutes == 20, true, "default is 20 min")

// toSeconds pure conversion
expectBool(IntervalConfig.toSeconds(20) == 1200, true, "20 min → 1200s")
expectBool(IntervalConfig.toSeconds(40) == 2400, true, "40 min → 2400s")
expectBool(IntervalConfig.toSeconds(60) == 3600, true, "60 min → 3600s")
expectBool(IntervalConfig.toSeconds(120) == 7200, true, "120 min → 7200s")

// Func round-trip tests
ud.removeObject(forKey: IntervalConfig.defaultsKey)

// Fresh state → default 20 min
expectBool(IntervalConfig.loadMinutes() == 20, true, "fresh → 20 min")
expectBool(IntervalConfig.currentIndex() == 0, true, "fresh → index 0 (20)")

// Save 60 → load 60
IntervalConfig.saveMinutes(60)
expectBool(IntervalConfig.loadMinutes() == 60, true, "save 60 → load 60")
expectBool(IntervalConfig.currentIndex() == 2, true, "save 60 → index 2")

// Out-of-range → no-op, keeps 60
IntervalConfig.saveMinutes(30)
expectBool(IntervalConfig.loadMinutes() == 60, true, "save 30 rejected, keeps 60")
IntervalConfig.saveMinutes(999)
expectBool(IntervalConfig.loadMinutes() == 60, true, "save 999 rejected, keeps 60")
IntervalConfig.saveMinutes(-5)
expectBool(IntervalConfig.loadMinutes() == 60, true, "save -5 rejected, keeps 60")

// Reset to default
IntervalConfig.saveMinutes(20)
expectBool(IntervalConfig.loadMinutes() == 20, true, "save 20 → load 20")

// UpdateConfig — GDLTDD empty-shape bindings
let _: (String) -> [Int]? = UpdateConfig.parseSemver
let _: ([Int], [Int]) -> ComparisonResult = UpdateConfig.compareSemver
let _: (String, String) -> Bool = UpdateConfig.isNewer
let _: ([UpdateConfig.Asset]) -> UpdateConfig.Asset? = UpdateConfig.pickAsset
let _: () -> Bool = UpdateConfig.shouldCheckNow
let _: () -> Void = UpdateConfig.markCheckedNow

// Constants
expect(UpdateConfig.repoOwner, "mengbingchen0214", "repo owner")
expect(UpdateConfig.repoName, "yourPetLovesYourEyes", "repo name")
expectBool(UpdateConfig.throttleInterval == 24 * 60 * 60, true, "24h throttle")

// parseSemver
expectBool(UpdateConfig.parseSemver("v4.0.0") == [4, 0, 0], true, "v prefix")
expectBool(UpdateConfig.parseSemver("4.0.0") == [4, 0, 0], true, "no prefix")
expectBool(UpdateConfig.parseSemver("v4.1.2") == [4, 1, 2], true, "patch")
expectBool(UpdateConfig.parseSemver("3.1.1") == [3, 1, 1], true, "minor")
expectBool(UpdateConfig.parseSemver("") == nil, true, "empty → nil")
expectBool(UpdateConfig.parseSemver("garbage") == nil, true, "garbage → nil")
expectBool(UpdateConfig.parseSemver("v1") == nil, true, "too few dots → nil")

// compareSemver
expectBool(UpdateConfig.compareSemver([1, 0, 0], [2, 0, 0]) == .orderedAscending, true, "1 < 2")
expectBool(UpdateConfig.compareSemver([2, 0, 0], [1, 9, 9]) == .orderedDescending, true, "2 > 1.9")
expectBool(UpdateConfig.compareSemver([4, 0, 0], [4, 0, 0]) == .orderedSame, true, "equal")
expectBool(UpdateConfig.compareSemver([1, 2, 3], [1, 2, 0]) == .orderedDescending, true, "patch diff")
// Different lengths pad with zeros
expectBool(UpdateConfig.compareSemver([1, 2], [1, 2, 0]) == .orderedSame, true, "padded equal")

// isNewer
expectBool(UpdateConfig.isNewer(remoteTag: "v4.1.0", currentVersion: "4.0.0"), true, "4.1 > 4.0")
expectBool(UpdateConfig.isNewer(remoteTag: "v4.0.0", currentVersion: "4.0.0"), false, "same not newer")
expectBool(UpdateConfig.isNewer(remoteTag: "v3.0.0", currentVersion: "4.0.0"), false, "older not newer")
expectBool(UpdateConfig.isNewer(remoteTag: "v4.0.1", currentVersion: "4.0.0"), true, "patch bump")
expectBool(UpdateConfig.isNewer(remoteTag: "invalid", currentVersion: "4.0.0"), false, "garbage tag → not newer")

// pickAsset — arm64 match
let armAsset = UpdateConfig.Asset(name: "EyePet-arm64.zip", browserDownloadUrl: URL(string: "https://example.com/EyePet-arm64.zip")!)
let intelAsset = UpdateConfig.Asset(name: "EyePet-x86_64.zip", browserDownloadUrl: URL(string: "https://example.com/EyePet-x86_64.zip")!)
let assets = [armAsset, intelAsset]
let picked = UpdateConfig.pickAsset(from: assets)
#if arch(arm64)
expectBool(picked?.name == "EyePet-arm64.zip", true, "arm64 picks arm64 zip")
#else
expectBool(picked?.name == "EyePet-x86_64.zip", true, "intel picks x86_64 zip")
#endif

// pickAsset — empty → nil
let emptyPicked = UpdateConfig.pickAsset(from: [])
expectBool(emptyPicked == nil, true, "empty assets → nil")

// Throttle fresh state
ud.removeObject(forKey: UpdateConfig.lastCheckKey)
expectBool(UpdateConfig.shouldCheckNow(), true, "fresh state → should check")

if failures > 0 {
    print("FAILED: \(failures) assertion(s)")
    exit(1)
}
print("ALL COUNTDOWN TESTS PASSED")
