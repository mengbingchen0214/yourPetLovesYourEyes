import Foundation
import AppKit

/// IO layer for auto-update: fetches GitHub Releases JSON, downloads the
/// matching asset zip, unzips it, replaces the running .app, and relaunches.
///
/// Pure logic lives in UpdateConfig (semver, throttle, asset matching). This
/// file only does networking + file IO + OS dialogs — the parts that can't
/// be headless-tested.
///
/// All errors surface as alerts to the user. The current .app is never
/// deleted until the new bundle is confirmed on disk, so a failed download
/// or unzip leaves the user running the old version.
final class UpdateChecker {

    enum UpdateError: LocalizedError {
        case networkFailed(Error)
        case parseFailed
        case noMatchingAsset
        case installFailed(String)

        var errorDescription: String? {
            switch self {
            case .networkFailed(let e): return "网络请求失败：\(e.localizedDescription)"
            case .parseFailed: return "无法解析版本信息"
            case .noMatchingAsset: return "未找到适合你系统的更新包"
            case .installFailed(let s): return "安装失败：\(s)"
            }
        }
    }

    // MARK: - Fetch latest release

    /// GET /releases/latest and decode ReleaseInfo.
    static func fetchLatest() async throws -> UpdateConfig.ReleaseInfo {
        let (data, _) = try await URLSession.shared.data(from: UpdateConfig.latestReleaseURL)
        let decoder = JSONDecoder()
        decoder.keyDecodingStrategy = .convertFromSnakeCase
        do {
            return try decoder.decode(UpdateConfig.ReleaseInfo.self, from: data)
        } catch {
            throw UpdateError.parseFailed
        }
    }

    // MARK: - Download + install pipeline

    /// Full pipeline: fetch → compare → offer → download → install → relaunch.
    /// Throttle-gated unless `force == true`.
    @MainActor
    static func checkAndOfferUpdate(force: Bool = false) async {
        if !force {
            guard UpdateConfig.shouldCheckNow() else { return }
        }
        UpdateConfig.markCheckedNow()

        // Get current version from Info.plist
        let currentVersion = Bundle.main.object(forInfoDictionaryKey: "CFBundleShortVersionString") as? String ?? "0.0.0"

        do {
            let release = try await fetchLatest()
            guard UpdateConfig.isNewer(remoteTag: release.tagName, currentVersion: currentVersion) else {
                if force {
                    let alert = NSAlert()
                    alert.messageText = "已是最新版本"
                    alert.informativeText = "当前版本 \(currentVersion)，没有可用更新。"
                    alert.alertStyle = .informational
                    alert.addButton(withTitle: "好")
                    alert.runModal()
                }
                return
            }
            guard let asset = UpdateConfig.pickAsset(from: release.assets) else {
                if force { showError(UpdateError.noMatchingAsset) }
                return
            }

            // Offer dialog
            let alert = NSAlert()
            alert.messageText = "发现新版本！"
            alert.informativeText = "版本 \(release.tagName)\n\n\(release.body)"
            alert.addButton(withTitle: "立即更新")
            alert.addButton(withTitle: "稍后再说")
            alert.alertStyle = .informational

            guard alert.runModal() == .alertFirstButtonReturn else { return }

            // Download
            let alert2 = NSAlert()
            alert2.messageText = "正在下载更新…"
            alert2.addButton(withTitle: "取消")
            alert2.window.orderFrontRegardless()

            do {
                let zipPath = try await downloadAsset(asset)
                try installAndRelaunch(from: zipPath)
            } catch {
                showError(error)
            }
        } catch {
            if force { showError(error) }
            // silent when throttle-triggered — network may be off
        }
    }

    // MARK: - Helpers

    /// Download the zip to ~/Library/Caches/EyePet/. Returns local URL.
    private static func downloadAsset(_ asset: UpdateConfig.Asset) async throws -> URL {
        let cacheDir = try FileManager.default.url(
            for: .cachesDirectory,
            in: .userDomainMask,
            appropriateFor: nil,
            create: true
        ).appendingPathComponent("EyePet", isDirectory: true)
        try FileManager.default.createDirectory(at: cacheDir, withIntermediateDirectories: true)

        let (url, _) = try await URLSession.shared.download(from: asset.browserDownloadUrl)
        let dest = cacheDir.appendingPathComponent(asset.name)
        if FileManager.default.fileExists(atPath: dest.path) {
            try FileManager.default.removeItem(at: dest)
        }
        try FileManager.default.moveItem(at: url, to: dest)
        return dest
    }

    /// Unzip, replace current .app, relaunch.
    private static func installAndRelaunch(from zipPath: URL) throws {
        let fm = FileManager.default
        let cacheDir = zipPath.deletingLastPathComponent()
        let extractDir = cacheDir.appendingPathComponent("extract-\(Date().timeIntervalSince1970)", isDirectory: true)
        try fm.createDirectory(at: extractDir, withIntermediateDirectories: true)

        // Unzip
        let process = Process()
        process.executableURL = URL(fileURLWithPath: "/usr/bin/unzip")
        process.arguments = ["-o", zipPath.path, "-d", extractDir.path]
        let pipe = Pipe()
        process.standardError = pipe
        try process.run()
        process.waitUntilExit()

        guard process.terminationStatus == 0 else {
            let data = pipe.fileHandleForReading.readDataToEndOfFile()
            let msg = String(data: data, encoding: .utf8) ?? "unzip failed"
            throw UpdateError.installFailed(msg.trimmingCharacters(in: .whitespacesAndNewlines))
        }

        // Find .app in extracted contents
        let contents = try fm.contentsOfDirectory(at: extractDir, includingPropertiesForKeys: nil)
        guard let newApp = contents.first(where: { $0.pathExtension == "app" }) else {
            throw UpdateError.installFailed("zip 内未找到 .app bundle")
        }

        // Current .app location (running binary's parent .app)
        let currentApp = Bundle.main.bundleURL
        let parentDir = currentApp.deletingLastPathComponent()
        let backupApp = parentDir.appendingPathComponent("EyePetSwift.app.bak")

        // Swap: current → backup, new → current, backup → trash
        if fm.fileExists(atPath: backupApp.path) {
            try? fm.removeItem(at: backupApp)
        }
        try fm.moveItem(at: currentApp, to: backupApp)
        try fm.moveItem(at: newApp, to: currentApp)
        try? fm.removeItem(at: backupApp)

        // Relaunch
        NSWorkspace.shared.openApplication(at: currentApp, configuration: .init()) { _, _ in
            // After relaunch, terminate the old process
            DispatchQueue.main.async { NSApp.terminate(nil) }
        }
    }

    @MainActor
    private static func showError(_ error: Error) {
        let alert = NSAlert()
        alert.messageText = "更新失败"
        alert.informativeText = error.localizedDescription
        alert.alertStyle = .warning
        alert.addButton(withTitle: "好")
        alert.runModal()
    }
}
