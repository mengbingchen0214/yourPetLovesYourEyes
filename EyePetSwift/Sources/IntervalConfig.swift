import Foundation

/// Pure-logic config for the work-phase interval preset. Foundation only —
/// no AppKit, so it stays headless-testable alongside the other config files.
///
/// Five presets, all integer minutes. Rest phase is fixed at 20s and never
/// user-selectable — that's the "20" end of 20-20-20, changing it would
/// defeat the guideline. The user picks only how long to work before the
/// reminder fires.
///
/// Three questions:
///   Q What does it do?      Loads/saves the selected work-interval preset.
///   Q Who uses it?          CycleController on init; AppDelegate menu on toggle.
///   Q Why exists?           06-02-PLAN.md — user wants configurable reminder cadence.
enum IntervalConfig {

    /// UserDefaults key for the stored value (minutes as Int).
    static let defaultsKey = "EyePet.workInterval"

    /// Allowed presets, in menu order (top → bottom).
    /// 20 min is the practical floor — anything shorter defeats the purpose.
    static let validMinutes: [Int] = [20, 40, 60, 120]

    /// Default = 20 min — keeps the original 20-20-20 behaviour.
    static let defaultMinutes = 20

    /// Load minutes from UserDefaults. Returns defaultMinutes on missing or
    /// out-of-range value. Pure.
    static func loadMinutes() -> Int {
        let ud = UserDefaults.standard
        if let val = ud.object(forKey: defaultsKey) as? Int,
           validMinutes.contains(val) {
            return val
        }
        return defaultMinutes
    }

    static func toSeconds(_ minutes: Int) -> Int {
        minutes * 60
    }

    static func saveMinutes(_ minutes: Int) {
        guard validMinutes.contains(minutes) else { return }
        UserDefaults.standard.set(minutes, forKey: defaultsKey)
    }

    static func currentIndex() -> Int {
        let m = loadMinutes()
        return validMinutes.firstIndex(of: m) ?? 1  // index 1 = defaultMinutes = 20
    }
}
