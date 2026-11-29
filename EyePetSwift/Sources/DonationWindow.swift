import AppKit

/// "支持开发者" dialog. The app is a menu-bar agent (LSUIElement), so this is
/// a normal AppKit window, not a SwiftUI sheet. Content mirrors Electron
/// `main.js:204-281`: title, amount, QR image and a short note.
final class DonationWindow {
    private var window: NSWindow?

    func show() {
        if let window, window.isVisible {
            window.orderFrontRegardless()
            return
        }

        // Electron used 400x550 for this dialog.
        let size = NSSize(width: 400, height: 550)
        let w = NSWindow(
            contentRect: NSRect(origin: .zero, size: size),
            styleMask: [.titled, .closable],
            backing: .buffered,
            defer: false
        )
        w.title = "支持开发者 - EyePet"
        w.isReleasedWhenClosed = false
        w.center()

        let root = NSView(frame: NSRect(origin: .zero, size: size))
        w.contentView = root

        let title = NSTextField(labelWithString: DonationContent.title)
        title.font = .systemFont(ofSize: 24, weight: .semibold)
        title.alignment = .center

        let amount = NSTextField(labelWithString: DonationContent.amount)
        amount.font = .systemFont(ofSize: 32, weight: .bold)
        amount.alignment = .center

        // Electron used a data URL with no existence check, which showed a
        // broken image. Show an explicit message instead if the asset is gone.
        let qrImage = NSImage(
            named: NSImage.Name("\(DonationContent.imageName).\(DonationContent.extension)")
        )
        let qr: NSView
        if let qrImage {
            let view = NSImageView()
            view.image = qrImage
            view.imageScaling = .scaleProportionallyUpOrDown
            qr = view
        } else {
            let label = NSTextField(labelWithString: "收款码图片缺失，请联系作者")
            label.font = .systemFont(ofSize: 14)
            label.alignment = .center
            label.textColor = .secondaryLabelColor
            qr = label
        }

        let thanks = NSTextField(labelWithString: "感谢您使用 EyePet！\n您的支持是我持续更新的动力")
        thanks.font = .systemFont(ofSize: 14)
        thanks.alignment = .center
        thanks.maximumNumberOfLines = 2

        let note = NSTextField(labelWithString: "扫码即可支持，无需注册或激活码")
        note.font = .systemFont(ofSize: 12)
        note.alignment = .center
        note.textColor = .secondaryLabelColor

        for view in [title, amount, qr, thanks, note] {
            view.translatesAutoresizingMaskIntoConstraints = false
            root.addSubview(view)
        }
        NSLayoutConstraint.activate([
            title.topAnchor.constraint(equalTo: root.topAnchor, constant: 28),
            title.leadingAnchor.constraint(equalTo: root.leadingAnchor, constant: 16),
            title.trailingAnchor.constraint(equalTo: root.trailingAnchor, constant: -16),

            amount.topAnchor.constraint(equalTo: title.bottomAnchor, constant: 10),
            amount.centerXAnchor.constraint(equalTo: root.centerXAnchor),

            qr.topAnchor.constraint(equalTo: amount.bottomAnchor, constant: 16),
            qr.centerXAnchor.constraint(equalTo: root.centerXAnchor),
            qr.widthAnchor.constraint(equalToConstant: 280),
            qr.heightAnchor.constraint(equalToConstant: 280),

            thanks.topAnchor.constraint(equalTo: qr.bottomAnchor, constant: 20),
            thanks.leadingAnchor.constraint(equalTo: root.leadingAnchor, constant: 24),
            thanks.trailingAnchor.constraint(equalTo: root.trailingAnchor, constant: -24),

            note.bottomAnchor.constraint(equalTo: root.bottomAnchor, constant: -24),
            note.leadingAnchor.constraint(equalTo: root.leadingAnchor, constant: 24),
            note.trailingAnchor.constraint(equalTo: root.trailingAnchor, constant: -24),
        ])

        self.window = w
        w.makeKeyAndOrderFront(nil)
        NSApp.activate(ignoringOtherApps: true)
    }
}
