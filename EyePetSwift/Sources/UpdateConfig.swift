import Foundation

/// Pure-logic update configuration. Foundation only — no URLSession, no
/// file IO. All networking happens in UpdateChecker.
///
/// Three questions:
///   Q What does it do?      Decodes GitHub Releases JSON, compares semver,
///                           matches the right asset for this arch, gates 24h throttle.
///   Q Who uses it?          UpdateChecker (IO layer); AppDelegate (menu + startup).
///   Q Why exists?           06-03-PLAN.md — auto-update migration from Rust version.
enum UpdateConfig {

    // MARK: - GitHub coordinates

    static let repoOwner = "mengbingchen0214"
    static let repoName = "yourPetLovesYourEyes"

    /// Full URL for the latest-release API endpoint.
    static var latestReleaseURL: URL {
        URL(string: "https://api.github.com/repos/\(repoOwner)/\(repoName)/releases/latest")!
    }

    // MARK: - Throttle keys

    static let lastCheckKey = "EyePet.lastUpdateCheck"
    static let throttleInterval: TimeInterval = 24 * 60 * 60  // 24 hours

    // MARK: - Decodable

    /// Lightweight release struct — we only need tag, body and assets.
    struct ReleaseInfo: Decodable {
        let tagName: String
        let body: String
        let assets: [Asset]

        enum CodingKeys: String, CodingKey {
            case tagName = "tag_name"
            case body
            case assets
        }
    }

    struct Asset: Decodable {
        let name: String
        let browserDownloadUrl: URL

        enum CodingKeys: String, CodingKey {
            case name
            case browserDownloadUrl = "browser_download_url"
        }
    }

    // MARK: - Semver

    /// Parse "v1.2.3" or "1.2.3" → [1, 2, 3]. Returns nil on failure.
    static func parseSemver(_ tag: String) -> [Int]? {
        // Strip leading 'v' or 'V'
        var s = tag
        if s.hasPrefix("v") || s.hasPrefix("V") { s.removeFirst() }
        let parts = s.split(separator: ".").compactMap { Int($0) }
        // Require at least major.minor.patch
        guard parts.count >= 3 else { return nil }
        return Array(parts.prefix(3))
    }

    /// Compare two semver arrays element-wise.
    static func compareSemver(_ a: [Int], _ b: [Int]) -> ComparisonResult {
        let maxLen = max(a.count, b.count)
        for i in 0..<maxLen {
            let av = i < a.count ? a[i] : 0
            let bv = i < b.count ? b[i] : 0
            if av < bv { return .orderedAscending }
            if av > bv { return .orderedDescending }
        }
        return .orderedSame
    }

    /// true if remoteTag > currentVersion
    static func isNewer(remoteTag: String, currentVersion: String) -> Bool {
        guard let remote = parseSemver(remoteTag),
              let current = parseSemver(currentVersion) else { return false }
        return compareSemver(remote, current) == .orderedDescending
    }

    // MARK: - Asset matching

    /// Find the asset matching this Mac's architecture.
    /// arm64 Mac → "EyePet-arm64.zip", Intel → "EyePet-x86_64.zip".
    static func pickAsset(from assets: [Asset]) -> Asset? {
        #if arch(arm64)
        let needle = "EyePet-arm64.zip"
        #else
        let needle = "EyePet-x86_64.zip"
        #endif
        return assets.first { $0.name == needle }
    }

    // MARK: - Throttle

    /// true if at least throttleInterval has passed since last check
    static func shouldCheckNow() -> Bool {
        let ud = UserDefaults.standard
        guard let last = ud.object(forKey: lastCheckKey) as? TimeInterval else { return true }
        return Date().timeIntervalSinceReferenceDate - last >= throttleInterval
    }

    /// Record current time as last update check
    static func markCheckedNow() {
        UserDefaults.standard.set(Date().timeIntervalSinceReferenceDate, forKey: lastCheckKey)
    }
}
