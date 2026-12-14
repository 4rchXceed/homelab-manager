use std::process::Command;

fn main() {
    let version_result = Command::new("git")
        .args(["describe", "--tags", "--always", "--dirty"])
        .output();

    match version_result {
        Ok(version) => {
            println!(
                "cargo:rustc-env=GIT_VERSION={}",
                String::from_utf8_lossy(&version.stdout).trim()
            );
        }
        Err(_) => {
            println!("cargo:rustc-env=GIT_VERSION=unknown");
        }
    }
}
