import AppKit

/// The transparent, headless pet.
///
/// This uses AppKit directly because the measured version is reliable: a
/// borderless window with a clear background, 0.88 alpha and a soft shadow,
/// moved by explicit mouse events in global screen coordinates. SwiftUI can
/// be layered back in later only if it preserves this behaviour.
final class PetWindow {
    private let window: NSWindow
    private let petView: PetView

    private enum Key {
        static let position = "EyePet.petPosition"
    }

    // One level above the rest overlay so the pet remains visible while the
    // screen is covered.
    private static let petLevel = NSWindow.Level(
        rawValue: NSWindow.Level.floating.rawValue + 1
    )

    init() {
        let size = NSSize(width: 200, height: 260)
        let workImage = PetWindow.loadImage(
            customKey: PetConfig.sleepImageKey,
            resource: "angel"
        ) ?? NSImage(systemSymbolName: "cat", accessibilityDescription: "pet") ?? NSImage()
        let restImage = PetWindow.loadImage(
            customKey: PetConfig.restImageKey,
            resource: "angel-wakeup"
        ) ?? workImage

        let view = PetView(
            image: workImage,
            restImage: restImage,
            frame: NSRect(origin: .zero, size: size)
        )
        self.petView = view

        let w = NSWindow(
            contentRect: NSRect(origin: .zero, size: size),
            styleMask: [.borderless],
            backing: .buffered,
            defer: false
        )
        w.contentView = view
        w.level = Self.petLevel
        w.alphaValue = 0.88
        w.isOpaque = false
        w.backgroundColor = .clear
        w.hasShadow = true
        // Explicit dragging in PetView replaces the old unverified native flag.
        w.isMovableByWindowBackground = false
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

    /// The rest state changes the pet image; the window identity and position
    /// are never touched.
    func setResting(_ resting: Bool) {
        petView.setResting(resting)
    }

    /// Use a user-chosen image, falling back to the bundled resource.
    private static func loadImage(customKey: String, resource: String) -> NSImage? {
        if let path = UserDefaults.standard.string(forKey: customKey),
           let image = NSImage(contentsOfFile: path) {
            return image
        }
        return NSImage(named: NSImage.Name(resource))
    }

    /// Hot-swap the two pet images after the user picks new ones.
    func reloadImages() {
        let work = PetWindow.loadImage(customKey: PetConfig.sleepImageKey, resource: "angel")
            ?? NSImage(systemSymbolName: "cat", accessibilityDescription: "pet")
            ?? NSImage()
        let rest = PetWindow.loadImage(customKey: PetConfig.restImageKey, resource: "angel-wakeup")
            ?? work
        petView.setImages(work: work, rest: rest)
    }

    @objc private func windowMoved() {
        // Remember where the user left the pet, so a restart keeps it there.
        let origin = NSStringFromPoint(window.frame.origin)
        UserDefaults.standard.set(origin, forKey: Key.position)
    }
}

/// The visible pet surface.
///
/// Dragging uses the offset between the cursor and the window origin at
/// mouse-down, then places the window at `cursor - offset` on each drag event.
/// No accumulated deltas, no flipped axes, and no movement once the mouse
/// stops.
private final class PetView: NSView {
    private let imageView: PetImageView
    private var workImage: NSImage
    private var restImage: NSImage
    private var isResting = false
    private var grabOffset: NSPoint?

    init(image: NSImage, restImage: NSImage, frame: NSRect) {
        self.workImage = image
        self.restImage = restImage

        let view = PetImageView(frame: frame)
        view.image = image
        view.imageScaling = .scaleProportionallyUpOrDown
        view.isEditable = false
        view.animates = false
        self.imageView = view

        super.init(frame: frame)
        addSubview(view)
    }

    required init?(coder: NSCoder) { fatalError("not used") }

    override func layout() {
        super.layout()
        imageView.frame = bounds
    }

    func setResting(_ resting: Bool) {
        isResting = resting
        imageView.image = resting ? restImage : workImage
    }

    func setImages(work: NSImage, rest: NSImage) {
        workImage = work
        restImage = rest
        imageView.image = isResting ? rest : work
    }

    override func mouseDown(with event: NSEvent) {
        window?.orderFrontRegardless()
        guard let window else { return }
        let mouse = NSEvent.mouseLocation
        grabOffset = NSPoint(
            x: mouse.x - window.frame.origin.x,
            y: mouse.y - window.frame.origin.y
        )
    }

    override func mouseDragged(with event: NSEvent) {
        guard let window, let grabOffset else { return }
        let mouse = NSEvent.mouseLocation
        window.setFrameOrigin(
            NSPoint(x: mouse.x - grabOffset.x, y: mouse.y - grabOffset.y)
        )
    }

    override func mouseUp(with event: NSEvent) {
        grabOffset = nil
    }
}

/// `NSImageView` does not forward mouse events by default.
private final class PetImageView: NSImageView {
    override func mouseDown(with event: NSEvent) {
        (superview as? PetView)?.mouseDown(with: event)
    }

    override func mouseDragged(with event: NSEvent) {
        (superview as? PetView)?.mouseDragged(with: event)
    }

    override func mouseUp(with event: NSEvent) {
        (superview as? PetView)?.mouseUp(with: event)
    }
}
