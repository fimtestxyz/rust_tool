fn main() {
    let output = std::process::Command::new("rustc")
        .arg("--version")
        .output()
        .expect("Failed to execute rustc");
    let version = String::from_utf8(output.stdout).expect("Failed to parse rustc version");
    println!("cargo:rustc-env=RUSTC_VERSION={}", version.trim());
}
