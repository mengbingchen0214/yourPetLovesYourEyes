import AppKit

/// Owns the menu bar item and the two windows. This is the whole app shell.
///
/// The menu bar item is an `NSStatusItem`, the standard AppKit way. Unlike
/// plushie's tray workarounds, it needs no thread_local dance: AppKit calls
/// menu actions on the main thread, which is where NSWindow must be used.
final class AppDelegate: NSObject, NSApplicationDelegate {
    private var statusItem: NSStatusItem?
    private let pet = PetWindow()
    private let overlay = OverlayWindow()

    func applicationDidFinishLaunching(_ notification: Notification) {
        let item = NSStatusBar.system.statusItem(withLength: NSStatusItem.squareLength)
        item.button?.image = NSImage(named: NSImage.Name("angelicon"))
            ?? NSImage(systemSymbolName: "eye", accessibilityDescription: "EyePet")
        item.menu = buildMenu()
        self.statusItem = item

        pet.show()
        overlay.hide()

        // A test hook: lets a script toggle the overlay without needing
        // Accessibility permission to click the menu. Harmless in normal use.
        DistributedNotificationCenter.default().addObserver(
            forName: NSNotification.Name("EyePetTestToggleOverlay"),
            object: nil,
            queue: .main
        ) { [weak self] _ in
            self?.overlay.toggle()
        }
    }

    private func buildMenu() -> NSMenu {
        let menu = NSMenu()
        menu.addItem(withTitle: "显示/隐藏宠物", action: #selector(togglePet), keyEquivalent: "")
            .target = self
        menu.addItem(withTitle: "测试遮罩", action: #selector(toggleOverlay), keyEquivalent: "")
            .target = self
        menu.addItem(NSMenuItem.separator())
        menu.addItem(withTitle: "退出", action: #selector(quit), keyEquivalent: "q")
            .target = self
        return menu
    }

    @objc private func togglePet() {
        pet.toggle()
    }

    @objc private func toggleOverlay() {
        overlay.toggle()
    }

    @objc private func quit() {
        NSApp.terminate(nil)
    }
}
