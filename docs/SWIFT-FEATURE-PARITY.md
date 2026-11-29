# Swift 版功能对齐（相对 Electron 原版）

本文件是 DLTDD 的"文档先行"产物：先把 Electron 原版的用户可见功能逐条写清楚，
标出 Swift 版现状，再决定补什么。所有 Electron 行为都来自 `electron-version` 分支
commit `7d25af73`，引用格式为 `文件:行`。Swift 现状来自 `EyePetSwift/Sources/`。

## 对齐表

| # | Electron 功能 | 来源 | Swift 现状 | 结论 |
|---|---|---|---|---|
| 1 | 菜单栏图标旁显示倒计时 `mm:ss`，SLEEPING/RESTING 时每秒刷新 | `web/lib/tray-manager.js:44-53,62,66-76` | `AppDelegate.swift:45-47,88-93` 有 `onTick` → `statusItem?.button?.title`，但托盘长度是 `squareLength`（`AppDelegate.swift:28`），没有 `variableLength`，且前缀是 emoji + 完整 `mm:ss` | **已实现但可能显示异常**：需要实测菜单栏是否真的显示；对齐 Electron 用 `variableLength` + 纯 `mm:ss` |
| 2 | 悬停提示 `护眼Pet  倒计时: mm:ss` / `已暂停` / `--:--` | `web/lib/tray-manager.js:23-42,59` | 无 tooltip | 缺失，补 |
| 3 | 显示宠物 / 隐藏宠物（两个独立菜单项） | `web/lib/tray-manager.js:154-155` | 合并为"显示/隐藏宠物"（`AppDelegate.swift:64`） | 功能等价，暂不强行拆 |
| 4 | 倒计时只读菜单项（点不了） | `web/lib/tray-manager.js:157` | 无，倒计时只在图标旁 | 可选，低优先 |
| 5 | 暂停/继续 | `web/lib/tray-manager.js:159-168` | `AppDelegate.swift:66,146-148` 有 | 已做 |
| 6 | 屏幕遮罩开关 | `web/lib/tray-manager.js:169-175` | `AppDelegate.swift:68,150-153` 有 | 已做 |
| 7 | 个性化 → 更换20分钟宠物照 | `web/lib/tray-manager.js:178` + `main.js:133-136` | 无 | 缺失，中优先 |
| 8 | 个性化 → 更换20秒宠物照 | `web/lib/tray-manager.js:179` + `main.js:138-141` | 无 | 缺失，中优先 |
| 9 | 个性化 → 更换顶部图标 | `web/lib/tray-manager.js:180` + `main.js:143-154` | 无 | 缺失，中优先 |
| 10 | 个性化 → 更换App图标 | `web/lib/tray-manager.js:181` + `main.js:156-162` | 无 | 缺失，中优先 |
| 11 | 个性化 → 修改问候语（默认"我是安球，阿弥陀佛。"） | `web/lib/tray-manager.js:182` + `main.js:196-202` | 无 | 缺失，中优先 |
| 12 | ☕ 支持开发者 → 400×550 窗口，¥2.88 支付宝收款码 `assets/donation-qrcode.jpeg` | `web/lib/tray-manager.js:185` + `main.js:204-281` | 无（资源已在 bundle 里） | **缺失，用户点名要补** |
| 13 | Quit 退出 | `web/lib/tray-manager.js:187-190` | `AppDelegate.swift:81,166-168` 有 | 已做 |
| 14 | 休息阶段换图 `angel-wakeup.png` | Electron `web/index.html` resting 状态 | `PetWindow.setResting` 有 | 已做 |
| 15 | 宠物拖动并保存位置 | `main.js:283-304` `savedPosition` | `PetWindow.swift:86-90,131-151` 有 | 已做 |
| 16 | 可选休息提示音 | Electron 无 | `AppDelegate.swift:70-76,133-139` 有（默认关） | Swift 增强，保留 |

## 第一轮已完成（已提交前工作区）

菜单栏倒计时 #1 + tooltip #2 + 支持开发者 #12 已实现，19 个 headless 断言全绿。
用户已肉眼确认倒计时显示正常。

## 第二轮：把 Electron 全部功能做齐、并修正 Electron 的不完善处

用户要求："其他原来 electron 中有的设计，你也要做，并且做完善，因为 electron 某些功能可能不完善，比如支持作者这部分。"

### 未做项与 Electron 行为（引用）

- **个性化 5 项**（#7-#11）：Electron 用 `dialog.showOpenDialog` 选图（`main.js:110-131`），
  复制到 `userData/<configKey><ext>` 并写 `config.json`（`main.js:121-129, config.js:19-24`）。
  - 睡觉图 → `sleepImage`（20 分钟），休息图 → `restImage`（20 秒），页面通过 `config-change` 换图（`index.html:273-279`）。
  - 顶部图标 → `trayIcon`，裁方缩到 18pt 后 `tray.setImage`（`main.js:143-154`）。
  - App 图标 → `appIcon`，`app.dock.setIcon`（`main.js:156-162`）。
  - 问候语 → `greetingText`，用文本输入框改，默认"我是安球，阿弥陀佛。"（`main.js:196-202`）。
- **问候屏**（`index.html:212-216`，`main.js:387` `sm.startGreeting()`）：启动先进 greeting 状态，
  显示宠物图 + 问候语 + "开始护眼"按钮，点了才进周期。
- **全局快捷键** `Command+Shift+E` 显示/隐藏宠物窗口（`main.js:425-433`）。
- **自动更新**：Electron 用 electron-updater 自动下载（`main.js:389-423`）；Swift/Rust 走自己的更新器。

### Electron 的不完善处 → Swift 的完善标准

| Electron 缺陷 | 证据 | Swift 完善标准 |
|---|---|---|
| 支持作者二维码可能是空图却不提示 | `main.js:222-223` 只读文件转 dataURL，无存在性检查；`:270` 直接塞进 `<img>` | 资源缺失时显示明确文字提示，不显示破图 |
| 捐赠窗口标题栏/无父窗口关系混乱 | `main.js:206-220` `parent: win` 但 win 在 greeting 阶段可能是主窗口 | Swift 用独立普通窗口，`isReleasedWhenClosed=false`，复用不重复创建 |
| 自定义图片无格式/大小校验 | `main.js:120-130` 只按扩展名复制 | 校验文件可读、是有效图片，失败时保留原图并提示 |
| 问候语无长度限制 | `main.js:196-202` 直接存字符串 | 限制长度并去掉换行，避免撑破托盘/问候屏 |
| 顶部图标换图后无回退 | `main.js:143-154` setImage 后无法恢复默认 | 菜单提供"恢复默认" |

### Swift 实现策略（本轮）

1. **配置层**：`PetConfig` 纯逻辑 —— 默认问候语、配置键、图片目标文件名生成、中文文案。
   headless 测试覆盖：默认问候语、扩展名解析、非法文件名、长度截断。
2. **个性化菜单**：用 AppKit `NSOpenPanel` 选图；复制进 `Application Support/EyePet/`；
   存 `UserDefaults`；失败时 `NSAlert` 提示且保留原值。
   - 睡觉图/休息图 → `PetWindow` 用 `setImages(work:rest:)` 热替换。
   - 顶部图标 → `AppDelegate` 重建 `statusBarImage()`。
   - App 图标 → 评估：换运行中 App 的 Dock 图标需 `NSApp.applicationIconImage`，
     对 LSUIElement 无 Dock 图标，此菜单项对当前形态无意义。**本轮不做**，在文档记为"形态不适用"。
   - 问候语 → 一个 `NSAlert` 文本框，不新增 SwiftUI；默认"我是安球，阿弥陀佛。"。
3. **问候语（用户已定）**：不做 Electron 那种拦截式启动屏、不用点"开始护眼"。
   把"我是安球，阿弥陀佛。"显示在**遮罩上"该让眼睛歇歇啦"下方**，或缓慢飘动。
   这样更自然，且不改变启动即进入周期的行为。默认文案沿用 Electron。
4. **更换App图标（用户已定）**：要做。理由：既然支持用户换宠物图，
   App 图标也应能对应替换。用 `NSApp.applicationIconImage` 设置；LSUIElement 下
   当前无 Dock 图标，但设置仍然有效于 Finder/关于对话框/将来形态。
5. **全局快捷键** `Command+Shift+E`：用 AppKit `NSEvent.addLocalMonitorForEvents` 或
   `Carbon` 注册热键。这个不改启动形态，本轮可做，先写可测的按键匹配纯函数。
6. **支持作者完善**：按上表修资源缺失提示、窗口复用。
7. **配置存储（用户已定）**：按 Apple 惯例 —— 偏好设置用 `UserDefaults`，
   用户图片文件存 `~/Library/Application Support/EyePet/`。不照搬 Electron 的 config.json。

## 第二轮实现结果（DLTDD 完成）

- `PetConfig.swift`：默认问候语、配置键、图片文件名、问候语 trim+截断。headless 测试通过。
- `Shortcut.swift` / `HotKey.swift`：Command+Shift+E 热键。纯函数测试通过；Carbon **注册监听**，不注入输入。
- `ImagePicker.swift`：NSOpenPanel 选图 → 校验是真图片 → 存 `~/Library/Application Support/EyePet/`，
  defaults 存路径；失败用 NSAlert 提示且保留原值。
- `PetWindow.reloadImages()`：睡觉/休息图热替换，保留当前阶段。
- `AppDelegate` 个性化子菜单 6 项：换20分钟图 / 换20秒图 / 换顶部图标 / 换App图标 / 改问候语 / 恢复默认。
- `OverlayWindow.setGreeting()`：问候语显示在遮罩"该让眼睛歇歇啦"下方（用户定的位置，无启动拦截屏）。
- 支持作者完善：`DonationWindow` 二维码缺失时显示文字提示而非破图。
- `test.sh` 现有 26 个 headless 断言，全部通过；`build.sh` 编译+签名通过。

## 可测设计（先于实现）

- `PetConfig`：默认问候语常量、图片目标文件名 `<key><ext>`、问候语截断长度、配置键名。
- 快捷键匹配：纯函数判断 NSEvent flags+key 是否为 Command+Shift+E。
- 所有测试 headless：只用 Foundation，不开窗口、不发全局输入。

## 回读核对

- Electron 倒计时：`tray-manager.js:23-28` `formatRemaining` 用 `Math.ceil(ms/1000)`、padStart(2,'0')；`:44-53` `getCountdownCompactText` 只在 SLEEPING/RESTING 返回时间，否则空串；`:62` macOS 走 `tray.setTitle`。
- Swift 倒计时：`AppDelegate.swift` 已改 `variableLength` + `CountdownText`，用户确认显示正常。
- Electron 捐赠：`main.js:267-275` 文案 "☕ 请作者喝杯咖啡" / "¥2.88" / "扫码即可支持，无需注册或激活码"；`:222` 资源路径 `assets/donation-qrcode.jpeg`。
- Electron 个性化：`main.js:110-131` 选图复制到 userData；`config.js:19-24` 写 JSON；`index.html:273-292` 应用配置。
- Electron 问候屏：`index.html:212-216` + `main.js:387` 启动进 greeting。
- Electron 快捷键：`main.js:425-433` `CommandOrControl+Shift+E`。
- 约束：不注入全局 CGEvent/AX 输入；不做启动流程改动除非用户确认。
