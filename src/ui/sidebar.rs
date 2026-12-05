
use iced::widget::{button, column, container, rule};
use iced::{Alignment, Background, Color, Element, Length};

use crate::messages::Message;
use crate::state::SidebarTab;
use crate::ui::theme;

pub fn view(active_tab: SidebarTab) -> Element<'static, Message> {
    container(
        column![
            rule::horizontal(1).style(|_theme| rule::Style {
                color: Color::from_rgb8(65, 48, 78),
                radius: 0.0.into(),
                fill_mode: rule::FillMode::Full,
                snap: true,
            }),

            button(
                iced::widget::text("EXPLORER")
                    .font(iced::Font {
                        weight: theme::REGULAR,
                        ..theme::UI_FONT
                    })
                    .size(theme::BODY_SIZE)
            )
                .on_press(Message::ExplorerPressed)
                .style(move |_theme, _status| {
                    let background = if active_tab == SidebarTab::Explorer {
                        Color::from_rgb8(117, 69, 160)
                    } else {
                        Color::from_rgb8(57, 38, 79)
                    };

                    button::Style {
                        background: Some(Background::Color(background)),
                        text_color: Color::from_rgb8(230, 223, 240),
                        ..button::Style::default()
                    }
                }),

            rule::horizontal(1).style(|_theme| rule::Style {
                color: Color::from_rgb8(65, 48, 78),
                radius: 0.0.into(),
                fill_mode: rule::FillMode::Full,
                snap: true,
            }),

            button("COMMANDS")
                .on_press(Message::CommandsPressed)
                .style(move |_theme, _status| {
                    let background = if active_tab == SidebarTab::Commands {
                        Color::from_rgb8(117, 69, 160)
                    } else {
                        Color::from_rgb8(57, 38, 79)
                    };

                    button::Style {
                        background: Some(Background::Color(background)),
                        text_color: Color::from_rgb8(230, 223, 240),
                        ..button::Style::default()
                    }
                }),

            rule::horizontal(1).style(|_theme| rule::Style {
                color: Color::from_rgb8(65, 48, 78),
                radius: 0.0.into(),
                fill_mode: rule::FillMode::Full,
                snap: true,
            }),

            button("SESSIONS")
                .on_press(Message::SessionsPressed)
                .style(move |_theme, _status| {
                    let background = if active_tab == SidebarTab::Sessions {
                        Color::from_rgb8(117, 69, 160)
                    } else {
                        Color::from_rgb8(57, 38, 79)
                    };

                    button::Style {
                        background: Some(Background::Color(background)),
                        text_color: Color::from_rgb8(230, 223, 240),
                        ..button::Style::default()
                    }
                }),

            rule::horizontal(1).style(|_theme| rule::Style {
                color: Color::from_rgb8(65, 48, 78),
                radius: 0.0.into(),
                fill_mode: rule::FillMode::Full,
                snap: true,
            }),
        ]
        .spacing(12)
        .align_x(Alignment::Center)
    )
    .width(220)
    .height(Length::Fill)
    .padding(15)
    .style(|_theme| container::Style {
        background: Some(Background::Color(Color::from_rgb8(33, 21, 47))),
        ..Default::default()
    })
    .into()
}
