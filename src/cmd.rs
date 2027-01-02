//! Helpers for calling OS tools. On Windows the console window is suppressed so
//! that running `reg`, `nvidia-smi` or `powershell` never flashes a terminal.

use std::path::Path;
use std::process::Command;

#[allow(unused_mut)]
pub fn command(program: &str) -> Command {
    let mut cmd = Command::new(program);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        cmd.creation_flags(CREATE_NO_WINDOW);
    }
    cmd
}

/// Runs a program to completion. On success returns trimmed stdout; on failure
/// returns stderr (or stdout / exit status if stderr is empty).
pub fn run_capture(program: &str, args: &[&str]) -> Result<String, String> {
    let out = command(program)
        .args(args)
        .output()
        .map_err(|e| format!("{program}: {e}"))?;
    if out.status.success() {
        Ok(String::from_utf8_lossy(&out.stdout).trim().to_string())
    } else {
        let stderr = String::from_utf8_lossy(&out.stderr).trim().to_string();
        let stdout = String::from_utf8_lossy(&out.stdout).trim().to_string();
        Err(if !stderr.is_empty() {
            stderr
        } else if !stdout.is_empty() {
            stdout
        } else {
            format!("{program} exited with {}", out.status)
        })
    }
}

/// Starts a program without waiting for it to finish.
pub fn spawn(program: &str, args: &[&str]) -> Result<(), String> {
    command(program)
        .args(args)
        .spawn()
        .map(|_| ())
        .map_err(|e| format!("{program}: {e}"))
}

/// Checks whether a program exists on PATH without executing it.
pub fn exists(program: &str) -> bool {
    let Some(paths) = std::env::var_os("PATH") else {
        return false;
    };
    std::env::split_paths(&paths).any(|dir| {
        dir.join(program).is_file()
            || (cfg!(windows) && dir.join(format!("{program}.exe")).is_file())
    })
}

/// Opens a folder in the OS file manager.
pub fn open_path(path: &Path) {
    let target = path.to_string_lossy().into_owned();
    let opener = if cfg!(windows) { "explorer" } else { "xdg-open" };
    let _ = spawn(opener, &[target.as_str()]);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn missing_program_is_not_found() {
        assert!(!exists("definitely-not-a-real-program-ufo-xyz"));
    }
}
