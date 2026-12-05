#[derive(Debug, Clone)]
pub enum Message {
    ExplorerPressed,
    CommandsPressed,
    SessionsPressed,
    TerminalInputChanged(String),
    TerminalInputSubmitted,
    TerminalOutputReceived(String),
    PollTerminalOutput,
    FocusTerminalInput,
}