use genomeplus_workbench::process_util::{
    hidden_command, run_output_with_timeout, wsl_executable, wsl_is_available,
};
use std::time::{Duration, Instant};

#[cfg(windows)]
fn shell_sleep_command(seconds: u32) -> std::process::Command {
    let mut cmd = hidden_command("cmd");
    cmd.args(["/C", &format!("ping -n {} 127.0.0.1 >nul", seconds + 1)]);
    cmd
}

#[cfg(not(windows))]
fn shell_sleep_command(seconds: u32) -> std::process::Command {
    let mut cmd = hidden_command("sh");
    cmd.args(["-c", &format!("sleep {seconds}")]);
    cmd
}

#[cfg(windows)]
fn noisy_output_command() -> std::process::Command {
    let mut cmd = hidden_command("cmd");
    cmd.args(["/C", "for /L %i in (1,1,400) do @echo GENOMEPLUS_LINE_%i"]);
    cmd
}

#[cfg(not(windows))]
fn noisy_output_command() -> std::process::Command {
    let mut cmd = hidden_command("sh");
    cmd.args([
        "-c",
        "i=1; while [ $i -le 400 ]; do echo GENOMEPLUS_LINE_$i; i=$((i+1)); done",
    ]);
    cmd
}

#[test]
fn hidden_command_captures_output_and_enforces_timeout() {
    let mut fast = {
        #[cfg(windows)]
        {
            let mut c = hidden_command("cmd");
            c.args(["/C", "echo GP_OK"]);
            c
        }
        #[cfg(not(windows))]
        {
            let mut c = hidden_command("sh");
            c.args(["-c", "echo GP_OK"]);
            c
        }
    };
    let out = run_output_with_timeout(&mut fast, Duration::from_secs(5), 4096).unwrap();
    assert!(out.status.success());
    assert!(String::from_utf8_lossy(&out.stdout).contains("GP_OK"));

    let mut slow = shell_sleep_command(5);
    let started = Instant::now();
    let err = run_output_with_timeout(&mut slow, Duration::from_millis(250), 4096).unwrap_err();
    assert_eq!(err.kind(), std::io::ErrorKind::TimedOut);
    assert!(
        started.elapsed() < Duration::from_secs(2),
        "timed out child took {:?}",
        started.elapsed()
    );
}

#[test]
fn bounded_capture_drains_large_streams_without_deadlock() {
    let mut noisy = noisy_output_command();
    let out = run_output_with_timeout(&mut noisy, Duration::from_secs(10), 256).unwrap();
    assert!(out.status.success());
    assert_eq!(out.stdout.len(), 256);
}

#[cfg(windows)]
#[test]
fn wsl_probe_uses_system32_executable_and_completes_bounded() {
    let wsl = wsl_executable();
    assert!(
        wsl.to_string_lossy()
            .to_ascii_lowercase()
            .ends_with("\\system32\\wsl.exe"),
        "unexpected wsl path: {}",
        wsl.display()
    );
    let started = Instant::now();
    // Must not hang or panic when run hidden, regardless of whether a distro is installed.
    let _ = wsl_is_available();
    assert!(
        started.elapsed() < Duration::from_secs(6),
        "wsl_is_available exceeded bounded timeout: {:?}",
        started.elapsed()
    );
}

#[cfg(windows)]
#[test]
#[ignore = "Requires WSL2 Ubuntu-22.04 provisioned on the local Windows host"]
fn wsl_host_ubuntu_is_available_hidden() {
    // Must not hang or fail pipe initialization (`0x800700e8`) when run hidden.
    assert!(
        wsl_is_available(),
        "WSL2 Ubuntu-22.04 host probe returned false"
    );
}
