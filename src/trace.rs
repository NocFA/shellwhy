use crate::model::{ModeState, ShellInfo, ShellKind, ShellMode, TraceInfo};
use crate::util;
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

#[derive(Debug, Clone)]
pub enum TraceResult {
    Observed {
        files: Vec<PathBuf>,
        info: TraceInfo,
    },
    Unavailable(TraceInfo),
    Failed(TraceInfo),
}

pub fn run_trace(
    shell: &ShellInfo,
    mode: &ShellMode,
    env: &BTreeMap<String, String>,
) -> TraceResult {
    if cfg!(target_os = "linux") {
        run_strace(shell, mode, env)
    } else if cfg!(target_os = "macos") {
        TraceResult::Unavailable(TraceInfo {
            requested: true,
            backend: Some("dtruss/fs_usage".to_string()),
            available: false,
            command: Vec::new(),
            observed_files: Vec::new(),
            warnings: vec![
                "macOS trace mode is not implemented in this MVP; dtruss/fs_usage support will be added later."
                    .to_string(),
            ],
        })
    } else {
        TraceResult::Unavailable(TraceInfo {
            requested: true,
            backend: None,
            available: false,
            command: Vec::new(),
            observed_files: Vec::new(),
            warnings: vec!["no trace backend is implemented for this platform".to_string()],
        })
    }
}

fn run_strace(shell: &ShellInfo, mode: &ShellMode, env: &BTreeMap<String, String>) -> TraceResult {
    let Some(strace) = util::find_in_path("strace", env) else {
        return TraceResult::Unavailable(TraceInfo {
            requested: true,
            backend: Some("strace".to_string()),
            available: false,
            command: Vec::new(),
            observed_files: Vec::new(),
            warnings: vec![
                "strace is not installed or not in PATH; falling back to static inference only."
                    .to_string(),
            ],
        });
    };

    let Some(shell_path) = shell.path.clone() else {
        return TraceResult::Unavailable(TraceInfo {
            requested: true,
            backend: Some("strace".to_string()),
            available: false,
            command: Vec::new(),
            observed_files: Vec::new(),
            warnings: vec![
                "cannot trace because the shell executable path was not resolved".to_string(),
            ],
        });
    };

    let trace_file = std::env::temp_dir().join(format!(
        "shellwhy-strace-{}-{}.log",
        std::process::id(),
        shell.kind.display_name()
    ));

    let shell_args = shell_args(&shell.kind, mode);
    let mut command_preview = vec![strace.display().to_string()];
    command_preview.extend([
        "-f".to_string(),
        "-e".to_string(),
        "trace=open,openat,openat2,access,stat,statx,newfstatat".to_string(),
        "-o".to_string(),
        trace_file.display().to_string(),
        shell_path.display().to_string(),
    ]);
    command_preview.extend(shell_args.clone());

    let mut command = Command::new(&strace);
    command.env_clear();
    for (key, value) in env {
        command.env(key, value);
    }

    let status = command
        .arg("-f")
        .arg("-e")
        .arg("trace=open,openat,openat2,access,stat,statx,newfstatat")
        .arg("-o")
        .arg(&trace_file)
        .arg(&shell_path)
        .args(&shell_args)
        .status();

    let mut info = TraceInfo {
        requested: true,
        backend: Some("strace".to_string()),
        available: true,
        command: command_preview,
        observed_files: Vec::new(),
        warnings: vec![
            "trace mode launches a fresh target shell and may run user startup code.".to_string(),
        ],
    };

    match status {
        Ok(status) if status.success() => {
            let files = parse_strace_file(&trace_file);
            let _ = fs::remove_file(&trace_file);
            info.observed_files = files.clone();
            TraceResult::Observed { files, info }
        }
        Ok(status) => {
            info.warnings
                .push(format!("strace command exited with status {status}"));
            let files = parse_strace_file(&trace_file);
            let _ = fs::remove_file(&trace_file);
            if files.is_empty() {
                TraceResult::Failed(info)
            } else {
                info.observed_files = files.clone();
                TraceResult::Observed { files, info }
            }
        }
        Err(error) => {
            info.available = false;
            info.warnings.push(format!("failed to run strace: {error}"));
            TraceResult::Failed(info)
        }
    }
}

fn shell_args(kind: &ShellKind, mode: &ShellMode) -> Vec<String> {
    match kind {
        ShellKind::Bash => {
            let mut args = Vec::new();
            if mode.login == ModeState::Yes {
                args.push("--login".to_string());
            }
            if mode.interactive != ModeState::No {
                args.push("-i".to_string());
            }
            args.extend(["-c".to_string(), "exit".to_string()]);
            args
        }
        ShellKind::Zsh => {
            let mut args = Vec::new();
            if mode.login == ModeState::Yes {
                args.push("-l".to_string());
            }
            if mode.interactive != ModeState::No {
                args.push("-i".to_string());
            }
            args.extend(["-c".to_string(), "exit".to_string()]);
            args
        }
        ShellKind::Fish => {
            let mut args = Vec::new();
            if mode.login == ModeState::Yes {
                args.push("--login".to_string());
            }
            if mode.interactive != ModeState::No {
                args.push("--interactive".to_string());
            }
            args.extend(["--command".to_string(), "exit".to_string()]);
            args
        }
        ShellKind::Nu => vec!["-c".to_string(), "exit".to_string()],
        _ => vec!["-c".to_string(), "exit".to_string()],
    }
}

fn parse_strace_file(path: &Path) -> Vec<PathBuf> {
    let Ok(content) = fs::read_to_string(path) else {
        return Vec::new();
    };

    let mut files = Vec::new();
    for line in content.lines() {
        if !(line.contains("open")
            || line.contains("access")
            || line.contains("stat")
            || line.contains("newfstatat"))
        {
            continue;
        }

        if line.contains(" = -1 ") {
            continue;
        }

        for quoted in quoted_strings(line) {
            if quoted.starts_with('/') {
                files.push(PathBuf::from(quoted));
            }
        }
    }

    util::dedupe_paths(files)
}

fn quoted_strings(line: &str) -> Vec<String> {
    let mut values = Vec::new();
    let mut current = String::new();
    let mut in_quote = false;
    let mut escape = false;

    for ch in line.chars() {
        if !in_quote {
            if ch == '"' {
                in_quote = true;
                current.clear();
            }
            continue;
        }

        if escape {
            current.push(ch);
            escape = false;
            continue;
        }

        match ch {
            '\\' => escape = true,
            '"' => {
                in_quote = false;
                values.push(current.clone());
                current.clear();
            }
            _ => current.push(ch),
        }
    }

    values
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_successful_strace_paths() {
        let content = r#"
123 openat(AT_FDCWD, "/etc/zsh/zshenv", O_RDONLY|O_CLOEXEC) = 3
123 access("/missing", R_OK) = -1 ENOENT (No such file or directory)
123 newfstatat(AT_FDCWD, "/home/me/.zshrc", {st_mode=S_IFREG}, 0) = 0
"#;
        let path = std::env::temp_dir().join(format!("shellwhy-test-{}.log", std::process::id()));
        fs::write(&path, content).unwrap();
        let files = parse_strace_file(&path);
        let _ = fs::remove_file(path);

        assert_eq!(
            files,
            vec![
                PathBuf::from("/etc/zsh/zshenv"),
                PathBuf::from("/home/me/.zshrc")
            ]
        );
    }
}
