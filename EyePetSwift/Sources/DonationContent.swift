import Foundation

/// Copy and resource identity for the "支持开发者" dialog, extracted so the
/// wording can be tested headlessly. Mirrors Electron `main.js:267-275`.
enum DonationContent {
    static let title = "☕ 请作者喝杯咖啡"
    static let amount = "¥2.88"
    static let imageName = "donation-qrcode"
    static let `extension` = "jpeg"
}
