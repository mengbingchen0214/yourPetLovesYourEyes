import Foundation

/// Command+Shift+E toggles the pet, matching Electron `main.js:425-433`.
/// Key matching is pure so it is testable without a running event loop.
enum Shortcut {
    /// Carbon virtual key code for E.
    static let togglePetKeyCode = 14

    static func isTogglePet(keyCode: UInt16, command: Bool, shift: Bool,
                            control: Bool, option: Bool) -> Bool {
        return keyCode == togglePetKeyCode && command && shift && !control && !option
    }
}
