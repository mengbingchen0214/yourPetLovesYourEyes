# Swift 版 GDLTDD 实践

> 从 Rust 版 `.planning/phases/05-plushie-rust/05-01-PLAN.md` 迁移过来的文档先行 TDD 模式，适配 Swift + AppKit + `swiftc -target ...` headless 测试的工具链。

## 一、核心理念

GDLTDD = Gleam-Document-Led TDD，由 Gleam 社区实践、在本项目 Phase 05 Rust 重写中落地，核心四条：

1. **文档先行** — `SPEC.md` / `.planning/phases/*-PLAN.md` 先写清楚"做什么、从 Electron 哪行来、为什么这样设计"，再动手写代码。没有文档的代码就是设计未决的代码。
2. **类型先行** — 每个类型、字段、方法都先写 `///` doc 和签名，body 留空（Rust 用 `todo!()`，Swift 用 `fatalError("todo")` 或干脆先不写）。编译器 warning 列表 = 未实现清单。
3. **GUI 与 domain 强制分层** — domain 层零 GUI 依赖，所以可以 headless test。在 Swift 里这意味着：domain 文件只 `import Foundation`，绝不 `import AppKit`。
4. **纯函数驱动测试** — 状态机、格式化、配置解析、快捷键匹配都写成 enum + static func，测试直接调纯函数，不开窗口、不注入事件。

## 二、Swift 工具链下的对应做法

| GDLTDD 纪律 | Rust 做法 | Swift 做法 |
|---|---|---|
| 类型先行 | `todo!()` body + `cargo clippy -- -D warnings` 当未实现清单 | `fatalError("todo: ...")` 或直接空实现 + `swiftc -typecheck` 报的 error 当清单 |
| GUI / domain 分层 | `src/domain/` 里零 plushie 依赖 | `EyePetSwift/Sources/` 里每文件头部 `import Foundation` vs `import AppKit` 是硬分界 |
| 时钟注入 | `Clock` trait + `FixedClock` impl | `advance(seconds:)` 纯方法替代 Timer 里的隐式时间推进（Timer 继续在生产用，headless 直接调 advance） |
| 效果返回 | `CycleEffect` enum，domain 只返回不执行 | 同样：`onPhaseChange` / `onTick` 闭包由 AppDelegate 注入，domain 不碰 window/tray |
| Headless test | `cargo test` + `Clock::FixedClock` | `bash EyePetSwift/test.sh` 用 `swiftc` 把纯逻辑文件编译成单 binary 跑断言 |
| 参考实现 | Electron `web/lib/*.js` 行号 | Electron 行号在 `SWIFT-FEATURE-PARITY.md` 里对应 Swift 实现 |

## 三、当前 Swift domain 分层状态

### 纯 Foundation（无 AppKit）— 可 headless test

| 文件 | 状态 | 测试 |
|------|------|------|
| `CountdownText.swift` | ✅ enum + static func | test.sh 编译，26 个断言 |
| `PetConfig.swift` | ✅ enum + static func | test.sh 编译 |
| `DonationContent.swift` | ✅ enum + static let | test.sh 编译 |
| `Shortcut.swift` | ✅ enum + static func | test.sh 编译 |
| `CycleController.swift` | ✅ class + `advance(seconds:)` 纯方法 | test.sh 编译，可直接调 advance() 覆盖所有 phase 边界 |

### AppKit 层 — 不 headless test

| 文件 | 职责 |
|------|------|
| `main.swift` | 入口 + `NSApplication.shared` + `setActivationPolicy(.accessory)` |
| `AppDelegate.swift` | 托盘、菜单、倒计时标题、Cycle 回调 → window/tray |
| `PetWindow.swift` | 宠物窗口（borderless, transparent, floating+1） |
| `OverlayWindow.swift` | 多屏全屏遮罩（ignoresMouseEvents=true） |
| `DonationWindow.swift` | 400×550 捐赠对话框 |
| `ImagePicker.swift` | NSOpenPanel → Application Support → UserDefaults |
| `HotKey.swift` | Carbon EventHotKeyRef 注册 |

### 层间契约

```
AppDelegate                      CycleController
    │  inject onPhaseChange ──→  phase 翻转时调
    │  inject onTick ────────→  每秒倒计时调
    │
    └───→ PetWindow / OverlayWindow / DonationWindow
          （只在 closure 里调，不 import 进 CycleController）
```

domain 不知道 window、不知道 tray、不知道 Timer 是谁调的它 — 它只暴露 `advance(seconds:)` 和两个闭包钩子。

## 四、test.sh 约定

```bash
swiftc -O -target arm64-apple-macosx13.0 \
    Sources/CountdownText.swift \
    Sources/PetConfig.swift \
    Sources/CycleController.swift \
    Sources/DonationContent.swift \
    Sources/Shortcut.swift \
    Tests/main.swift \
    -o /tmp/eyepet-tests
```

**规则**：
- 每个要测的 domain 文件必须 `import Foundation`（不能 `import AppKit`，否则编译失败）
- 不依赖 Swift Package Manager，一个 `swiftc` 命令编所有 headless 文件
- `Tests/main.swift` 里手写 `expect(_:_:_:)` 断言，exit code 1 表示有失败
- 在 GitHub Actions CI 上 `macos-latest` runner 跑 — arm64 target 13.0 在那台机器上能编

## 五、新增功能的 TDD 流程（必须遵守）

```
Step 1. 文档先行
  └─ 在 SPEC.md 或新建 .planning/phases/XX-*-PLAN.md 写清楚：
       - 做什么
       - 从 Electron 或 Rust 哪行来
       - 为什么这样设计（不是另一种设计）
       - 用户可见的行为边界
  └─ 类型/签名先行（Swift 版不强制 body 留空，但 /// 必须有）

Step 2. 写纯函数 / 纯方法（Foundation only）
  └─ 先实现纯逻辑部分，不碰 AppKit
  └─ 每个方法加 /// 说清楚读什么、写什么、返回什么

Step 3. 加 headless 测试
  └─ 把新源文件加进 test.sh 编译列表
  └─ 在 Tests/main.swift 里加 expect(...) 断言
  └─ 跑 bash EyePetSwift/test.sh 确认全绿

Step 4. 接 AppKit / NSWindow / NSTray
  └─ 在 AppDelegate 里注入回调
  └─ 不在 domain 里 import AppKit

Step 5. GitHub Actions CI 验证
  └─ push 到 branch → release.yml 的 build jobs 跑
  └─ 看 artifacts 能下载解压
```

## 六、当前已知偏离 GDLTDD 的点

| 项目 | Rust 版做法 | Swift 版现状 | 评估 |
|------|------------|-------------|------|
| Clock trait + FixedClock | ✅ `Cycle` 不读 Date.now()，每次 transition 传 `now_millis` | ⚠️ `CycleController` 有 Timer，但 phase 边界在 `advance(seconds:)` 里纯逻辑，Timer 只是胶水 | **可接受** — `advance(seconds:)` 就是 Rust `tick(now)` 的等价物，headless 可直接跳边界 |
| Effects enum | ✅ `CycleEffect`，domain 不调 GUI | ⚠️ 用两个 closure `onPhaseChange` / `onTick`，domain 闭包触发 | **可接受** — 闭包是 Effects enum 的简化版，行为等价 |
| Electron 参考 | ✅ 每 function 写 `/// port of web/lib/xxx.js:NNN` | ⚠️ 只在 `SWIFT-FEATURE-PARITY.md` 汇总 | **待补** — 每个 Swift 文件顶部加 `/// 端口 Electron xxx:NNN` |
| Clippy 当未实现清单 | ✅ `cargo clippy -- -D warnings` | ❌ 无 Swift 等价 | — Swift 编译器本身的 error 就是清单，类型检查天然强 |

## 七、禁止事项

（从 Rust GDLTDD 规则延续过来）

1. 不要让 domain 层 `import AppKit` — 否则无法 headless test
2. 不要让 domain 层直接读 `Date.now` / `Timer` — 通过 `advance(seconds:)` 推进时间
3. 不要让 domain 层调 window/tray — 通过闭包通知 AppDelegate
4. 不要在文档里写"这个存在来持有 X"但没有 reader — 每个类型/字段必须被某处读
5. 不要注释掉公开 API 方法 — 没有调用 ≠ 应该被删除或注释
6. 不要写"空壳留以后填" — 真正需要时再加，不要预加字段
7. 不要在未确认方案前改生产代码 — 先问用户

## 八、文件布局参考

```
EyePetSwift/
├── build.sh            ← swiftc 编 + 手写 Info.plist + ad-hoc sign
├── test.sh             ← headless 测试（纯 Foundation 文件）
├── Sources/
│   ├── main.swift            ← 入口（AppKit，特殊）
│   ├── AppDelegate.swift     ← 壳 + 回调注入（AppKit）
│   ├── CountdownText.swift   ← domain（Foundation only，可测）
│   ├── PetConfig.swift       ← domain（Foundation only，可测）
│   ├── DonationContent.swift ← domain（Foundation only，可测）
│   ├── Shortcut.swift        ← domain（Foundation only，可测）
│   ├── CycleController.swift ← domain + advance() 纯方法（Foundation only）
│   ├── PetWindow.swift       ← view（AppKit）
│   ├── PetView.swift         ← view（AppKit）
│   ├── PetImageView.swift    ← view（AppKit）
│   ├── OverlayWindow.swift   ← view（AppKit）
│   ├── OverlayView.swift     ← view（AppKit）
│   ├── DonationWindow.swift  ← view（AppKit）
│   ├── ImagePicker.swift     ← AppKit + UserDefaults（GUI 选图）
│   └── HotKey.swift          ← Carbon + AppKit（注册）
└── Tests/
    └── main.swift            ← headless 断言（纯 Foundation，全源文件编译进来）
```

---

*本文档是 Swift 版 GDLTDD 的权威来源。所有新增 domain 逻辑必须遵守 Section 五的流程。*
