//! Bounded, console-hidden subprocess lifecycle helpers for desktop GUI safety on Windows.
use std::{
    ffi::{OsStr, OsString},
    io::Read,
    path::PathBuf,
    process::{Command, Output, Stdio},
    sync::{Mutex, OnceLock},
    time::{Duration, Instant},
};

#[cfg(windows)]
use std::os::windows::{io::AsRawHandle, process::CommandExt};

/// Win32 process creation flag suppressing visible console / Windows Terminal popups
/// when console utilities (`wsl.exe`, `python.exe`, CLI probes) are launched by a GUI binary.
#[cfg(windows)]
pub const CREATE_NO_WINDOW: u32 = 0x0800_0000;

#[cfg(windows)]
mod win_job {
    use std::ffi::c_void;
    use std::os::windows::io::RawHandle;

    const JOB_OBJECT_EXTENDED_LIMIT_INFORMATION_CLASS: u32 = 9;
    const JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE: u32 = 0x0000_2000;

    #[repr(C)]
    struct IoCounters {
        read_operation_count: u64,
        write_operation_count: u64,
        other_operation_count: u64,
        read_transfer_count: u64,
        write_transfer_count: u64,
        other_transfer_count: u64,
    }

    #[repr(C)]
    struct JobObjectBasicLimitInformation {
        per_process_user_time_limit: i64,
        per_job_user_time_limit: i64,
        limit_flags: u32,
        minimum_working_set_size: usize,
        maximum_working_set_size: usize,
        active_process_limit: u32,
        affinity: usize,
        priority_class: u32,
        scheduling_class: u32,
    }

    #[repr(C)]
    struct JobObjectExtendedLimitInformation {
        basic_limit_information: JobObjectBasicLimitInformation,
        io_info: IoCounters,
        process_memory_limit: usize,
        job_memory_limit: usize,
        peak_process_memory_used: usize,
        peak_job_memory_used: usize,
    }

    unsafe extern "system" {
        fn CreateJobObjectW(attributes: *mut c_void, name: *const u16) -> *mut c_void;
        fn SetInformationJobObject(
            job: *mut c_void,
            info_class: u32,
            info: *const c_void,
            length: u32,
        ) -> i32;
        fn AssignProcessToJobObject(job: *mut c_void, process: *mut c_void) -> i32;
        fn TerminateJobObject(job: *mut c_void, exit_code: u32) -> i32;
        fn CloseHandle(handle: *mut c_void) -> i32;
    }

    pub struct JobGuard {
        handle: *mut c_void,
    }

    impl JobGuard {
        pub fn attach(process_handle: RawHandle) -> Option<Self> {
            // Safety: Null security/name pointers allocate a private anonymous Job Object.
            let handle = unsafe { CreateJobObjectW(std::ptr::null_mut(), std::ptr::null()) };
            if handle.is_null() {
                return None;
            }
            // Safety: Zeroed POD struct matching Win32 JOBOBJECT_EXTENDED_LIMIT_INFORMATION (144 B on x64).
            let mut info: JobObjectExtendedLimitInformation = unsafe { std::mem::zeroed() };
            info.basic_limit_information.limit_flags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE;
            let configured = unsafe {
                SetInformationJobObject(
                    handle,
                    JOB_OBJECT_EXTENDED_LIMIT_INFORMATION_CLASS,
                    (&raw const info).cast(),
                    std::mem::size_of::<JobObjectExtendedLimitInformation>() as u32,
                )
            };
            if configured == 0
                || unsafe { AssignProcessToJobObject(handle, process_handle.cast()) } == 0
            {
                unsafe { CloseHandle(handle) };
                return None;
            }
            Some(Self { handle })
        }

        pub fn terminate_tree(&self) {
            unsafe {
                TerminateJobObject(self.handle, 1);
            }
        }
    }

    impl Drop for JobGuard {
        fn drop(&mut self) {
            unsafe {
                CloseHandle(self.handle);
            }
        }
    }
}

/// Resolves the canonical Windows System32 `wsl.exe` path without relying on PATH ambiguity.
pub fn wsl_executable() -> PathBuf {
    #[cfg(windows)]
    {
        PathBuf::from(
            std::env::var_os("SystemRoot").unwrap_or_else(|| OsString::from("C:\\Windows")),
        )
        .join("System32\\wsl.exe")
    }
    #[cfg(not(windows))]
    {
        PathBuf::from("wsl")
    }
}

/// Constructs a subprocess `Command` configured with `Stdio::null()` stdin and, on Windows,
/// `CREATE_NO_WINDOW` (`0x08000000`) to prevent terminal window flashing or ConPTY `0x800700e8`.
pub fn hidden_command<S: AsRef<OsStr>>(program: S) -> Command {
    let mut cmd = Command::new(program);
    cmd.stdin(Stdio::null());
    #[cfg(windows)]
    {
        cmd.creation_flags(CREATE_NO_WINDOW);
    }
    cmd
}

fn spawn_bounded_reader<R: Read + Send + 'static>(
    mut reader: R,
    max_bytes: usize,
) -> std::thread::JoinHandle<std::io::Result<Vec<u8>>> {
    std::thread::spawn(move || {
        let mut captured = Vec::new();
        let mut buf = [0u8; 8192];
        loop {
            let n = reader.read(&mut buf)?;
            if n == 0 {
                break;
            }
            if captured.len() < max_bytes {
                let take = (max_bytes - captured.len()).min(n);
                captured.extend_from_slice(&buf[..take]);
            }
        }
        Ok(captured)
    })
}

/// Runs a `Command` with null stdin, piped stdout/stderr drained up to `max_capture_bytes`
/// per stream, and hard timeout cleanup (killing the full process tree on Windows) to avoid
/// hung or orphaned processes.
pub fn run_output_with_timeout(
    cmd: &mut Command,
    timeout: Duration,
    max_capture_bytes: usize,
) -> std::io::Result<Output> {
    cmd.stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    let mut child = cmd.spawn()?;
    #[cfg(windows)]
    let job = win_job::JobGuard::attach(child.as_raw_handle());

    let stdout_pipe = child
        .stdout
        .take()
        .ok_or_else(|| std::io::Error::other("missing piped stdout"))?;
    let stderr_pipe = child
        .stderr
        .take()
        .ok_or_else(|| std::io::Error::other("missing piped stderr"))?;
    let out_reader = spawn_bounded_reader(stdout_pipe, max_capture_bytes);
    let err_reader = spawn_bounded_reader(stderr_pipe, max_capture_bytes);

    let deadline = Instant::now() + timeout;
    let status = loop {
        if let Some(exit) = child.try_wait()? {
            break exit;
        }
        if Instant::now() >= deadline {
            #[cfg(windows)]
            if let Some(ref guard) = job {
                guard.terminate_tree();
            }
            let _ = child.kill();
            let _ = child.wait();
            #[cfg(windows)]
            drop(job);
            let _ = out_reader.join();
            let _ = err_reader.join();
            return Err(std::io::Error::new(
                std::io::ErrorKind::TimedOut,
                "subprocess exceeded timeout",
            ));
        }
        std::thread::sleep(Duration::from_millis(15));
    };

    let stdout = out_reader
        .join()
        .map_err(|_| std::io::Error::other("stdout reader thread panicked"))??;
    let stderr = err_reader
        .join()
        .map_err(|_| std::io::Error::other("stderr reader thread panicked"))??;
    #[cfg(windows)]
    drop(job);
    Ok(Output {
        status,
        stdout,
        stderr,
    })
}

/// Checks whether WSL2 is available using `CREATE_NO_WINDOW`, a 5s timeout, and a short 15s TTL
/// cache to avoid redundant `wsl --status` subprocess storms across tabs.
pub fn wsl_is_available() -> bool {
    static CACHE: OnceLock<Mutex<Option<(Instant, bool)>>> = OnceLock::new();
    let cache = CACHE.get_or_init(|| Mutex::new(None));
    if let Some((checked_at, ok)) = *cache.lock().unwrap_or_else(|e| e.into_inner())
        && checked_at.elapsed() < Duration::from_secs(15)
    {
        return ok;
    }

    let ok = {
        let mut cmd = hidden_command(wsl_executable());
        cmd.arg("--status");
        run_output_with_timeout(&mut cmd, Duration::from_secs(5), 64 * 1024)
            .is_ok_and(|o| o.status.success())
    };
    *cache.lock().unwrap_or_else(|e| e.into_inner()) = Some((Instant::now(), ok));
    ok
}
