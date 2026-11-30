use gpui::{Div, FontWeight, div, px, rgb, svg};
use gpui::prelude::*;

// Pockets design tokens (dark sidebar kept)
pub const SIDEBAR_BG: u32 = 0x102622;
pub const SIDEBAR_ROW_IDLE: u32 = 0x142b28;
pub const SIDEBAR_ROW_HOVER: u32 = 0x1c3a35;
pub const SIDEBAR_ROW_PRESS: u32 = 0x0d1f1d;
pub const SIDEBAR_SELECTED: u32 = 0x254b42;
pub const SIDEBAR_TEXT_IDLE: u32 = 0xb8c9c4;
pub const SIDEBAR_TEXT: u32 = 0xffffff;
pub const SIDEBAR_SECTION: u32 = 0x8fa9a1;
pub const SIDEBAR_ACCENT: u32 = 0x7fb8a6;
pub const SIDEBAR_DIVIDER: u32 = 0x1e3a35;

pub const CARD_BG: u32 = 0xffffff;
pub const CARD_BORDER: u32 = 0xe5ece9;
pub const HERO_BG: u32 = 0xe3eee9;
pub const INK: u32 = 0x183630;
pub const INK_MUTED: u32 = 0x5b6f69;

pub const PRIMARY: u32 = 0x254b42;
pub const PRIMARY_HOVER: u32 = 0x1f5d52;
pub const PRIMARY_PRESS: u32 = 0x143d38;

pub const SECONDARY_BG: u32 = 0xe7e5e4;
pub const SECONDARY_HOVER: u32 = 0xdedad7;
pub const SECONDARY_PRESS: u32 = 0xd6d3d1;

pub const INPUT_BG_IDLE: u32 = 0xf7f9f7;
pub const INPUT_BG: u32 = 0xffffff;
pub const INPUT_BORDER: u32 = 0xd9e1dd;
pub const INPUT_BORDER_HOVER: u32 = 0xb9c8c1;
pub const INPUT_FOCUS: u32 = 0x4d8978;

pub const SELECTED_ROW: u32 = 0xdce9e5;
pub const HOVER_ROW: u32 = 0xf1f5f3;

pub const DANGER_BG: u32 = 0xfce8e6;
pub const DANGER_TEXT: u32 = 0x8f2d26;
pub const DANGER_PRESS: u32 = 0xf3c9c5;

pub fn page_title(text: String) -> Div {
    div()
        .text_size(px(26.))
        .text_color(rgb(INK))
        .font_weight(FontWeight::BOLD)
        .child(text)
}

pub fn page_desc(text: String) -> Div {
    div().text_color(rgb(INK_MUTED)).child(text)
}

pub fn card_title(text: String) -> Div {
    div()
        .text_size(px(14.))
        .text_color(rgb(INK))
        .font_weight(FontWeight::SEMIBOLD)
        .child(text)
}

pub fn card_subtitle(text: String) -> Div {
    div().text_size(px(13.)).text_color(rgb(INK_MUTED)).child(text)
}

pub fn metric_value(text: String) -> Div {
    div()
        .text_size(px(28.))
        .text_color(rgb(INK))
        .font_weight(FontWeight::BOLD)
        .child(text)
}

pub fn metric_label(text: &str) -> Div {
    div()
        .text_size(px(11.))
        .text_color(rgb(INK_MUTED))
        .font_weight(FontWeight::SEMIBOLD)
        .child(text.to_uppercase())
}

pub fn section_label(text: &str) -> Div {
    div()
        .text_size(px(11.))
        .text_color(rgb(SIDEBAR_SECTION))
        .font_weight(FontWeight::SEMIBOLD)
        .child(text.to_uppercase())
}

pub fn field_label(text: String) -> Div {
    div()
        .text_size(px(12.))
        .text_color(rgb(INK_MUTED))
        .font_weight(FontWeight::SEMIBOLD)
        .child(text)
}

pub fn card() -> Div {
    div()
        .flex()
        .flex_col()
        .gap_3()
        .p_4()
        .rounded_lg()
        .bg(rgb(CARD_BG))
        .border_1()
        .border_color(rgb(CARD_BORDER))
        .shadow_sm()
}

pub fn hero_card() -> Div {
    div()
        .flex()
        .flex_col()
        .gap_2()
        .p_5()
        .rounded_lg()
        .bg(rgb(HERO_BG))
        .border_1()
        .border_color(rgb(CARD_BORDER))
}

pub fn metric_card() -> Div {
    div()
        .flex()
        .flex_col()
        .gap_2()
        .flex_grow()
        .p_4()
        .rounded_lg()
        .bg(rgb(CARD_BG))
        .border_1()
        .border_color(rgb(CARD_BORDER))
        .shadow_xs()
}

pub fn sidebar() -> Div {
    div()
        .w(px(232.))
        .h_full()
        .p_4()
        .bg(rgb(SIDEBAR_BG))
        .flex()
        .flex_col()
        .gap_5()
}

pub fn divider_dark() -> Div {
    div().w_full().h(px(1.)).bg(rgb(SIDEBAR_DIVIDER))
}

pub fn brand_title(text: &str) -> Div {
    div()
        .text_size(px(22.))
        .text_color(rgb(SIDEBAR_TEXT))
        .font_weight(FontWeight::BOLD)
        .child(text.to_string())
}

pub fn brand_subtitle(text: &str) -> Div {
    div()
        .text_size(px(13.))
        .text_color(rgb(0xaac0b9))
        .child(text.to_string())
}

pub fn nav_row(selected: bool) -> Div {
    let base = div()
        .w_full()
        .p_3()
        .rounded_lg()
        .cursor_pointer()
        .bg(if selected {
            rgb(SIDEBAR_SELECTED)
        } else {
            rgb(SIDEBAR_ROW_IDLE)
        })
        .text_color(if selected {
            rgb(SIDEBAR_TEXT)
        } else {
            rgb(SIDEBAR_TEXT_IDLE)
        })
        .hover(|s| {
            if selected {
                s.bg(rgb(SIDEBAR_SELECTED)).text_color(rgb(SIDEBAR_TEXT))
            } else {
                s.bg(rgb(SIDEBAR_ROW_HOVER)).text_color(rgb(SIDEBAR_TEXT))
            }
        });
    if selected {
        base.font_weight(FontWeight::SEMIBOLD)
    } else {
        base
    }
}

pub fn nav_accent(selected: bool) -> Div {
    div().w(px(3.)).h(px(20.)).rounded_lg().bg(if selected {
        rgb(SIDEBAR_ACCENT)
    } else {
        // Transparent placeholder keeps label x stable between selected states.
        rgb(0x00000000)
    })
}

pub fn nav_icon(path: &str, selected: bool) -> Div {
    // File-based SVG: 16px glyph inside fixed 22px width (height auto from
    // the 16px child) preserves row height so NAV pitch stays 56px.
    // text_color is required — paint_svg tints via MonochromeSprite using
    // style.text.color.
    div()
        .w(px(22.))
        .flex()
        .items_center()
        .justify_center()
        .child(
            svg()
                .path(path.to_string())
                .w(px(16.))
                .h(px(16.))
                .text_color(if selected {
                    rgb(SIDEBAR_TEXT)
                } else {
                    rgb(SIDEBAR_TEXT_IDLE)
                }),
        )
}

pub fn btn_primary() -> Div {
    div()
        .p_3()
        .rounded_lg()
        .bg(rgb(PRIMARY))
        .text_color(rgb(0xffffff))
        .cursor_pointer()
        .font_weight(FontWeight::SEMIBOLD)
        .hover(|s| s.bg(rgb(PRIMARY_HOVER)))
}

pub fn btn_secondary() -> Div {
    div()
        .p_2()
        .rounded_lg()
        .bg(rgb(SECONDARY_BG))
        .text_color(rgb(INK))
        .cursor_pointer()
        .border_1()
        .border_color(rgb(CARD_BORDER))
        .hover(|s| s.bg(rgb(SECONDARY_HOVER)))
}

pub fn btn_danger() -> Div {
    div()
        .p_2()
        .rounded_lg()
        .bg(rgb(DANGER_BG))
        .text_color(rgb(DANGER_TEXT))
        .cursor_pointer()
        .font_weight(FontWeight::SEMIBOLD)
        .border_1()
        .border_color(rgb(0xf0c4c0))
        .hover(|s| s.bg(rgb(0xf9d9d6)))
}

pub fn chip_clear() -> Div {
    div()
        .p_2()
        .rounded_lg()
        .bg(rgb(SECONDARY_BG))
        .text_color(rgb(INK_MUTED))
        .cursor_pointer()
        .hover(|s| s.bg(rgb(SECONDARY_HOVER)).text_color(rgb(INK)))
}

pub fn selectable_row(selected: bool) -> Div {
    div()
        .p_2()
        .rounded_lg()
        .cursor_pointer()
        .border_1()
        .border_color(if selected {
            rgb(INPUT_FOCUS)
        } else {
            rgb(0x00000000)
        })
        .bg(if selected {
            rgb(SELECTED_ROW)
        } else {
            rgb(HOVER_ROW)
        })
        .text_color(rgb(0x24463e))
        .hover(|s| {
            if selected {
                s.bg(rgb(SELECTED_ROW))
            } else {
                s.bg(rgb(0xffffff))
            }
        })
}

pub fn input_box(active: bool) -> Div {
    div()
        .flex_grow()
        .p_3()
        .rounded_lg()
        .border_1()
        .border_color(if active {
            rgb(INPUT_FOCUS)
        } else {
            rgb(INPUT_BORDER)
        })
        .bg(if active { rgb(INPUT_BG) } else { rgb(INPUT_BG_IDLE) })
        .cursor_text()
        .hover(|s| {
            if active {
                s.border_color(rgb(INPUT_FOCUS))
            } else {
                s.border_color(rgb(INPUT_BORDER_HOVER))
            }
        })
}

pub fn status_pill() -> Div {
    div()
        .p_2()
        .rounded_lg()
        .bg(rgb(SELECTED_ROW))
        .text_color(rgb(0x24463e))
}

pub fn idle_pill() -> Div {
    div()
        .p_2()
        .rounded_lg()
        .bg(rgb(CARD_BG))
        .text_color(rgb(INK_MUTED))
        .border_1()
        .border_color(rgb(CARD_BORDER))
}
