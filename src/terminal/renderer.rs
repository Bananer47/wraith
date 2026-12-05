
use iced::widget::{column, row, text, scrollable};
use iced::{Color, Element, Length};

use crate::messages::Message;
use crate::terminal::session::TerminalEntry;
use crate::ui::theme;

pub fn view<'a>(
    entries: &'a [TerminalEntry],
    value: &'a str,
    scroll_id: &iced::widget::Id,
) -> Element<'a, Message> {
    let mut lines = column![];

    for entry in entries {
        match entry {
            TerminalEntry::Command(command) => {
                lines = lines.push(
                    row![
                        text(r"C:\Users\User>")
                            .font(theme::UI_FONT)
                            .size(theme::BODY_SIZE)
                            .color(Color::from_rgb8(230, 223, 240)),
                        text(command)
                            .font(theme::UI_FONT)
                            .size(theme::BODY_SIZE)
                            .color(Color::from_rgb8(230, 223, 240)),
                    ]
                );
            }

            TerminalEntry::Output(output) => {
                lines = lines.push(
                    text(output)
                        .font(theme::UI_FONT)
                        .size(theme::BODY_SIZE)
                        .color(Color::from_rgb8(190, 170, 215)),
                );
            }
        }
    }

    let input = row![
        text(r"C:\Users\User>")
            .font(theme::UI_FONT)
            .size(theme::BODY_SIZE)
            .color(Color::from_rgb8(230, 223, 240)),
        crate::terminal::input::view(value),
    ]
    .width(Length::Fill)
    .spacing(6);

    column![
        scrollable(lines.width(Length::Fill))
            .id(scroll_id.clone())
            .width(Length::Fill)
            .height(Length::Fill),
        input,
    ]
    .width(Length::Fill)
    .height(Length::Fill)
    .spacing(4)
    .into()
}
