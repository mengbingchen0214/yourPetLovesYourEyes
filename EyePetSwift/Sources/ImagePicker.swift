import AppKit

/// Picks an image, copies it into ~/Library/Application Support/EyePet/, and
/// returns the saved path. Apple-convention storage (user preference = defaults,
/// user asset = Application Support). Mirrors Electron `main.js:110-131` but
/// validates that the picked file is a real image before replacing anything.
enum ImagePicker {
    static func pick(key: String, defaultsKey: String, panelTitle: String) -> String? {
        let panel = NSOpenPanel()
        panel.title = panelTitle
        panel.canChooseFiles = true
        panel.canChooseDirectories = false
        panel.allowsMultipleSelection = false
        panel.allowedContentTypes = [.image]
        panel.message = "选择一张图片"

        guard panel.runModal() == .OK, let url = panel.url else { return nil }
        guard let image = NSImage(contentsOf: url) else {
            alert("无法读取图片", "请选择有效的图片文件。")
            return nil
        }

        let ext = url.pathExtension.lowercased()
        guard !ext.isEmpty else {
            alert("图片格式不支持", "请选择一个带扩展名的图片文件。")
            return nil
        }

        do {
            try FileManager.default.createDirectory(
                at: PetConfig.supportDirectory,
                withIntermediateDirectories: true
            )
            let dest = PetConfig.supportDirectory
                .appendingPathComponent(PetConfig.imageFileName(for: key, extension: ext))
            // NSImage(contentsOf:) proved it decodes; now replace the saved copy.
            if FileManager.default.fileExists(atPath: dest.path) {
                try FileManager.default.removeItem(at: dest)
            }
            try FileManager.default.copyItem(at: url, to: dest)
            UserDefaults.standard.set(dest.path, forKey: defaultsKey)
            _ = image
            return dest.path
        } catch {
            alert("保存失败", "无法保存图片：\(error.localizedDescription)")
            return nil
        }
    }

    private static func alert(_ title: String, _ message: String) {
        let a = NSAlert()
        a.alertStyle = .warning
        a.messageText = title
        a.informativeText = message
        a.runModal()
    }
}
