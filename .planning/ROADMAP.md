# Roadmap: EyePet — Swift + AppKit

## 现状

Swift 版 EyePet 已重写完成 Phase 1-4（对应 Rust 版 Phase 1-4），功能对齐 Electron 原版 + 额外完善（捐赠窗口资源检测、个性化完整 5 项、问候语在遮罩上）。当前 SPEC.md 的 Phase 5-6 待实现。

## 已完成

| Phase | 内容 | 状态 |
|-------|------|------|
| Phase 1-4 | 护眼提醒、桌面宠物、个性化设置、托盘菜单（完整 5 项）、捐赠窗口、GitHub Actions CI | ✅ 已完成（SPEC.md 第 172-182 行） |

## 待实现（Phase 6 — Swift 功能增强）

按 PLAN 顺序执行，每个 PLAN 独立、可验证：

| PLAN | 功能 | 难度 | 文件 |
|------|------|------|------|
| 06-01 | 遮罩窗口透明度切换（半透明 / 不透明） | 轻 | OverlayOpacityConfig.swift + OverlayWindow + AppDelegate 菜单 |
| 06-02 | 可配置提醒间隔（15/20/30/45/60 分钟） | 中 | IntervalConfig.swift + CycleController.configure() + AppDelegate 菜单 |
| 06-03 | 自动更新（GitHub Releases + semver + 下载 + 替换 + 重启） | 重 | UpdateConfig.swift + UpdateChecker.swift + AppDelegate 菜单 |

## 执行规则

- 纯逻辑先用 headless 测试写绿，再接 AppKit 层（DLTDD）
- 所有设置入口仅在托盘菜单增加子菜单，不新建设置窗口
- 保持零第三方依赖（纯 Foundation + AppKit + /usr/bin/unzip）
- 每个 PLAN 完成后 `test.sh` + `build.sh` 双验证
