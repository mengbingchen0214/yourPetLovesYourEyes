import AppKit

/// Owns the menu bar item and coordinates the pet, the overlay, and the
/// 20-20-20 cycle. This is the whole app shell.
///
/// AppKit calls menu actions on the main thread, which is where NSWindow
/// must be used. None of plushie's thread_local tray workaround is needed.
final class AppDelegate: NSObject, NSApplicationDelegate {
    private var statusItem: NSStatusItem?
    private let pet = PetWindow()
    private let overlay = OverlayWindow()
    // Short cycles when testing (EYEPET_TEST_CYCLE=1), real 20/20/20 otherwise.
    private let cycle = CycleController(
        workSeconds: ProcessInfo.processInfo.environment["EYEPET_TEST_CYCLE"] == "1" ? 3 : 20 * 60,
        restSeconds: ProcessInfo.processInfo.environment["EYEPET_TEST_CYCLE"] == "1" ? 2 : 20
    )

    private var showPet = true
    private var overlayEnabled = true

    func applicationDidFinishLaunching(_ notification: Notification) {
        let item = NSStatusBar.system.statusItem(withLength: NSStatusItem.squareLength)
        item.button?.image = NSImage(named: NSImage.Name("angelicon"))
            ?? NSImage(systemSymbolName: "eye", accessibilityDescription: "EyePet")
        item.menu = buildMenu()
        self.statusItem = item

        // The cycle drives the overlay: rest shows it, work hides it.
        cycle.onPhaseChange = { [weak self] phase in
            guard let self else { return }
            if phase == .rest && self.overlayEnabled {
                self.overlay.show()
            } else {
                self.overlay.hide()
            }
        }
        cycle.onTick = { [weak self] remaining, phase in
            self?.updateMenuTitle(remaining: remaining, phase: phase)
        }

        pet.show()
        overlay.hide()
        cycle.start()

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
        menu.addItem(withTitle: "暂停/继续", action: #selector(togglePause), keyEquivalent: "")
            .target = self
        menu.addItem(withTitle: "遮罩开关", action: #selector(toggleOverlayEnabled), keyEquivalent: "")
            .target = self
        menu.addItem(NSMenuItem.separator())
        menu.addItem(withTitle: "测试遮罩", action: #selector(toggleOverlay), keyEquivalent: "")
            .target = self
        menu.addItem(NSMenuItem.separator())
        menu.addItem(withTitle: "退出", action: #selector(quit), keyEquivalent: "q")
            .target = self
        return menu
    }

    /// The countdown lives in the menu bar title, always visible without
    /// opening the menu -- the Electron version showed it the same way.
    private func updateMenuTitle(remaining: Int, phase: CycleController.Phase) {
        let minutes = remaining / 60
        let seconds = remaining % 60
        let prefix = cycle.isPaused ? "⏸" : (phase == .rest ? "🌿" : "👁")
        statusItem?.button?.title = String(format: "%@ %02d:%02d", prefix, minutes, seconds)
    }

    @objc private func togglePet() {
        showPet.toggle()
        showPet ? pet.show() : pet.hide()
    }

    @objc private func togglePause() {
        cycle.togglePause()
    }

    @objc private func toggleOverlayEnabled() {
        overlayEnabled.toggle()
        if !overlayEnabled { overlay.hide() }
    }

    @objc private func toggleOverlay() {
        overlay.toggle()
    }

    @objc private func quit() {
        NSApp.terminate(nil)
    }
}
