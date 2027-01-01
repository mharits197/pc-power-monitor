use std::sync::atomic::{AtomicBool, Ordering};

use iced::{
    font::{Family, Stretch, Style as FontStyle, Weight},
    overlay::menu,
    widget::{button, checkbox, container, pick_list, text_input},
    Border, Color, Font, Shadow, Theme,
};

/// Semantic palette for the "struk token PLN" look, in light and dark.
/// The receipt stays a receipt at night: dark slate paper, cream ink,
/// sky-blue headings, coral-red accents.
pub struct Palette {
    pub bg: Color,
    pub surface: Color,
    pub ink: Color,
    pub blue: Color,
    pub blue_bg: Color,
    pub blue_hover: Color,
    pub blue_soft: Color,
    pub on_accent: Color,
    pub topbar_soft: Color,
    pub red: Color,
    pub red_bg: Color,
    pub red_hover: Color,
    pub warn_bg: Color,
    pub warn_text: Color,
    pub border: Color,
    pub grid: Color,
    pub muted: Color,
    pub muted2: Color,
    pub muted3: Color,
    pub dim: Color,
    pub hover_bg: Color,
    pub chart_fill: Color,
    pub chart_cursor: Color,
}

const LIGHT: Palette = Palette {
    bg: Color::from_rgb8(0xE9, 0xE6, 0xDC),
    surface: Color::from_rgb8(0xF7, 0xF5, 0xEE),
    ink: Color::from_rgb8(0x1A, 0x1A, 0x1A),
    blue: Color::from_rgb8(0x0E, 0x3A, 0x8C),
    blue_bg: Color::from_rgb8(0x0E, 0x3A, 0x8C),
    blue_hover: Color::from_rgb8(0x0A, 0x2C, 0x6B),
    blue_soft: Color::from_rgb8(0xFF, 0xD7, 0xD3),
    on_accent: Color::from_rgb8(0xF7, 0xF5, 0xEE),
    topbar_soft: Color::from_rgb8(0xFF, 0xD7, 0xD3),
    red: Color::from_rgb8(0xD6, 0x28, 0x28),
    red_bg: Color::from_rgb8(0xD6, 0x28, 0x28),
    red_hover: Color::from_rgb8(0x8F, 0x1B, 0x1B),
    warn_bg: Color::from_rgb8(0xFF, 0xF1, 0xD6),
    warn_text: Color::from_rgb8(0x8F, 0x1B, 0x1B),
    border: Color::from_rgb8(0xC9, 0xC4, 0xB5),
    grid: Color::from_rgb8(0xD8, 0xD3, 0xC6),
    muted: Color::from_rgb8(0x55, 0x55, 0x55),
    muted2: Color::from_rgb8(0x6A, 0x66, 0x5B),
    muted3: Color::from_rgb8(0x77, 0x73, 0x6A),
    dim: Color::from_rgb8(0x8E, 0x8A, 0x7E),
    hover_bg: Color::from_rgb8(0xED, 0xEA, 0xE0),
    chart_fill: Color::from_rgba8(0x0E, 0x3A, 0x8C, 0.10),
    chart_cursor: Color::from_rgba8(0x0E, 0x3A, 0x8C, 0.35),
};

const DARK: Palette = Palette {
    bg: Color::from_rgb8(0x12, 0x14, 0x1A),
    surface: Color::from_rgb8(0x1C, 0x20, 0x29),
    ink: Color::from_rgb8(0xF0, 0xEC, 0xE0),
    blue: Color::from_rgb8(0x7F, 0xB2, 0xF0),
    blue_bg: Color::from_rgb8(0x14, 0x2E, 0x5E),
    blue_hover: Color::from_rgb8(0x1D, 0x40, 0x7E),
    blue_soft: Color::from_rgb8(0x3A, 0x2E, 0x3D),
    on_accent: Color::from_rgb8(0xF7, 0xF5, 0xEE),
    topbar_soft: Color::from_rgb8(0x9F, 0xC2, 0xF5),
    red: Color::from_rgb8(0xFF, 0x6B, 0x5E),
    red_bg: Color::from_rgb8(0xB7, 0x1F, 0x1F),
    red_hover: Color::from_rgb8(0x8F, 0x1B, 0x1B),
    warn_bg: Color::from_rgb8(0x3A, 0x2C, 0x14),
    warn_text: Color::from_rgb8(0xFF, 0xC9, 0x8A),
    border: Color::from_rgb8(0x34, 0x3A, 0x47),
    grid: Color::from_rgb8(0x2A, 0x30, 0x3C),
    muted: Color::from_rgb8(0xC9, 0xC4, 0xB5),
    muted2: Color::from_rgb8(0xA8, 0xA2, 0x94),
    muted3: Color::from_rgb8(0x93, 0x8D, 0x7F),
    dim: Color::from_rgb8(0x7A, 0x75, 0x68),
    hover_bg: Color::from_rgb8(0x26, 0x2C, 0x38),
    chart_fill: Color::from_rgba8(0x7F, 0xB2, 0xF0, 0.14),
    chart_cursor: Color::from_rgba8(0x7F, 0xB2, 0xF0, 0.40),
};

static DARK_MODE: AtomicBool = AtomicBool::new(false);

pub fn set_dark(dark: bool) {
    DARK_MODE.store(dark, Ordering::SeqCst);
}

pub fn is_dark() -> bool {
    DARK_MODE.load(Ordering::SeqCst)
}

pub fn palette() -> &'static Palette {
    if is_dark() {
        &DARK
    } else {
        &LIGHT
    }
}

pub fn bg() -> Color {
    palette().bg
}
pub fn surface() -> Color {
    palette().surface
}
pub fn ink() -> Color {
    palette().ink
}
pub fn blue() -> Color {
    palette().blue
}
pub fn on_accent() -> Color {
    palette().on_accent
}
pub fn topbar_soft() -> Color {
    palette().topbar_soft
}
pub fn red() -> Color {
    palette().red
}
pub fn warn_text() -> Color {
    palette().warn_text
}
pub fn grid() -> Color {
    palette().grid
}
pub fn muted() -> Color {
    palette().muted
}
pub fn muted2() -> Color {
    palette().muted2
}
pub fn muted3() -> Color {
    palette().muted3
}
pub fn dim() -> Color {
    palette().dim
}

pub fn pill_border() -> Color {
    Color::from_rgba8(0xF7, 0xF5, 0xEE, 0.35)
}

pub fn pill_fill() -> Color {
    Color::from_rgba8(0xF7, 0xF5, 0xEE, 0.12)
}

pub const fn barlow(weight: Weight) -> Font {
    Font {
        family: Family::Name("Barlow Condensed"),
        weight,
        stretch: Stretch::Normal,
        style: FontStyle::Normal,
    }
}

pub const fn mono() -> Font {
    Font {
        family: Family::Name("Share Tech Mono"),
        weight: Weight::Normal,
        stretch: Stretch::Normal,
        style: FontStyle::Normal,
    }
}

pub fn display() -> Font {
    barlow(Weight::Bold)
}

pub fn heading() -> Font {
    barlow(Weight::Semibold)
}

pub fn app_theme() -> Theme {
    let p = palette();
    Theme::custom(
        if is_dark() {
            "Struk Token PLN Gelap"
        } else {
            "Struk Token PLN"
        },
        iced::theme::Palette {
            background: p.bg,
            text: p.ink,
            primary: p.blue,
            success: p.blue,
            warning: p.red,
            danger: p.red,
        },
    )
}

pub fn paper(_: &Theme) -> container::Style {
    let p = palette();
    container::Style {
        background: Some(p.surface.into()),
        border: Border::default().color(p.border).width(1.0),
        text_color: Some(p.ink),
        // No drop shadow: the tiny-skia software renderer paints blurred
        // shadows as a solid black block over the receipt (and slowly).
        ..Default::default()
    }
}

pub fn panel(_: &Theme) -> container::Style {
    let p = palette();
    container::Style {
        background: Some(p.surface.into()),
        border: Border::default().color(p.border).width(1.0),
        text_color: Some(p.ink),
        ..Default::default()
    }
}

pub fn topbar(_: &Theme) -> container::Style {
    let p = palette();
    container::Style {
        background: Some(p.blue_bg.into()),
        text_color: Some(p.on_accent),
        ..Default::default()
    }
}

pub fn red_bar(_: &Theme) -> container::Style {
    container::Style {
        background: Some(palette().red.into()),
        ..Default::default()
    }
}

pub fn warn(_: &Theme) -> container::Style {
    let p = palette();
    container::Style {
        background: Some(p.warn_bg.into()),
        border: Border::default().color(p.red).width(1.0),
        text_color: Some(p.warn_text),
        ..Default::default()
    }
}

pub fn footer(_: &Theme) -> container::Style {
    let p = palette();
    container::Style {
        background: Some(p.bg.into()),
        border: Border::default().color(p.border).width(1.0),
        text_color: Some(p.muted2),
        ..Default::default()
    }
}

pub fn pill(_: &Theme) -> container::Style {
    container::Style {
        border: Border::default()
            .color(Color::from_rgba8(0xF7, 0xF5, 0xEE, 0.5))
            .width(1.0),
        text_color: Some(palette().on_accent),
        ..Default::default()
    }
}

pub fn seg_box(_: &Theme) -> container::Style {
    container::Style {
        border: Border::default().color(palette().blue).width(1.0),
        ..Default::default()
    }
}

pub fn btn_primary(_: &Theme, status: button::Status) -> button::Style {
    let p = palette();
    let (bg, fg) = match status {
        button::Status::Hovered => (p.blue_hover, p.on_accent),
        button::Status::Pressed => (p.ink, p.surface),
        button::Status::Disabled => (p.grid, p.dim),
        button::Status::Active => (p.blue_bg, p.on_accent),
    };
    button::Style {
        background: Some(bg.into()),
        text_color: fg,
        border: Border::default(),
        shadow: Shadow::default(),
        ..Default::default()
    }
}

pub fn btn_red(_: &Theme, status: button::Status) -> button::Style {
    let p = palette();
    let (bg, fg) = match status {
        button::Status::Hovered => (p.red_hover, p.on_accent),
        button::Status::Pressed => (p.ink, p.surface),
        button::Status::Disabled => (p.grid, p.dim),
        button::Status::Active => (p.red_bg, p.on_accent),
    };
    button::Style {
        background: Some(bg.into()),
        text_color: fg,
        border: Border::default(),
        shadow: Shadow::default(),
        ..Default::default()
    }
}

pub fn btn_ghost(_: &Theme, status: button::Status) -> button::Style {
    let p = palette();
    let (bg, fg, border) = match status {
        button::Status::Hovered => (p.hover_bg, p.blue, p.blue),
        button::Status::Pressed => (p.blue_bg, p.on_accent, p.blue_bg),
        button::Status::Disabled => (p.surface, p.dim, p.border),
        button::Status::Active => (p.surface, p.blue, p.blue),
    };
    button::Style {
        background: Some(bg.into()),
        text_color: fg,
        border: Border::default().color(border).width(1.0),
        shadow: Shadow::default(),
        ..Default::default()
    }
}

pub fn btn_danger(_: &Theme, status: button::Status) -> button::Style {
    let p = palette();
    let (bg, fg) = match status {
        button::Status::Hovered | button::Status::Pressed => (p.red_bg, p.on_accent),
        button::Status::Disabled => (p.surface, p.dim),
        button::Status::Active => (p.surface, p.red),
    };
    button::Style {
        background: Some(bg.into()),
        text_color: fg,
        border: Border::default().color(p.red).width(1.0),
        shadow: Shadow::default(),
        ..Default::default()
    }
}

pub fn btn_tab(_: &Theme, status: button::Status, active: bool) -> button::Style {
    let p = palette();
    let (bg, fg, border) = if active {
        (p.on_accent, p.blue_bg, p.on_accent)
    } else {
        match status {
            button::Status::Hovered | button::Status::Pressed => (
                pill_fill(),
                p.on_accent,
                Color::from_rgba8(0xF7, 0xF5, 0xEE, 0.6),
            ),
            _ => (Color::TRANSPARENT, p.on_accent, pill_border()),
        }
    };
    button::Style {
        background: Some(bg.into()),
        text_color: fg,
        border: Border::default().color(border).width(1.0),
        shadow: Shadow::default(),
        ..Default::default()
    }
}

pub fn btn_seg(_: &Theme, status: button::Status, active: bool) -> button::Style {
    let p = palette();
    let (bg, fg) = if active {
        (p.blue_bg, p.on_accent)
    } else {
        match status {
            button::Status::Hovered | button::Status::Pressed => (p.hover_bg, p.blue),
            _ => (p.surface, p.blue),
        }
    };
    button::Style {
        background: Some(bg.into()),
        text_color: fg,
        border: Border::default(),
        shadow: Shadow::default(),
        ..Default::default()
    }
}

pub fn btn_update(_: &Theme, status: button::Status) -> button::Style {
    let p = palette();
    let (bg, fg) = match status {
        button::Status::Hovered => (p.on_accent, p.red),
        button::Status::Pressed => (p.blue_soft, p.red),
        _ => (p.red_bg, p.on_accent),
    };
    button::Style {
        background: Some(bg.into()),
        text_color: fg,
        border: Border::default(),
        shadow: Shadow::default(),
        ..Default::default()
    }
}

pub fn input(_: &Theme, status: text_input::Status, invalid: bool) -> text_input::Style {
    let p = palette();
    let (border, background, value) = if invalid {
        (p.red, p.surface, p.ink)
    } else {
        match status {
            text_input::Status::Focused { .. } => (p.blue, p.surface, p.ink),
            text_input::Status::Hovered => (p.dim, p.surface, p.ink),
            text_input::Status::Disabled => (p.border, p.bg, p.dim),
            text_input::Status::Active => (p.border, p.surface, p.ink),
        }
    };
    text_input::Style {
        background: background.into(),
        border: Border::default().color(border).width(1.0),
        icon: p.muted,
        placeholder: p.dim,
        value,
        selection: p.blue_soft,
    }
}

pub fn pick(_: &Theme, status: pick_list::Status) -> pick_list::Style {
    let p = palette();
    let border = match status {
        pick_list::Status::Opened { .. } => p.blue,
        pick_list::Status::Hovered => p.dim,
        pick_list::Status::Active => p.border,
    };
    pick_list::Style {
        text_color: p.ink,
        placeholder_color: p.muted2,
        handle_color: p.blue,
        background: p.surface.into(),
        border: Border::default().color(border).width(1.0),
    }
}

pub fn pick_menu(_: &Theme) -> menu::Style {
    let p = palette();
    menu::Style {
        background: p.surface.into(),
        border: Border::default().color(p.blue).width(1.0),
        text_color: p.ink,
        selected_text_color: p.on_accent,
        selected_background: p.blue_bg.into(),
        // No shadow: tiny-skia paints blurred shadows as a solid black block.
        shadow: Shadow::default(),
    }
}

pub fn checkbox_style(_: &Theme, status: checkbox::Status) -> checkbox::Style {
    let p = palette();
    let (is_checked, hovered) = match status {
        checkbox::Status::Active { is_checked } => (is_checked, false),
        checkbox::Status::Hovered { is_checked } => (is_checked, true),
        checkbox::Status::Disabled { is_checked } => (is_checked, false),
    };
    checkbox::Style {
        background: if is_checked {
            p.blue_bg.into()
        } else {
            p.surface.into()
        },
        icon_color: p.on_accent,
        border: Border::default()
            .color(if hovered { p.blue } else { p.dim })
            .width(1.0),
        text_color: Some(p.ink),
    }
}
