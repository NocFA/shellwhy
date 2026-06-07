use std::collections::{BTreeMap, HashMap};
use std::env;
use std::ffi::OsStr;
use std::fs;
use std::path::{Path, PathBuf};

pub fn env_snapshot() -> BTreeMap<String, String> {
    env::vars().collect()
}

pub fn interesting_env(env: &BTreeMap<String, String>) -> BTreeMap<String, String> {
    [
        "SHELL",
        "HOME",
        "ZDOTDIR",
        "XDG_CONFIG_HOME",
        "BASH_ENV",
        "ENV",
        "ZSH",
        "NVM_DIR",
        "SSH_CONNECTION",
        "SSH_CLIENT",
        "TERM",
    ]
    .iter()
    .filter_map(|key| {
        env.get(*key)
            .map(|value| ((*key).to_string(), value.clone()))
    })
    .collect()
}

pub fn find_in_path(name: &str, env: &BTreeMap<String, String>) -> Option<PathBuf> {
    let path = env.get("PATH")?;
    env::split_paths(path).find_map(|dir| {
        let candidate = dir.join(name);
        if is_executable_file(&candidate) {
            Some(candidate)
        } else {
            None
        }
    })
}

pub fn is_executable_file(path: &Path) -> bool {
    fs::metadata(path).map(|m| m.is_file()).unwrap_or(false)
}

pub fn sorted_files_with_extension(dir: &Path, ext: &str) -> Vec<PathBuf> {
    let Ok(entries) = fs::read_dir(dir) else {
        return Vec::new();
    };

    let mut files: Vec<PathBuf> = entries
        .filter_map(Result::ok)
        .map(|entry| entry.path())
        .filter(|path| path.is_file())
        .filter(|path| path.extension() == Some(OsStr::new(ext)))
        .collect();
    files.sort();
    files
}

pub fn read_to_string_if_file(path: &Path) -> Option<String> {
    if path.is_file() {
        fs::read_to_string(path).ok()
    } else {
        None
    }
}

pub fn dedupe_paths(paths: Vec<PathBuf>) -> Vec<PathBuf> {
    let mut seen = HashMap::new();
    let mut out = Vec::new();
    for path in paths {
        let key = path.to_string_lossy().to_string();
        if seen.insert(key, ()).is_none() {
            out.push(path);
        }
    }
    out
}

pub fn home_from_env(env: &BTreeMap<String, String>) -> PathBuf {
    env.get("HOME")
        .map(PathBuf::from)
        .or_else(|| env::var_os("HOME").map(PathBuf::from))
        .unwrap_or_else(|| PathBuf::from("."))
}

pub fn display_command(command: &[String]) -> String {
    command.join(" ")
}
