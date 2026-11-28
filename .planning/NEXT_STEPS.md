# Next Steps — Rust 迁移后续工作

> 创建日期：2026-11-28
> 前置文档：`RUST_MIGRATION_AUDIT.md`（功能差异评审）
> 进度基线：rust-review 分支已修 D1（移除无效 App 图标菜单项）、D2（补回双击气泡）

---

## 阻塞性产品决策（必须先拍板）

- [ ] **Q1 是否保留 Netlify 落地页？**
  - 保留 → `backend/`（Python FastAPI 图片处理）+ `netlify.toml` + `web/` 落地页重建
  - 舍弃 → 三者在清理阶段删除
- [ ] **Q2 是否近期做 macOS `.app` / DMG 打包？**
  - 是 → 保留 `build/icon.icns` + `build/icon.iconset/`，后续补 `.github/workflows/release.yml`
  - 否 → 清理阶段删 `build/`
- [ ] **Q3 休息遮罩：保持增强（🌿文字+倒计时）还是回退纯灰？**
  - Rust 当前是"🌿 该让眼睛歇歇啦" + 大号倒计时文字
  - develop 是纯灰色遮罩 `rgba(128,128,128,0.55)` 无任何文字

---

## 待修复的功能偏离

### D3 自动更新（需重新设计发布管道）

**develop 实现**：`main.js:389-423` 用 electron-updater，`.github/workflows/release.yml` 用 tauri-action 打 DMG
**Rust 现状**：无任何更新机制、无 CI 工作流

**工作项**：
1. 新建 `.github/workflows/release.yml`：`cargo build --release` → （用 `create-dmg`）→ 上传 artifact
2. 新建 `.github/workflows/build.yml`：PR 时跑 `cargo test` + `cargo check`
3. Rust updater 选型：`tauri-plugin-updater` 不适用（不用 Tauri），考虑 `auto-updater` crate 或 GitHub Releases + Sparkle
4. 在 `Cargo.toml` 加资源 manifest（appcast.xml 位置）
5. 弹窗逻辑移植：`update-available` 弹 MessageBox、`update-downloaded` 弹「立即重启/稍后」

### D4 休息遮罩（产品决策 Q3）

若决策回退纯灰，改 `src/app/overlay_view.rs`：
- 移除 `.text("🌿  该让眼睛歇歇啦")` 和倒计时文字容器
- 保留 `rgba(128,128,128,0.55)` 纯色背景

---

## plushie 硬限制的缓解工作

### F2 全局快捷键 ⌘⇧E（优先级：低）

**develop**：`main.js:425` `globalShortcut.register('CommandOrControl+Shift+E', toggle show/hide)`

**方案**：用 `hotkey` crate（或 `nsevent` crate）绑定 Carbon hotkey，在 plushie 窗口外监听。
- 新增依赖：`hotkey`（`cargo add hotkey`）
- 在 `src/main.rs` 启动时注册，退出时 unregister
- callback 里模拟 `TrayAction::ShowPet/HidePet` 的切换逻辑
- **风险**：macOS 需要辅助功能权限（`Accessibility`）才能注册全局 hotkey，首次启动会弹授权提示

### F3/F5 多显示器遮罩（优先级：低，工作量大）

**develop**：`overlay-manager.js:createOverlayWindows` 遍历 `screen.getAllDisplays()`，每个显示器一个 BrowserWindow

**方案**：
- 用 `display-info` crate（或 `CGDisplayCopyAllDisplayModes` via `core-graphics` crate）枚举显示器
- 每个显示器创建一个 plushie window，`set_ignore_mouse_events(true)`
- monitor 变化时（显示器插拔）重建 overlay windows
- **风险**：plushie 0.7 是否支持多窗口管理？需实测

### F4 初始位置用工作区（优先级：中）

**develop**：`workAreaSize`（扣除 Dock/菜单栏）
**Rust**：`Monitor::primary().bounds` 返回整屏尺寸

**方案**：
- 检查 plushie 0.7 是否有 `Monitor::work_area()` 方法
- 若无，用 `core-graphics` crate 手动取 `CGDisplayCopyWorkArea`
- 或者硬编码 Dock 高度（macOS 固定值 24pt）

---

## 清理旧文件（按 RUST_MIGRATION_AUDIT.md 阶段执行）

### 阶段 1：迁移资源（前置：无决策依赖）

- [ ] 把 `web/assets/` 5 张图迁到根 `assets/`
- [ ] 更新 `src/app/paths.rs::asset_dirs()` 查找顺序
- [ ] `cargo run` 验证默认图、托盘图标、捐赠码正常加载
- [ ] 提交：`move default images out of web/assets/`

### 阶段 2：删除安全项（前置：阶段 1 完成 + Q1 决策）

- [ ] 删除 3.1 的 18 项：`main.js`、`package.json`、`pnpm-*`、`.npmrc`、`test.js`、`test/`、`scripts/package.sh`、`web/index.html`、`web/overlay.html`、`web/input-dialog.html`、`web/upgrade-dialog.html`、`web/preload.js`、`web/dialog-preload.js`、`web/donation-qrcode.jpeg`、`web/lib/`、`REVIEW.md`、`.github/`
- [ ] 根据 Q1 结果删除 `web/`、`netlify.toml`、`backend/`
- [ ] 根据 Q2 结果删除 `build/`
- [ ] `cargo test` + `cargo run` 验证
- [ ] 提交：`remove old Electron files`

### 阶段 3：收尾

- [ ] 更新 `SPEC.md` 技术栈章节为 Rust + plushie
- [ ] 精简 `.gitignore`：移除 `node_modules/`、`dist/`、`npm-debug.log*`
- [ ] 更新 `README.md` 的「Honest differences」章节，反映 Q1/Q2/Q3 决策 + D3 进度
- [ ] `cargo test` + `cargo build --release` 全绿
- [ ] 提交：`update docs and gitignore for Rust-only project`

---

## 里程碑建议

| 里程碑 | 完成标志 |
|---|---|
| M1 清理完成 | 旧 Electron 文件全部删除，`cargo test` 绿，Q1-Q3 决策落地 |
| M2 发布就绪 | `.github/workflows/release.yml` 可产出 DMG，D3 updater 最小实现 |
| M3 对齐原始体验 | F2/F4 缓解（全局快捷键 + 工作区坐标） |

---

## 参考位置速查

| 功能 | develop | Rust |
|---|---|---|
| 菜单 | `web/lib/tray-manager.js:buildMenu` | `src/tray/menu.rs::describe` |
| 状态机 | `web/lib/state-machine.js` | `src/domain/cycle.rs` |
| 遮罩 | `web/lib/overlay-manager.js` + `web/overlay.html` | `src/app/overlay_view.rs` |
| 双击气泡 | `web/index.html:333-335,506-512` | `src/app/pet_view.rs::speech_bubble` |
| 快捷键 | `main.js:425` | 缺失（F2） |
| auto-updater | `main.js:389-423` | 缺失（D3） |
| CI | `.github/workflows/*.yml` | 缺失 |
