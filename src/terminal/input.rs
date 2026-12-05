use iced::widget::text_input;
use iced::{Background, Border, Color, Element};

use crate::messages::Message;

pub fn view(value: &str) -> Element<'_, Message> {
    text_input("", value)
        .on_input(Message::TerminalInputChanged)
        .on_submit(Message::TerminalInputSubmitted)
        .size(14)
        .padding(0)
        .id("terminal-input")
        .style(|_theme, _status| text_input::Style {
            background: Background::Color(Color::TRANSPARENT),
            border: Border::default(),
            icon: Color::TRANSPARENT,
            placeholder: Color::from_rgb8(190, 170, 215),
            value: Color::from_rgb8(230, 223, 240),
            selection: Color::from_rgb8(117, 69, 160),
        })
        .into()
}