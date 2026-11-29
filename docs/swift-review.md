# Swift AppKit 代码审查

**日期**: 2026-11-29
**审查范围**: `EyePetSwift/Sources/` 下全部 12 个 .swift 文件 + `EyePetSwift/build.sh` + `.github/workflows/release.yml`
**审查目的**: 迁移到 Swift AppKit 后，v4.0.x 发布前的一次完整静态 review。运行时测试放在 GitHub Actions CI 上，本地不装 Xcode。

---

## 一、架构评估

**整体结论：干净，分层清晰。**

- 纯 AppKit，零 SwiftUI 依赖；跟旧 Electron `main.js` 行为严格对齐（每个模块注释里都写了对应的 Electron 行号，这很好）。
- `CountdownText`、`PetConfig`、`DonationContent`、`Shortcut` 都是 enum + 纯函数，可 headless test。
- 生命周期清晰：`main.swift` → `AppDelegate.applicationDidFinishLaunching` → 各 window/view 都由 AppDelegate 强持有。
- 线程模型正确：`Timer.scheduledTimer` 在 main run loop，所有 window/NSView 操作都在 main thread。
- `main.swift` 开头就是 `let app = NSApplication.shared`，没有 Rust 版 `NSStatusItem` 在 NSApplication 之前构造的问题（那是 macOS 15 crash 的根因，Swift 版天然规避了）。

---

## 二、文件逐一核对

| 文件 | 状态 | 备注 |
|------|------|------|
| `main.swift` | ✅ | 标准 LSUIElement 入口，`setActivationPolicy(.accessory)` |
| `AppDelegate.swift` | ✅ | 托盘 + 菜单 + 倒计时标题 + 子菜单，Electron 行为对齐；测试菜单项（测试遮罩 + DistributedNotification observer）已从生产移除 |
| `CycleController.swift` | ✅ | pause/resume 逻辑正确（phase 没变，不该触发 onPhaseChange） |
| `PetWindow.swift` | ✅ | 拖拽 offset 正确，无累积漂移 |
| `PetView.swift` | ✅ | PetImageView 转发 mouse 事件（NSImageView 默认不转发） |
| `OverlayWindow.swift` | ✅ | 多屏循环，`ignoresMouseEvents=true`，pet level = floating+1 |
| `OverlayView.swift` | ✅ | 0.18 white overlay + greeting，autolayout |
| `DonationWindow.swift` | ✅ | 400×550，QR 缺图 fallback 文本正确 |
| `DonationContent.swift` | ✅ | 纯常量 enum |
| `ImagePicker.swift` | ⚠️ Issue #3 | `_ = image` suppress 没用上，复制后缺验证 |
| `HotKey.swift` | ⚠️ Bug #1 | Carbon `InstallEventHandler` 没保存 `EventHandlerRef`，deinit 不清理 |
| `Shortcut.swift` | ✅ | 纯函数，keyCode=14（Virtual key 'E'）+ cmd+shift |
| `CountdownText.swift` | ✅ | 纯函数，Electron `tray-manager.js` 行为对齐 |
| `PetConfig.swift` | ✅ | enum + static 纯函数，无状态 |
| `build.sh` | ✅ | 显式 compile target + plist gate 分开了（Intel 13.0/15.0，arm64 26.0/26.0） |
| `release.yml` | ✅ | macos-13 runner for Intel（最后一个 Intel runner），macos-latest for arm64 |

---

## 三、发现的问题

### Bug #1 — `HotKey` 没保存 `EventHandlerRef`（资源泄漏）

**位置**: `EyePetSwift/Sources/HotKey.swift:19-31`

```swift
InstallEventHandler(
    GetApplicationEventTarget(),
    { _, _, _ in HotKey.active?.onToggle(); return noErr },
    1, &eventType, nil, nil
)
```

Carbon `InstallEventHandler` 返回 `EventHandlerRef`，但我们既没存也没在 `deinit` 里 `RemoveEventHandler`。现在闭包用 `HotKey.active?` weak var，HotKey 释放后 weak 变 nil，回调不会崩 — 但 event handler **永远挂在 Carbon 事件目标上**，进程不退出不会清理。如果用户多次 activate/deactivate（目前 AppDelegate 只调一次，所以不会在生产触发，但代码有隐患）。

**修法**:

```swift
private var eventHandlerRef: EventHandlerRef?

func register() {
    InstallEventHandler(..., &eventHandlerRef)
}

deinit {
    if let hotKeyRef { UnregisterEventHotKey(hotKeyRef) }
    if let eventHandlerRef { RemoveEventHandler(eventHandlerRef) }
    HotKey.active = nil
}
```

---

### ~~Bug #2 — `CycleController` pause→resume 不触发 `onPhaseChange`~~

**❌ 撤销 — 审查误判**。pause/resume **不改变 phase**，只是 timer stop/start：
- `.rest` phase pause → phase 还是 `.rest` → overlay 继续显示 → 正确
- `.work` phase pause → phase 还是 `.work` → overlay 保持 hidden → 正确
- resume 后 timer 继续跑 → secondElapsed → phase 边界自然翻转 → onPhaseChange 正确触发

onPhaseChange 只应该在 `remaining <= 0`、phase 真的翻转时触发（`secondElapsed()` 里已经做了）。pause/resume 期间状态完全正确，不需要额外 fire。Electron 版也对。

---

### Bug #3 — `ImagePicker` 复制后没验证文件可解码

**位置**: `EyePetSwift/Sources/ImagePicker.swift:37-43`

```swift
if FileManager.default.fileExists(atPath: dest.path) {
    try FileManager.default.removeItem(at: dest)
}
try FileManager.default.copyItem(at: url, to: dest)
UserDefaults.standard.set(dest.path, forKey: defaultsKey)
_ = image   // suppress unused — 但这个变量其实应该用上
return dest.path
```

原文件能被 `NSImage(contentsOf: url)` 解码（第 18 行 guard），所以概率很低 — 但复制到 `Application Support` 后磁盘可能损坏。更关键的是 `_ = image` 是个 code smell：image 已经在 guard 里验证过了，这里 suppress 说明作者知道这里逻辑不完整。

**修法**:

```swift
try FileManager.default.copyItem(at: url, to: dest)
guard NSImage(contentsOfFile: dest.path) != nil else {
    alert("保存失败", "复制后的图片损坏，请重试")
    try? FileManager.default.removeItem(at: dest)
    return nil
}
UserDefaults.standard.set(dest.path, forKey: defaultsKey)
return dest.path
```

---

### Issue #4 — AppDelegate 里测试开关太粗糙

**位置**: `EyePetSwift/Sources/AppDelegate.swift:17-20`

```swift
private let cycle = CycleController(
    workSeconds: ProcessInfo.processInfo.environment["EYEPET_TEST_CYCLE"] == "1" ? 3 : 20 * 60,
    restSeconds: ProcessInfo.processInfo.environment["EYEPET_TEST_CYCLE"] == "1" ? 2 : 20
)
```

`EYEPET_TEST_CYCLE=1` 把 work 压到 3 秒 — 能测但没人会用。应该支持两个独立变量：

```swift
let env = ProcessInfo.processInfo.environment
let work = env["EYEPET_WORK_SECONDS"].flatMap { Int($0) } ?? 20 * 60
let rest = env["EYEPET_REST_SECONDS"].flatMap { Int($0) } ?? 20
```

这样用户也可以 override（比如 15 分钟 work / 30 秒 rest）。

---

### Issue #5 — build.sh 生成的 Info.plist 缺两个 key

**位置**: `EyePetSwift/build.sh` 里的 plist 模板

缺：
```xml
<key>NSPrincipalClass</key><string>NSApplication</string>
<key>NSHumanReadableCopyright</key><string>© 2026 EyePet</string>
```

Xcode 项目会自动加，但手写 plist 没加。虽然 swiftc 出来的二进制 `NSApplication.main` 隐含主类，但 plist 写明更规范。

---

## 四、GitHub Actions 相关

### v4.0.5 工作流关键设计（review 结果）

| 项 | 值 | 评估 |
|----|----|------|
| Intel runner | `macos-13` | ✅ GitHub 最后一个 Intel runner |
| Intel -target | `x86_64-apple-macosx13.0` | ✅ runner 有 macOS 13 SDK，能编 |
| Intel LSMinimumSystemVersion | `15.0` | ✅ 运行时 gate，14 及以下机器拒绝启动 |
| arm64 runner | `macos-latest` | ✅ 当前 macOS 26 |
| arm64 -target | `aarch64-apple-macosx26.0` | ✅ 用户要求 |
| arm64 LSMinimumSystemVersion | `26.0` | ✅ 一致 |
| 版本号 | 从 `GITHUB_REF_NAME` 读 tag 自动注入 | ✅ 不硬编码 |
| ad-hoc sign | `codesign --sign -` | ✅ 接受（非正式发布不需要 Developer ID） |

### 历史版本号（全部已推）

| Tag | Commit | 状态 | 备注 |
|-----|--------|------|------|
| v4.0.0 | `2e0e862` | ✅ 构建过 | arm64 成功，Intel 被 cancel（没 runner） |
| v4.0.1 | `...` | cancelled | macos-13 queue 20+ min |
| v4.0.2 | `...` | cancelled | 同上 |
| v4.0.3 | `...` | cancelled | 同上 |
| v4.0.4 | `...` | arm64 ✅, Intel queued | arm64 用 26.0 target 成功 |
| **v4.0.5** | `4a412ac` | 🔄 running | 当前，compile target ≠ plist gate |

### 平台策略

```
Intel 最低 15+ → macos-13 runner → compile 13.0, gate 15.0 (plist)
arm64 最新  → macos-latest → compile 26.0, gate 26.0
```

这是 Apple 生态标准做法：compiler target 决定 runner 能否编过，plist gate 决定哪台机器能跑。两者独立。

---

## 五、修订优先级

| 优先级 | 问题 | 影响 |
|--------|------|------|
| 🟠 尽快 | Bug #1 — HotKey EventHandlerRef 泄漏 | 资源泄漏 |
| 🟠 尽快 | Bug #3 — ImagePicker 复制后缺验证 | 边界数据损坏 |
| 🟡 便利 | Issue #4 — 测试开关太粗 | 用户不能自定义 |
| ⚪ 规范 | Issue #5 — plist 缺 key | cosmetic |
| ~~🔴 立刻~~ | ~~Bug #2 pause/resume 缺 onPhaseChange~~ | **❌ 误判，已撤销** |

---

## 六、v4.0.5 待 CI 结果

- 如果 Intel build 成功（macos-13 runner 编 -target 13.0 过，Info.plist 写 15.0）→ 推 v4.0.6 修上述 bug
- 如果 Intel build 失败（macos-13 SDK 太老编不了我们用的 Swift API）→ 可能得换 runner（但 GitHub Intel runner 只有 macos-12/13 了）

---

*本 review 纯静态分析，没有本地编译（不装 Xcode）。运行时行为等 GitHub Actions CI 通过后再验证。*
