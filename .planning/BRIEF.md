# EyePet — Swift + AppKit

**One-liner**: 一只桌面宠物提醒你每 20 分钟休息眼睛（20-20-20 法则），原生 Mac AppKit 实现，托盘常驻。

## 演进

1. **Electron** (v1.x) — ~200MB，npm toolchain 烂
2. **Rust + plushie** (v3.x) — 原生但框架 pre-1.0，维护负担
3. **Swift + AppKit** (v4.x, 当前) — 纯 `swiftc` 构建，零第三方依赖，无 SwiftPM 无 Xcode 项目

## 核心功能（已完成）

- 每 20 分钟提醒休息，休息期 20 秒
- 多屏全屏遮罩（遍历 NSScreen.screens）
- 无边框透明宠物窗口（200×260，88% 不透明度，可拖拽）
- 托盘菜单（左键弹出）：倒计时、暂停/继续、遮罩开关、个性化（5 项）、捐赠、退出
- 自定义睡觉图 / 休息图 / 托盘图标 / App 图标 / 问候语
- 捐赠窗口 + QR 码
- 全局热键 `⌘?` 暂停/继续，`⌘⇧E` 显示/隐藏宠物
- GitHub Actions CI（Intel macos-13 + arm64 macos-latest）

## 技术约束

- 纯 `swiftc` 构建，无 SwiftPM，无 Xcode 项目
- 零第三方依赖：Foundation + AppKit + Carbon(EventHotKeyInstall)
- 配置：UserDefaults 存偏好，`~/Library/Application Support/EyePet/` 存用户图片
- 测试：headless Foundation-only 纯逻辑测试（`Tests/main.swift` + `test.sh`）
- CI：`.app` bundle 手动组装（Info.plist + Resources + ad-hoc codesign）

## 待实现（Phase 6）

| 功能 | 计划 |
|------|------|
| 遮罩透明度切换（半透明/不透明） | 06-01-PLAN.md |
| 可配置提醒间隔（15/20/30/45/60 min） | 06-02-PLAN.md |
| 自动更新（GitHub Releases + semver + 下载替换） | 06-03-PLAN.md |

## 商业化

免费桌面端 → 小红书内容 → 微信私域 → 付费 Q 版宠物图定制（19.9 元/张）
