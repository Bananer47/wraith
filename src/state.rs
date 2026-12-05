use crate::terminal::session::Session;
use std::sync::mpsc::Receiver;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum SidebarTab {
    Explorer,
    Commands,
    Sessions,
}

pub struct State {
    pub active_tab: SidebarTab,
    pub terminal_input: String,
    pub terminal_session: Session,
    pub terminal_output: Receiver<String>,
    pub terminal_scroll_id: iced::widget::Id,
}