import Foundation

/// Tray countdown formatting, extracted as pure functions so it can be tested
/// headlessly. Behaviour mirrors Electron `web/lib/tray-manager.js:23-53`.
enum CountdownText {
    enum Phase {
        case work
        case rest
    }

    /// `formatRemaining` in Electron: clamp to zero, pad to two digits.
    static func format(_ seconds: Int) -> String {
        let total = max(0, seconds)
        return String(format: "%02d:%02d", total / 60, total % 60)
    }

    /// Electron `getCountdownCompactText`: macOS tray title shows mm:ss only
    /// while a phase is running; paused/greeting shows nothing beside the icon.
    static func compact(phase: Phase, isPaused: Bool, remaining: Int) -> String {
        guard !isPaused else { return "" }
        switch phase {
        case .work, .rest:
            return format(remaining)
        }
    }

    /// Electron `getCountdownText` + `setToolTip("护眼Pet  ...")`.
    static func tooltip(phase: Phase, isPaused: Bool, remaining: Int) -> String {
        if isPaused {
            return "护眼Pet  倒计时: 已暂停"
        }
        switch phase {
        case .work, .rest:
            return "护眼Pet  倒计时: \(format(remaining))"
        }
    }
}
