use crate::model::{Confidence, ShellKind, ToolFinding};
use crate::util;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SourceReference {
    pub target: PathBuf,
    pub line: usize,
    pub raw: String,
}

pub fn parse_source_references(
    content: &str,
    from_path: &Path,
    env: &BTreeMap<String, String>,
    home: &Path,
) -> Vec<SourceReference> {
    let base_dir = from_path.parent().unwrap_or_else(|| Path::new("."));
    let mut refs = Vec::new();

    for (index, line) in content.lines().enumerate() {
        let words = shell_words(line);
        for pos in 0..words.len() {
            let token = words[pos].trim_start_matches('\\');
            if token != "source" && token != "." {
                continue;
            }

            let Some(next) = words.get(pos + 1) else {
                continue;
            };

            if next.starts_with('-') {
                continue;
            }

            if let Some(expanded) = expand_safe_path(next, env, home, base_dir) {
                refs.push(SourceReference {
                    target: expanded,
                    line: index + 1,
                    raw: line.trim().to_string(),
                });
            }
        }
    }

    refs
}

pub fn detect_tooling_in_file(
    content: &str,
    path: &Path,
    _env: &BTreeMap<String, String>,
    _home: &Path,
) -> Vec<ToolFinding> {
    let mut findings = Vec::new();
    let lower_content = content.to_ascii_lowercase();

    let mut add = |name: &str, evidence: String| {
        findings.push(ToolFinding {
            name: name.to_string(),
            confidence: Confidence::Inferred,
            evidence,
            path: Some(path.to_path_buf()),
        });
    };

    for (line_no, line) in content.lines().enumerate() {
        if line.trim_start().starts_with('#') {
            continue;
        }

        let lower = line.to_ascii_lowercase();
        let evidence = || format!("{}:{}: {}", path.display(), line_no + 1, line.trim());

        if lower.contains("starship init") {
            add("starship", evidence());
        }
        if lower.contains("oh-my-zsh.sh") || lower.contains(".oh-my-zsh") {
            add("oh-my-zsh", evidence());
        }
        if lower.contains("prezto") {
            add("prezto", evidence());
        }
        if lower.contains("antidote") {
            add("antidote", evidence());
        }
        if lower.contains("zinit") {
            add("zinit", evidence());
        }
        if lower.contains("powerlevel10k") || lower.contains("p10k") {
            add("powerlevel10k", evidence());
        }
        if lower.contains("oh-my-posh") || lower.contains("ohmyposh") {
            add("oh-my-posh", evidence());
        }
        if lower.contains("direnv hook") {
            add("direnv", evidence());
        }
        if lower.contains("asdf.sh") || lower.contains("asdf.fish") || lower.contains("asdf exec") {
            add("asdf", evidence());
        }
        if lower.contains("pyenv init") || lower.contains(".pyenv") {
            add("pyenv", evidence());
        }
        if lower.contains("rbenv init") || lower.contains(".rbenv") {
            add("rbenv", evidence());
        }
        if lower.contains("nvm.sh") || lower.contains("nvm_dir") {
            add("nvm", evidence());
        }
        if lower.contains("fnm env") {
            add("fnm", evidence());
        }
        if lower.contains("fisher") {
            add("fisher", evidence());
        }
        if lower.contains("tide") {
            add("tide", evidence());
        }
    }

    if path.file_name().and_then(|name| name.to_str()) == Some("fish_plugins") {
        for plugin in lower_content.lines().map(str::trim) {
            if plugin.contains("fisher") {
                add(
                    "fisher",
                    format!("{} lists fish plugin `{plugin}`", path.display()),
                );
            }
            if plugin.contains("tide") {
                add(
                    "tide",
                    format!("{} lists fish plugin `{plugin}`", path.display()),
                );
            }
        }
    }

    findings
        .into_iter()
        .filter(|finding| !finding.evidence.trim().is_empty())
        .collect()
}

pub fn detect_possible_tooling(
    env: &BTreeMap<String, String>,
    home: &Path,
    fish_config_home: &Path,
    shell: &ShellKind,
) -> Vec<ToolFinding> {
    let mut findings = Vec::new();

    let mut dirs = vec![
        ("asdf", home.join(".asdf")),
        ("pyenv", home.join(".pyenv")),
        ("rbenv", home.join(".rbenv")),
        (
            "nvm",
            env.get("NVM_DIR")
                .map(PathBuf::from)
                .unwrap_or_else(|| home.join(".nvm")),
        ),
    ];

    if shell == &ShellKind::Zsh {
        dirs.extend([
            (
                "oh-my-zsh",
                env.get("ZSH")
                    .map(PathBuf::from)
                    .unwrap_or_else(|| home.join(".oh-my-zsh")),
            ),
            ("prezto", home.join(".zprezto")),
        ]);
    }

    for (name, path) in dirs {
        if path.exists() {
            findings.push(ToolFinding {
                name: name.to_string(),
                confidence: Confidence::ExistsMayNotLoad,
                evidence: format!(
                    "{} exists, but no startup hook was inferred",
                    path.display()
                ),
                path: Some(path),
            });
        }
    }

    if shell == &ShellKind::Fish {
        let fish_functions = fish_config_home.join("fish/functions");
        for (name, file) in [
            ("fisher", fish_functions.join("fisher.fish")),
            ("tide", fish_functions.join("tide.fish")),
        ] {
            if file.exists() {
                findings.push(ToolFinding {
                    name: name.to_string(),
                    confidence: Confidence::ExistsMayNotLoad,
                    evidence: format!(
                        "{} exists, but fish may autoload it only on demand",
                        file.display()
                    ),
                    path: Some(file),
                });
            }
        }
    }

    for binary in ["starship", "oh-my-posh", "direnv", "fnm"] {
        if let Some(path) = util::find_in_path(binary, env) {
            findings.push(ToolFinding {
                name: binary.to_string(),
                confidence: Confidence::ExistsMayNotLoad,
                evidence: format!(
                    "{} is installed in PATH, but no shell hook was inferred",
                    binary
                ),
                path: Some(path),
            });
        }
    }

    findings
}

fn expand_safe_path(
    raw: &str,
    env: &BTreeMap<String, String>,
    home: &Path,
    base_dir: &Path,
) -> Option<PathBuf> {
    let mut value = strip_shell_quotes(raw.trim()).to_string();

    if value.is_empty()
        || value.contains("$(")
        || value.contains('`')
        || value.contains('*')
        || value.contains('?')
        || value.starts_with('(')
    {
        return None;
    }

    let known = safe_vars(env, home);
    for (name, replacement) in known {
        value = value.replace(&format!("${{{name}}}"), &replacement);
        value = value.replace(&format!("${name}"), &replacement);
    }

    if value.contains('$') {
        return None;
    }

    if value == "~" {
        return Some(home.to_path_buf());
    }
    if let Some(rest) = value.strip_prefix("~/") {
        return Some(home.join(rest));
    }

    let path = PathBuf::from(value);
    if path.is_absolute() {
        Some(path)
    } else {
        Some(base_dir.join(path))
    }
}

fn safe_vars(env: &BTreeMap<String, String>, home: &Path) -> Vec<(&'static str, String)> {
    let default_xdg = home.join(".config").to_string_lossy().to_string();
    let default_zdotdir = home.to_string_lossy().to_string();
    let default_nvm = home.join(".nvm").to_string_lossy().to_string();
    let default_zsh = home.join(".oh-my-zsh").to_string_lossy().to_string();

    vec![
        ("HOME", home.to_string_lossy().to_string()),
        (
            "ZDOTDIR",
            env.get("ZDOTDIR").cloned().unwrap_or(default_zdotdir),
        ),
        (
            "XDG_CONFIG_HOME",
            env.get("XDG_CONFIG_HOME").cloned().unwrap_or(default_xdg),
        ),
        ("BASH_ENV", env.get("BASH_ENV").cloned().unwrap_or_default()),
        ("ENV", env.get("ENV").cloned().unwrap_or_default()),
        ("ZSH", env.get("ZSH").cloned().unwrap_or(default_zsh)),
        (
            "NVM_DIR",
            env.get("NVM_DIR").cloned().unwrap_or(default_nvm),
        ),
    ]
}

fn strip_shell_quotes(raw: &str) -> &str {
    let bytes = raw.as_bytes();
    if bytes.len() >= 2 {
        let first = bytes[0];
        let last = bytes[bytes.len() - 1];
        if (first == b'\'' && last == b'\'') || (first == b'"' && last == b'"') {
            return &raw[1..raw.len() - 1];
        }
    }
    raw
}

fn shell_words(line: &str) -> Vec<String> {
    let mut words = Vec::new();
    let mut current = String::new();
    let mut quote: Option<char> = None;
    let mut chars = line.chars().peekable();

    while let Some(ch) = chars.next() {
        match (ch, quote) {
            ('#', None) if current.trim().is_empty() => break,
            ('#', None) => current.push(ch),
            ('\'' | '"', None) => {
                quote = Some(ch);
                current.push(ch);
            }
            (q, Some(active)) if q == active => {
                quote = None;
                current.push(q);
            }
            ('\\', _) => {
                current.push(ch);
                if let Some(next) = chars.next() {
                    current.push(next);
                }
            }
            (';' | '\n' | '\t' | ' ', None) => {
                if !current.is_empty() {
                    words.push(current.clone());
                    current.clear();
                }
            }
            ('&', None) if chars.peek() == Some(&'&') => {
                let _ = chars.next();
                if !current.is_empty() {
                    words.push(current.clone());
                    current.clear();
                }
            }
            ('|', None) if chars.peek() == Some(&'|') => {
                let _ = chars.next();
                if !current.is_empty() {
                    words.push(current.clone());
                    current.clear();
                }
            }
            _ => current.push(ch),
        }
    }

    if !current.is_empty() {
        words.push(current);
    }

    words
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_simple_source_statements() {
        let home = PathBuf::from("/tmp/home");
        let env = BTreeMap::from([("HOME".to_string(), home.display().to_string())]);
        let refs = parse_source_references(
            r#"
            source ~/.bashrc
            [ -f "$HOME/.aliases" ] && . "$HOME/.aliases"
            source "$(something)"
            "#,
            &home.join(".bash_profile"),
            &env,
            &home,
        );

        let targets: Vec<_> = refs.into_iter().map(|reference| reference.target).collect();
        assert_eq!(targets, vec![home.join(".bashrc"), home.join(".aliases")]);
    }

    #[test]
    fn leaves_unknown_variables_unexpanded() {
        let home = PathBuf::from("/tmp/home");
        let env = BTreeMap::new();
        let refs = parse_source_references(
            "source $PLUGIN_HOME/init.sh",
            &home.join(".zshrc"),
            &env,
            &home,
        );
        assert!(refs.is_empty());
    }
}
