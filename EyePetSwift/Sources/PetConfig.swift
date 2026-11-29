import Foundation

/// User-facing configuration, stored the Apple way: preferences in UserDefaults,
/// user-supplied images under ~/Library/Application Support/EyePet/.
/// Kept as pure logic here so naming/defaults are headless-testable.
enum PetConfig {
    static let defaultGreeting = "我是安球，阿弥陀佛。"
    static let greetingKey = "EyePet.greetingText"
    static let sleepImageKey = "EyePet.sleepImage"
    static let restImageKey = "EyePet.restImage"
    static let trayIconKey = "EyePet.trayIcon"
    static let appIconKey = "EyePet.appIcon"

    static var supportDirectory: URL {
        let base = FileManager.default.urls(for: .applicationSupportDirectory, in: .userDomainMask)[0]
        return base.appendingPathComponent("EyePet", isDirectory: true)
    }

    /// Electron copied picks to `userData/<configKey><ext>` (main.js:121).
    static func imageFileName(for key: String, extension ext: String) -> String {
        return "\(key).\(ext.lowercased())"
    }

    /// Greeting is shown on the overlay, so strip newlines and bound length.
    static func truncateGreeting(_ text: String, limit: Int = 40) -> String {
        let flat = text.replacingOccurrences(of: "\n", with: " ")
                       .replacingOccurrences(of: "\r", with: " ")
        let trimmed = flat.trimmingCharacters(in: .whitespaces)
        return String(trimmed.prefix(max(0, limit)))
    }
}
