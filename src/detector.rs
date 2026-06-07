use crate::model::{ModeState, ProcessInfo, ShellInfo, ShellKind, ShellMode};
use crate::util;
use std::collections::BTreeMap;
use std::io::IsTerminal;
use std::path::PathBuf;
use std::process::Command;

#[derive(Debug, Clone, Default)]
pub struct DetectionOverrides {
    pub shell: Option<String>,
    pub login: Option<bool>,
    pub interactive: Option<bool>,
}

pub fn detect(
    env: &BTreeMap<String, String>,
    overrides: &DetectionOverrides,
) -> (ShellInfo, ShellMode) {
    let parent_process = parent_process();
    let shell_input = overrides
        .shell
        .clone()
        .or_else(|| env.get("SHELL").cloned())
        .or_else(|| {
            parent_process
                .as_ref()
                .and_then(|process| process.argv0.clone())
        })
        .unwrap_or_else(|| "sh".to_string());

    let shell_path = resolve_shell_path(&shell_input, env);
    let shell_name = shell_path
        .as_ref()
        .and_then(|path| path.file_name())
        .and_then(|name| name.to_str())
        .or_else(|| shell_input.rsplit('/').next())
        .unwrap_or(&shell_input)
        .trim_start_matches('-')
        .to_string();

    let kind = ShellKind::from_name(&shell_name);
    let mut notes = Vec::new();
    if overrides.shell.is_some() {
        notes.push("shell selected from --shell".to_string());
    } else if env.get("SHELL").is_some() {
        notes.push("shell inferred from SHELL environment variable".to_string());
    } else if parent_process.is_some() {
        notes.push("shell inferred from parent process argv0".to_string());
    } else {
        notes.push(
            "shell fallback selected because neither SHELL nor parent process was available"
                .to_string(),
        );
    }

    if !kind.is_supported_static_mvp() {
        notes.push("this shell has conservative/non-MVP static rule coverage".to_string());
    }

    let version = shell_path
        .as_ref()
        .and_then(|path| detect_version(&kind, path));

    let login = overrides
        .login
        .map(ModeState::from_bool)
        .unwrap_or_else(|| {
            parent_process
                .as_ref()
                .and_then(|process| process.argv0.as_ref())
                .map(|argv0| ModeState::from_bool(argv0.starts_with('-')))
                .unwrap_or(ModeState::Unknown)
        });

    let interactive = overrides
        .interactive
        .map(ModeState::from_bool)
        .unwrap_or_else(|| {
            let tty = std::io::stdin().is_terminal() || std::io::stdout().is_terminal();
            if tty || env.get("PS1").is_some() {
                ModeState::Yes
            } else {
                ModeState::Unknown
            }
        });

    let ssh = ModeState::from_bool(
        env.get("SSH_CONNECTION").is_some() || env.get("SSH_CLIENT").is_some(),
    );
    let terminal = ModeState::from_bool(
        env.get("TERM")
            .map(|term| term != "dumb" && !term.is_empty())
            .unwrap_or(false)
            && (std::io::stdin().is_terminal() || std::io::stdout().is_terminal()),
    );

    (
        ShellInfo {
            kind,
            name: shell_name,
            path: shell_path,
            version,
            parent_process,
            detection_notes: notes,
        },
        ShellMode {
            login,
            interactive,
            ssh,
            terminal,
        },
    )
}

fn resolve_shell_path(input: &str, env: &BTreeMap<String, String>) -> Option<PathBuf> {
    let path = PathBuf::from(input.trim_start_matches('-'));
    if path.is_absolute() && path.exists() {
        Some(path)
    } else {
        util::find_in_path(input.trim_start_matches('-'), env)
    }
}

fn detect_version(kind: &ShellKind, path: &PathBuf) -> Option<String> {
    let args: &[&str] = match kind {
        ShellKind::Bash | ShellKind::Zsh | ShellKind::Fish | ShellKind::Nu => &["--version"],
        ShellKind::Dash => &["-c", "echo dash"],
        ShellKind::Ksh | ShellKind::Mksh => &["--version"],
        _ => return None,
    };

    let output = Command::new(path).args(args).output().ok()?;
    let text = if output.stdout.is_empty() {
        String::from_utf8_lossy(&output.stderr).to_string()
    } else {
        String::from_utf8_lossy(&output.stdout).to_string()
    };

    text.lines()
        .next()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .map(ToOwned::to_owned)
}

#[cfg(target_family = "unix")]
fn parent_process() -> Option<ProcessInfo> {
    let pid = std::os::unix::process::parent_id();
    process_info(pid)
}

#[cfg(not(target_family = "unix"))]
fn parent_process() -> Option<ProcessInfo> {
    None
}

#[cfg(target_os = "linux")]
fn process_info(pid: u32) -> Option<ProcessInfo> {
    let comm = std::fs::read_to_string(format!("/proc/{pid}/comm"))
        .ok()
        .map(|value| value.trim().to_string())
        .filter(|value| !value.is_empty());

    let argv = std::fs::read(format!("/proc/{pid}/cmdline"))
        .ok()
        .map(|bytes| {
            bytes
                .split(|byte| *byte == 0)
                .filter(|part| !part.is_empty())
                .map(|part| String::from_utf8_lossy(part).to_string())
                .collect::<Vec<_>>()
        })
        .unwrap_or_default();

    let command = if argv.is_empty() {
        comm.clone()?
    } else {
        argv.join(" ")
    };

    let argv0 = argv
        .first()
        .cloned()
        .or_else(|| comm.clone())
        .and_then(|value| value.rsplit('/').next().map(ToOwned::to_owned));

    Some(ProcessInfo {
        pid,
        command,
        argv0,
    })
}

#[cfg(all(target_family = "unix", not(target_os = "linux")))]
fn process_info(pid: u32) -> Option<ProcessInfo> {
    let output = Command::new("ps")
        .args(["-p", &pid.to_string(), "-o", "command="])
        .output()
        .ok()?;
    if !output.status.success() {
        return None;
    }

    let command = String::from_utf8_lossy(&output.stdout).trim().to_string();
    if command.is_empty() {
        return None;
    }

    let argv0 = command
        .split_whitespace()
        .next()
        .and_then(|value| value.rsplit('/').next())
        .map(ToOwned::to_owned);

    Some(ProcessInfo {
        pid,
        command,
        argv0,
    })
}
