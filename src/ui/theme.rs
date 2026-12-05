
use iced::Font;

// Application typography
pub const UI_FONT_NAME: &str = "Exo 2";

pub const UI_FONT: Font = Font {
    family: iced::font::Family::Name(UI_FONT_NAME),
    weight: iced::font::Weight::Normal,
    stretch: iced::font::Stretch::Normal,
    style: iced::font::Style::Normal,
};

// Font weights
pub const REGULAR: iced::font::Weight = iced::font::Weight::Normal;
pub const SEMIBOLD: iced::font::Weight = iced::font::Weight::Semibold;

// Font sizes
pub const BODY_SIZE: u32 = 14;
pub const SMALL_SIZE: u32 = 12;
pub const SUBHEADING_SIZE: u32 = 18;
pub const HEADING_SIZE: u32 = 24;
pub const TITLE_SIZE: u32 = 32;