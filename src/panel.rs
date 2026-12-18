// SPDX-License-Identifier: GPL-3.0-or-later
//! One physical window. Pages share the same navigation rail, content and feedback bounds.
use super::{PANEL, label};
use xr_spatial_kit::{Scene, Widget};

pub const LOGICAL: [f32; 2] = [1248., 736.];
pub const SIZE_M: [f32; 2] = [1.34, 0.79];
pub const LEFT: f32 = 344.;
pub const WIDTH: f32 = 876.;
pub const TOP: f32 = 100.;
pub const GAP: f32 = 16.;
pub const HALF: f32 = (WIDTH - GAP) / 2.;
// The opaque key surface follows Aether's light and dark palettes. It keeps fine
// type legible over the sky without the outlines of the Dock's secondary pills.
pub const SHEET: &str = "keyboard.key";

pub fn header(s: &mut Scene, nested: bool, title: &str, search: bool) {
    s.push(Widget::card("rail", [8., 8., 308., 720.], "tile.active").parent(PANEL));
    if !nested {
        s.push(
            Widget::icon(
                "settings-glyph",
                [42., 29., 36., 36.],
                "ukui-xr-status-settings",
                "text.primary",
            )
            .parent(PANEL),
        );
    }
    label(
        s,
        "settings-title",
        [100., 16., 205., 62.],
        "空间设置",
        "text.primary",
    );
    label(
        s,
        "page-title",
        [LEFT, 16., 520., 62.],
        title,
        "text.primary",
    );
    if search {
        s.push(Widget::button("search", [888., 18., 252., 60.], "", "search", SHEET).parent(PANEL));
        s.push(
            Widget::icon(
                "search-glyph",
                [22., 16., 28., 28.],
                "xr-settings-search-symbolic",
                "text.primary",
            )
            .parent("search"),
        );
        s.push(
            Widget::text(
                "search-hint",
                [66., 0., 170., 60.],
                "搜索设置",
                "taskbar.caption",
            )
            .parent("search"),
        );
    }
    s.push(
        Widget::button("close", [1156., 16., 64., 64.], "", "close", SHEET)
            .with_icon("ukui-xr-close")
            .parent(PANEL),
    );
}

pub fn item(
    s: &mut Scene,
    id: &str,
    rect: [f32; 4],
    action: &str,
    badge: &str,
    title: &str,
    subtitle: &str,
) {
    let [_, _, w, h] = rect;
    s.push(Widget::button(id, rect, "", action, SHEET).parent(PANEL));
    s.push(
        Widget::icon(
            &format!("{id}-icon"),
            [22., (h - 60.) / 2., 60., 60.],
            &format!("xr-settings-{badge}-badge"),
            "text.primary",
        )
        .parent(id),
    );
    let y = (h - 72.) / 2.;
    s.push(
        Widget::text(
            &format!("{id}-title"),
            [102., y, w - 162., 38.],
            title,
            "taskbar.heading",
        )
        .parent(id),
    );
    s.push(
        Widget::text(
            &format!("{id}-subtitle"),
            [102., y + 40., w - 162., 32.],
            subtitle,
            "taskbar.caption",
        )
        .parent(id),
    );
    arrow(s, id, w, h);
}

pub fn arrow(s: &mut Scene, id: &str, w: f32, h: f32) {
    s.push(
        Widget::icon(
            &format!("{id}-arrow"),
            [w - 46., (h - 26.) / 2., 26., 26.],
            "xr-settings-arrow-symbolic",
            "text.secondary",
        )
        .parent(id),
    );
}

/// Keep device and application names on their own line without competing
/// with the right-aligned selection state.
pub fn detail_row(
    s: &mut Scene,
    index: usize,
    y: f32,
    title: &str,
    detail: &str,
    state: &str,
    action: &str,
) {
    let id = format!("row-{index}");
    s.push(Widget::button(&id, [LEFT, y, WIDTH, 92.], "", action, SHEET).parent(PANEL));
    for (part, rect, value, style) in [
        (
            "title",
            [28., 5., WIDTH - 304., 42.],
            title,
            "taskbar.heading",
        ),
        (
            "value",
            [WIDTH - 244., 5., 176., 42.],
            state,
            "taskbar.caption",
        ),
        (
            "detail",
            [28., 47., WIDTH - 96., 38.],
            detail,
            "taskbar.caption",
        ),
    ] {
        s.push(Widget::text(&format!("{id}-{part}"), rect, value, style).parent(&id));
    }
    arrow(s, &id, WIDTH, 92.);
}

/// Labels and values occupy fixed columns, with one sheet and inset rules for
/// the whole group. Only rows that navigate receive a hit target.
pub fn facts<'a>(
    s: &mut Scene,
    top: f32,
    step: f32,
    rows: impl ExactSizeIterator<Item = (&'a str, &'a str)>,
) {
    let group = "facts";
    s.push(
        Widget::card(
            group,
            [LEFT, top, WIDTH, step * rows.len() as f32 + 16.],
            SHEET,
        )
        .parent(PANEL),
    );
    for (i, (name, value)) in rows.enumerate() {
        let id = format!("fact-{i}");
        let y = 8. + i as f32 * step;
        if i > 0 {
            s.push(
                Widget::card(
                    &format!("{id}-rule"),
                    [28., y, WIDTH - 56., 1.5],
                    "taskbar.separator",
                )
                .parent(group),
            );
        }
        s.push(Widget::text(&id, [28., y, 338., step], name, "text.secondary").parent(group));
        s.push(
            Widget::text(
                &format!("{id}-value"),
                [388., y, WIDTH - 416., step],
                value,
                "taskbar.status",
            )
            .parent(group),
        );
    }
}
