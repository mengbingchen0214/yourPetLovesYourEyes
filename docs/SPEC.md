# 护眼Pet / EyePet — 产品规格书 v1.1

> 2026-11 更新：从 Electron + JS 重写为 **Rust + plushie**。
> 本文件只保留**产品设计**（用户看到什么、能做什么）。**实现细节**（窗口系统、托盘、20/20/20 状态机）在 README.md 的 "Layout" 和 "The hard parts of using plushie" 章节。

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
- 提醒时全屏遮罩覆盖**主显示器**（plushie 限制，不支持多显示器枚举），宠物**不强制移回屏幕中央**（保持用户上次拖动的位置）
- 休息持续 **20 秒**，结束后自动进入下一个周期
- 可通过托盘菜单暂停 / 继续

### 2.2 桌面宠物（核心交互）
- 宠物在桌面浮动（**带系统标题栏的透明普通窗口**，始终置顶；由 macOS 原生拖动）
- 窗口整体 **88% 不透明度**，背后桌面隐约可见
- 可拖动位置（位置自动记住）
- 双击宠物显示气泡提示
- 睡觉状态有轻微浮动动画，休息状态有点头动画

### 2.3 宠物外观系统
- 默认提供 1 种预设宠物形象（安球）
- 用户可通过托盘菜单分别上传两张图片：
  - **20 分钟睡觉图**：日常陪伴状态
  - **20 秒休息图**：提醒休息时的唤醒状态
- 同时可替换菜单栏图标

### 2.4 个性化设置（托盘菜单）
右键托盘图标 → 个性化：
- 更换 20 分钟宠物照（睡觉状态图）
- 更换 20 秒宠物照（休息状态图）
- 更换顶部图标（菜单栏图标）
- 修改问候语（首次启动欢迎文字）

### 2.5 系统托盘
- **左键单击**：显示 / 隐藏宠物窗口
- **右键单击**显示菜单：
  - 显示 / 隐藏宠物
  - 倒计时实时显示
  - 暂停 / 继续
  - 屏幕遮罩开关
  - 个性化子菜单
  - 检查更新（→ 自动下载 GitHub Release 的 .app）
  - 退出

### 2.6 自动更新
- 启动时 + 每 24 小时后台检查一次 GitHub Release
- 托盘菜单 → 检查更新 → 即时检查
- 发现新版本时弹窗提示版本号和更新说明
- 确认后下载对应架构的 .app zip，自动替换并重启

---

## 3. 已知限制（plushie / macOS 框架约束）

| 限制 | 原因 | 影响 |
|---|---|---|
| 无 Dock 图标 | plushie `direct` 模式无 dock tile API | 正常设计，就是托盘 app |
| 遮罩仅覆盖主显示器 | plushie 不能枚举显示器 | 外接屏幕上看不到遮罩 |
| 窗口初始位置用整屏而非工作区 | 无 Dock/menu bar 区域探测 | 可能有点低 |
| 全局快捷键（⌘⇧E）未移植 | plushie 无全局 hotkey API | 只有托盘菜单切换 |
| App 图标（Dock 图标）菜单项已移除 | LSUIElement=true 本来就不显示 Dock 图标 | 菜单项是空操作 |
| 跨平台支持 | objc2-* 是 macOS-only crates，缺 cfg guard | 目前仅 macOS；Windows/Linux 留社区 PR |

---

## 4. 技术方案

### 4.1 桌面客户端（macOS）
**框架**：Rust + [plushie](https://plushie-ui.dev)（原生 GUI，基于 iced，无 Chromium）
**托盘**：`tray` + `tray-menu` crates（NSStatusItem）
**窗口规格**：
- 宠物窗口：200 × 260 px 内容区，**带系统标题栏**（由 macOS 原生拖动）、透明背景、始终置顶
- 遮罩窗口：覆盖主显示器全屏、**无边框**、始终置顶；窗口常驻，靠内容切换显隐

**状态机**：

| 状态 | 描述 |
|---|---|
| GREETING | 初始状态，显示问候语和「开始护眼」按钮 |
| SLEEPING | 20 分钟倒计时中，宠物在 home spot 随机位置浮动 |
| RESTING | 20 秒休息中，全屏遮罩，宠物保持原位 |
| PAUSED | 已暂停，保留剩余时间 |

**配置持久化**：用户自定义图片和问候语保存在 `~/Library/Application Support/EyePet/config.json`

**资源加载顺序**（`src/app/paths.rs`）：
1. `EYEPET_ASSETS` 环境变量（测试用）
2. `.app bundle`: `Contents/Resources/assets/`
3. 裸 binary 运行时：`./assets/`
4. 源码树 fallback：`./assets/`（项目根）

### 4.2 自动更新
**后端**：GitHub Releases API（`https://api.github.com/repos/{owner}/{repo}/releases/latest`）
**分发**：macOS arm64 + x86_64 两个 native runner 在 CI 上编 .app zip
**流程**：
```
定时触发 → 请求 latest release → 比较 tag_name vs Cargo.toml version
    ↓ 版本不同
弹窗提示 → 用户确认 → 下载 .zip 到 ~/Library/Caches/EyePet/
    ↓
解压 → open 新 .app（macOS Gatekeeper 处理）
```

---

## 5. 商业化路径

**推荐方案**：免费桌面端获取用户 → 小红书内容（宠物+Q版图对比）→ 引流微信私域 → 付费定制 Q 版宠物图（19.9 元/张）

**小红书内容方向**：
- "我的桌面有一只自己的宠物！用自家猫狗生成的 Q 版桌面宠物"
- "每天对着电脑，眼睛还好吗？"
- **关键词**：Mac桌面宠物、自家宠物Q版、护眼提醒、办公室好物

> 注：原 Electron 版有 Web 落地页（Netlify）和 Python FastAPI 图片处理后端，v1.1 起已从仓库移除。桌面端不再集成图片处理功能——纯 Rust 实现不含 Python 依赖。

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

### ✅ Phase 2（Rust 重写，2026 v3.0.1）
- [x] Rust + plushie 原生重写（无 Chromium）
- [x] 20/20/20 状态机 + 倒计时显示
- [x] 托盘（倒计时、暂停/继续、个性化、对话框）
- [x] 自定义图片、图标、问候语（FileDialog）
- [x] 拖拽位置自动保存
- [x] 双击宠物气泡提示
- [x] 休息时不强制跳屏幕中央
- [x] 宠物窗口 88% 不透明度
- [x] GitHub Actions CI（arm64 latest + x86_64 15+ native runner）
- [x] 删除旧 Electron 文件（25 项）
- [x] 删除 Web 落地页 + Python backend（Q1 决策：不保留 Netlify）
- [x] macOS 15 Sequoia 托盘初始化修复（NSApplication bootstrap 在 NSStatusItem 之前）

### ✅ Phase 3（自动更新，2026 v3.1.0）
- [x] 托盘菜单 → 检查更新 → GitHub Release 检查
- [x] 新版本弹窗（版本号、更新说明、取消/更新）
- [x] 下载 zip 到 `~/Library/Caches/EyePet/`
- [x] 解压 + 替换 + 重启
- [x] 启动时自动检查（24 小时节流，可在设置中关闭）
- [x] 清理 ~~cargo-bundle~~ 打包（GitHub Actions 直接组 .app，arm64 + x86_64 双 runner）

### 🔲 Phase 4（跨平台）
- [ ] `Cargo.toml` objc2-* 依赖加 `cfg(target_os = "macos")`
- [ ] `src/tray/mod.rs` / `src/app/display.rs` 加 cfg guard，Windows/Linux 用 `tray` crate 等价 API
- [ ] Windows tray-menu popup_position 实现
- [ ] Linux StatusNotifierItem 验证
- [ ] CI 加 Windows + Linux build job

### 🔲 Phase 5（功能增强）
- [ ] 可配置提醒间隔（15/20/30/45/60 分钟）
- [ ] 更多预设宠物形象
- [ ] 登录启动项设置
- [ ] 护眼次数统计面板

### 🔲 Phase 6（增长）
- [ ] 小红书账号启动
- [ ] 付费 Q 版图定制服务（单独 Web 项目）
- [ ] 护眼次数统计面板

---

## 7. 技术栈总结

| 层 | 技术 |
|---|---|
| 桌面客户端 | Rust + plushie 0.7.1（基于 iced） |
| 托盘 | `tray 0.1.2` + `tray-menu 0.1.2` + `objc2-app-kit` / `objc2-core-graphics` |
| 图片解码 | `image 0.25` |
| 状态机 | 纯 Rust 枚举 + 模式匹配（无外部状态库） |
| 配置持久化 | JSON（serde）写入 `~/Library/Application Support/EyePet/config.json` |
| 自动更新 | GitHub Releases API + reqwest + zip |
| CI/CD | GitHub Actions（arm64 macOS-latest + x86_64 macOS-15 native runner） |
| 分发 | `.app` bundle（Info.plist + assets + binary，codesign ad-hoc） |

---

## 8. 文件结构

```
eye-pet/
├── SPEC.md                  ← 本规格书
├── README.md                ← GitHub 项目说明（含架构和 plushie 坑）
├── Cargo.toml               ← Rust 包定义（依赖、bundle 元数据）
├── Cargo.lock               ← 精确依赖锁文件（二进制项目必须提交）
├── src/
│   ├── main.rs              ← 入口：做 NSStatusItem，交 plushie
│   ├── lib.rs               ← 模块导出
│   ├── domain/              ← 纯逻辑，无 GUI 依赖
│   │   ├── cycle.rs         ← 20/20/20 状态机 + effects 枚举
│   │   ├── config.rs        ← 设置读写（JSON 持久化）
│   │   └── clock.rs         ← 可注入时钟（测试用固定时钟）
│   ├── app/                 ← domain effects → plushie windows/commands
│   │   ├── mod.rs           ← model + update + view
│   │   ├── pet_view.rs      ← 宠物窗口（sprite + opacity + speech bubble）
│   │   ├── overlay_view.rs  ← 休息遮罩（全屏 + 文字 + 倒计时）
│   │   ├── dialog.rs        ← 问候 / 捐赠 / 更新对话框
│   │   ├── effects.rs       ← CycleEffect → Command 翻译
│   │   ├── display.rs       ← 主显示器尺寸（CGDisplayBounds）
│   │   ├── window.rs        ← 窗口规格（普通标题栏宠物窗口 + 常驻无边框遮罩 + AlwaysOnTop）
│   │   ├── paths.rs         ← 资源加载顺序 + config dir 路径
│   │   └── images.rs        ← ImageSlot 枚举 + PNG 解码
│   └── tray/                ← macOS 菜单 bar item（NSStatusItem）
│       ├── mod.rs           ← Tray 结构体 + 生命周期（thread_local + take/put）
│       └── menu.rs          ← 菜单定义 + TrayAction 枚举
├── assets/                  ← 项目根资源（Rust 版 canonical 位置）
│   ├── angel.png            ← 默认宠物（睡觉）
│   ├── angel-wakeup.png     ← 默认宠物（休息唤醒）
│   ├── angelicon.PNG        ← 菜单栏图标
│   ├── icon.png             ← 备用图标
│   └── donation-qrcode.jpeg ← 捐赠二维码
├── build/
│   ├── Info.plist           ← .app bundle 元数据（LSUIElement=true）
│   ├── icon.icns            ← .app 图标
│   └── icon.iconset/        ← icns 源文件
├── tests/                   ← 黑盒测试（无 GUI）
│   ├── cycle_behaviour.rs   ← 状态机所有分支
│   ├── tray_menu.rs         ← 菜单项和 develop 一致
│   └── ...
├── .github/
│   └── workflows/
│       └── release.yml      ← CI：arm64 + x86_64 native build + Release
└── .planning/
    ├── RUST_MIGRATION_AUDIT.md  ← Rust 重写 vs develop 分支功能差异
    └── NEXT_STEPS.md            ← 后续路线图
```
