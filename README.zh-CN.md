# 护眼Pet 🐾

> 桌宠，每 20 分钟提醒你眺望远处 20 秒。

用 Rust + [plushie](https://plushie-ui.dev) 重写，替代原来的 Electron 版。plushie 是基于 iced 的原生 GUI 框架：**不嵌入 Chromium**，整个应用就是一个二进制。

---

## 编译与运行

需要 Rust 1.95+（edition 2024）与 macOS。

```bash
cargo run                 # 开发运行
cargo test                # 跑测试（不需要显示器）
cargo build --release     # 产物在 target/release/eyepet
```

第一次编译会拉取 plushie 及其渲染器依赖，比较久。

运行后应用**没有 Dock 图标**，只在菜单栏右侧留一个图标：

| 操作 | 效果 |
| --- | --- |
| 左键点菜单栏图标 | 显示宠物 |
| 右键点菜单栏图标 | 打开菜单 |
| 在宠物上按住拖动 | 移动宠物（位置会被记住） |
| 点宠物上的「开始护眼」 | 进入 20 分钟工作阶段 |

菜单里还有：暂停/继续、休息浮层开关、倒计时、更换宠物照与图标、修改问候语、赞赏、退出。

---

## 项目结构

```
src/
  main.rs              入口：建托盘图标，然后交给 plushie
  domain/              纯逻辑，不碰 GUI
    cycle.rs           20 分钟 / 20 秒的状态机与效果
    config.rs          设置的读写
    clock.rs           可注入的时钟（测试用固定时钟）
  app/                 把 domain 的效果变成窗口与命令
    mod.rs             模型、事件处理、视图
    pet_view.rs        宠物窗口的内容
    overlay_view.rs    休息浮层
    dialog.rs          问候语框、赞赏框
    drag.rs            拖动宠物
    window.rs          窗口的创建
    paths.rs           资源与设置文件的路径
  tray/                macOS 菜单栏项（不走窗口系统）
backend/               旧的 Python 后端，保留未用
```

---

## plushie 移植中遇到的技术难点

记录在这里，因为这些都不是「读文档就能解决」的。

### 1. 菜单栏图标：plushie 和 iced 都没有系统托盘 API

用 `tray` crate（`NSStatusItem`）自己实现。`NSStatusItem` 属于主线程，所以应用必须以 **direct 模式**运行 plushie（渲染器与 app 同进程同线程），托盘图标才能在窗口系统启动前建好。

### 2. 托盘菜单位置：三套坐标系

菜单要落在鼠标点击处，中间却隔着三层坐标系：

- **AppKit** 把 `at:` 当作菜单**左上角**，屏幕坐标，原点在左下；
- **`tray-menu`** 会把收到的 y 翻一次：`CGDisplayPixelsHigh - y`；
- **`NSEvent`** 报告鼠标时原点在**左下**。

而 `tray` crate 给的点击位置是**物理像素**（Retina 上 ×2），`tray-menu` 翻的却是**逻辑高度**，两者对不上——菜单会跑到屏幕外。

解决办法：不用 `tray` 的位置，自己用 `NSEvent::mouseLocation()` 量，并**转成左上角原点**再交给 `tray-menu`，让它那一次翻转正好还原成 AppKit 要的。翻转用与 `tray-menu` 完全相同的 `CGDisplayPixelsHigh`，两边就对齐了。

因为菜单截不了图（没有录屏权限），这套结论是用一个 Swift 探针直接调 AppKit、再用 `CGWindowListCopyWindowInfo` 量菜单窗口位置**实测**出来的：请求 (923.4, 314.5) → 菜单左边缘落在 923、顶边缘落在 319。

### 3. 拖动宠物：`Command::drag_window` 在 macOS 上不可能生效

原生拖动是 `NSWindow.performWindowDragWithEvent(currentEvent)`，而 `currentEvent` 只在鼠标事件**分发中**才非空。iced 会把**所有窗口动作延后**到引发它的事件结束之后才执行（`iced_winit` 源码注释：*"Defer all window actions to avoid compositor race conditions"*），那时 `currentEvent` 已是 `nil`，winit 的 `drag_window` 直接返回 `Err(Ignored)`，**屏幕上没有任何提示**。

于是手写拖动，和 Electron 版一样（`web/index.html:340-355`）：按下时记住光标相对窗口左上角的偏移，之后窗口跟着光标走。

**跟随用 16ms 的定时器，而不是指针自己的移动事件**：指针移动事件一旦光标离开窗口就停止到达，而触摸板快速滑动时，光标会在手指停下之前就滑出 200×260 的窗口。拖动结束也不靠 release 事件（那时可能已经收不到），而是**问系统左键是否还按着**。

### 4. 窗口尺寸与位置属性名和直觉不一样

- 渲染器读的是 `width` / `height` 两个属性，**不读 `size`**。只设 `size` 的话，宠物会留在一个 800×600 的窗口里。
- `position` 属性要么写字符串 `"centered"`，要么写 `{x, y}` 对象；**数组会被忽略**，窗口就会开在屏幕中央。宠物因此是在窗口 `Opened` 之后用 `Command::move_window` 摆到位的。

### 5. 窗口之间没有父子关系

Electron 版的对话框用 `parent: win` 建在宠物之上。plushie 没有这个概念，只有 `Normal` / `AlwaysOnTop` / `AlwaysOnBottom` 三档。

于是：**对话框打开时，宠物降到 `Normal` 层级**，对话框保持在 `AlwaysOnTop`。否则宠物（置顶、200×260、又在屏幕正中）会把对话框整个盖住——赞赏框里的二维码就是这样看不见的。

### 6. 对话框的开关 = 在不在视图列表里

渲染器会关掉所有不在视图列表里的窗口。所以「打开对话框」就是把它放进列表，「关闭」就是拿出来，没有单独的显示/隐藏状态需要同步。

### 7. 文本框是受控组件

`text_input` 的编辑器缓冲区在每次重建 widget 时都由 `value` 属性重新播种。所以模型必须持有草稿文本，每次按键事件都要写回模型，否则下一次渲染会把旧文本放回去。

---

## 与 Electron 版的行为差异（如实说明）

| | 说明 |
| --- | --- |
| 菜单栏 vs Dock | 只有菜单栏图标，没有 Dock 图标。 |
| `Cmd+Shift+E` 全局快捷键 | **没有移植**，plushie 目前没有全局热键的 API。 |
| 休息浮层 | 只覆盖**主显示器**。plushie 无法枚举显示器（`monitor_size` 只报一个窗口所在屏幕的尺寸）。单屏机器上与原版一致。 |
| 宠物初始位置 | 原版用显示器的 *work area*（不含 Dock 和菜单栏），这里用整块显示器，宠物会略低一点。 |
| 浮层期间 | 浮层只挡住主显示器，多屏时其它屏不受影响。 |

---

## 待评审的临时决策

> **`tray::TrayIcon` 在 macOS 上其实不是 `Send`。**
> `tray` crate 的文档说自己是线程安全的，但它的 macOS 实现持有 `MainThreadMarker`，因此既不是 `Send` 也不是 `Sync`。
>
> **当前的临时做法**：把托盘图标放进 `thread_local!` 的 `RefCell<Option<Tray>>`，并提供 `install` / `take` / `put` / `with` 四个函数。类型系统因此能说清楚「只有主线程能碰它」，而不是只写在注释里。
>
> **为什么可以接受**：这个应用的一切本来就在主线程上——这正是选择 plushie direct 模式的原因（托盘图标必须在窗口系统启动前、在主线程建好）。打开菜单时会把图标 `take()` 出来、关掉后再 `put()` 回去，因为菜单是模态的、它自己会跑一个事件循环。
>
> **待评审的点**：这个做法把「只有主线程」这一事实写进了类型，而不是靠约定。如果将来要支持多线程（例如把文件对话框放到后台），需要重新评估。

---

## 许可

见仓库中的 LICENSE 文件。
