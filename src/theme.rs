//! Presentation tokens shared by every screen.
//!
//! The palette is selected once per frame from persisted preferences and read
//! back through small accessors. Keeping the tokens in one place means the
//! transcript, composer, overlays and settings page cannot drift apart.

use ratatui::style::Color;
use std::cell::Cell;

thread_local! {
    /// Each renderer (including parallel tests) owns its selected palette.
    static ACTIVE: Cell<u8> = const { Cell::new(0) };
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum ThemeKind {
    #[default]
    TelegramBlue,
    Dark,
    Light,
    Mono,
}

impl ThemeKind {
    pub const ALL: [Self; 4] = [Self::TelegramBlue, Self::Dark, Self::Light, Self::Mono];

    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::TelegramBlue => "Telegram 蓝",
            Self::Dark => "暗色",
            Self::Light => "浅色",
            Self::Mono => "单色",
        }
    }

    #[must_use]
    pub const fn persisted(self) -> &'static str {
        match self {
            Self::TelegramBlue => "telegram_blue",
            Self::Dark => "dark",
            Self::Light => "light",
            Self::Mono => "mono",
        }
    }

    #[must_use]
    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "telegram_blue" | "blue" => Some(Self::TelegramBlue),
            "dark" => Some(Self::Dark),
            "light" => Some(Self::Light),
            "mono" => Some(Self::Mono),
            _ => None,
        }
    }

    #[must_use]
    pub const fn next(self) -> Self {
        match self {
            Self::TelegramBlue => Self::Dark,
            Self::Dark => Self::Light,
            Self::Light => Self::Mono,
            Self::Mono => Self::TelegramBlue,
        }
    }

    const fn index(self) -> u8 {
        match self {
            Self::TelegramBlue => 0,
            Self::Dark => 1,
            Self::Light => 2,
            Self::Mono => 3,
        }
    }

    const fn from_index(index: u8) -> Self {
        match index {
            1 => Self::Dark,
            2 => Self::Light,
            3 => Self::Mono,
            _ => Self::TelegramBlue,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum LayoutMode {
    #[default]
    Auto,
    Three,
    Two,
    Single,
}

impl LayoutMode {
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Auto => "自动",
            Self::Three => "三栏",
            Self::Two => "双栏",
            Self::Single => "单栏",
        }
    }

    #[must_use]
    pub const fn hint(self) -> &'static str {
        match self {
            Self::Auto => "按窗口宽度自动选择",
            Self::Three => "聊天列表 + 消息 + 会话概览",
            Self::Two => "聊天列表 + 消息",
            Self::Single => "只显示当前对话",
        }
    }

    #[must_use]
    pub const fn persisted(self) -> &'static str {
        match self {
            Self::Auto => "auto",
            Self::Three => "three",
            Self::Two => "two",
            Self::Single => "single",
        }
    }

    #[must_use]
    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "auto" => Some(Self::Auto),
            "three" => Some(Self::Three),
            "two" => Some(Self::Two),
            "single" => Some(Self::Single),
            _ => None,
        }
    }

    #[must_use]
    pub const fn next(self) -> Self {
        match self {
            Self::Auto => Self::Three,
            Self::Three => Self::Two,
            Self::Two => Self::Single,
            Self::Single => Self::Auto,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum Density {
    Compact,
    #[default]
    Comfortable,
    Relaxed,
}

impl Density {
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Compact => "紧凑",
            Self::Comfortable => "标准",
            Self::Relaxed => "宽松",
        }
    }

    #[must_use]
    pub const fn spacing(self) -> u16 {
        match self {
            Self::Compact => 0,
            Self::Comfortable => 1,
            Self::Relaxed => 2,
        }
    }

    #[must_use]
    pub const fn persisted(self) -> &'static str {
        match self {
            Self::Compact => "compact",
            Self::Comfortable => "comfortable",
            Self::Relaxed => "relaxed",
        }
    }

    #[must_use]
    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "compact" => Some(Self::Compact),
            "comfortable" | "standard" => Some(Self::Comfortable),
            "relaxed" => Some(Self::Relaxed),
            _ => None,
        }
    }

    #[must_use]
    pub const fn next(self) -> Self {
        match self {
            Self::Compact => Self::Comfortable,
            Self::Comfortable => Self::Relaxed,
            Self::Relaxed => Self::Compact,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum StatuslineMode {
    #[default]
    Full,
    Compact,
    Hidden,
}

impl StatuslineMode {
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Full => "完整",
            Self::Compact => "简洁",
            Self::Hidden => "隐藏",
        }
    }

    #[must_use]
    pub const fn persisted(self) -> &'static str {
        match self {
            Self::Full => "full",
            Self::Compact => "compact",
            Self::Hidden => "hidden",
        }
    }

    #[must_use]
    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "full" => Some(Self::Full),
            "compact" => Some(Self::Compact),
            "hidden" => Some(Self::Hidden),
            _ => None,
        }
    }

    #[must_use]
    pub const fn next(self) -> Self {
        match self {
            Self::Full => Self::Compact,
            Self::Compact => Self::Hidden,
            Self::Hidden => Self::Full,
        }
    }
}

/// Semantic colors consumed by the UI. `background` and `text` may be
/// `Color::Reset`, which keeps the terminal's own palette.
#[derive(Clone, Copy, Debug)]
pub struct Palette {
    pub accent: Color,
    pub accent_soft: Color,
    pub muted: Color,
    pub success: Color,
    pub warning: Color,
    pub danger: Color,
    pub background: Color,
    pub panel: Color,
    pub text: Color,
    pub border: Color,
    pub card: Color,
    pub stripe: Color,
    pub selected_text: Color,
}

impl Palette {
    #[must_use]
    pub const fn for_kind(kind: ThemeKind) -> Self {
        match kind {
            ThemeKind::TelegramBlue => Self {
                accent: Color::Rgb(51, 144, 236),
                accent_soft: Color::Rgb(38, 92, 148),
                muted: Color::Rgb(125, 142, 159),
                success: Color::Rgb(126, 211, 166),
                warning: Color::Rgb(245, 194, 107),
                danger: Color::Rgb(242, 139, 130),
                background: Color::Rgb(15, 24, 32),
                panel: Color::Rgb(23, 33, 43),
                text: Color::Rgb(245, 248, 250),
                border: Color::Rgb(43, 82, 120),
                card: Color::Rgb(30, 44, 58),
                stripe: Color::Rgb(20, 31, 41),
                selected_text: Color::Rgb(255, 255, 255),
            },
            ThemeKind::Dark => Self {
                accent: Color::Rgb(138, 180, 248),
                accent_soft: Color::Rgb(52, 74, 104),
                muted: Color::Rgb(138, 138, 147),
                success: Color::Rgb(129, 201, 149),
                warning: Color::Rgb(253, 214, 99),
                danger: Color::Rgb(242, 139, 130),
                background: Color::Rgb(11, 11, 13),
                panel: Color::Rgb(22, 22, 26),
                text: Color::Rgb(232, 232, 234),
                border: Color::Rgb(48, 48, 54),
                card: Color::Rgb(32, 32, 38),
                stripe: Color::Rgb(27, 27, 32),
                selected_text: Color::Rgb(11, 11, 13),
            },
            ThemeKind::Light => Self {
                accent: Color::Rgb(42, 124, 219),
                accent_soft: Color::Rgb(213, 229, 248),
                muted: Color::Rgb(107, 114, 128),
                success: Color::Rgb(30, 142, 90),
                warning: Color::Rgb(166, 107, 0),
                danger: Color::Rgb(192, 57, 43),
                background: Color::Rgb(255, 255, 255),
                panel: Color::Rgb(245, 246, 247),
                text: Color::Rgb(26, 26, 26),
                border: Color::Rgb(214, 217, 222),
                card: Color::Rgb(238, 243, 248),
                stripe: Color::Rgb(247, 249, 251),
                selected_text: Color::Rgb(255, 255, 255),
            },
            ThemeKind::Mono => Self {
                accent: Color::White,
                accent_soft: Color::DarkGray,
                muted: Color::Gray,
                success: Color::White,
                warning: Color::White,
                danger: Color::White,
                background: Color::Rgb(0, 0, 0),
                panel: Color::Rgb(16, 16, 16),
                text: Color::Rgb(238, 238, 238),
                border: Color::Gray,
                card: Color::Rgb(26, 26, 26),
                stripe: Color::Rgb(10, 10, 10),
                selected_text: Color::Black,
            },
        }
    }
}

pub fn set(kind: ThemeKind) {
    ACTIVE.with(|active| active.set(kind.index()));
}

#[must_use]
pub fn current() -> ThemeKind {
    ACTIVE.with(|active| ThemeKind::from_index(active.get()))
}

#[must_use]
pub fn palette() -> Palette {
    Palette::for_kind(current())
}

#[must_use]
pub fn accent() -> Color {
    palette().accent
}

#[must_use]
pub fn accent_soft() -> Color {
    palette().accent_soft
}

#[must_use]
pub fn muted() -> Color {
    palette().muted
}

#[must_use]
pub fn success() -> Color {
    palette().success
}

#[must_use]
pub fn warning() -> Color {
    palette().warning
}

#[must_use]
pub fn danger() -> Color {
    palette().danger
}

#[must_use]
pub fn background() -> Color {
    palette().background
}

#[must_use]
pub fn panel() -> Color {
    palette().panel
}

#[must_use]
pub fn text() -> Color {
    palette().text
}

#[must_use]
pub fn border() -> Color {
    palette().border
}

#[must_use]
pub fn card() -> Color {
    palette().card
}

#[must_use]
pub fn stripe() -> Color {
    palette().stripe
}

#[must_use]
pub fn selected_text() -> Color {
    palette().selected_text
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_theme_cycles_and_roundtrips_through_its_storage_key() {
        for kind in ThemeKind::ALL {
            assert_eq!(ThemeKind::parse(kind.persisted()), Some(kind));
            assert_ne!(kind.next(), kind);
        }
        for mode in [
            LayoutMode::Auto,
            LayoutMode::Three,
            LayoutMode::Two,
            LayoutMode::Single,
        ] {
            assert_eq!(LayoutMode::parse(mode.persisted()), Some(mode));
        }
        for density in [Density::Compact, Density::Comfortable, Density::Relaxed] {
            assert_eq!(Density::parse(density.persisted()), Some(density));
        }
        for mode in [
            StatuslineMode::Full,
            StatuslineMode::Compact,
            StatuslineMode::Hidden,
        ] {
            assert_eq!(StatuslineMode::parse(mode.persisted()), Some(mode));
        }
    }

    #[test]
    fn light_palette_keeps_readable_contrast() {
        let palette = Palette::for_kind(ThemeKind::Light);
        assert_ne!(palette.background, palette.text);
        assert_ne!(palette.background, palette.muted);
    }
}
