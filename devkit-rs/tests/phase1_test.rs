use std::net::TcpListener;
use std::process::Command;

#[test]
fn test_sys_proc() {
    let status = Command::new("cargo")
        .args([
            "run", "--", "--format", "json", "sys", "proc", "--limit", "5",
        ])
        .current_dir("devkit-rs")
        .status()
        .expect("Failed to execute command");

    assert!(status.success());
}

#[test]
fn test_sys_top() {
    let status = Command::new("cargo")
        .args(["run", "--", "sys", "top"])
        .current_dir("devkit-rs")
        .status()
        .expect("Failed to execute command");

    assert!(status.success());
}

#[test]
fn test_sys_port() {
    // Open a random port
    let listener = TcpListener::bind("127.0.0.1:0").expect("Failed to bind to random port");
    let port = listener
        .local_addr()
        .expect("Failed to get local addr")
        .port();

    let output = Command::new("cargo")
        .args([
            "run",
            "--",
            "--format",
            "json",
            "sys",
            "port",
            port.to_string().as_str(),
        ])
        .current_dir("devkit-rs")
        .output()
        .expect("Failed to execute command");

    if !output.status.success() {
        println!("STDOUT: {}", String::from_utf8_lossy(&output.stdout));
        println!("STDERR: {}", String::from_utf8_lossy(&output.stderr));
    }
    assert!(output.status.success());

    let stdout = String::from_utf8_lossy(&output.stdout);
    // On macOS, this should find the port. On other OS, it might skip.
    #[cfg(target_os = "macos")]
    {
        assert!(stdout.contains(&port.to_string()));
    }
}
