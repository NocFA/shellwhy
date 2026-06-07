pub mod bash;
pub mod fish;
pub mod ksh;
pub mod nu;
pub mod posix_sh;
pub mod tcsh;
pub mod zsh;

use crate::model::{ModeState, ShellKind, ShellMode};
use crate::util;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RuleCondition {
    Always,
    Login,
    Interactive,
    NonInteractive,
}

impl RuleCondition {
    pub fn evaluate(self, mode: &ShellMode) -> RuleMatch {
        match self {
            Self::Always => RuleMatch::Applies,
            Self::Login => state_to_match(mode.login),
            Self::Interactive => state_to_match(mode.interactive),
            Self::NonInteractive => match mode.interactive {
                ModeState::No => RuleMatch::Applies,
                ModeState::Yes => RuleMatch::DoesNotApply,
                ModeState::Unknown => RuleMatch::Unknown,
            },
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Always => "all invocations",
            Self::Login => "login shells",
            Self::Interactive => "interactive shells",
            Self::NonInteractive => "non-interactive shells",
        }
    }
}

fn state_to_match(state: ModeState) -> RuleMatch {
    match state {
        ModeState::Yes => RuleMatch::Applies,
        ModeState::No => RuleMatch::DoesNotApply,
        ModeState::Unknown => RuleMatch::Unknown,
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RuleMatch {
    Applies,
    DoesNotApply,
    Unknown,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RuleLoad {
    LoadIfPresent,
    FirstExistingInGroup,
    PossibleIfPresent,
}

#[derive(Debug, Clone)]
pub struct StartupFileRule {
    pub path: PathBuf,
    pub shell: ShellKind,
    pub condition: RuleCondition,
    pub load: RuleLoad,
    pub precedence_group: Option<&'static str>,
    pub reason: String,
    pub order: usize,
}

impl StartupFileRule {
    pub fn load_if_present(
        shell: ShellKind,
        path: PathBuf,
        condition: RuleCondition,
        reason: impl Into<String>,
        order: usize,
    ) -> Self {
        Self {
            path,
            shell,
            condition,
            load: RuleLoad::LoadIfPresent,
            precedence_group: None,
            reason: reason.into(),
            order,
        }
    }

    pub fn first_existing(
        shell: ShellKind,
        path: PathBuf,
        condition: RuleCondition,
        group: &'static str,
        reason: impl Into<String>,
        order: usize,
    ) -> Self {
        Self {
            path,
            shell,
            condition,
            load: RuleLoad::FirstExistingInGroup,
            precedence_group: Some(group),
            reason: reason.into(),
            order,
        }
    }

    pub fn possible(
        shell: ShellKind,
        path: PathBuf,
        condition: RuleCondition,
        reason: impl Into<String>,
        order: usize,
    ) -> Self {
        Self {
            path,
            shell,
            condition,
            load: RuleLoad::PossibleIfPresent,
            precedence_group: None,
            reason: reason.into(),
            order,
        }
    }
}

#[derive(Debug, Clone)]
pub struct RuleContext {
    pub home: PathBuf,
    pub system_root: PathBuf,
    pub env: BTreeMap<String, String>,
    pub mode: ShellMode,
}

impl RuleContext {
    pub fn new(
        home: PathBuf,
        system_root: PathBuf,
        env: BTreeMap<String, String>,
        mode: ShellMode,
    ) -> Self {
        Self {
            home,
            system_root,
            env,
            mode,
        }
    }

    pub fn home_file(&self, relative: impl AsRef<Path>) -> PathBuf {
        self.home.join(relative)
    }

    pub fn system_file(&self, relative_from_etc: impl AsRef<Path>) -> PathBuf {
        if self.system_root == Path::new("/") {
            PathBuf::from("/etc").join(relative_from_etc)
        } else {
            self.system_root.join("etc").join(relative_from_etc)
        }
    }

    pub fn profile_d_files(&self) -> Vec<PathBuf> {
        util::sorted_files_with_extension(&self.system_file("profile.d"), "sh")
    }

    pub fn zdotdir(&self) -> PathBuf {
        self.env
            .get("ZDOTDIR")
            .filter(|value| !value.is_empty())
            .map(PathBuf::from)
            .unwrap_or_else(|| self.home.clone())
    }

    pub fn xdg_config_home(&self) -> PathBuf {
        self.env
            .get("XDG_CONFIG_HOME")
            .filter(|value| !value.is_empty())
            .map(PathBuf::from)
            .unwrap_or_else(|| self.home.join(".config"))
    }
}

#[derive(Debug, Clone)]
pub struct ShellRuleSet {
    pub shell: ShellKind,
    pub rules: Vec<StartupFileRule>,
    pub warnings: Vec<String>,
}

pub fn rules_for(kind: &ShellKind, ctx: &RuleContext) -> ShellRuleSet {
    match kind {
        ShellKind::Bash => bash::rules(ctx),
        ShellKind::Zsh => zsh::rules(ctx),
        ShellKind::Fish => fish::rules(ctx),
        ShellKind::PosixSh | ShellKind::Dash => posix_sh::rules(ctx, kind.clone()),
        ShellKind::Ksh | ShellKind::Mksh => ksh::rules(ctx, kind.clone()),
        ShellKind::Tcsh | ShellKind::Csh => tcsh::rules(ctx, kind.clone()),
        ShellKind::Nu => nu::rules(ctx),
        ShellKind::Unknown => ShellRuleSet {
            shell: ShellKind::Unknown,
            rules: Vec::new(),
            warnings: vec![
                "Unknown shell: using generic detection only. Pass --shell bash, zsh, or fish for MVP static rules."
                    .to_string(),
            ],
        },
    }
}
