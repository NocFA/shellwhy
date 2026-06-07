use serde::Serialize;
use std::collections::BTreeMap;
use std::fmt;
use std::path::PathBuf;

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ShellKind {
    Bash,
    Zsh,
    Fish,
    PosixSh,
    Dash,
    Ksh,
    Mksh,
    Tcsh,
    Csh,
    Nu,
    Unknown,
}

impl ShellKind {
    pub fn from_name(name: &str) -> Self {
        let lower = name
            .rsplit('/')
            .next()
            .unwrap_or(name)
            .trim_start_matches('-')
            .to_ascii_lowercase();

        match lower.as_str() {
            "bash" => Self::Bash,
            "zsh" => Self::Zsh,
            "fish" => Self::Fish,
            "sh" => Self::PosixSh,
            "dash" => Self::Dash,
            "ksh" | "ksh93" => Self::Ksh,
            "mksh" => Self::Mksh,
            "tcsh" => Self::Tcsh,
            "csh" => Self::Csh,
            "nu" | "nushell" => Self::Nu,
            _ => Self::Unknown,
        }
    }

    pub fn display_name(&self) -> &'static str {
        match self {
            Self::Bash => "bash",
            Self::Zsh => "zsh",
            Self::Fish => "fish",
            Self::PosixSh => "sh",
            Self::Dash => "dash",
            Self::Ksh => "ksh",
            Self::Mksh => "mksh",
            Self::Tcsh => "tcsh",
            Self::Csh => "csh",
            Self::Nu => "nu",
            Self::Unknown => "unknown",
        }
    }

    pub fn is_supported_static_mvp(&self) -> bool {
        matches!(self, Self::Bash | Self::Zsh | Self::Fish)
    }
}

impl fmt::Display for ShellKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.display_name())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ModeState {
    Yes,
    No,
    Unknown,
}

impl ModeState {
    pub fn from_bool(value: bool) -> Self {
        if value { Self::Yes } else { Self::No }
    }

    pub fn is_yes(self) -> bool {
        self == Self::Yes
    }

    pub fn is_no(self) -> bool {
        self == Self::No
    }
}

impl fmt::Display for ModeState {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Yes => f.write_str("yes"),
            Self::No => f.write_str("no"),
            Self::Unknown => f.write_str("unknown"),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ShellMode {
    pub login: ModeState,
    pub interactive: ModeState,
    pub ssh: ModeState,
    pub terminal: ModeState,
}

impl Default for ShellMode {
    fn default() -> Self {
        Self {
            login: ModeState::Unknown,
            interactive: ModeState::Unknown,
            ssh: ModeState::Unknown,
            terminal: ModeState::Unknown,
        }
    }
}

impl ShellMode {
    pub fn label(&self) -> String {
        let mut parts = Vec::new();

        match self.interactive {
            ModeState::Yes => parts.push("interactive"),
            ModeState::No => parts.push("non-interactive"),
            ModeState::Unknown => parts.push("unknown-interactivity"),
        }

        match self.login {
            ModeState::Yes => parts.push("login"),
            ModeState::No => parts.push("non-login"),
            ModeState::Unknown => parts.push("unknown-login"),
        }

        parts.push("shell");
        parts.join(" ")
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ShellInfo {
    pub kind: ShellKind,
    pub name: String,
    pub path: Option<PathBuf>,
    pub version: Option<String>,
    pub parent_process: Option<ProcessInfo>,
    pub detection_notes: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ProcessInfo {
    pub pid: u32,
    pub command: String,
    pub argv0: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Confidence {
    Confirmed,
    Inferred,
    ExistsMayNotLoad,
    NotFound,
    Skipped,
    Unknown,
}

impl Confidence {
    pub fn label(self) -> &'static str {
        match self {
            Self::Confirmed => "confirmed",
            Self::Inferred => "inferred",
            Self::ExistsMayNotLoad => "possible",
            Self::NotFound => "missing",
            Self::Skipped => "skipped",
            Self::Unknown => "unknown",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct FileFinding {
    pub path: PathBuf,
    pub confidence: Confidence,
    pub reason: String,
    pub shell: ShellKind,
    pub source: FindingSource,
    pub order: usize,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum FindingSource {
    ShellRule,
    SourceStatement { from: PathBuf },
    Trace,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ToolFinding {
    pub name: String,
    pub confidence: Confidence,
    pub evidence: String,
    pub path: Option<PathBuf>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct TraceInfo {
    pub requested: bool,
    pub backend: Option<String>,
    pub available: bool,
    pub command: Vec<String>,
    pub observed_files: Vec<PathBuf>,
    pub warnings: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Report {
    pub tool_name: String,
    pub shell: ShellInfo,
    pub mode: ShellMode,
    pub files: Vec<FileFinding>,
    pub tooling: Vec<ToolFinding>,
    pub warnings: Vec<String>,
    pub trace: Option<TraceInfo>,
    pub environment: BTreeMap<String, String>,
}
