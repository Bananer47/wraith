use iced::widget::{column, container, rule, text};
use iced::{Alignment, Background, Color, Element, Length};

use crate::messages::Message;
use crate::ui::theme;

pub fn view() -> Element<'static, Message> {
    container(
        column![
            text("WRAITH")
                .font(iced::Font {
                    weight: theme::SEMIBOLD,
                    ..theme::UI_FONT
                })
                .size(theme::TITLE_SIZE)
                .color(Color::from_rgb8(230, 223, 240)),
                
            rule::horizontal(2).style(|_theme| rule::Style {
                color: Color::from_rgb8(117, 69, 160),
                radius: 0.0.into(),
                fill_mode: rule::FillMode::Full,
                snap: true,
            })
        ]
        .width(Length::Fill)
        .align_x(Alignment::Center)
        .spacing(8)
    )
    .width(Length::Fill)
    .padding([8.0, 20.0])
    .style(|_theme| container::Style {
        background: Some(Background::Color(
            Color::from_rgb8(33, 21, 47)
        )),
        ..Default::default()
    })
    .into()
}