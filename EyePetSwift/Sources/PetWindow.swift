import AppKit

/// The little pet floating on the desktop.
///
/// It is an ordinary titled window, dragged by macOS through its native
/// title bar. This is deliberate: an earlier borderless attempt relied on
/// `isMovableByWindowBackground` that was never actually verified to work,
/// and the owner asked for a normal window precisely to avoid that class of
/// guesswork. Native dragging has no Retina coordinate math to go wrong.
///
/// `level = .floating` keeps it above ordinary windows. `orderOut` /
/// `orderFrontRegardless` hide and show the SAME window, so it is never
/// closed and reopened (which would move it back to screen centre).
final class PetWindow {
    private let window: NSWindow

    private enum Key {
        static let position = "EyePet.petPosition"
    }

    init() {
        let size = NSSize(width: 200, height: 260)
        let content = NSImageView(frame: NSRect(origin: .zero, size: size))
        content.imageScaling = .scaleProportionallyUpOrDown
        content.image = NSImage(named: NSImage.Name("angel"))
            ?? NSImage(systemSymbolName: "cat", accessibilityDescription: "pet")

        let w = NSWindow(
            contentRect: NSRect(origin: .zero, size: size),
            // A normal window with a title bar: macOS handles dragging.
            styleMask: [.titled, .closable, .miniaturizable],
            backing: .buffered,
            defer: false
        )
        w.title = "护眼Pet - 眺眺蛙"
        w.contentView = content
        w.level = .floating
        // Keep the red/yellow buttons from ending the pet's life by accident;
        // the menu bar item is the way to hide or quit.
        w.styleMask.remove(.closable)
        w.styleMask.remove(.miniaturizable)
        w.isReleasedWhenClosed = false
        w.collectionBehavior = [.canJoinAllSpaces, .fullScreenAuxiliary]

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
