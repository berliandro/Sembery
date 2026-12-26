use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

const DATA: &str =
    "x1,x2,y\n1,-1,-0.5\n-1,1,0.5\n1,1,1.5\n-1,-1,-1.5\n1,1,2.5\n-1,-1,-2.5\n1,-1,0.5\n-1,1,-0.5\n";

const PROJECT_JSON: &str = r#"{
  "name": "Cancel fixture",
  "data": "data.csv",
  "delimiter": ",",
  "model": {
    "name": "fixture model",
    "constructs": [
      { "name": "X1", "indicators": ["x1"], "mode": "a" },
      { "name": "X2", "indicators": ["x2"], "mode": "a" },
      { "name": "Y", "indicators": ["y"], "mode": "a" }
    ],
    "paths": [
      { "from": "X1", "to": "Y" },
      { "from": "X2", "to": "Y" }
    ]
  }
}"#;

fn fixture_dir(label: &str) -> std::path::PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "sembery-cli-cancel-{label}-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("data.csv"), DATA).unwrap();
    std::fs::write(dir.join("project.json"), PROJECT_JSON).unwrap();
    dir
}

fn wait_until_exit(
    child: &mut std::process::Child,
    timeout: Duration,
) -> Option<std::process::ExitStatus> {
    let started = Instant::now();
    loop {
        match child.try_wait().expect("poll CLI child") {
            Some(status) => return Some(status),
            None if started.elapsed() > timeout => return None,
            None => std::thread::sleep(Duration::from_millis(20)),
        }
    }
}

#[test]
fn cancel_after_ms_stops_long_nca_promptly_without_writing_results() {
    let dir = fixture_dir("nca");
    let started = Instant::now();
    let output = Command::new(env!("CARGO_BIN_EXE_sembery"))
        .arg("nca")
        .arg("--project")
        .arg(dir.join("project.json"))
        .arg("--cause")
        .arg("x1")
        .arg("--outcome")
        .arg("y")
        .arg("--permutations")
        .arg("50000000")
        .arg("--cancel-after-ms")
        .arg("30")
        .output()
        .expect("run sembery nca");
    let elapsed = started.elapsed();
    assert!(!output.status.success(), "cancelled CLI must exit non-zero");
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        stderr.contains("calculation cancelled"),
        "expected cancellation message, got: {stderr}"
    );
    assert!(
        elapsed < Duration::from_secs(10),
        "cancellation took too long: {elapsed:?}"
    );
    assert!(
        !dir.join("nca.json").exists(),
        "cancelled NCA must not write nca.json"
    );
}

#[cfg(windows)]
#[test]
fn ctrl_break_event_sets_cancellation_flag_windows() {
    use std::os::windows::process::CommandExt;
    use windows_sys::Win32::System::Console::{CTRL_BREAK_EVENT, GenerateConsoleCtrlEvent};
    const CREATE_NEW_PROCESS_GROUP: u32 = 0x0000_0200;
    let dir = fixture_dir("ctrlbreak");
    let mut child = Command::new(env!("CARGO_BIN_EXE_sembery"))
        .arg("bootstrap")
        .arg("--project")
        .arg(dir.join("project.json"))
        .arg("--samples")
        .arg("5000000")
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .creation_flags(CREATE_NEW_PROCESS_GROUP)
        .spawn()
        .expect("spawn sembery bootstrap");
    std::thread::sleep(Duration::from_millis(150));
    assert!(
        child.try_wait().expect("poll CLI child").is_none(),
        "bootstrap finished before CTRL_BREAK was sent"
    );
    // This test harness may run without an attached console (for example in a
    // headless CI runner); skip the real signal delivery in that case because
    // GenerateConsoleCtrlEvent cannot deliver CTRL_BREAK without a console.
    let delivered = unsafe { GenerateConsoleCtrlEvent(CTRL_BREAK_EVENT, child.id()) };
    if delivered == 0 {
        eprintln!(
            "skipping CTRL_BREAK delivery: no attached console (error {})",
            std::io::Error::last_os_error()
        );
        let _ = child.kill();
        let _ = child.wait();
        return;
    }
    let status = wait_until_exit(&mut child, Duration::from_secs(10));
    let Some(status) = status else {
        let _ = child.kill();
        panic!("CLI did not stop after CTRL_BREAK");
    };
    let output = child.wait_with_output().expect("collect CLI output");
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(!status.success(), "cancelled CLI must exit non-zero");
    assert!(
        stderr.contains("calculation cancelled"),
        "expected cancellation message after CTRL_BREAK, got: {stderr}"
    );
    assert!(!dir.join("bootstrap.json").exists());
}

#[test]
fn cancel_file_stops_running_bootstrap_while_it_is_still_active() {
    let dir = fixture_dir("bootstrap");
    let cancel_path = dir.join("cancel.flag");
    let mut child = Command::new(env!("CARGO_BIN_EXE_sembery"))
        .arg("bootstrap")
        .arg("--project")
        .arg(dir.join("project.json"))
        .arg("--samples")
        .arg("5000000")
        .arg("--cancel-file")
        .arg(&cancel_path)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("spawn sembery bootstrap");
    // Give the CLI time to enter the bootstrap resampling loop.
    std::thread::sleep(Duration::from_millis(150));
    assert!(
        child.try_wait().expect("poll CLI child").is_none(),
        "bootstrap finished before cancellation file was created"
    );
    std::fs::write(&cancel_path, b"cancel").unwrap();
    let cancel_started = Instant::now();
    let status = wait_until_exit(&mut child, Duration::from_secs(15));
    let elapsed = cancel_started.elapsed();
    let Some(status) = status else {
        let _ = child.kill();
        panic!("CLI did not stop after cancel file was created");
    };
    let output = child.wait_with_output().expect("collect CLI output");
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(!status.success(), "cancelled CLI must exit non-zero");
    assert!(
        stderr.contains("calculation cancelled"),
        "expected cancellation message, got: {stderr}"
    );
    assert!(
        elapsed < Duration::from_secs(5),
        "cancel file response too slow: {elapsed:?}"
    );
    assert!(
        !dir.join("bootstrap.json").exists(),
        "cancelled bootstrap must not write bootstrap.json"
    );
    assert!(output.stdout.is_empty(), "no partial results expected");
}

#[cfg(unix)]
fn unix_signal_stops_running_bootstrap(signal: i32, label: &str) {
    let dir = fixture_dir(label);
    let mut child = Command::new(env!("CARGO_BIN_EXE_sembery"))
        .arg("bootstrap")
        .arg("--project")
        .arg(dir.join("project.json"))
        .arg("--samples")
        .arg("5000000")
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("spawn sembery bootstrap");
    // Give the CLI time to install its signal handler and enter resampling.
    std::thread::sleep(Duration::from_millis(150));
    assert!(
        child.try_wait().expect("poll CLI child").is_none(),
        "bootstrap finished before {label} signal was sent"
    );
    let delivered = unsafe { libc::kill(child.id() as libc::pid_t, signal) };
    assert_eq!(
        delivered,
        0,
        "sending {label} failed: {}",
        std::io::Error::last_os_error()
    );
    let signal_started = Instant::now();
    let status = wait_until_exit(&mut child, Duration::from_secs(15));
    let elapsed = signal_started.elapsed();
    let Some(status) = status else {
        let _ = child.kill();
        panic!("CLI did not stop after {label}");
    };
    let output = child.wait_with_output().expect("collect CLI output");
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(!status.success(), "cancelled CLI must exit non-zero");
    assert!(
        stderr.contains("calculation cancelled"),
        "expected cancellation message after {label}, got: {stderr}"
    );
    assert!(
        elapsed < Duration::from_secs(5),
        "{label} cancellation took too long: {elapsed:?}"
    );
    assert!(
        !dir.join("bootstrap.json").exists(),
        "cancelled bootstrap must not write bootstrap.json after {label}"
    );
    assert!(output.stdout.is_empty(), "no partial results expected");
}

#[cfg(unix)]
#[test]
fn unix_sigterm_sets_cancellation_flag_and_stops_cli() {
    unix_signal_stops_running_bootstrap(libc::SIGTERM, "sigterm");
}

#[cfg(unix)]
#[test]
fn unix_sigint_sets_cancellation_flag_and_stops_cli() {
    unix_signal_stops_running_bootstrap(libc::SIGINT, "sigint");
}
