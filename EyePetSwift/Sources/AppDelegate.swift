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
        workSeconds: ProcessInfo.processInfo.environment["EYEPET_TEST_CYCLE"] == "1"
            ? 3 : IntervalConfig.toSeconds(IntervalConfig.loadMinutes()),
        restSeconds: ProcessInfo.processInfo.environment["EYEPET_TEST_CYCLE"] == "1" ? 2 : 20
    )

    private let donation = DonationWindow()
    private lazy var hotKey: HotKey = HotKey { [weak self] in self?.togglePet() }
    private var showPet = true
    private var overlayEnabled = true
    private var soundEnabled = UserDefaults.standard.bool(forKey: Key.soundEnabled)
    private weak var soundMenuItem: NSMenuItem?
    private weak var overlayEnabledMenuItem: NSMenuItem?
    private weak var opacityMenuItem: NSMenuItem?
    private weak var intervalSubmenu: NSMenu?

    func applicationDidFinishLaunching(_ notification: Notification) {
        // Electron shows a countdown beside the icon via tray.setTitle, so the
        // status item must allow a variable width; squareLength would clip it.
        let item = NSStatusBar.system.statusItem(withLength: NSStatusItem.variableLength)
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
        overlay.setGreeting(Self.currentGreeting())
        cycle.start()

        hotKey.activate()
        hotKey.register()

        // Silent, throttle-gated check on launch (UpdateChecker handles UI)
        Task { @MainActor in
            await UpdateChecker.checkAndOfferUpdate()
        }
    }

    private func buildMenu() -> NSMenu {
        let menu = NSMenu()
        menu.addItem(withTitle: "显示/隐藏宠物", action: #selector(togglePet), keyEquivalent: "")
            .target = self
        menu.addItem(withTitle: "暂停/继续", action: #selector(togglePause), keyEquivalent: "")
            .target = self
        let overlay = menu.addItem(
            withTitle: overlayEnabledTitle,
            action: #selector(toggleOverlayEnabled),
            keyEquivalent: ""
        )
        overlay.target = self
        overlayEnabledMenuItem = overlay

        let opacity = menu.addItem(
            withTitle: opacityTitle,
            action: #selector(toggleOpacity),
            keyEquivalent: ""
        )
        opacity.target = self
        opacityMenuItem = opacity

        let sound = menu.addItem(
            withTitle: soundTitle,
            action: #selector(toggleSound),
            keyEquivalent: ""
        )
        sound.target = self
        soundMenuItem = sound

        menu.addItem(NSMenuItem.separator())
        menu.addItem(makeIntervalSubmenu())

        menu.addItem(NSMenuItem.separator())
        let personalize = NSMenuItem(title: "个性化", action: nil, keyEquivalent: "")
        let sub = NSMenu()
        sub.addItem(withTitle: "更换20分钟宠物照", action: #selector(pickSleepImage), keyEquivalent: "").target = self
        sub.addItem(withTitle: "更换20秒宠物照", action: #selector(pickRestImage), keyEquivalent: "").target = self
        sub.addItem(withTitle: "更换顶部图标", action: #selector(pickTrayIcon), keyEquivalent: "").target = self
        sub.addItem(withTitle: "更换App图标", action: #selector(pickAppIcon), keyEquivalent: "").target = self
        sub.addItem(withTitle: "修改问候语", action: #selector(setGreeting), keyEquivalent: "").target = self
        sub.addItem(NSMenuItem.separator())
        sub.addItem(withTitle: "恢复默认图片和图标", action: #selector(resetPersonalization), keyEquivalent: "").target = self
        personalize.submenu = sub
        menu.addItem(personalize)

        menu.addItem(NSMenuItem.separator())
        menu.addItem(withTitle: "☕ 支持开发者", action: #selector(showDonation), keyEquivalent: "")
            .target = self

        menu.addItem(NSMenuItem.separator())
        menu.addItem(withTitle: "检查更新…", action: #selector(checkForUpdate), keyEquivalent: "")
            .target = self

        menu.addItem(NSMenuItem.separator())
        menu.addItem(withTitle: "退出", action: #selector(quit), keyEquivalent: "q")
            .target = self
        return menu
    }

    // MARK: - Menu item title helpers

    private var overlayEnabledTitle: String {
        overlayEnabled ? "休息时遮罩：开" : "休息时遮罩：关"
    }

    private var opacityTitle: String {
        // index 0 = 半透明, 1 = 不透明 — 用户缩写为 "半透"/"不透"
        OverlayOpacityConfig.currentIndex() == 0 ? "遮罩透明度：半透" : "遮罩透明度：不透"
    }

    // MARK: - Interval submenu

    private func makeIntervalSubmenu() -> NSMenuItem {
        let item = NSMenuItem(title: "提醒间隔", action: nil, keyEquivalent: "")
        let sub = NSMenu()
        let currentIdx = IntervalConfig.currentIndex()
        for (index, minutes) in IntervalConfig.validMinutes.enumerated() {
            let mi = NSMenuItem(title: "\(minutes) 分钟", action: #selector(pickInterval(_:)), keyEquivalent: "")
            mi.target = self
            mi.tag = index
            mi.state = (index == currentIdx) ? .on : .off
            sub.addItem(mi)
        }
        item.submenu = sub
        intervalSubmenu = sub
        return item
    }

    @objc private func pickInterval(_ sender: NSMenuItem) {
        let index = sender.tag
        guard index >= 0, index < IntervalConfig.validMinutes.count else { return }
        let minutes = IntervalConfig.validMinutes[index]
        IntervalConfig.saveMinutes(minutes)
        cycle.configureWorkSeconds(IntervalConfig.toSeconds(minutes))
        refreshIntervalChecks()
    }

    private func refreshIntervalChecks() {
        guard let sub = intervalSubmenu else { return }
        let current = IntervalConfig.currentIndex()
        for (i, item) in sub.items.enumerated() {
            item.state = (i == current) ? .on : .off
        }
    }

    /// The countdown lives beside the menu bar icon, always visible without
    /// opening the menu -- same as Electron `tray.setTitle` / `setToolTip`.
    /// All text comes from the headless-tested `CountdownText` pure functions.
    private func updateMenuTitle(remaining: Int, phase: CyclePhase) {
        let textPhase: CountdownText.Phase = (phase == .rest) ? .rest : .work
        let compact = CountdownText.compact(
            phase: textPhase,
            isPaused: cycle.isPaused,
            remaining: remaining
        )
        statusItem?.button?.title = compact
        statusItem?.button?.toolTip = CountdownText.tooltip(
            phase: textPhase,
            isPaused: cycle.isPaused,
            remaining: remaining
        )
    }

    /// Use the project's coloured dog icon unless the user picked a custom
    /// tray icon. Centre-crop to square and resize to 18pt, same as Electron.
    private static func statusBarImage() -> NSImage? {
        let image: NSImage?
        if let path = UserDefaults.standard.string(forKey: PetConfig.trayIconKey) {
            image = NSImage(contentsOfFile: path)
        } else {
            image = NSImage(named: NSImage.Name("angelicon"))
        }
        guard let image else { return nil }
        return squareCrop(image, to: 18)
    }

    /// Centre-crop any image to a square and resize to `pt`. Used for the
    /// default dog icon and for a user-picked tray icon.
    private static func squareCrop(_ image: NSImage, to pt: CGFloat) -> NSImage {
        let side = min(image.size.width, image.size.height)
        let source = NSRect(
            x: (image.size.width - side) / 2,
            y: (image.size.height - side) / 2,
            width: side,
            height: side
        )
        let square = NSImage(size: NSSize(width: side, height: side))
        square.lockFocus()
        image.draw(in: NSRect(origin: .zero, size: square.size),
                   from: source, operation: .sourceOver, fraction: 1)
        square.unlockFocus()

        let target = NSSize(width: pt, height: pt)
        let small = NSImage(size: target)
        small.lockFocus()
        square.draw(in: NSRect(origin: .zero, size: target),
                    from: NSRect(origin: .zero, size: square.size),
                    operation: .sourceOver, fraction: 1)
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
        overlayEnabledMenuItem?.title = overlayEnabledTitle
    }

    @objc private func toggleOpacity() {
        let current = OverlayOpacityConfig.currentIndex()
        let next = (current == 0) ? 1 : 0
        OverlayOpacityConfig.saveIndex(next)
        overlay.setOpacity(CGFloat(OverlayOpacityConfig.presets[next]))
        opacityMenuItem?.title = opacityTitle
    }

    @objc private func toggleSound() {
        soundEnabled.toggle()
        UserDefaults.standard.set(soundEnabled, forKey: Key.soundEnabled)
        soundMenuItem?.title = soundTitle
        if soundEnabled { playRestSound() }
    }

    @objc private func pickSleepImage() {
        if ImagePicker.pick(key: "sleepImage", defaultsKey: PetConfig.sleepImageKey,
                            panelTitle: "选择睡觉图片（20分钟）") != nil {
            pet.reloadImages()
        }
    }

    @objc private func pickRestImage() {
        if ImagePicker.pick(key: "restImage", defaultsKey: PetConfig.restImageKey,
                            panelTitle: "选择休息图片（20秒）") != nil {
            pet.reloadImages()
        }
    }

    @objc private func pickTrayIcon() {
        guard let path = ImagePicker.pick(key: "trayIcon", defaultsKey: PetConfig.trayIconKey,
                                          panelTitle: "选择顶部图标") else { return }
        guard let image = NSImage(contentsOfFile: path) else { return }
        statusItem?.button?.image = Self.squareCrop(image, to: 18)
    }

    @objc private func pickAppIcon() {
        guard ImagePicker.pick(key: "appIcon", defaultsKey: PetConfig.appIconKey,
                               panelTitle: "选择App图标") != nil else { return }
        if let path = UserDefaults.standard.string(forKey: PetConfig.appIconKey),
           let image = NSImage(contentsOfFile: path) {
            NSApp.applicationIconImage = image
        }
    }

    @objc private func setGreeting() {
        let alert = NSAlert()
        alert.messageText = "修改问候语"
        alert.informativeText = "休息遮罩上显示的文字"
        let field = NSTextField(string: Self.currentGreeting())
        field.frame = NSRect(x: 0, y: 0, width: 260, height: 24)
        alert.accessoryView = field
        alert.addButton(withTitle: "确定")
        alert.addButton(withTitle: "取消")
        guard alert.runModal() == .alertFirstButtonReturn else { return }
        let text = PetConfig.truncateGreeting(field.stringValue)
        UserDefaults.standard.set(text, forKey: PetConfig.greetingKey)
        overlay.setGreeting(text)
    }

    @objc private func resetPersonalization() {
        for key in [PetConfig.sleepImageKey, PetConfig.restImageKey,
                    PetConfig.trayIconKey, PetConfig.appIconKey, PetConfig.greetingKey] {
            UserDefaults.standard.removeObject(forKey: key)
        }
        pet.reloadImages()
        statusItem?.button?.image = Self.statusBarImage()
        NSApp.applicationIconImage = nil
        overlay.setGreeting(Self.currentGreeting())
    }

    private static func currentGreeting() -> String {
        let saved = UserDefaults.standard.string(forKey: PetConfig.greetingKey) ?? ""
        return saved.isEmpty ? PetConfig.defaultGreeting : saved
    }

    @objc private func showDonation() {
        donation.show()
    }

    @objc private func checkForUpdate() {
        Task { @MainActor in
            await UpdateChecker.checkAndOfferUpdate(force: true)
        }
    }

    @objc private func quit() {
        NSApp.terminate(nil)
    }
}
