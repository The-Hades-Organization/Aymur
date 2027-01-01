//! The sizes of text: 13, 15 and 20, and one number.

use nsh_core::prelude::*;

use super::paint;

pub fn title(t: impl IntoReactive<SharedString>) -> Text {
    text(t)
        .text_size(px(20.0))
        .line_height(px(26.0))
        .font_weight(FontWeight::BOLD)
        .role(AccessibilityRole::Header)
}

pub fn body(t: impl IntoReactive<SharedString>) -> Text {
    text(t).text_size(px(15.0)).line_height(px(21.0))
}

pub fn strong(t: impl IntoReactive<SharedString>) -> Text {
    body(t).font_weight(FontWeight::BOLD)
}

pub fn quiet(t: impl IntoReactive<SharedString>) -> Text {
    text(t)
        .text_size(px(13.0))
        .line_height(px(18.0))
        .text_color(|| paint("muted-foreground"))
}

pub fn row() -> View {
    view().flex_row().items_center().gap(px(8.0))
}
