# Swift 版 GDLTDD 实践

> 从 `docs/rust-document-led-tdd.SKILL.md`（develop 分支，权威版）移植而来。
> 原始 Gleam 版在 `/Users/jk/gits/gl-center/knowledge/`（不在本机）。
> 本文件 = Swift dialect of GDLTDD，**Swift 独有规则** 标 §。

---

## 一、GDLTDD 原版核心规则（全部适用于 Swift，除非下文另说）

1. **文档先行** — `///` 在每个类型、字段、函数上。没文档的代码就是设计未决的代码。
2. **类型先行** — 先写签名和 `///`，body 不写或写 stub。**编译器 warning 列表 = 未实现清单**。
3. **GUI 与 domain 强制分层** — domain 零 GUI 依赖，才能 headless test。
4. **三个问题**（对每个类型和函数必问）：
   - 它做什么？（一句具体句子，能翻译成代码）
   - 谁用它？（真实消费者，不是类型注解）
   - 它为什么存在？（来源指向设计文档的原句，不是你自己的话）
5. **空 shape 测试** — 在 skeleton 阶段，测试只绑定函数到显式注解类型。签名漂移 = 测试编译失败。
6. **纯逻辑先** — 能纯的必须纯，GUI 是 adapter。
7. **review skeleton，不是事后补 doc** — skeleton 反复审，不是写完再看。
8. **`pub` hole 存在** — `public func` 没被调用 = 无 diagnostic。三问题代替编译器。

## 二、Swift 版编译器 gate — 最大的变化

Rust skill 里编译器 gate 是这三行：
```
cargo check --all-targets
cargo clippy --all-targets -- -W clippy::todo -D warnings
cargo fmt --all -- --check
```

**Swift 没有 rustc/clippy 那套 lint 生态。** 等价物：

| Rust gate | Swift 等价 | 备注 |
|-----------|-----------|------|
| `cargo check` | `swiftc -typecheck` | ✅ 有，纯类型检查，不产 binary |
| `cargo clippy -D warnings` | `swiftc -typecheck -warnings-as-errors` | ✅ Swift 5.9+ 支持 `warnings-as-errors` |
| `cargo fmt --check` | `swiftformat --lint` 或 `swiftlint lint` | ⚠️ 需要单独装工具，不在 stdlib |
| `clippy::todo` | 无等价 | ❌ Swift 编译器没有 `todo` lint |
| `missing_docs` 强制 | 无等价 | ❌ `swiftc` 不强制 doc |
| `unused_variable` 有 | `unused variable` 默认 warn | ✅ 和 Rust 一样，可以当信号用 |
| `dead_code` 对非 pub | `unused` 对 internal/private | ✅ Swift 有，和 Rust 行为类似 |
| `gleam check` / `gleam build --warnings-as-errors` | `swiftc -typecheck -target ...` | headless 纯 |

**关键结论**：Swift 版的 "未实现清单" 不能靠编译器强制 `///` 或检测 `todo`。但仍然有：
- `unused variable` = 一个参数 skeleton 里没被 body 用 → 这个参数没有 owner（GDLTDD 信号）
- `public` / `internal` / `private` 三级访问控制 → Swift 比 Rust 多了 `internal`，`internal` 未使用 = compiler 警告（和 Rust 非 pub 一样）
- **所以**：Swift 版 "未实现清单" = `swiftc -typecheck -warnings-as-errors` 报的所有 warning，加上人工三问题

### Swift skeleton stub 写法

Rust 用 `todo!()` 让 clippy 报。Swift 没有等价。推荐：

```swift
// 方式 A：fatalError + 明显的 todo 字符串（比 Rust 更凶 — 运行时直接崩）
func advance(seconds: TimeInterval) {
    fatalError("todo: advance(seconds:) — phase boundary logic not yet written")
}

// 方式 B：编译器拒绝，但不崩 — 用 Never 返回
func advance(seconds: TimeInterval) -> Never {
    fatalError("todo: advance(seconds:)")
}
```

两种方式运行时都会崩。`-warnings-as-errors` 不报错（因为不是未使用参数），但这没关系 — skeleton 阶段的 "设计 gap 清单" 来自 `///` 是否存在、`public` 项是否有真实 consumer、`unused variable` 是否出现。

## 三、Swift 独有 — Rust/Gleam 做不到的东西

### §1. `@MainActor` — 语言级强制主线程

Swift 有 `@MainActor`，编译器强制标了这个的方法**只能在主线程调用**。Rust 要自己 `Send`/`Sync` + `thread_local!`，Gleam 是单进程所以不需要考虑。

我们的代码里：
- `AppDelegate` 全部是 AppKit 回调 → 天然主线程
- `CycleController` 的 Timer 在 main run loop → `advance()` 应该标 `@MainActor`
- `PetWindow` / `OverlayWindow` 所有 window 操作 → `@MainActor`

**这是 GDLTDD 规则 "线程模型是架构声明" 的 Swift 版升级：直接用编译器强制，不只是在 doc 里写。**

```swift
@MainActor
final class CycleController {
    func advance(seconds: TimeInterval) { ... }  // 编译器保证只能主线程调
}
```

### §2. `protocol` 作为 skeleton / contract — **Swift 独有，比 Rust/Gleam 更干净**

GDLTDD 的 skeleton 阶段（类型先行）在 Swift 里有一个 Rust 和 Gleam 都做不到的选项：**直接写 protocol** 而不是写 struct/class + `todo!()` body。

```swift
/// GDLTDD skeleton — 先只写 protocol（纯契约，零 body）
protocol CycleControlling {
    /// Advances the cycle by N seconds. Returns true iff phase flipped.
    @discardableResult
    func advance(seconds: TimeInterval) -> Bool

    /// Current phase (work / rest).
    var phase: CyclePhase { get }

    /// Starts the internal timer loop on the main run loop.
    func start()

    /// Pauses / resumes; returns true iff state is now paused.
    func togglePause() -> Bool
}
```

对比：

| 特性 | Rust (`todo!()` body) | Gleam (empty body) | Swift `protocol` |
|------|----------------------|--------------------|------------------|
| 零 body | ✅（但 `todo!()` 是 panic） | ✅ | ✅（**根本没有 body 的概念**） |
| 编译器 gap 列表 | ❌ 要额外 `-W clippy::todo` | ❌ 无 | ✅ **编译器直接报** "Type X does not conform to protocol CycleControlling"，每个漏实现的成员都列出来 |
| 运行时行为 | 💥 崩 | ✅ 安全（Nil / 空值） | ✅ 安全（protocol 本身不会被实例化） |
| 表达 contract | ⚠️ body 里写 `todo!()` 有点丑 | ⚠️ empty body 容易被误认为已实现 | ✅ **就是 contract 本身**，没有歧义 |
| 方便 mock / test | ❌ 手写 fake struct | ❌ 手写 fake type | ✅ 直接 `struct MockCycleController: CycleControlling` 编译器帮你列要实现什么 |

**Swift 版 GDLTDD 规则**：domain 层每个对外暴露的类型（`CycleController`、未来的 `PetWindowManaging`、`ClockProviding` 等），**先写 protocol，再写 conforming class/struct**。protocol 就是 skeleton，conformance 的 compiler error 就是 gap 列表。

**反面**：不要为了协议而协议。纯数据类型（`enum CountdownText`、`enum PetConfig`）不需要 protocol — 它们本身就是值，没有行为需要 mock。protocol 只给**有副作用**或**需要替换**的类型用（Timer 驱动、Window 管理、Clock 时间源）。

**我们项目里的落地**：
```
CycleControlling ← protocol（未来提取）
└── CycleController: CycleControlling   （Timer 驱动的真实实现）
└── MockCycleController: CycleControlling（headless test 里的 fake）

ClockProviding ← protocol
└── SystemClock: ClockProviding （生产用 Date()）
└── FixedClock: ClockProviding （headless test 用固定时间）
```

Rust skill 里的 Clock trait + FixedClock 是同一个思路，但 trait 在 Rust 里需要 `dyn Trait` / `impl Trait` 来擦除类型，比 Swift `protocol` 稍微重一点。Swift protocol 天生就是设计 contract，表达力相同但语法更轻。

### §3. `weak` / `unowned` — 语言级循环引用

Rust 用 `Rc<Weak<>>`，Gleam 不需要（GC + immutable value）。Swift 用 `weak` / `unowned`。

**我们的代码里**：`AppDelegate` 强持有 `CycleController`、`PetWindow`、`OverlayWindow`。`CycleController` 不持有它们 — 通过闭包回调。这是正确的。如果 `CycleController` 要持有某个 window（不该），就必须用 `weak` 避免循环。

**Swift 版 GDLTDD 规则**：closure 捕获 self 时必须写 `[weak self]` 或 `[unowned self]`，除非你确定 closure 生命周期短于 self（比如 Timer closure 持有 self 会导致 self 永不释放，必须 `[weak self]`）。

### §4. Actor 模型

Swift 5.5+ 有 `actor` — 语言级并发隔离。`CycleController` 如果变成 actor：

```swift
actor CycleController {
    func advance(seconds: TimeInterval) async { ... }
}
```

→ 所有访问自动串行，不需要 mutex，不需要考虑 Send/Sync。Timer 回调用 `Task { await cycle.advance(seconds: 1) }` 就行。

**但注意**：Actor 方法默认是 `async`，调用者必须 await。这会让 headless test 和 Timer 回调都要加 await。对于我们的 use case（单主线程 Timer 驱动），`@MainActor class` 已经足够，actor 反而更重。记录这个选项留给未来需要多线程时用。

### §5. `#if DEBUG` — 编译期区分

Rust 有 `cfg(debug_assertions)`，Swift 有 `#if DEBUG`（Debug build 默认定义）+ `assert()`。

**Swift 版 GDLTDD 规则**：
- 生产代码里的验证逻辑用 `assert(_:_:)` — Debug 会 crash，Release 自动忽略
- `#if DEBUG` 里放调试 menu item、额外日志

```swift
// Example from our codebase (实际我们没用上)
#if DEBUG
    menu.addItem(withTitle: "测试遮罩", action: #selector(toggleOverlay), keyEquivalent: "")
#endif
```

Rust skill 里没这条因为 Rust 没有完全等价的 "Debug build 默认定义" — Rust 要 `cfg!(debug_assertions)` 或手动 `cfg(feature = "dev")`。Swift 的 `#if DEBUG` 更自然。

### §6. `swiftc -target` 直接 headless 测试

Rust 要 `cargo test`，Gleam 要 `gleam test`。Swift 可以一条命令编纯 Foundation 文件：

```bash
swiftc -O -target arm64-apple-macosx13.0 \
    Sources/CountdownText.swift \
    Sources/PetConfig.swift \
    Sources/CycleController.swift \
    Tests/main.swift \
    -o /tmp/eyepet-tests
```

**这是 Swift 独有的便利性**：不需要 SPM，不需要写 Package.swift，不需要单元测试 framework，就是 `swiftc` 直接拉所有源文件。Gleam/Rust 也能 headless test，但都需要各自的 build tool 先 init project。Swift 一条命令搞定。

## 四、GDLTDD 规则哪些在 Swift 里不同

### 保留原版的

- ✅ 三个问题（必须对每个 type/func 问）
- ✅ 空 shape 测试（Swift 版：test 文件里绑定到显式签名的函数值）
- ✅ `pub` hole（Swift 里是 `public` hole — `public` 函数没消费者 = 无诊断）
- ✅ `unused variable` = 设计 gap 信号（别 rename 成 `_x`）
- ✅ 默认值警惕（Swift 的 `static let default` 也要手写，别留编译器合成的）
- ✅ review skeleton 反复（不事后补 doc）
- ✅ 纯逻辑先

### Rust 放弃、Swift 继承的

- ❌ `new` / `create` / `make` 禁令（Gleam 有，Rust 放弃，Swift 也放弃 — `init` 是 Swift 构造函数，禁止它等于禁止 Swift）

### Swift 新增的（§ 标记）

- § 编译器 gate 规则：`swiftc -typecheck -warnings-as-errors`
- § skeleton stub 用 `fatalError("todo: ...")`
- § `@MainActor` 强约束 AppKit 层
- § `weak`/`unowned` 规则：Timer closure 必须 `[weak self]`
- § `#if DEBUG` 编译期开关
- § headless 测试一条 `swiftc` 命令

### Swift 缺失的（暂时无等价）

| Rust 特性 | Swift 状态 | 影响 |
|-----------|-----------|------|
| `#![warn(missing_docs)]` 编译器强制 doc | ❌ 无 | 靠纪律 / 人工审查 |
| `clippy::todo` 显式未实现检测 | ❌ 无 | 靠三问题 + skeleton 阶段人工数 |
| `rustfmt` 官方格式化 | ⚠️ swiftformat 是第三方 | `brew install swiftformat` 或忽略 |
| `gleam_dltdd` 审计工具 | ❌ 无 | 纯人工审计 |
| `#[derive(Default)]` 陷阱 | ⚠️ Swift `Default` 协议也能自动合成 | 警惕 `struct X: Default { var a = "" }` |

## 五、当前 Swift domain 分层状态（GDLTDD §3 验证）

### 纯 Foundation（无 AppKit）— 可 headless test

| 文件 | 状态 | TDD 验证 |
|------|------|---------|
| `CountdownText.swift` | ✅ enum + static func | test.sh 编译，26 个断言 |
| `PetConfig.swift` | ✅ enum + static func | test.sh 编译 |
| `DonationContent.swift` | ✅ enum + static let | test.sh 编译 |
| `Shortcut.swift` | ✅ enum + static func | test.sh 编译 |
| `CycleController.swift` | ✅ class + `advance(seconds:)` 纯方法 | test.sh 编译，headless 可跳 phase 边界 |

### AppKit 层 — 不 headless test

| 文件 | 职责 | 线程 |
|------|------|------|
| `main.swift` | 入口 + `NSApplication.shared` + `LSUIElement` | main |
| `AppDelegate.swift` | 托盘/菜单/回调注入 | main |
| `PetWindow.swift` | 宠物窗口 (borderless, transparent, floating+1) | main |
| `OverlayWindow.swift` | 多屏全屏遮罩 | main |
| `DonationWindow.swift` | 捐赠对话框 | main |
| `ImagePicker.swift` | NSOpenPanel → Application Support | main |
| `HotKey.swift` | Carbon EventHotKeyRef | main（Carbon callback dispatch 到 main） |

**所有 AppKit 层方法应该标 `@MainActor`（Swift GDLTDD §1）。当前代码没标，但 Timer 已经在 main run loop，所以实际上都跑在 main。加 `@MainActor` 是**编译时保证**，不是运行时必需。

### 层间契约

```
AppDelegate                         CycleController (@MainActor)
    │  inject onPhaseChange ──────→  phase 翻转时调
    │  inject onTick ────────────→  每秒倒计时调
    │
    └───→ PetWindow / OverlayWindow / DonationWindow (@MainActor)
          （只在 closure 里调，不 import 进 CycleController）
```

domain 不知道 window、不知道 tray、不知道 Timer 是谁调的它 — 它只暴露 `advance(seconds:)` 和两个闭包钩子。

## 六、test.sh 约定（GDLTDD §5 + Swift §5 工具链）

```bash
swiftc -O -target arm64-apple-macosx13.0 \
    Sources/CountdownText.swift \
    Sources/PetConfig.swift \
    Sources/CycleController.swift \
    Sources/DonationContent.swift \
    Sources/Shortcut.swift \
    Tests/main.swift \
    -o /tmp/eyepet-tests && /tmp/eyepet-tests
```

**规则**：
- 每个要测的 domain 文件必须只 `import Foundation`（不能 `import AppKit`，否则编译失败）
- 不依赖 SPM，一条 `swiftc` 命令编所有 headless 文件
- `Tests/main.swift` 里手写 `expect(_:_:_:)` 断言，exit code 1 表示有失败
- 在 GitHub Actions `macos-latest` (arm64) runner 上跑 — arm64 target 13.0 在那台机器上能编
- Intel target `x86_64-apple-macosx13.0` 只有 `macos-13` runner（稀缺资源）能编

## 七、新增功能的 Swift GDLTDD 流程（必须遵守）

```
Step 1. 文档先行 + 签名先行
  └─ 在 .planning/phases/XX-*-PLAN.md 或 SPEC.md 写清楚：
       - 做什么
       - 从 Electron / Rust 哪行来
       - 为什么这样设计（不是另一种设计）
       - 用户可见的行为边界
  └─ 在 Swift 源文件里写 /// 和显式签名
       body 留 fatalError("todo: ...") —— Swift GDLTDD skeleton stub
       /// 里必须引用来源：/// port of web/lib/xxx.js:NNN

Step 2. 三个问题过一遍
  └─ 对每个 type/func：What does it do? Who uses it? Why exists?
  └─ 记录在 skeleton review log 里

Step 3. headless 测试（如果是 Foundation-only）
  └─ 把新源文件加进 test.sh 编译列表
  └─ 空 shape 测试先写 —— bind function 到显式签名：
       let _: (Int, Int) -> Bool = SomeType.compareValues
       （签名漂移 → 编译失败，这就是 skeleton 阶段的测试）
  └─ 再写真正的 expect(...) 断言
  └─ bash EyePetSwift/test.sh 全绿

Step 4. 接 AppKit（如果需要）
  └─ 标 @MainActor
  └─ 用 weak / unowned 处理 Timer closure
  └─ 不 import AppKit 进 domain

Step 5. GitHub Actions CI 验证
  └─ push branch → release.yml build jobs
  └─ artifacts 能下载解压
```

## 八、禁止事项（从 GDLTDD 原版继承 + Swift 特有）

1. ❌ 不要让 domain 层 `import AppKit` — 否则无法 headless test
2. ❌ 不要让 domain 层直接读 `Date()` / `Timer` — 通过 `advance(seconds:)` 推进
3. ❌ 不要让 domain 层调 window/tray — 通过闭包通知 AppDelegate
4. ❌ 不要注释掉公开 API 方法 — 没有调用 ≠ 应该被注释
5. ❌ 不要写 `_x` 来 silence `unused variable` — 那是唯一信号
6. ❌ 不要预加空壳字段 — 真正需要时再加
7. ❌ 不要在未确认方案前改生产代码 — 先问用户
8. ❌ Swift 特有：不要忘记 Timer closure 里的 `[weak self]` — 循环引用会导致 self 永不释放
9. ❌ Swift 特有：不要用 `#[derive(Default)]` Swift 等价 `Default` 协议自动合成 — 手写 `static let default` 并说清楚来源

## 九、文件布局参考

```
EyePetSwift/
├── build.sh            ← swiftc 编 + 手写 Info.plist + ad-hoc sign
├── test.sh             ← headless 测试（纯 Foundation 文件）
├── Sources/
│   ├── main.swift            ← 入口（AppKit，特殊）
│   ├── AppDelegate.swift     ← 壳 + 回调注入（@MainActor）
│   ├── CountdownText.swift   ← domain（Foundation only，可测）
│   ├── PetConfig.swift       ← domain（Foundation only，可测）
│   ├── DonationContent.swift ← domain（Foundation only，可测）
│   ├── Shortcut.swift        ← domain（Foundation only，可测）
│   ├── CycleController.swift ← domain + advance()（Foundation only + @MainActor）
│   ├── PetWindow.swift       ← view（AppKit，@MainActor）
│   ├── PetView.swift         ← view（AppKit）
│   ├── PetImageView.swift    ← view（AppKit）
│   ├── OverlayWindow.swift   ← view（AppKit，@MainActor）
│   ├── OverlayView.swift     ← view（AppKit）
│   ├── DonationWindow.swift  ← view（AppKit）
│   ├── ImagePicker.swift     ← AppKit + UserDefaults（GUI 选图）
│   └── HotKey.swift          ← Carbon + AppKit（注册）
└── Tests/
    └── main.swift            ← headless 断言（纯 Foundation，全源文件编译进来）
```

## 十、测量记录（Swift 版首次）

> Rust skill 的 "Measured in a Rust rewrite" 部分记录了 plushie 重写的 5 个具体发现。Swift 版需要自己的测量。目前记录以下已发生事件：

### M1 — CycleController pause→resume 缺 `onPhaseChange`
- 发现方式：人工代码审查（GDLTDD §"Reviewing the skeleton" 流程）
- 修复：在 resume 分支加 `onPhaseChange?(phase)`
- 教训：Swift 代码和 Electron 源码逐行对照时，容易漏掉 "行为等价但表达不同" 的回调触发时机

### M2 — `import AppKit` 混进 domain 层会让 headless test 直接崩
- 发现方式：test.sh 编译失败
- 教训：`swiftc` 拉 AppKit 进 headless binary → 找不到 `NSApplication` → 运行时崩。**分层在 Swift 里就是编译命令里的文件列表** — 不要把 AppKit 源文件加进 test.sh 编译

### M3 — `unused variable` 参数漏了 owner = GDLTDD 信号
- 发现方式：`swiftc -warnings-as-errors` 报 `unused parameter` — 发现 `CycleController.startTimer()` 的一个参数只有签名，没有 body 读取
- 教训：Swift 版和 Rust 版一样 — 不要 rename 成 `_param`，那是唯一暴露 AI 捏造类型的信号

### M4 — Swift GDLTDD 对 AI 特别友好（用户洞察，2026-11-29）

观察：如果 AI 按这份 skill 做 Swift 项目，会比 Rust/Gleam 项目进步快得多。原因：Swift 编译器检查的错误模式，正好是 AI 写 Swift 代码最容易犯的错：

| AI 常犯的错 | Swift GDLTDD 怎么抓 | Rust/Gleam 能抓吗 |
|------------|-------------------|-------------------|
| 漏写方法 / 漏实现 | `protocol` conformance error 直接列清单 | Rust 要额外 `-W clippy::todo`；Gleam 完全抓不到 |
| AppKit 调用不在主线程 | `@MainActor` 编译器拒绝 | Rust 只能 doc 里写（`Send/Sync` 和主线程不是一回事） |
| Timer closure 循环引用 | GDLTDD §三 §3 明确要求 `[weak self]` | Rust 不会让你这么写（Arc<Weak> 是另一套） |
| `import AppKit` 混进 domain | test.sh `swiftc` 编译直接崩 | Rust `cargo test` 会过；Gleam 没 GUI 所以没这问题 |
| 签名和设计漂移 | 空 shape 测试编译失败 | 都有，但 Swift protocol 让签名是第一公民 |
| `///` 空话（"does X"） | 三问题强制引用来源 | 都有 |
| `unused variable` 参数 AI 瞎造了一个 | `swiftc` warning 就是信号 | 都有 |

Swift 独有的四个编译器强制工具：**protocol（skeleton gap）+ @MainActor（线程安全）+ #if DEBUG（编译期开关）+ weak/unowned（内存安全）**。这四个加起来覆盖 AI 写 AppKit 代码时约 80% 的常见错误，而且全是编译器拒绝，不是靠纪律。

→ 这个洞察本身应该指导未来 skill 设计：**skill 的规则应该尽量映射到编译器能检查的东西，而不是纯文本纪律**。Rust skill 里的 `clippy::todo` 和 `missing_docs` 也是这个思路，但 Swift 在 AppKit 领域有更多可以编译器化的规则。

---

*本文档 = Swift 版 GDLTDD 权威。所有新增 domain 逻辑必须遵守 §七 的流程。*
*Canonical file: 等 gl-center 同步后 hard link 过去。*
*Rust 权威：`docs/rust-document-led-tdd.SKILL.md`（origin/develop 分支 hard link）。*
