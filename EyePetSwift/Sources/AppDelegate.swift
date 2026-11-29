import AppKit

/// Owns the menu bar item and coordinates the pet, the overlay, and the
/// 20-20-20 cycle. This is the whole app shell.
///
/// AppKit calls menu actions on the main thread, which is where NSWindow
/// must be used. None of plushie's thread_local tray workaround is needed.
final class AppDelegate: NSObject, NSApplicationDelegate {
    private enum Key {
        static let soundEnabled = "EyePet.soundEnabled"
    }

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
    private var soundEnabled = UserDefaults.standard.bool(forKey: Key.soundEnabled)
    private weak var soundMenuItem: NSMenuItem?

    func applicationDidFinishLaunching(_ notification: Notification) {
        let item = NSStatusBar.system.statusItem(withLength: NSStatusItem.squareLength)
        item.button?.image = Self.statusBarImage()
            ?? NSImage(systemSymbolName: "eye", accessibilityDescription: "EyePet")
        item.menu = buildMenu()
        self.statusItem = item

        // The cycle drives the overlay: rest shows it, work hides it.
        cycle.onPhaseChange = { [weak self] phase in
            guard let self else { return }
            self.pet.setResting(phase == .rest)
            if phase == .rest {
                if self.overlayEnabled { self.overlay.show() }
                if self.soundEnabled { self.playRestSound() }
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
        let sound = menu.addItem(
            withTitle: soundTitle,
            action: #selector(toggleSound),
            keyEquivalent: ""
        )
        sound.target = self
        soundMenuItem = sound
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

    /// Use the project's coloured dog icon, centred-cropped and resized to
    /// the same 18pt target the Electron version used for macOS.
    private static func statusBarImage() -> NSImage? {
        guard let image = NSImage(named: NSImage.Name("angelicon")) else { return nil }
        let side = min(image.size.width, image.size.height)
        let source = NSRect(
            x: (image.size.width - side) / 2,
            y: (image.size.height - side) / 2,
            width: side,
            height: side
        )
        let square = NSImage(size: NSSize(width: side, height: side))
        square.lockFocus()
        image.draw(
            in: NSRect(origin: .zero, size: square.size),
            from: source,
            operation: .sourceOver,
            fraction: 1
        )
        square.unlockFocus()

        let target = NSSize(width: 18, height: 18)
        let small = NSImage(size: target)
        small.lockFocus()
        square.draw(
            in: NSRect(origin: .zero, size: target),
            from: NSRect(origin: .zero, size: square.size),
            operation: .sourceOver,
            fraction: 1
        )
        small.unlockFocus()
        return small
    }

    private var soundTitle: String {
        soundEnabled ? "休息提示音：开" : "休息提示音：关"
    }

    /// A quiet, optional cue. Off by default; never tied to the manual test
    /// overlay, only to a real rest phase.
    private func playRestSound() {
        for name in ["Glass", "Tink", "Ping"] {
            if let sound = NSSound(named: NSSound.Name(name)), sound.play() { return }
        }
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

    @objc private func toggleSound() {
        soundEnabled.toggle()
        UserDefaults.standard.set(soundEnabled, forKey: Key.soundEnabled)
        soundMenuItem?.title = soundTitle
        if soundEnabled { playRestSound() }
    }

    @objc private func toggleOverlay() {
        overlay.toggle()
    }

    @objc private func quit() {
        NSApp.terminate(nil)
    }
}
