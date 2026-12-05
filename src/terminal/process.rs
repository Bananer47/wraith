
use std::io;
use std::sync::mpsc::Sender;
use std::thread;

use crate::terminal::backend::windows::WindowsTerminal;

#[derive(Debug, Clone, Copy)]
pub struct TerminalSize {
    pub columns: u16,
    pub rows: u16,
}

impl TerminalSize {
    pub const DEFAULT: Self = Self {
        columns: 100,
        rows: 30,
    };

    pub fn new(columns: u16, rows: u16) -> Self {
        Self {
            columns: columns.max(1),
            rows: rows.max(1),
        }
    }
}

pub struct TerminalProcess {
    backend: WindowsTerminal,
    pub size: TerminalSize,
}

impl TerminalProcess {
    // Create a terminal process using the default dimensions.
    pub fn spawn() -> Self {
        Self::try_spawn()
            .expect("Failed to start Windows terminal process")
    }

    // Fallible process creation.
    pub fn try_spawn() -> io::Result<Self> {
        let size = TerminalSize::DEFAULT;

        let backend = WindowsTerminal::new(
            size.columns,
            size.rows,
        )?;

        Ok(Self {
            backend,
            size,
        })
    }

    // Send raw bytes to the terminal.
    pub fn write_input(&self, bytes: &[u8]) -> io::Result<usize> {
        self.backend.write_input(bytes)
    }

    // Submit a command to the shell.
    pub fn write_command(&self, command: &str) -> io::Result<()> {
        if command.is_empty() {
            return Ok(());
        }

        let command_line = format!("{command}\r\n");
        let bytes = command_line.as_bytes();

        let mut total_written = 0;

        // Continue writing until the entire command is sent.
        while total_written < bytes.len() {
            let written = self.write_input(
                &bytes[total_written..]
            )?;

            if written == 0 {
                return Err(io::Error::other(
                    "Failed to write command to terminal"
                ));
            }

            total_written += written;
        }

        Ok(())
    }

    // Read one chunk of terminal output.
    pub fn read_output(&self) -> io::Result<String> {
        let mut buffer = [0u8; 4096];

        let bytes_read = self.backend.read_output(&mut buffer)?;

        Ok(String::from_utf8_lossy(
            &buffer[..bytes_read]
        ).into_owned())
    }

    // Resize the terminal.
    pub fn resize(
        &mut self,
        columns: u16,
        rows: u16,
    ) -> io::Result<()> {
        let size = TerminalSize::new(columns, rows);

        self.backend.resize(
            size.columns,
            size.rows,
        )?;

        self.size = size;

        Ok(())
    }

    // Check whether the shell is running.
    pub fn is_running(&self) -> io::Result<bool> {
        self.backend.is_running()
    }

    // Get the shell exit code.
    pub fn exit_code(&self) -> io::Result<Option<u32>> {
        self.backend.exit_code()
    }

    // Shut down the shell and release resources.
    pub fn shutdown(&mut self) -> io::Result<()> {
        self.backend.shutdown()
    }

    // Start a background thread that continuously reads output.
    pub fn start_reader(&mut self, sender: Sender<String>) {
        let mut reader = match self.backend.output_reader() {
            Ok(reader) => reader,

            Err(error) => {
                let _ = sender.send(format!(
                    "[Terminal output reader error: {error}]"
                ));

                return;
            }
        };

        thread::spawn(move || {
            let mut buffer = [0u8; 4096];

            loop {
                match reader.read(&mut buffer) {
                    Ok(0) => break,

                    Ok(bytes_read) => {
                        let output = String::from_utf8_lossy(
                            &buffer[..bytes_read]
                        ).into_owned();

                        if sender.send(output).is_err() {
                            break;
                        }
                    }

                    Err(error) => {
                        let _ = sender.send(format!(
                            "\r\n[Terminal read error: {error}]\r\n"
                        ));

                        break;
                    }
                }
            }
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn terminal_size_rejects_zero_dimensions() {
        let size = TerminalSize::new(0, 0);

        assert_eq!(size.columns, 1);
        assert_eq!(size.rows, 1);
    }

    #[test]
    fn terminal_size_preserves_valid_dimensions() {
        let size = TerminalSize::new(120, 40);

        assert_eq!(size.columns, 120);
        assert_eq!(size.rows, 40);
    }

    #[test]
    fn cmd_reads_command_output() {
        let mut process = TerminalProcess::spawn();

        process.write_command("echo WRAITH_TEST_MARKER").unwrap();

        let mut output = String::new();

        loop {
            let chunk = process.read_output().unwrap();

            output.push_str(&chunk);

            if output.contains("WRAITH_TEST_MARKER") {
                break;
            }
        }

        assert!(output.contains("WRAITH_TEST_MARKER"));

        process.shutdown().unwrap();
    }

    #[test]
    fn cmd_process_starts_and_runs() {
        let process = TerminalProcess::try_spawn().unwrap();

        assert!(process.is_running().unwrap());
    }
}
