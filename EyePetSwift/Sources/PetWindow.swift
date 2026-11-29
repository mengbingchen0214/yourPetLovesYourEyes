import AppKit

/// The little draggable pet floating on the desktop.
///
/// AppKit gives us directly what plushie made us fight for:
/// - `level = .floating` keeps it above normal windows, always.
/// - `isMovableByWindowBackground` makes a borderless window draggable from
///   anywhere, so there is no hand-written NSEvent math (and no Retina bug).
/// - `orderOut`/`makeKeyAndOrderFront` really hide and show it; no window is
///   ever closed and rebuilt, so nothing can jump back to screen centre.
final class PetWindow {
    private let window: NSWindow
    private let imageView: NSImageView

    private enum Key {
        static let position = "EyePet.petPosition"
    }

    init() {
        let size = NSSize(width: 200, height: 260)
        let content = NSImageView(frame: NSRect(origin: .zero, size: size))
        content.imageScaling = .scaleProportionallyUpOrDown
        content.image = NSImage(named: NSImage.Name("angel")) ?? NSImage(systemSymbolName: "cat", accessibilityDescription: "pet")
        self.imageView = content

        let w = NSWindow(
            contentRect: NSRect(origin: .zero, size: size),
            styleMask: [.borderless],
            backing: .buffered,
            defer: false
        )
        w.contentView = content
        w.level = .floating
        w.alphaValue = 0.88
        w.isOpaque = false
        w.backgroundColor = .clear
        w.hasShadow = true
        // Drag from anywhere on the pet, not just a title bar.
        w.isMovableByWindowBackground = true
        // Don't steal focus when clicked.
        w.collectionBehavior = [.canJoinAllSpaces, .fullScreenAuxiliary]
        w.isReleasedWhenClosed = false
        self.window = w

        NotificationCenter.default.addObserver(
            self,
            selector: #selector(windowMoved),
            name: NSWindow.didMoveNotification,
            object: w
        )
    }

    func show() {
        if let saved = UserDefaults.standard.string(forKey: Key.position) {
            window.setFrameOrigin(NSPointFromString(saved))
        } else {
            window.center()
        }
        window.orderFrontRegardless()
    }

    func hide() {
        window.orderOut(nil)
    }

    func toggle() {
        window.isVisible ? hide() : show()
    }

    @objc private func windowMoved() {
        // Remember where the user left the pet, so a restart keeps it there.
        let origin = NSStringFromPoint(window.frame.origin)
        UserDefaults.standard.set(origin, forKey: Key.position)
    }
}
