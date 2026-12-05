
use std::io;
use std::sync::mpsc::Sender;

use crate::terminal::process::{
    TerminalProcess,
    TerminalSize,
};

#[derive(Debug, Clone)]
pub enum TerminalEntry {
    Command(String),
    Output(String),
}

pub struct Session {
    pub entries: Vec<TerminalEntry>,
    pub process: TerminalProcess,
}

impl Session {
    // Create a new session using the default terminal dimensions.
    pub fn new() -> Self {
        Self::try_new()
            .expect("Failed to create terminal session")
    }

    // Fallible session creation.
    pub fn try_new() -> io::Result<Self> {
        Ok(Self {
            entries: Vec::new(),
            process: TerminalProcess::try_spawn()?,
        })
    }

    // Record a submitted command in terminal history.
    pub fn add_command(&mut self, command: String) {
        self.entries.push(TerminalEntry::Command(command));
    }

    // Record received terminal output.
    pub fn add_output(&mut self, output: String) {
        self.entries.push(TerminalEntry::Output(output));
    }

    // Submit a command and record it in terminal history.
    pub fn execute(&mut self, command: &str) -> io::Result<()> {
        if command.trim().is_empty() {
            return Ok(());
        }

        self.add_command(command.to_string());

        self.process.write_command(command)
    }

    // Send raw keyboard input to the terminal.
    pub fn write_input(&self, bytes: &[u8]) -> io::Result<usize> {
        self.process.write_input(bytes)
    }

    // Start the background terminal output reader.
    pub fn start_reader(&mut self, sender: Sender<String>) {
        self.process.start_reader(sender);
    }

    // Resize the terminal.
    pub fn resize(
        &mut self,
        columns: u16,
        rows: u16,
    ) -> io::Result<()> {
        self.process.resize(columns, rows)
    }

    // Get the current terminal dimensions.
    pub fn dimensions(&self) -> TerminalSize {
        self.process.size
    }

    // Check whether the terminal process is running.
    pub fn is_running(&self) -> io::Result<bool> {
        self.process.is_running()
    }

    // Retrieve the terminal process exit code.
    pub fn exit_code(&self) -> io::Result<Option<u32>> {
        self.process.exit_code()
    }

    // Clear displayed history without closing the shell.
    pub fn clear_history(&mut self) {
        self.entries.clear();
    }

    // Shut down this terminal session.
    pub fn shutdown(&mut self) -> io::Result<()> {
        self.process.shutdown()
    }
}
