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
