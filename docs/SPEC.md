# 护眼Pet / EyePet — 产品规格书 v2.0

> 2026-12 更新：从 Rust + plushie 重写为 **Swift + AppKit**（v4.x）。
> 本文件保留**产品设计**（用户看到什么、能做什么）。**实现细节**（窗口系统、托盘、20/20/20 状态机）在 README.md 的 "Layout" 章节。

## 1. Concept & Vision

**产品名称**：护眼Pet / EyePet

**一句话描述**：用一只桌面宠物提醒你每 20 分钟休息眼睛，治愈又实用。

**核心体验**：
- 一只可爱的宠物长期在你的 Mac 桌面上"生活"
- 安静时轻微浮动，每 20 分钟主动找你互动，提醒你望远护眼
- 支持上传自家宠物照片替换默认形象
- 护眼提醒就像宠物自发的关心，而不是闹钟的机械通知

**用户情绪**：温暖、被治愈、"这只好可爱，我要每天看到它"

---

## 2. 核心功能

### 2.1 护眼提醒系统
- 每 **20 分钟**触发一次休息提醒（遵循 20-20-20 法则）
- 提醒时全屏遮罩覆盖**所有显示器**（Swift AppKit 遍历 NSScreen.screens），宠物**不强制移回屏幕中央**（保持用户上次拖动的位置）
- 休息持续 **20 秒**，结束后自动进入下一个周期
- 可通过托盘菜单暂停 / 继续

### 2.2 桌面宠物（核心交互）
- 宠物在桌面浮动（**无边框透明窗口**，始终置顶；拖拽由 NSPanel + 鼠标事件处理）
- 窗口整体 **88% 不透明度**，背后桌面隐约可见
- 可拖动位置（位置自动记住）
- 休息时有点头动画，日常状态轻微浮动

### 2.3 宠物外观系统
- 默认提供 1 种预设宠物形象（安球）
- 用户可通过托盘菜单分别上传两张图片：
  - **20 分钟睡觉图**：日常陪伴状态
  - **20 秒休息图**：提醒休息时的唤醒状态
- 同时可替换菜单栏图标和 .app 图标

### 2.4 个性化设置（托盘菜单）
右键托盘图标 → 个性化：
- 更换 20 分钟宠物照（睡觉状态图）
- 更换 20 秒宠物照（休息状态图）
- 更换顶部图标（菜单栏图标）
- 更换 App 图标
- 修改问候语（默认"我是安球，阿弥陀佛。"）

### 2.5 系统托盘
- **倒计时实时显示**在图标旁（`mm:ss` 格式）
- **右键单击**显示菜单：
  - 显示 / 隐藏宠物
  - 暂停 / 继续
  - 屏幕遮罩开关
  - 个性化子菜单
  - （声音开关）
  - ☕ 支持开发者
  - 退出
- **全局快捷键**：`⌘?` 暂停/继续（默认，可通过 Shortcut.swift 修改）

### 2.6 自动更新（待实现）
- 启动时 + 每 24 小时后台检查一次 GitHub Release
- 托盘菜单 → 检查更新 → 即时检查
- 发现新版本时弹窗提示版本号和更新说明
- 确认后下载对应架构的 .app zip，自动替换并重启

---

## 3. 已知限制

| 限制 | 原因 | 影响 |
|---|---|---|
| 无 Dock 图标 | Info.plist `LSUIElement=true` | 正常设计，就是托盘 app（Cmd-Tab 也看不到） |
| 窗口初始位置用整屏而非工作区 | 无 Dock/menu bar 区域探测 | 可能有点低 |
| 自动更新未实现 | Swift 重写后 Phase 3 功能还没移植 | 需要手动去 GitHub Releases 下载 |
| GREETING 状态未实现 | CycleController 只有 work/rest，没有初始问候屏 | 启动直接进入 20 分钟周期，没有"开始护眼"按钮 |
| 跨平台仅 macOS | AppKit 是 macOS-only 框架 | 目前仅 macOS；Windows/Linux 不在 roadmap 内 |

---

## 4. 技术方案

### 4.1 桌面客户端（macOS）
**语言 / 框架**：Swift 6 + AppKit（NSApplication, NSStatusItem, NSWindow, NSScreen）
**构建**：Plain `swiftc`，无 SwiftPM、无 Xcode 项目
**入口**：`main.swift` — 创建 `NSApplication` + `AppDelegate` + `NSStatusItem`

**窗口规格**：
- 宠物窗口：200 × 260 px，**无边框** + 透明背景 + 始终置顶（`NSWindow` / `NSPanel`）
- 遮罩窗口：覆盖**所有显示器**全屏（遍历 `NSScreen.screens` 为每块屏建一个窗口），**无边框**，靠显隐切换

**状态机**（`CycleController.swift`，无外部依赖）：

| 状态 | 描述 |
|---|---|
| SLEEPING (.work) | 20 分钟倒计时中 |
| RESTING (.rest) | 20 秒休息中，全屏遮罩 |
| PAUSED | 已暂停，保留剩余时间 |

**配置持久化**：用户自定义图片、图标、问候语保存在 `~/Library/Application Support/EyePet/`（`PetConfig.swift`），用 UserDefaults + 文件系统双轨

**资源加载顺序**（`PetConfig.swift`）：
1. `EYEPET_ASSETS` 环境变量（测试用）
2. `.app bundle`: `Contents/Resources/`
3. 源码树 fallback：`./assets/`（项目根）

**热键**（`HotKey.swift`）：`EventHotKeyInstall`（Carbon API），注册全局热键 + EventHandlerRef 回调

### 4.2 自动更新（Rust 版已实现，Swift 版待移植）
**后端**：GitHub Releases API（`https://api.github.com/repos/{owner}/{repo}/releases/latest`）
**分发**：`bash EyePetSwift/build.sh intel` + `bash EyePetSwift/build.sh arm64`，GitHub Actions 上双 runner 构建并发布 Release zip

CI 工作流（`.github/workflows/release.yml`）：
```
tag push → 触发 release.yml
    ↓
macos-13 runner → build.sh intel → x86_64 .app (target 13.0, gate 15.0)
macos-latest runner → build.sh arm64 → arm64 .app (target+gate 26.0)
    ↓
ubuntu-latest → 下载两个 artifact → zip → softprops/action-gh-release
```

---

## 5. 商业化路径

**推荐方案**：免费桌面端获取用户 → 小红书内容（宠物+Q版图对比）→ 引流微信私域 → 付费定制 Q 版宠物图（19.9 元/张）

**小红书内容方向**：
- "我的桌面有一只自己的宠物！用自家猫狗生成的 Q 版桌面宠物"
- "每天对着电脑，眼睛还好吗？"
- **关键词**：Mac桌面宠物、自家宠物Q版、护眼提醒、办公室好物

> 注：原 Electron 版有 Web 落地页（Netlify）和 Python FastAPI 图片处理后端，v1.1 起已从仓库移除。桌面端不再集成图片处理功能。

---

## 6. 产品路线图

### ✅ Phase 1（Electron 版，已上线）
- [x] Electron 桌面客户端
- [x] 20 分钟 / 20 秒护眼周期
- [x] 全屏遮罩（支持多显示器）
- [x] 系统托盘（倒计时、暂停/继续、个性化）
- [x] 自定义宠物图片、图标、问候语
- [x] 快捷键显隐
- [x] Python 后端（去背景 + Q版化）
- [x] Web 落地页（Netlify）

### ✅ Phase 2（Rust 重写，2026 v3.0.4）
- [x] Rust + plushie 原生重写（无 Chromium）
- [x] 20/20/20 状态机 + 倒计时显示
- [x] 托盘（倒计时、暂停/继续、个性化、对话框）
- [x] 自定义图片、图标、问候语（FileDialog）
- [x] 拖拽位置自动保存
- [x] 双击宠物气泡提示
- [x] 休息时不强制跳屏幕中央
- [x] 宠物窗口 88% 不透明度
- [x] GitHub Actions CI（arm64 + x86_64 native runner）
- [x] macOS 15 Sequoia 托盘初始化修复（NSApplication bootstrap 在 NSStatusItem 之前）

### ✅ Phase 3（自动更新，Rust 版 2026 v3.1.1）
- [x] 托盘菜单 → 检查更新 → GitHub Release 检查
- [x] 新版本弹窗（版本号、更新说明、取消/更新）
- [x] 下载 zip 到 `~/Library/Caches/EyePet/`
- [x] 解压 + 替换 + 重启
- [x] 启动时自动检查（24 小时节流）
- [x] 清理 cargo-bundle，GitHub Actions 直接组 .app

### ✅ Phase 4（Swift + AppKit 重写，2026 v4.0.0）
- [x] Swift 6 + AppKit，无 Electron / Chromium / plushie
- [x] Plain `swiftc` 构建，无需 Xcode 项目
- [x] 多屏全屏遮罩（NSScreen.screens 遍历）
- [x] 全局热键（EventHotKeyInstall）
- [x] 完整个性化：睡觉图 / 休息图 / 托盘图标 / App 图标 / 问候语
- [x] 捐赠窗口 + QR 码
- [x] CycleController.advance(seconds:) headless 测试入口 + Swift GDLTDD 协议骨架
- [x] 移除菜单中的测试入口
- [x] GitHub Actions：Intel `macos-13` runner → target 13.0 / gate 15.0；arm64 `macos-latest` → target+gate 26.0
- [x] .app icon（CFBundleIconFile + build/icon.icns）

### 🔲 Phase 5（Swift 版自动更新移植）
- [ ] GitHub Releases API fetch（URLSession + JSON Decodable）
- [ ] 版本号 semver 比较
- [ ] 下载 zip 到 cache + 解压 + 替换 .app + relaunch（LaunchServices）
- [ ] 托盘菜单"检查更新"接线
- [ ] 启动时自动检查 + 24 小时节流
- [ ] 更新进度 UI（后台弹窗）

### 🔲 Phase 6（功能增强）
- [ ] GREETING 初始状态（启动先显示问候屏 + "开始护眼"按钮）
- [ ] 左键单击托盘切换宠物显隐（当前只有右键菜单）
- [ ] 可配置提醒间隔（15/20/30/45/60 分钟）
- [ ] 更多预设宠物形象
- [ ] 登录启动项设置
- [ ] 护眼次数统计面板

### 🔲 Phase 7（增长）
- [ ] 小红书账号启动
- [ ] 付费 Q 版图定制服务（单独 Web 项目）

---

## 7. 技术栈总结

| 层 | 技术 |
|---|---|
| 语言 | Swift 6 |
| 桌面客户端 | AppKit（NSApplication, NSWindow, NSStatusItem, NSScreen） |
| 构建 | Plain `swiftc`（无 SwiftPM、无 Xcode 项目） |
| 全局热键 | Carbon `EventHotKeyInstall` |
| 状态机 | CycleController 纯 Swift 枚举 + Timer（无外部状态库） |
| 配置持久化 | UserDefaults + 文件拷贝，路径 `~/Library/Application Support/EyePet/` |
| 资源加载 | `.app bundle Contents/Resources/` |
| CI/CD | GitHub Actions（Intel `macos-13` + arm64 `macos-latest` + Ubuntu release） |
| 分发 | `.app` bundle（Info.plist + Resources + ad-hoc codesign） |

---

## 8. 文件结构

```
yourPetLovesYourEyes/
├── README.md                       ← GitHub 项目说明（含构建和布局）
├── EyePetSwift/
│   ├── Sources/
│   │   ├── main.swift              ← 入口：NSApplication + AppDelegate
│   │   ├── AppDelegate.swift       ← 托盘、宠物、遮罩、CycleController 接线
│   │   ├── CycleController.swift   ← 20/20/20 状态机（纯逻辑，advance(seconds:) 可 headless 测）
│   │   ├── PetWindow.swift         ← 无边框宠物窗口（拖拽、透明度、浮动）
│   │   ├── OverlayWindow.swift     ← 多屏全屏休息遮罩（NSScreen.screens）
│   │   ├── DonationWindow.swift    ← 捐赠 QR 码对话框
│   │   ├── DonationContent.swift   ← 捐赠窗口字符串常量
│   │   ├── PetConfig.swift         ← UserDefaults + Application Support 路径
│   │   ├── ImagePicker.swift       ← NSOpenPanel + 拷贝自定义图片
│   │   ├── CountdownText.swift     ← mm:ss 格式化
│   │   ├── HotKey.swift            ← Carbon EventHotKeyInstall 封装
│   │   └── Shortcut.swift          ← 默认热键定义（⌘?）
│   ├── Tests/
│   │   └── main.swift              ← Headless 测试入口（只编译无 GUI）
│   ├── build.sh                    ← 本地 + CI 构建脚本（swiftc + .app 组装 + codesign）
│   └── test.sh                      ← Headless 测试脚本
├── build/
│   ├── icon.icns                   ← .app 图标（Rust 版遗留，Swift 版沿用）
│   ├── Info.plist                  ← 旧模板，build.sh 运行时会重写 bundle 内的 Info.plist
│   └── icon.iconset/               ← icns 源文件（多尺寸 PNG）
├── assets/                         ← 项目根资源
│   ├── angel.png                   ← 默认宠物（睡觉 20min）
│   ├── angel-wakeup.png            ← 默认宠物（休息 20sec）
│   ├── angelicon.PNG               ← 菜单栏图标
│   ├── icon.png                    ← 备用图标
│   └── donation-qrcode.jpeg        ← 捐赠二维码
├── .github/
│   └── workflows/
│       └── release.yml             ← CI：tag push → Intel + arm64 build → zip → GitHub Release
├── docs/
│   ├── SPEC.md                     ← 本规格书
│   ├── SWIFT-FEATURE-PARITY.md     ← Swift vs Electron 功能对齐表
│   └── SWIFT-GDLTDD.md             ← Swift GDLTDD 方法论（protocol as skeleton）
└── .planning/
    ├── BRIEF.md                    ← 原始产品简报
    ├── ROADMAP.md                  ← 路线图
    └── BRIEF.tauri-archived.md     ← 废弃的 Tauri 方案（仅归档）
```
