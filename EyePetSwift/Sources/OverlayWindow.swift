import AppKit

/// The full-screen grey scrim shown during the 20-second rest.
///
/// The important AppKit facts, each replacing a plushie workaround:
/// - `orderFront`/`orderOut` show and hide the SAME window. It is never
///   destroyed, so other windows' identities never change.
/// - `ignoresMouseEvents = true` makes clicks pass through to the desktop
///   behind it, which is what `setIgnoreMouseEvents` did in Electron.
/// - created once at the display's current frame; the level is constant.
final class OverlayWindow {
    private let window: NSWindow
    private var visible = false

    init() {
        let frame = NSScreen.main?.frame ?? NSRect(x: 0, y: 0, width: 1920, height: 1080)
        let w = NSWindow(
            contentRect: frame,
            styleMask: [.borderless],
            backing: .buffered,
            defer: false
        )
        w.contentView = OverlayView(frame: frame)
        w.level = .floating
        w.isOpaque = false
        w.backgroundColor = .clear
        w.ignoresMouseEvents = true
        w.isReleasedWhenClosed = false
        self.window = w
    }

    func show() {
        // Re-read the frame in case the display setup changed since launch.
        window.setFrame(NSScreen.main?.frame ?? window.frame, display: false)
        window.orderFrontRegardless()
        visible = true
    }

    func hide() {
        window.orderOut(nil)
        visible = false
    }

    func toggle() {
        visible ? hide() : show()
    }
}

/// A grey sheet with a message near the bottom, matching SPEC 2.1.
private final class OverlayView: NSView {
    private let message = NSTextField(labelWithString: "🌿  该让眼睛歇歇啦")

    override init(frame frameRect: NSRect) {
        super.init(frame: frameRect)
        wantsLayer = true
        layer?.backgroundColor = NSColor(calibratedWhite: 0.5, alpha: 0.55).cgColor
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
