//! The two windows the menu bar can open on top of the pet.
//!
//! Implements `.planning/phases/05-plushie-rust/05-05-PLAN.md`.
//!
//! The Electron app opens a second `BrowserWindow` for the greeting text
//! (`main.js:164-202`) and a third for the donation code
//! (`main.js:204-281`). In plushie they are two more windows in the view,
//! opened on demand.
//!
//! # How a window is opened and closed here
//!
//! The renderer closes every window that is no longer in the view list
//! (`plushie-renderer-lib`'s window sync). So "open the dialog" means "put
//! its window in the view list", and "close the dialog" means "take it out
//! again". There is no separate show/hide state to keep in step.

use plushie::prelude::*;

use crate::app::EyePet;
use crate::app::paths::asset_path;

/// The id of the greeting dialog's window.
pub const GREETING_WINDOW_ID: &str = "greeting_dialog";

/// The id of the donation dialog's window.
pub const DONATION_WINDOW_ID: &str = "donation_dialog";

/// The id of the greeting dialog's text field.
pub const GREETING_INPUT_ID: &str = "greeting_input";

/// The id of the greeting dialog's confirm button.
pub const GREETING_OK_ID: &str = "greeting_ok";

/// The id of the greeting dialog's cancel button.
pub const GREETING_CANCEL_ID: &str = "greeting_cancel";

/// The id of the donation dialog's QR code.
pub const DONATION_QR_ID: &str = "donation_qr";

/// The id of the donation dialog's amount.
pub const DONATION_AMOUNT_ID: &str = "donation_amount";

/// The width of the greeting dialog, in logical pixels.
///
/// The Electron dialog is 340 by 130 (`main.js:167`).
pub const GREETING_WIDTH: f32 = 340.0;

/// The height of the greeting dialog, in logical pixels.
///
/// The Electron dialog is 340 by 130 (`main.js:167`).
pub const GREETING_HEIGHT: f32 = 130.0;

/// The width of the donation dialog, in logical pixels.
///
/// The Electron dialog is 400 wide (`main.js:206`).
pub const DONATION_WIDTH: f32 = 400.0;

/// The height of the donation dialog, in logical pixels.
///
/// The Electron dialog is 400 wide and as tall as its content
/// (`main.js:206-212`). Here the height is fixed, because the poster is
/// shown at its own shape rather than squashed into a square.
pub const DONATION_HEIGHT: f32 = 640.0;

/// The width of the donation poster, in logical pixels.
///
/// The poster is 725 by 1086 pixels -- a portrait, not a square. The
/// Electron version put it in a 280 by 280 box, which stretched it. Here
/// it keeps its shape, so the code in it stays readable.
pub const DONATION_QR_WIDTH: f32 = 240.0;

/// The height of the donation poster, in logical pixels.
///
/// 240 times 1086 over 725 is 359.6, so 360 keeps the shape.
pub const DONATION_QR_HEIGHT: f32 = 360.0;

/// The amount the donation dialog asks for.
///
/// The Electron dialog asks for two yuan and eighty-eight fen
/// (`main.js:220`).
pub const DONATION_AMOUNT: &str = "¥2.88";

/// The name of the QR code image in the assets directory.
const DONATION_QR_IMAGE: &str = "donation-qrcode.jpeg";

/// A window the user has asked for.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Dialog {
    /// The window that changes the greeting the pet says.
    ///
    /// The text being typed is carried along, because the text field is
    /// controlled: what the user has typed so far has to come back from
    /// the model on the next frame, or the field would show the old text
    /// again after every keystroke.
    Greeting {
        /// The text in the field right now.
        draft: String,
    },

    /// The window that shows the donation code.
    Donation,

    /// The window that shows the auto-update state.
    ///
    /// Phase 3. Lives in a state machine:
    ///
    /// ```text
    ///   Checking → Available ──[Cancel]──→ (close)
    ///       │        │
    ///       │        └─[Update Now]──→ Downloading
    ///       │                             │
    ///       ├─[no update]──→ UpToDate ──→ (close)
    ///       └─[error]───→ Error ──────→ (close)
    /// Available ──[Cancel]──→ (close)
    /// ```
    Update {
        /// Current phase of the update flow.
        state: UpdateState,
    },
}

/// Where the update dialog is in its little state machine.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum UpdateState {
    /// GitHub API call in flight; the user sees "正在检查...".
    Checking,

    /// A newer release exists; `latest` carries what we found.
    Available {
        /// Current version of this binary (from `CARGO_PKG_VERSION`).
        current: String,
        /// Latest tag without the `v` prefix, e.g. `"3.1.0"`.
        latest: String,
        /// Changelog markdown from the release body.
        body: String,
        /// Size of the zip, in bytes -- shown to the user.
        size: u64,
        /// The URL we will download from if the user confirms.
        download_url: String,
    },

    /// We are up to date; the dialog tells the user and closes on OK.
    UpToDate {
        current: String,
    },

    /// The download is in flight -- cannot cancel mid-flight.
    Downloading {
        latest: String,
    },

    /// Something went wrong during check or download.
    Error {
        message: String,
    },
}

/// The greeting dialog: a text field with the current greeting in it, and
/// a cancel button and a confirm button.
///
/// READS: the model's draft text.
/// WRITES: nothing.
///
/// Ports `showTextInputDialog` (`main.js:164-202`) and the markup of
/// `web/input-dialog.html`: a single-line field, then the two buttons on
/// the right.
pub fn greeting_window(model: &EyePet) -> WindowBuilder {
    window(GREETING_WINDOW_ID)
        .title("修改问候语")
        .width(GREETING_WIDTH)
        .height(GREETING_HEIGHT)
        .resizable(false)
        .level(WindowLevel::AlwaysOnTop)
        .child(greeting_body(model))
}

/// The greeting dialog's contents.
///
/// READS: the model's draft text.
/// WRITES: nothing.
fn greeting_body(model: &EyePet) -> View {
    container()
        .id("greeting_body")
        .padding(Padding::all(20.0))
        .width(Fill)
        .height(Fill)
        .background(Color::hex("#f5f5f5"))
        .child(
            column()
                .id("greeting_column")
                .spacing(12.0)
                .width(Fill)
                .height(Fill)
                .child(
                    text_input(GREETING_INPUT_ID, model.greeting_draft())
                        .placeholder("请输入问候语")
                        .size(14.0)
                        .padding(Padding::new(8.0, 10.0, 8.0, 10.0))
                        .width(Fill)
                        .on_submit(true),
                )
                .child(
                    row()
                        .id("greeting_buttons")
                        .spacing(8.0)
                        .align_x(Align::End)
                        .width(Fill)
                        .children([
                            View::from(
                                button(GREETING_CANCEL_ID, "取消").style(cancel_button_style()),
                            ),
                            View::from(button(GREETING_OK_ID, "确定").style(ok_button_style())),
                        ]),
                ),
        )
        .into()
}

/// The donation dialog: the QR code, and the amount it asks for.
///
/// READS: nothing.
/// WRITES: nothing.
///
/// Ports `showDonationDialog` (`main.js:204-281`). The Electron version
/// builds the whole window as a `data:text/html` URL with the QR code
/// embedded as a base64 data URL; here the QR code is an image widget
/// pointing at the file in the assets directory.
pub fn donation_window() -> WindowBuilder {
    window(DONATION_WINDOW_ID)
        .title("支持开发者 - EyePet")
        .width(DONATION_WIDTH)
        .height(DONATION_HEIGHT)
        .resizable(false)
        .level(WindowLevel::AlwaysOnTop)
        .child(donation_body())
}

/// The donation dialog's contents.
///
/// READS: the filesystem, for the QR code.
/// WRITES: nothing.
fn donation_body() -> View {
    let qr_path = asset_path(DONATION_QR_IMAGE);
    let qr_source = qr_path.to_string_lossy().into_owned();

    container()
        .id("donation_body")
        .align_x(Align::Center)
        .align_y(Align::Center)
        .padding(Padding::all(24.0))
        .width(Fill)
        .height(Fill)
        .background(Gradient::linear_from_angle(
            45.0,
            vec![(0.0, Color::hex("#667eea")), (1.0, Color::hex("#764ba2"))],
        ))
        .child(
            column()
                .id("donation_column")
                .align_x(Align::Center)
                .spacing(8.0)
                .width(Fill)
                .children([
                    View::from(
                        text("☕ 请作者喝杯咖啡")
                            .id("donation_title")
                            .size(24.0)
                            .color(Color::white()),
                    ),
                    View::from(
                        text(DONATION_AMOUNT)
                            .id(DONATION_AMOUNT_ID)
                            .size(32.0)
                            .color(Color::white()),
                    ),
                    View::from(
                        container()
                            .id("donation_qr_frame")
                            .padding(Padding::all(20.0))
                            .background(Color::white())
                            .border(Border::new().radius(12.0))
                            .shadow(
                                Shadow::new()
                                    .color(Color::rgba(0.0, 0.0, 0.0, 0.2))
                                    .offset(0.0, 8.0)
                                    .blur_radius(32.0),
                            )
                            .child(
                                image(&qr_source)
                                    .id(DONATION_QR_ID)
                                    .width(DONATION_QR_WIDTH)
                                    .height(DONATION_QR_HEIGHT)
                                    .content_fit(ContentFit::Contain)
                                    .alt("支付宝收款码"),
                            ),
                    ),
                    View::from(
                        text("感谢您使用 EyePet！")
                            .id("donation_thanks")
                            .size(14.0)
                            .color(Color::white()),
                    ),
                    View::from(
                        text("您的支持是我持续更新的动力 💪")
                            .id("donation_motivation")
                            .size(14.0)
                            .color(Color::white()),
                    ),
                    View::from(
                        container()
                            .id("donation_note")
                            .padding(Padding::all(10.0))
                            .background(Color::rgba(255.0, 255.0, 255.0, 0.2))
                            .border(Border::new().radius(8.0))
                            .child(
                                text("💡 扫码即可支持，无需注册或激活码")
                                    .id("donation_note_text")
                                    .size(12.0)
                                    .color(Color::white()),
                            ),
                    ),
                ]),
        )
        .into()
}

/// The cancel button's grey.
///
/// READS: nothing.
/// WRITES: nothing.
///
/// Ports `.cancel` from `web/input-dialog.html:35`: a grey `#ddd` button
/// with dark text.
fn cancel_button_style() -> Style {
    StyleMap::new()
        .background(Color::hex("#dddddd"))
        .text_color(Color::hex("#333333"))
        .border(Border::new().radius(6.0))
        .into()
}

/// The confirm button's blue.
///
/// READS: nothing.
/// WRITES: nothing.
///
/// Ports `.ok` from `web/input-dialog.html:34`: a `#007AFF` button with
/// white text.
fn ok_button_style() -> Style {
    StyleMap::new()
        .background(Color::hex("#007AFF"))
        .text_color(Color::white())
        .border(Border::new().radius(6.0))
        .into()
}

// ── Update dialog (Phase 3) ────────────────────────────────────────────

/// The id of the update dialog window.
pub const UPDATE_WINDOW_ID: &str = "update_dialog";
pub const UPDATE_INSTALL_ID: &str = "update_install";
pub const UPDATE_CANCEL_ID: &str = "update_cancel";
pub const UPDATE_OK_ID: &str = "update_ok";

const UPDATE_WIDTH: f32 = 400.0;
const UPDATE_HEIGHT: f32 = 260.0;

/// The update dialog: shows what state the auto-update is in.
pub fn update_window(model: &EyePet) -> WindowBuilder {
    window(UPDATE_WINDOW_ID)
        .title("检查更新")
        .width(UPDATE_WIDTH)
        .height(UPDATE_HEIGHT)
        .resizable(false)
        .level(WindowLevel::AlwaysOnTop)
        .child(update_body(model))
}

fn update_body(model: &EyePet) -> View {
    let Dialog::Update { state } = &model.dialog.as_ref().unwrap() else {
        unreachable!();
    };

    let body_text = match state {
        UpdateState::Checking => "正在检查最新版本...".to_string(),
        UpdateState::Available { current, latest, size, .. } => format!(
            "📦 EyePet v{latest} 已发布！\n当前版本: v{current}\n下载大小: {}",
            format_bytes(*size)
        ),
        UpdateState::UpToDate { current } => format!("✨ 已是最新版本 v{current}"),
        UpdateState::Downloading { latest } => format!("正在下载 v{latest}，下载完成后将自动重启..."),
        UpdateState::Error { message } => format!("❌ 更新失败\n{message}"),
    };

    // Buttons depend on state.
    let buttons: Vec<View> = match state {
        UpdateState::Available { .. } => vec![
            View::from(button(UPDATE_CANCEL_ID, "取消").style(cancel_button_style())),
            View::from(button(UPDATE_INSTALL_ID, "立即更新").style(ok_button_style())),
        ],
        UpdateState::UpToDate { .. } | UpdateState::Error { .. } => vec![
            View::from(button(UPDATE_OK_ID, "关闭").style(ok_button_style())),
        ],
        UpdateState::Checking | UpdateState::Downloading { .. } => {
            vec![] // no buttons while in flight
        }
    };

    let mut col = column()
        .id("update_column")
        .spacing(16.0)
        .width(Fill)
        .height(Fill)
        .child(
            text("EyePet 自动更新")
                .id("update_title")
                .size(18.0)
                .weight(FontWeight::Bold),
        )
        .child(
            text(&body_text)
                .id("update_body")
                .size(14.0)
                .wrap(true),
        );

    if !buttons.is_empty() {
        col = col.child(
            row()
                .id("update_buttons")
                .spacing(8.0)
                .align_x(Align::End)
                .width(Fill)
                .children(buttons),
        );
    }

    container()
        .id("update_body_container")
        .padding(Padding::all(20.0))
        .width(Fill)
        .height(Fill)
        .background(Color::hex("#ffffff"))
        .child(col)
        .into()
}

/// Format byte count as e.g. "14.2 MB" or "256 KB".
fn format_bytes(bytes: u64) -> String {
    const KB: u64 = 1024;
    const MB: u64 = KB * 1024;
    const GB: u64 = MB * 1024;

    if bytes >= GB {
        format!("{:.1} GB", bytes as f64 / GB as f64)
    } else if bytes >= MB {
        format!("{:.1} MB", bytes as f64 / MB as f64)
    } else if bytes >= KB {
        format!("{:.0} KB", bytes as f64 / KB as f64)
    } else {
        format!("{bytes} B")
    }
}
