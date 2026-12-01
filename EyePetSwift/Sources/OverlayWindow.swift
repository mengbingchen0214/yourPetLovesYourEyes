import AppKit

/// Full-screen rest cover, modelled on the Electron overlay manager.
///
/// Electron created one borderless, always-on-top, mouse-ignoring window per
/// display. This does the same with AppKit windows. Unlike Electron's
/// 0.55-alpha grey, this cover is opaque: the point is to stop looking at
/// work, not to leave it faintly visible underneath.
final class OverlayWindow {
    private var windows: [NSWindow] = []
    private var visible = false

    func show() {
        let screens = NSScreen.screens
        guard !screens.isEmpty else { return }

        while windows.count < screens.count {
            windows.append(Self.makeWindow(for: screens[windows.count]))
        }

        for (index, screen) in screens.enumerated() {
            let window = windows[index]
            window.setFrame(screen.frame, display: false)
            window.orderFrontRegardless()
        }
        for extra in windows.dropFirst(screens.count) {
            extra.orderOut(nil)
        }
        visible = true
    }

    func hide() {
        windows.forEach { $0.orderOut(nil) }
        visible = false
    }

    func toggle() {
        visible ? hide() : show()
    }

    /// The greeting sits under the "rest your eyes" line (owner's choice:
    /// no blocking start screen, no button, just a gentle message).
    func setGreeting(_ text: String) {
        for window in windows {
            (window.contentView as? OverlayView)?.setGreeting(text)
        }
    }

    /// Switch the background alpha on all existing overlay views.
    /// Called from the menu when the user toggles presets.
    func setOpacity(_ alpha: CGFloat) {
        for window in windows {
            (window.contentView as? OverlayView)?.setBackgroundAlpha(alpha)
        }
    }

    private static func makeWindow(for screen: NSScreen) -> NSWindow {
        let frame = screen.frame
        let w = NSWindow(
            contentRect: frame,
            styleMask: [.borderless],
            backing: .buffered,
            defer: false
        )
        w.contentView = OverlayView(
            frame: NSRect(origin: .zero, size: frame.size),
            alpha: CGFloat(OverlayOpacityConfig.loadAlpha())
        )
        // The pet sits at floating + 1, so it stays visible above the cover.
        w.level = .floating
        w.isOpaque = true
        w.backgroundColor = .clear
        w.ignoresMouseEvents = true
        w.isReleasedWhenClosed = false
        w.hasShadow = false
        w.collectionBehavior = [.canJoinAllSpaces, .fullScreenAuxiliary]
        return w
    }
}

/// A grey rest sheet whose background alpha is user-configurable
/// (半透明 0.55 for dim, 不透明 1.0 for full blackout).
private final class OverlayView: NSView {
    private let message = NSTextField(labelWithString: "🌿  该让眼睛歇歇啦")
    private let greeting = NSTextField(labelWithString: PetConfig.defaultGreeting)
    private var backgroundAlpha: CGFloat = 1.0

    init(frame frameRect: NSRect, alpha: CGFloat = 1.0) {
        super.init(frame: frameRect)
        wantsLayer = true
        self.backgroundAlpha = alpha
        layer?.backgroundColor = NSColor(calibratedWhite: 0.18, alpha: alpha).cgColor
        message.font = .systemFont(ofSize: 26, weight: .medium)
        message.textColor = .white
        message.alignment = .center
        greeting.font = .systemFont(ofSize: 18)
        greeting.textColor = .white
        greeting.alignment = .center
        for view in [message, greeting] {
            view.translatesAutoresizingMaskIntoConstraints = false
            addSubview(view)
        }
        NSLayoutConstraint.activate([
            message.centerXAnchor.constraint(equalTo: centerXAnchor),
            message.bottomAnchor.constraint(equalTo: bottomAnchor, constant: -124),
            greeting.centerXAnchor.constraint(equalTo: centerXAnchor),
            greeting.bottomAnchor.constraint(equalTo: bottomAnchor, constant: -96),
        ])
    }

    func setGreeting(_ text: String) {
        greeting.stringValue = text
    }

    /// Update the background tint alpha. Called when the user toggles
    /// presets from the menu; the overlay may or may not be visible.
    func setBackgroundAlpha(_ alpha: CGFloat) {
        backgroundAlpha = alpha
        layer?.backgroundColor = NSColor(calibratedWhite: 0.18, alpha: alpha).cgColor
    }

    required init?(coder: NSCoder) { fatalError("not used") }
}
