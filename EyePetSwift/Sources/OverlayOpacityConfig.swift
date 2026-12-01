import Foundation

/// Pure-logic config for overlay opacity presets. Foundation only — no
/// AppKit, so it can be headless-tested.
///
/// The overlay rest cover has two user-selectable presets: translucent
/// (0.55) for dim-but-see-through, and opaque (1.0) for full blackout.
/// Values are stored as a preset index in UserDefaults; the actual alpha
/// is mapped in the AppKit layer.
///
/// Three questions:
///   Q What does it do?      Loads/saves the selected preset index.
///   Q Who uses it?          OverlayWindow on init; AppDelegate menu on toggle.
///   Q Why exists?           06-01-PLAN.md — user wants a translucent overlay.
enum OverlayOpacityConfig {

    /// UserDefaults key for the stored preset index.
    static let defaultsKey = "EyePet.overlayOpacity"

    /// Two presets. Array order = menu order (top → bottom).
    /// Values are Double here so this file stays Foundation-only;
    /// OverlayWindow converts to CGFloat when painting.
    static let presets: [Double] = [0.55, 1.0]

    /// Human-readable labels, parallel to `presets`.
    static let labels: [String] = ["半透明", "不透明"]

    /// Index of the default preset. Opaque keeps current behaviour —
    /// existing users should see no change on first launch after update.
    static let defaultIndex = 1

    /// Load the stored alpha value. Falls back to defaultIndex when the
    /// key is missing or out-of-range. Pure — reads UserDefaults only.
    static func loadAlpha() -> Double {
        let idx = currentIndex()
        return presets[idx]
    }

    static func saveIndex(_ index: Int) {
        guard index >= 0, index < presets.count else { return }
        UserDefaults.standard.set(index, forKey: defaultsKey)
    }

    static func currentIndex() -> Int {
        let ud = UserDefaults.standard
        if let val = ud.object(forKey: defaultsKey) as? Int,
           val >= 0 && val < presets.count {
            return val
        }
        return defaultIndex
    }
}
