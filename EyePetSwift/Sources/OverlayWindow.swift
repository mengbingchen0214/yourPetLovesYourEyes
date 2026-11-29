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

    private static func makeWindow(for screen: NSScreen) -> NSWindow {
        let frame = screen.frame
        let w = NSWindow(
            contentRect: frame,
            styleMask: [.borderless],
            backing: .buffered,
            defer: false
        )
        w.contentView = OverlayView(
            frame: NSRect(origin: .zero, size: frame.size)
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

/// An opaque, screensaver-like grey sheet with a quiet reminder near the
/// bottom. The grey is deliberately strong enough to hide what was on screen.
private final class OverlayView: NSView {
    private let message = NSTextField(labelWithString: "🌿  该让眼睛歇歇啦")

    override init(frame frameRect: NSRect) {
        super.init(frame: frameRect)
        wantsLayer = true
        layer?.backgroundColor = NSColor(calibratedWhite: 0.18, alpha: 1.0).cgColor
        message.font = .systemFont(ofSize: 26, weight: .medium)
        message.textColor = .white
        message.alignment = .center
        message.translatesAutoresizingMaskIntoConstraints = false
        addSubview(message)
        NSLayoutConstraint.activate([
            message.centerXAnchor.constraint(equalTo: centerXAnchor),
            message.bottomAnchor.constraint(equalTo: bottomAnchor, constant: -96),
        ])
    }

    required init?(coder: NSCoder) { fatalError("not used") }
}
