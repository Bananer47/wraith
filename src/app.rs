
use iced::widget::{column, row};
use iced::{Element, Task};

use std::sync::mpsc;

use crate::messages::Message;
use crate::state::{SidebarTab, State};
use crate::terminal::session::Session;

// Initialize the application and start the terminal session.
pub fn boot() -> (State, Task<Message>) {
    let (sender, receiver) = mpsc::channel();

    let mut terminal_session = Session::new();

    // Start receiving terminal output in the background.
    terminal_session.start_reader(sender);

    (
        State {
            active_tab: SidebarTab::Explorer,
            terminal_input: String::new(),
            terminal_session,
            terminal_output: receiver,
            terminal_scroll_id: iced::widget::Id::new("terminal-output"),
        },
        Task::done(Message::FocusTerminalInput),
    )
}

// Poll for terminal output every 50 milliseconds.
pub fn subscription(_state: &State) -> iced::Subscription<Message> {
    iced::time::every(std::time::Duration::from_millis(50))
        .map(|_| Message::PollTerminalOutput)
}

// Handle application messages.
pub fn update(state: &mut State, message: Message) -> Task<Message> {
    match message {
        Message::ExplorerPressed => {
            state.active_tab = SidebarTab::Explorer;
            Task::none()
        }

        Message::CommandsPressed => {
            state.active_tab = SidebarTab::Commands;
            Task::none()
        }

        Message::SessionsPressed => {
            state.active_tab = SidebarTab::Sessions;
            Task::none()
        }

        Message::TerminalInputChanged(value) => {
            state.terminal_input = value;
            Task::none()
        }

        Message::TerminalInputSubmitted => {
            let command = state.terminal_input.trim().to_string();

            if !command.is_empty() {
                // Confirm that the input submission handler was triggered.
                state.terminal_session.add_output(format!(
                    "\r\n[DEBUG] Sending command: {command}\r\n"
                ));

                // Attempt to send the command to CMD.
                match state.terminal_session.execute(&command) {
                    Ok(()) => {
                        state.terminal_session.add_output(
                            "[DEBUG] WriteFile succeeded.\r\n".to_string()
                        );
                    }

                    Err(error) => {
                        state.terminal_session.add_output(format!(
                            "[DEBUG] WriteFile failed: {error}\r\n"
                        ));
                    }
                }
            }

            state.terminal_input.clear();

            // Return focus to the terminal input.
            iced::widget::operation::focus("terminal-input")
        }

        Message::TerminalOutputReceived(output) => {
            state.terminal_session.add_output(output);
            Task::none()
        }

        Message::PollTerminalOutput => {
            let mut received_output = false;

            // Collect all currently available terminal output.
            while let Ok(output) = state.terminal_output.try_recv() {
                state.terminal_session.add_output(output);
                received_output = true;
            }

            // Scroll down when new output arrives.
            if received_output {
                iced::widget::operation::snap_to_end(
                    state.terminal_scroll_id.clone()
                )
            } else {
                Task::none()
            }
        }

        Message::FocusTerminalInput => {
            iced::widget::operation::focus("terminal-input")
        }
    }
}

// Build the application interface.
pub fn view(state: &State) -> Element<'_, Message> {
    column![
        crate::ui::header::view(),

        row![
            crate::ui::sidebar::view(state.active_tab),

            crate::ui::workspace::view(
                &state.terminal_session.entries,
                &state.terminal_input,
                &state.terminal_scroll_id,
            ),
        ]
    ]
    .into()
}
