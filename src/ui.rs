use gpui::{Div, ElementId, FontWeight, Stateful, div, px, rgb, rgba, svg};
use gpui::prelude::*;

// Pockets design tokens (dark sidebar kept)
pub const SIDEBAR_BG: u32 = 0x102622;
pub const SIDEBAR_ROW_HOVER: u32 = 0x1c3a35;
pub const SIDEBAR_ROW_PRESS: u32 = 0x152f2a;
pub const SIDEBAR_SELECTED: u32 = 0x254b42;
pub const SIDEBAR_SELECTED_PRESS: u32 = 0x1f4139;
pub const SIDEBAR_TEXT_IDLE: u32 = 0xb8c9c4;
pub const SIDEBAR_TEXT: u32 = 0xffffff;
pub const SIDEBAR_SECTION: u32 = 0x8fa9a1;
pub const SIDEBAR_ACCENT: u32 = 0x7fb8a6;
pub const SIDEBAR_DIVIDER: u32 = 0x1e3a35;
pub const SIDEBAR_BADGE_BG: u32 = 0x1c3d36;
pub const SIDEBAR_BADGE_SELECTED_BG: u32 = 0x316156;
pub const SIDEBAR_LIVE_DOT: u32 = 0x4ade80;
pub const SIDEBAR_ERROR_DOT: u32 = 0xf87171;
pub const NAV_GROUP: &str = "nav-row";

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

// Status pill surfaces for the Overview project rows.
pub const AMBER_BG: u32 = 0xfef3c7;
pub const AMBER_FG: u32 = 0x92400e;
pub const LIVE_BG: u32 = 0xdcfce7;
pub const LIVE_FG: u32 = 0x166534;

/// Deterministic per-project wayfinding colors (week chart, rows, timer strip).
/// Earthy set tuned to sit next to the forest greens without merging into them.
pub const PROJECT_COLORS: [u32; 5] = [0x2f6f5e, 0xd97706, 0x54708c, 0x7fa893, 0x8c6f4e];

pub fn project_color(id: i64) -> u32 {
    PROJECT_COLORS[((id - 1).rem_euclid(PROJECT_COLORS.len() as i64)) as usize]
}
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

pub fn section_label(text: &str) -> Div {
    div()
        .px_2()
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

pub fn sidebar() -> Div {
    div()
        .w(px(232.))
        .flex_shrink_0()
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
        .group(NAV_GROUP)
        .bg(if selected {
            rgb(SIDEBAR_SELECTED)
        } else {
            // Keep idle rows flush with the sidebar canvas so only hover/active states stand out.
            rgba(0x00000000)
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
        // True zero-alpha keeps label x stable without painting black (rgb() forces alpha=1).
        rgba(0x00000000)
    })
}

pub fn nav_icon(path: &str, selected: bool) -> Div {
    // File-based SVG: 16px glyph inside fixed 22px width (height auto from
    // the 16px child) preserves row height so NAV pitch stays 56px.
    // text_color is required — paint_svg tints via MonochromeSprite using
    // style.text.color.
    let icon = svg()
        .path(path.to_string())
        .w(px(16.))
        .h(px(16.))
        .text_color(if selected {
            rgb(SIDEBAR_TEXT)
        } else {
            rgb(SIDEBAR_TEXT_IDLE)
        });
    let icon = if selected {
        icon
    } else {
        icon.group_hover(NAV_GROUP, |s| s.text_color(rgb(SIDEBAR_TEXT)))
    };
    div()
        .w(px(22.))
        .flex()
        .items_center()
        .justify_center()
        .child(icon)
}

pub fn nav_badge(count: usize, selected: bool) -> Div {
    div()
        .px_2()
        .py(px(1.))
        .rounded_full()
        .text_size(px(11.))
        .font_weight(FontWeight::SEMIBOLD)
        .bg(rgb(if selected {
            SIDEBAR_BADGE_SELECTED_BG
        } else {
            SIDEBAR_BADGE_BG
        }))
        .text_color(rgb(if selected {
            SIDEBAR_TEXT
        } else {
            SIDEBAR_TEXT_IDLE
        }))
        .child(count.to_string())
}

pub fn nav_live_indicator() -> Div {
    div()
        .w(px(12.))
        .h(px(12.))
        .rounded_full()
        .bg(rgba(0x4ade8033))
        .flex()
        .items_center()
        .justify_center()
        .child(
            div()
                .w(px(6.))
                .h(px(6.))
                .rounded_full()
                .bg(rgb(SIDEBAR_LIVE_DOT)),
        )
}

pub fn sidebar_status(label: &str, connected: bool) -> Div {
    div()
        .p_2()
        .flex()
        .items_center()
        .gap_2()
        .text_size(px(12.))
        .text_color(rgb(SIDEBAR_SECTION))
        .child(
            div()
                .w(px(6.))
                .h(px(6.))
                .rounded_full()
                .bg(rgb(if connected {
                    SIDEBAR_LIVE_DOT
                } else {
                    SIDEBAR_ERROR_DOT
                })),
        )
        .child(label.to_string())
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

pub fn btn_primary_compact() -> Div {
    div()
        .px_3()
        .py_2()
        .rounded_md()
        .bg(rgb(PRIMARY))
        .text_color(rgb(0xffffff))
        .text_size(px(13.))
        .font_weight(FontWeight::SEMIBOLD)
        .cursor_pointer()
        .whitespace_nowrap()
        .flex()
        .items_center()
        .justify_center()
        .flex_shrink_0()
        .hover(|s| s.bg(rgb(PRIMARY_HOVER)))
}

pub fn btn_secondary_compact() -> Div {
    div()
        .px_2()
        .py_1()
        .rounded_md()
        .bg(rgb(SECONDARY_BG))
        .text_color(rgb(INK))
        .text_size(px(12.))
        .font_weight(FontWeight::SEMIBOLD)
        .cursor_pointer()
        .whitespace_nowrap()
        .border_1()
        .border_color(rgb(CARD_BORDER))
        .flex()
        .items_center()
        .justify_center()
        .flex_shrink_0()
        .hover(|s| s.bg(rgb(SECONDARY_HOVER)))
}

pub fn btn_danger_compact() -> Div {
    div()
        .px_2()
        .py_1()
        .rounded_md()
        .bg(rgb(DANGER_BG))
        .text_color(rgb(DANGER_TEXT))
        .text_size(px(12.))
        .font_weight(FontWeight::SEMIBOLD)
        .cursor_pointer()
        .whitespace_nowrap()
        .border_1()
        .border_color(rgb(0xf0c4c0))
        .flex()
        .items_center()
        .justify_center()
        .flex_shrink_0()
        .hover(|s| s.bg(rgb(0xf9d9d6)))
}

pub fn btn_continue() -> Div {
    div()
        .px_2()
        .py_1()
        .rounded_md()
        .bg(rgb(HERO_BG))
        .text_color(rgb(INK))
        .text_size(px(12.))
        .font_weight(FontWeight::SEMIBOLD)
        .cursor_pointer()
        .whitespace_nowrap()
        .border_1()
        .border_color(rgb(0xcde0d8))
        .flex()
        .items_center()
        .justify_center()
        .flex_shrink_0()
        .hover(|s| s.bg(rgb(SELECTED_ROW)))
}

pub fn pill(bg: u32, fg: u32) -> Div {
    div()
        .px_2()
        .py(px(3.))
        .rounded_md()
        .bg(rgb(bg))
        .text_color(rgb(fg))
        .text_size(px(11.))
        .font_weight(FontWeight::SEMIBOLD)
        .whitespace_nowrap()
        .flex_shrink_0()
}

pub fn filter_chip(id: impl Into<ElementId>, selected: bool) -> Stateful<Div> {
    div()
        .id(id)
        .px_2()
        .py(px(5.))
        .rounded_md()
        .cursor_pointer()
        .border_1()
        .border_color(rgb(if selected { PRIMARY } else { CARD_BORDER }))
        .bg(rgb(if selected { PRIMARY } else { INPUT_BG_IDLE }))
        .text_size(px(12.))
        .font_weight(if selected {
            FontWeight::SEMIBOLD
        } else {
            FontWeight::NORMAL
        })
        .text_color(rgb(if selected { 0xffffff } else { INK }))
        .hover(move |s| {
            if selected {
                s.bg(rgb(PRIMARY_HOVER))
            } else {
                s.bg(rgb(HOVER_ROW))
            }
        })
        .active(move |s| {
            if selected {
                s.bg(rgb(PRIMARY_PRESS))
            } else {
                s.bg(rgb(SECONDARY_PRESS))
            }
        })
}

pub fn project_dot(id: i64, size: f32) -> Div {
    div()
        .w(px(size))
        .h(px(size))
        .rounded_full()
        .flex_shrink_0()
        .bg(rgb(project_color(id)))
}

pub fn chip_clear() -> Div {
    div()
        .p_2()
        .rounded_lg()
        .bg(rgb(SECONDARY_BG))
        .text_color(rgb(INK_MUTED))
        .cursor_pointer()
        .flex()
        .items_center()
        .justify_center()
        .flex_shrink_0()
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
            rgba(0x00000000)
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
        .min_w_0()
        .overflow_hidden()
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn idle_nav_row_accent_and_selectable_row_use_true_transparency() {
        let mut idle_row = nav_row(false);
        let idle_bg = idle_row
            .style()
            .background
            .as_ref()
            .and_then(|fill| fill.color());
        assert!(
            idle_bg.is_none_or(|bg| bg.is_transparent()),
            "idle nav row must not paint an opaque background, got {idle_bg:?}"
        );

        let mut selected_row = nav_row(true);
        let selected_bg = selected_row
            .style()
            .background
            .as_ref()
            .and_then(|fill| fill.color())
            .expect("selected nav row has background");
        assert!(!selected_bg.is_transparent());

        let mut idle_accent = nav_accent(false);
        let accent_bg = idle_accent
            .style()
            .background
            .as_ref()
            .and_then(|fill| fill.color());
        assert!(
            accent_bg.is_none_or(|bg| bg.is_transparent()),
            "idle nav accent must stay transparent (not opaque black), got {accent_bg:?}"
        );

        let mut idle_selectable = selectable_row(false);
        let border = idle_selectable.style().border_color;
        assert!(
            border.is_none_or(|color| color.a == 0.0),
            "idle selectable row border must stay transparent, got {border:?}"
        );
    }
}
