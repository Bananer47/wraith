use iced::widget::{container, text, column, row, rule, Space};
use iced::{Background, Color, Element, Length, Alignment};

use crate::messages::Message;
use crate::terminal::session::TerminalEntry;
use crate::ui::theme;

pub fn view<'a>(
    entries: &'a [TerminalEntry],
    value: &'a str,
    scroll_id: &iced::widget::Id,
) -> Element<'a, Message> {
    container(
        column![
            // Workspace heading
            row![
                text("TERMINAL")
                    .font(iced::Font {
                        weight: theme::SEMIBOLD,
                        ..theme::UI_FONT
                    })
                    .size(theme::SUBHEADING_SIZE)
                    .color(Color::from_rgb8(190, 170, 215)),
            ]
            .width(Length::Fill),

            // Terminal tabs
            row![
                container(
                    text("Terminal 1")
                        .font(theme::UI_FONT)
                        .size(theme::BODY_SIZE)
                        .color(Color::from_rgb8(230, 223, 240))
                )
                .padding(10)
                .style(|_theme| container::Style {
                    background: Some(Background::Color(
                        Color::from_rgb8(117, 69, 160)
                    )),
                    ..Default::default()
                }),

                container(
                    text("+")
                        .font(theme::UI_FONT)
                        .size(theme::SUBHEADING_SIZE)
                        .color(Color::from_rgb8(190, 170, 215))
                )
                .padding(8),
            ]
            .spacing(5),

            // Divider
            rule::horizontal(1).style(|_theme| rule::Style {
                color: Color::from_rgb8(65, 48, 78),
                radius: 0.0.into(),
                fill_mode: rule::FillMode::Full,
                snap: true,
            }),

            // Terminal display area
            container(crate::terminal::renderer::view(
                entries,
                value,
                scroll_id,
            ))
                .width(Length::Fill)
                .height(Length::Fill)
                .padding(12)
                .style(|_theme| container::Style {
                    background: Some(Background::Color(
                        Color::from_rgb8(23, 18, 31)
                    )),
                    ..Default::default()
                }),

            // Status bar
            container(
                row![
                    text("CMD").font(theme::UI_FONT).size(theme::SMALL_SIZE),
                    text("•").font(theme::UI_FONT).size(theme::SMALL_SIZE),
                    text("Ready").font(theme::UI_FONT).size(theme::SMALL_SIZE),

                    Space::new().width(Length::Fill),

                    text("UTF-8").font(theme::UI_FONT).size(theme::SMALL_SIZE),
                ]
                .spacing(8)
                .align_y(Alignment::Center)
            )
            .width(Length::Fill)
            .padding(8)
            .style(|_theme| container::Style {
                background: Some(Background::Color(
                    Color::from_rgb8(33, 21, 47)
                )),
                ..Default::default()
            }),
        ]
        .spacing(12)
    )
    .width(Length::Fill)
    .height(Length::Fill)
    .padding(15)
    .style(|_theme| container::Style {
        background: Some(Background::Color(Color::from_rgb8(25, 20, 32))),
        ..Default::default()
    })
    .into()
}