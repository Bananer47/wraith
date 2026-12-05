
use std::io;
use std::mem::size_of;
use std::os::windows::ffi::OsStrExt;
use std::path::PathBuf;

use windows::core::{Error as WindowsError, PCWSTR, PWSTR};

use windows::Win32::Foundation::{
    CloseHandle,
    DuplicateHandle,
    HANDLE,
    DUPLICATE_SAME_ACCESS,
    WAIT_TIMEOUT,
};

use windows::Win32::System::Console::{
    ClosePseudoConsole,
    CreatePseudoConsole,
    ResizePseudoConsole,
    COORD,
    HPCON,
};

use windows::Win32::System::Pipes::CreatePipe;

use windows::Win32::System::Threading::{
    CreateProcessW,
    DeleteProcThreadAttributeList,
    GetCurrentProcess,
    GetExitCodeProcess,
    InitializeProcThreadAttributeList,
    TerminateProcess,
    UpdateProcThreadAttribute,
    WaitForSingleObject,
    EXTENDED_STARTUPINFO_PRESENT,
    INFINITE,
    LPPROC_THREAD_ATTRIBUTE_LIST,
    PROCESS_INFORMATION,
    PROC_THREAD_ATTRIBUTE_PSEUDOCONSOLE,
    STARTUPINFOEXW,
    STARTUPINFOW,
};

use windows::Win32::Storage::FileSystem::{
    ReadFile,
    WriteFile,
};

fn to_io_error(error: WindowsError) -> io::Error {
    io::Error::other(error.to_string())
}

fn close_handle(handle: HANDLE) {
    if !handle.is_invalid() {
        unsafe {
            let _ = CloseHandle(handle);
        }
    }
}

pub struct WindowsTerminal {
    pseudoconsole: HPCON,
    input: HANDLE,
    output: HANDLE,
    process: HANDLE,
    thread: HANDLE,
    columns: u16,
    rows: u16,
}

impl WindowsTerminal {
    pub fn new(columns: u16, rows: u16) -> io::Result<Self> {
        let columns = columns.max(1);
        let rows = rows.max(1);

        // Resolve the exact Windows system CMD executable.
        let windir = std::env::var_os("WINDIR")
            .ok_or_else(|| {
                io::Error::new(
                    io::ErrorKind::NotFound,
                    "WINDIR environment variable not found",
                )
            })?;

        let cmd_path = PathBuf::from(windir)
            .join("System32")
            .join("cmd.exe");

        let application_name: Vec<u16> = cmd_path
            .as_os_str()
            .encode_wide()
            .chain(std::iter::once(0))
            .collect();

        let mut input_read = HANDLE::default();
        let mut input_write = HANDLE::default();

        let mut output_read = HANDLE::default();
        let mut output_write = HANDLE::default();

        // Create the input pipe.
        unsafe {
            CreatePipe(
                &mut input_read,
                &mut input_write,
                None,
                0,
            )
            .map_err(to_io_error)?;
        }

        // Create the output pipe.
        if let Err(error) = unsafe {
            CreatePipe(
                &mut output_read,
                &mut output_write,
                None,
                0,
            )
        } {
            close_handle(input_read);
            close_handle(input_write);

            return Err(to_io_error(error));
        }

        let size = COORD {
            X: columns as i16,
            Y: rows as i16,
        };

        // Create the pseudo console.
        let pseudoconsole = match unsafe {
            CreatePseudoConsole(
                size,
                input_read,
                output_write,
                0,
            )
        } {
            Ok(handle) => handle,

            Err(error) => {
                close_handle(input_read);
                close_handle(input_write);
                close_handle(output_read);
                close_handle(output_write);

                return Err(to_io_error(error));
            }
        };

        // ConPTY now owns these two pipe ends.
        close_handle(input_read);
        close_handle(output_write);

        // Determine the required attribute-list size.
        let mut attribute_size = 0usize;

        unsafe {
            let _ = InitializeProcThreadAttributeList(
                None,
                1,
                None,
                &mut attribute_size,
            );
        }

        if attribute_size == 0 {
            close_handle(input_write);
            close_handle(output_read);

            unsafe {
                ClosePseudoConsole(pseudoconsole);
            }

            return Err(io::Error::last_os_error());
        }

        // Allocate pointer-aligned memory.
        let word_count = attribute_size.div_ceil(size_of::<usize>());

        let mut attribute_buffer = vec![0usize; word_count];

        let attribute_list = LPPROC_THREAD_ATTRIBUTE_LIST(
            attribute_buffer.as_mut_ptr().cast()
        );

        // Initialize the attribute list.
        if let Err(error) = unsafe {
            InitializeProcThreadAttributeList(
                Some(attribute_list),
                1,
                None,
                &mut attribute_size,
            )
        } {
            close_handle(input_write);
            close_handle(output_read);

            unsafe {
                ClosePseudoConsole(pseudoconsole);
            }

            return Err(to_io_error(error));
        }

        // Attach the pseudo console to the child process.
        let attribute_result = unsafe {
            UpdateProcThreadAttribute(
                attribute_list,
                0,
                PROC_THREAD_ATTRIBUTE_PSEUDOCONSOLE as usize,
                Some(pseudoconsole.0 as *const std::ffi::c_void),
                size_of::<HPCON>(),
                None,
                None,
            )
        };

        if let Err(error) = attribute_result {
            unsafe {
                DeleteProcThreadAttributeList(attribute_list);
                ClosePseudoConsole(pseudoconsole);
            }

            close_handle(input_write);
            close_handle(output_read);

            return Err(to_io_error(error));
        }

        // Prepare extended startup information.
        let startup_info = STARTUPINFOEXW {
            StartupInfo: STARTUPINFOW {
                cb: size_of::<STARTUPINFOEXW>() as u32,
                ..Default::default()
            },
            lpAttributeList: attribute_list,
        };

        let mut process_info = PROCESS_INFORMATION::default();

        // Prepare the CMD command line.
        let mut command_line: Vec<u16> =
            "cmd.exe /D /Q".encode_utf16().collect();

        command_line.push(0);

        // Launch the exact System32 CMD executable attached to ConPTY.
        let process_result = unsafe {
            CreateProcessW(
                PCWSTR(application_name.as_ptr()),
                Some(PWSTR(command_line.as_mut_ptr())),
                None,
                None,
                false,
                EXTENDED_STARTUPINFO_PRESENT,
                None,
                PCWSTR::null(),
                &startup_info.StartupInfo,
                &mut process_info,
            )
        };

        // The attribute list is no longer needed.
        unsafe {
            DeleteProcThreadAttributeList(attribute_list);
        }

        if let Err(error) = process_result {
            unsafe {
                ClosePseudoConsole(pseudoconsole);
            }

            close_handle(input_write);
            close_handle(output_read);

            return Err(to_io_error(error));
        }

        Ok(Self {
            pseudoconsole,
            input: input_write,
            output: output_read,
            process: process_info.hProcess,
            thread: process_info.hThread,
            columns,
            rows,
        })
    }

    // Write raw terminal input.
    pub fn write_input(&self, bytes: &[u8]) -> io::Result<usize> {
        if bytes.is_empty() {
            return Ok(0);
        }

        let mut bytes_written = 0u32;

        unsafe {
            WriteFile(
                self.input,
                Some(bytes),
                Some(&mut bytes_written),
                None,
            )
            .map_err(to_io_error)?;
        }

        Ok(bytes_written as usize)
    }

    // Read raw terminal output.
    pub fn read_output(&self, buffer: &mut [u8]) -> io::Result<usize> {
        if buffer.is_empty() {
            return Ok(0);
        }

        let mut bytes_read = 0u32;

        unsafe {
            ReadFile(
                self.output,
                Some(buffer),
                Some(&mut bytes_read),
                None,
            )
            .map_err(to_io_error)?;
        }

        Ok(bytes_read as usize)
    }

    // Create an independent handle for a background output reader.
    pub fn output_reader(&self) -> io::Result<WindowsOutputReader> {
        let mut duplicate = HANDLE::default();

        unsafe {
            DuplicateHandle(
                GetCurrentProcess(),
                self.output,
                GetCurrentProcess(),
                &mut duplicate,
                0,
                false,
                DUPLICATE_SAME_ACCESS,
            )
            .map_err(to_io_error)?;
        }

        Ok(WindowsOutputReader {
            handle: duplicate,
        })
    }

    // Resize the pseudo console.
    pub fn resize(
        &mut self,
        columns: u16,
        rows: u16,
    ) -> io::Result<()> {
        let columns = columns.max(1);
        let rows = rows.max(1);

        let size = COORD {
            X: columns as i16,
            Y: rows as i16,
        };

        unsafe {
            ResizePseudoConsole(
                self.pseudoconsole,
                size,
            )
            .map_err(to_io_error)?;
        }

        self.columns = columns;
        self.rows = rows;

        Ok(())
    }

    pub fn dimensions(&self) -> (u16, u16) {
        (self.columns, self.rows)
    }

    // Check whether CMD is still running.
    pub fn is_running(&self) -> io::Result<bool> {
        let result = unsafe {
            WaitForSingleObject(self.process, 0)
        };

        Ok(result == WAIT_TIMEOUT)
    }

    // Get the process exit code.
    pub fn exit_code(&self) -> io::Result<Option<u32>> {
        let mut exit_code = 0u32;

        unsafe {
            GetExitCodeProcess(
                self.process,
                &mut exit_code,
            )
            .map_err(to_io_error)?;
        }

        // 259 means STILL_ACTIVE.
        if exit_code == 259 {
            Ok(None)
        } else {
            Ok(Some(exit_code))
        }
    }

    // Shut down the process and release resources.
    pub fn shutdown(&mut self) -> io::Result<()> {
        if self.process.is_invalid() {
            return Ok(());
        }

        if self.is_running()? {
            unsafe {
                TerminateProcess(self.process, 1)
                    .map_err(to_io_error)?;

                let _ = WaitForSingleObject(
                    self.process,
                    INFINITE,
                );
            }
        }

        close_handle(self.process);
        close_handle(self.thread);
        close_handle(self.input);
        close_handle(self.output);

        unsafe {
            ClosePseudoConsole(self.pseudoconsole);
        }

        self.process = HANDLE::default();
        self.thread = HANDLE::default();
        self.input = HANDLE::default();
        self.output = HANDLE::default();

        Ok(())
    }
}

// Owns a duplicated output-pipe handle.
pub struct WindowsOutputReader {
    handle: HANDLE,
}

// SAFETY: This reader exclusively owns its duplicated Windows handle.
unsafe impl Send for WindowsOutputReader {}

impl WindowsOutputReader {
    pub fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
        if buffer.is_empty() {
            return Ok(0);
        }

        let mut bytes_read = 0u32;

        unsafe {
            ReadFile(
                self.handle,
                Some(buffer),
                Some(&mut bytes_read),
                None,
            )
            .map_err(to_io_error)?;
        }

        Ok(bytes_read as usize)
    }
}

impl Drop for WindowsOutputReader {
    fn drop(&mut self) {
        close_handle(self.handle);
    }
}

impl Drop for WindowsTerminal {
    fn drop(&mut self) {
        let _ = self.shutdown();
    }
}
