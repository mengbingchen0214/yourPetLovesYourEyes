import AppKit

// A menu-bar agent: no Dock icon, no main menu. This is the same shape the
// Rust version used (LSUIElement) and is what a desktop pet needs.
let app = NSApplication.shared
let delegate = AppDelegate()
app.delegate = delegate
app.setActivationPolicy(.accessory)
app.run()
