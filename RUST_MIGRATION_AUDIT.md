# EyePet Rust 迁移评审与清理清单

> 评审日期：2026-11-28
> 当前分支：`rust-review`（基于 `use-plushie`，已修 2 处功能偏离）
> 对比基线：**develop 分支的 Electron 实现**（git 确认 `main.js` / `web/lib/*` 在 develop 与 use-plushie 两分支完全一致，基线没跑）

---

## 一、评审基线

| 项 | 内容 |
|---|---|
| 原始实现 | develop 分支：根 `main.js` + `web/` + `web/lib/` + `test/`，Electron + JS |
| 迁移定位 | `.planning/BRIEF.md`：**纯迁移，不新增功能**；"在 Rust 功能完备前不要删除 Electron 实现" |
| 新版实现 | 当前分支：`src/`（Rust + plushie 0.7.1 direct mode） |
| 已知框架限制 | plushie 无 Dock 图标、无全局热键、无法枚举多显示器、无法读取 macOS 工作区（workAreaSize） |

**重要**：SPEC.md 中的"技术栈"章节描述的是 Electron，已过时，但产品愿景（4 状态周期、菜单栏倒计时、休息遮罩、个性化 4 图）依然有效。

---

## 二、功能设计差异（对比 develop 分支）

### 2.1 ✅ 已完整对齐的功能（逐项对比 develop 源码）

| 功能 | develop 实现位置 | Rust 实现位置 | 结论 |
|---|---|---|---|
| 4 状态周期（GREETING → SLEEPING 20min → RESTING 20sec → PAUSED） | `web/lib/state-machine.js` | `src/domain/cycle.rs` | 完全一致 |
| 暂停保留剩余时间、续接从暂停点恢复 | `state-machine.js:pauseCycle/resumeCycle` | `cycle.rs::pause/resume` | 完全一致 |
| 暂停时隐藏遮罩 | `state-machine.js:pauseCycle → overlayManager.hideOverlay` | `src/domain/cycle.rs` | 一致 |
| 菜单栏左键显示宠物、右键菜单 | `web/lib/tray-manager.js:createTray` | `src/tray/menu.rs` + plushie tray handler | 一致 |
| 倒计时显示在菜单栏标题 + tooltip（运行中 mm:ss / 已暂停 / --:--） | `tray-manager.js:getCountdownText/getCountdownCompactText` | `src/app/mod.rs::refresh_countdown` + `TrayAction::SetTitle` | 一致 |
| 菜单完整对齐：显示/隐藏/暂停/屏幕遮罩开关/个性化子菜单/支持开发者/退出 | `tray-manager.js:buildMenu` | `tray/menu.rs:describe`（item for item） | 一致 |
| 个性化 4 图（20min / 20sec / 托盘 / App）+ 问候语持久化 | `main.js:_pickSleepImage 等` + `web/lib/config.js` | `src/app/images.rs` + `src/domain/config.rs` | 一致（App 图标例外，见 2.2 D1） |
| 默认值：`angel.png` / `angel-wakeup.png` / 问候语「我是安球，阿弥陀佛」 | `web/index.html:272-294 applyConfig` | `src/app/pet_view.rs::DEFAULT_SLEEP_IMAGE/DEFAULT_REST_IMAGE` | 一致 |
| 拖拽移动 + 位置持久化 | `main.js:pet-container pointermove` + `config.savePosition` | `src/app/mod.rs::drag_start/drag_continue/move` + 节流写盘 | 行为等价 |
| 宠物窗口：200×260、无边框透明、始终置顶 | `main.js:BrowserWindow` | `src/main.rs::open_pet_window` | 一致 |
| 浮动动画（sleep-float 8px/3s，EaseInOut） | `web/index.html:96-103` CSS | `pet_view.rs::sleep_float` | 一致 |
| 点头动画（rest-nod 3px/4s） | `web/index.html:106-113` CSS | `pet_view.rs::rest_nod` | 一致 |
| 捐赠对话框（¥2.88、二维码、文案） | `main.js:showDonationDialog` | `dialog.rs::donation_window` | 一致 |
| 暂停遮罩（⏸ 已暂停） | `index.html` 有元素但旧版 `handleStateChange` **从未给它加 visible 类**（实际不显示） | `src/app/pet_view.rs::paused` 正确显示 | **修复性偏离**，对齐 SPEC 意图，保留 |
| 退出时清理（state-machine.destroy / tray ticker stop / overlay destroy / shortcut unregister） | `main.js:app.on('before-quit')` | `src/main.rs::on_window_closed` + plushie window drop | 行为等价 |

### 2.2 🔧 已修复的功能偏离（本次在 rust-review 分支修掉）

#### D1：「更换 App 图标」菜单项 — 移除

| 项 | develop | Rust（修前） | Rust（修后） |
|---|---|---|---|
| 菜单项 | `tray-manager.js:buildMenu` 有，调用 `main.js:_pickAppIcon`，后者调 `app.dock.setIcon()` | 菜单项存在，写入 `config.app_icon` 但**全代码库无任何地方读取** → 空操作 | 菜单项移除，`ImageSlot::AppIcon` 变体移除，`TrayAction::PickAppIcon` 移除 |
| 性质 | 真实有效（Electron 有 Dock） | 死功能（plushie 无 Dock） | 对齐"不做无效果的入口"的最小修复原则；`config.app_icon` 字段保留在 domain/config.rs 留作未来 |
| 影响文件 | — | — | `src/tray/mod.rs`、`src/tray/menu.rs`、`src/app/mod.rs`、`src/app/images.rs`、`tests/tray_menu.rs` |

#### D2：双击宠物气泡提示 — 补回

| 项 | develop | Rust（修前） | Rust（修后） |
|---|---|---|---|
| 行为 | `web/index.html:333-335` 注册 `dblclick` 事件调 `showBubble('右键托盘图标查看设置')`（`506-512`），3s 自动消失 | 无双击事件、无气泡组件 | pointer_area 加 `on_double_click(true)`，model 加 `speech_bubble` 字段 + `bubble_expires_millis`，tick() 自动清理过期气泡，update() 匹配 `DoubleClick(PET_SPRITE_ID)` |
| 视觉 | 白色圆角 pill + 软阴影，悬浮在宠物上方 38px | — | plushie `floating().translate_y(-38)` 包 `container`（白色半透明 + shadow），视觉对齐 `#speech-bubble` |
| 影响文件 | — | — | `src/app/mod.rs`、`src/app/pet_view.rs` |

### 2.3 ⚠️ 仍存在的功能偏离（需要继续修）

#### D3：自动更新 — 缺失

| 项 | develop | Rust |
|---|---|---|
| 行为 | `main.js:389-423` 接 `electron-updater`：`autoDownload=true`，`autoInstallOnAppQuit=true`，注册 `update-available`（弹 MessageBox）、`update-downloaded`（弹「立即重启/稍后」）、`error` | 无任何更新机制 |
| 发布管道 | `.github/workflows/release.yml` 有 Tauri `.dmg` 构建（但构建目标是 tauri-action，当前项目已不用 Tauri） | 无 CI 工作流（develop 的 `.github/workflows/` 已在迁移时丢失） |
| 评估 | BRIEF 路线图 Phase 5 列了 "release pipeline" 但未完成。**不是加几行代码能搞定的**——需要重新设计发布流程（appcast？GitHub release？）。 | — |
| 建议 | 单独开一个 phase：先补 `.github/workflows/release.yml`（cargo build → create-dmg → 上传 artifact），再做 updater。当前可视为**有意暂缓**，而非回归。 | — |

#### D4：休息遮罩内容 — 有意偏离

| 项 | develop | Rust |
|---|---|---|
| 行为 | `web/overlay.html` 是**纯灰色遮罩**（`rgba(128,128,128,0.55)`），无文字无倒计时 | `src/app/overlay_view.rs` 加了「🌿 该让眼睛歇歇啦」+ 大号倒计时文字 |
| 性质 | — | 产品增强，非纯迁移；若坚持 BRIEF "纯迁移" 的承诺，应知晓此处视觉与旧版不同 |
| 建议 | 与产品决策：**保持增强**（遮罩信息密度更高，对用户更友好）还是**回退纯灰**（严格对齐）。倾向保持增强，因为是改进而非破坏。 | — |

### 2.4 🧱 框架硬限制（plushie 无对应 API，无法抹平）

这些 README 已声明，但这里补充 develop 实现证据：

| # | 功能 | develop 实现 | plushie 限制 | 可缓解方案 |
|---|---|---|---|---|
| F1 | **Dock 图标** | `main.js` 使用 `app.dock.setIcon()` 支持"更换 App 图标"菜单项 | plushie 无 Dock API（direct mode 纯托盘应用） | 已通过 D1 移除空操作菜单项。真正的 Dock 图标需要切换到 AppKit/Winit window 创建方式，不在 plushie 范围内 |
| F2 | **全局快捷键 ⌘⇧E** | `main.js:425` `globalShortcut.register('CommandOrControl+Shift+E', toggle show/hide)`，`456` `before-quit` 时 `unregisterAll()` | plushie 无全局热键 API，不注册 Carbon hotkey | 需用 `hotkey` crate 注册 Carbon event tap，或自己绑 NSEvent global monitor。优先级低 |
| F3 | **遮罩覆盖所有显示器** | `overlay-manager.js:createOverlayWindows` 遍历 `screen.getAllDisplays()`，每个显示器一个 BrowserWindow | plushie 仅返回主显示器 bounds（`Monitor::primary()`） | 需要多窗口创建 + 位置管理，工作量大。README 已标注 |
| F4 | **宠物初始位置用工作区（扣除 Dock/菜单栏）** | `state-machine.js:getRandomPosition` 用 `workAreaSize`（200×200 工作区） | plushie `Monitor::bounds` 返回整屏尺寸（含 Dock/菜单栏） | 可尝试 `Monitor::work_area()`（plushie 0.7 是否支持待确认），否则在 Rust 里硬编码 Dock 高度偏移 |
| F5 | **休息时其他显示器被遮罩** | F3 的自然延伸 | 同 F3 | 同 F3 |

### 2.5 💀 develop 中存在但从未上线的功能（不算回归）

`web/lib/happiness.js`、`web/lib/license.js`、`web/lib/payment.js` 三个模块 + `test/happiness.test.js` / `test/license.test.js`：

- happiness：宠物亲密度 0-100、心情 emoji、宠物名、休息/暂停/跳过/连续天数统计、随时间衰减。
- license：Free / 14 天 Trial / Pro 三档授权、LemonSqueezy 激活/校验/解绑、机器指纹。

**判定**：从未上线，不算功能缺失：

1. `web/index.html` 中 `#happiness-bar`、`#pet-name-display`、`#mood-emoji` 全部 `display:none !important` 硬隐藏。
2. `web/preload.js` 暴露了 `getLicenseInfo` / `activateLicense` / `getHappinessStatus` / `setPetName` IPC，但 develop 的 `main.js` **没有实现任何对应 handler**（main.js 只注册了 cycle / overlay / 图片 / 问候语 / 退出 + autoUpdater）。
3. SPEC.md 完全没提亲密度、授权、LemonSqueezy。商业化路径只提"付费定制 Q 版图"，非应用内授权。

结论：Rust 版未移植它们是**正确的**。这些旧文件可直接清理（见第三节）。

---

## 三、可清理的旧文件 / 文件夹清单

> ⚠️ **本清单只记录，不执行删除。** 物理删除前请按"前置条件"确认；删除是可逆的（git 可恢复）。

图例：
- ✅ **可安全删除** — Rust 侧零引用，确认无依赖。
- ⚠️ **有条件删除** — 需先完成某步迁移或用户决策。
- 🔶 **建议保留** — 有历史价值或仍可能被用到。

### 3.1 ✅ 可安全删除

| 路径 | 原用途 | 引用检查 | 删除理由 |
|---|---|---|---|
| `main.js` | Electron 主进程 | Rust 不引用；且该文件**引用了根目录不存在的 `./lib/*`**（真实模块在 `web/lib/`），在本分支是**失效孤儿** | 入口已由 `src/main.rs` 取代 |
| `package.json` | Electron 清单 | Rust 用 Cargo.toml，含 electron-builder 配置 | Electron 构建链已死 |
| `pnpm-lock.yaml` / `pnpm-workspace.yaml` / `.npmrc` | pnpm/npm 锁文件与配置 | 项目不再用 Node 工具链 | 死配置 |
| `test.js` | 旧手动诊断脚本 | 非自动化测试 | 已被 `tests/` 的 Rust 集成测试取代 |
| `test/` | 旧 JS 单测（`happiness.test.js`、`license.test.js`、`state-machine.test.js`） | `state-machine.test.js` 的内容已由 `tests/tray_menu.rs` + `tests/cycle.rs` 等覆盖；happiness/license 属未上线功能 | 死测试 |
| `scripts/package.sh` | Electron 打包脚本（操作 `dist/mac-*/护眼Pet.app`） | 引用的产物和资源文件均不存在 | electron-builder 管线已死 |
| `web/index.html` | 旧 Electron 宠物渲染层（含 `window.__TAURI__` 兼容分支） | 已由 `src/app/pet_view.rs` 重建 | 无引用 |
| `web/overlay.html` | 旧纯灰遮罩页 | 已由 `src/app/overlay_view.rs` 重建 | 无引用 |
| `web/input-dialog.html` | 旧问候语输入弹窗 | 已由 `src/app/dialog.rs::greeting_window` 重建 | 无引用 |
| `web/upgrade-dialog.html` | 旧更新弹窗 | 配合未移植的 autoUpdater（D3） | 随 updater 暂缓 |
| `web/preload.js` | IPC 桥（含未上线的 license/happiness API） | plushie 无 webview | 无引用 |
| `web/dialog-preload.js` | 弹窗 IPC 桥 | 同上 | 无引用 |
| `web/donation-qrcode.jpeg` | `web/` 根目录下的捐赠码副本 | Rust 用的是 `web/assets/donation-qrcode.jpeg` | 与 assets 下同名文件重复 |
| `web/lib/` | 旧 JS 模块（`config.js`、`constants.js`、`overlay-manager.js`、`tray-manager.js`、`state-machine.js`、`happiness.js`、`license.js`、`payment.js`） | 逻辑已移植到 `src/domain/` + `src/app/`；其中后三个是从未上线的死功能 | BRIEF 允许功能完备后删除 |
| `REVIEW.md` | 2026-05-05 的旧 Electron 评审 | 内容已过时（误把当前 `src/` 当成遗留副本） | 可替换为本文档 |
| `.github/` 整个目录 | Tauri 构建工作流（build.yml + release.yml） | develop 的 CI 基于 tauri-action，当前项目已不用 Tauri；release.yml 目标 `src-tauri/target/**` 路径不存在 | 死 CI，待新 Rust 发布管线设计后重建 |

### 3.2 ⚠️ 有条件删除

| 路径 | 原用途 | 阻塞原因 | 前置条件 |
|---|---|---|---|
| `web/assets/` | 默认宠物图、托盘图标、捐赠码 | **Rust 运行时依赖它**：`src/app/paths.rs::asset_dirs()` 回退查 `web/assets/`，`cargo run` 时加载 `angel.png` / `angel-wakeup.png` / `icon.png` / `donation-qrcode.jpeg` / `angelicon.PNG` | 先把这些图片迁到新资源目录（如根 `assets/`），更新 `paths.rs::asset_dirs()` 查找顺序，`cargo run` 验证默认图正常后再删 |
| `web/` 整个目录 | 旧渲染层 + 旧 JS 模块 + 资源 | 见上（`web/assets/` 被 Rust 依赖）；且 `netlify.toml` 把 `web` 设为发布目录 | 先完成 `web/assets/` 迁移；再决策**是否还需要 Netlify 落地页** |
| `netlify.toml` | Netlify 部署配置（发布 `web/`） | 若保留落地页则需保留；且当前 `web/index.html` 已是宠物渲染器而非真正的落地页 | 决策：① 不再要落地页 → 删 `netlify.toml` + 整个 `web/`（资产迁移后）；② 仍要落地页 → 保留 `netlify.toml`，但需重建 `web/` 为真正的落地页内容 |
| `build/` | `icon.icns`、`icon.iconset/`、`angelicon.PNG` | Rust 构建当前**不引用**（grep 确认 `src/` 无 `build/`、`icon.icns` 引用）；但若做 `.app` 打包，`icon.icns` 是标配 | 决策：近期是否做 macOS `.app` 打包？是 → 保留 `build/icon.icns` + `icon.iconset/`；否 → 整个 `build/` 可删。`angelicon.PNG` 仅旧版 Dock 用，可先删 |
| `backend/` | Python FastAPI 图片处理（rembg 去背景 + Q 版化） | 服务于落地页（`netlify.toml` 指向的 web 前端） | 决策：是否保留落地页？保留 → 保留 `backend/`；不保留 → 连同 netlify.toml 和 web/ 一起清理 |

### 3.3 🔶 建议保留

| 路径 | 理由 |
|---|---|
| `SPEC.md` | 产品愿景 / 功能清单 / 路线图仍有价值；仅"技术栈"章节（Electron）过时，可后续更新 |
| `.planning/` | 迁移决策记录；`*.tauri-archived.md` 已显式标记归档，保留以备追溯 |
| `README.md` | 已更新为 Rust 版，保留 |
| `.gitignore` | 保留；`/target/` 是 Rust 必需。其中 `node_modules/`、`dist/`、`release/`、`*.dmg` 等 Electron 条目可后续精简，但非必须 |
| `Cargo.toml` / `Cargo.lock` / `rust-toolchain.toml` / `src/` / `tests/` / `target/` | Rust 项目本体，保留 |

---

## 四、清理执行计划（建议）

> 本计划不在本次评审内执行。每个步骤独立可提交，失败可回退。

### 阶段 0 — 决策（阻塞后续步骤）

- [ ] **Q1**：是否保留 Netlify 落地页？
  - 保留 → `backend/`、`netlify.toml`、`web/`（需重建为真正落地页）都保留
  - 舍弃 → 三者在阶段 2 清理
- [ ] **Q2**：近期是否做 macOS `.app` 打包（或 DMG）？
  - 是 → 保留 `build/icon.icns` + `build/icon.iconset/`，后续补 `.github/workflows/release.yml`
  - 否 → 阶段 2 删 `build/`

### 阶段 1 — 迁移资源（前置：阶段 0 Q2 不影响）

- [ ] 把 `web/assets/` 的 5 张图（`angel.png`、`angel-wakeup.png`、`icon.png`、`donation-qrcode.jpeg`、`angelicon.PNG`）迁到根 `assets/`
- [ ] 更新 `src/app/paths.rs::asset_dirs()` 的查找顺序，把新路径放首位
- [ ] `cargo run` 验证默认图、托盘图标、捐赠码正常加载
- [ ] 提交：`move default images out of web/assets/`

### 阶段 2 — 删除安全项（前置：阶段 1 完成 + 阶段 0 Q1 决策）

- [ ] 删除 3.1 的 18 项（`main.js`、`package.json`、`pnpm-*`、`.npmrc`、`test.js`、`test/`、`scripts/package.sh`、`web/index.html`、`web/overlay.html`、`web/input-dialog.html`、`web/upgrade-dialog.html`、`web/preload.js`、`web/dialog-preload.js`、`web/donation-qrcode.jpeg`、`web/lib/`、`REVIEW.md`、`.github/`）
- [ ] 根据 Q1 结果删除 `web/`、`netlify.toml`、`backend/`
- [ ] 根据 Q2 结果删除 `build/`
- [ ] `cargo test` + `cargo run` 验证
- [ ] 提交：`remove old Electron files`

### 阶段 3 — 收尾

- [ ] 更新 `SPEC.md` "技术栈"章节为 Rust + plushie
- [ ] 精简 `.gitignore`：移除 `node_modules/`、`dist/`、`npm-debug.log*` 等 Electron 条目
- [ ] `cargo test` + `cargo build --release` 全绿
- [ ] 提交：`update docs and gitignore for Rust-only project`

### 阶段 4 — 功能出入修复（可选，独立跟踪）

- [ ] D3：自动更新 + 新 CI 工作流（**需单独开一个 phase**，不在本次评审范围内）
- [ ] D4：决定休息遮罩保持增强还是回退纯灰
- [ ] F2：`⌘⇧E` 全局快捷键（优先级低）
- [ ] F3/F5：多显示器遮罩（优先级低，工作量大）
- [ ] F4：初始位置用工作区（可能 plushie 0.7 的 `Monitor::work_area()` 已支持，需实测）
- [ ] 更新 README 的「Honest differences」章节，反映上述决策

---

## 五、附录：本次 rust-review 分支的代码改动

> 已提交 `e4afb53` — `fix: align with original Electron design (develop branch)`
> `cargo test` 通过（10 passed）

| 文件 | 改动 |
|---|---|
| `src/tray/mod.rs` | 移除 `TrayAction::PickAppIcon` 枚举变体 |
| `src/tray/menu.rs` | 移除 `PICK_APP_ICON` 常量、菜单项、`action_of` 映射 |
| `src/app/mod.rs` | 移除 `PICK_APP_ICON_TAG` 常量、`PickAppIcon` handler；新增 `BUBBLE_DURATION_MILLIS` 常量；model 新增 `speech_bubble` + `bubble_expires_millis` 字段；新增 `show_speech_bubble()` + `clear_expired_bubble()` 方法；`tick()` 调用清理；`update()` 匹配 `DoubleClick(PET_SPRITE_ID)` |
| `src/app/images.rs` | 移除 `ImageSlot::AppIcon` 变体、分支、config 写入 |
| `src/app/pet_view.rs` | `pointer_area` 加 `on_double_click(true)`；拆分 `pet_view → bubble_layer`；新增 `speech_bubble()`（白色圆角 pill + 软阴影，floating translate_y(-38)） |
| `tests/tray_menu.rs` | 更新 import、移除 `PICK_APP_ICON` 行、个性化子菜单期望值删掉"更换App图标" |
