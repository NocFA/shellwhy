use crate::detector::{self, DetectionOverrides};
use crate::model::{Report, ShellMode};
use crate::rules::{RuleContext, rules_for};
use crate::scanner;
use crate::trace;
use crate::util;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone)]
pub struct AnalysisOptions {
    pub env: BTreeMap<String, String>,
    pub home: Option<PathBuf>,
    pub system_root: PathBuf,
    pub overrides: DetectionOverrides,
    pub trace: bool,
}

impl Default for AnalysisOptions {
    fn default() -> Self {
        Self {
            env: util::env_snapshot(),
            home: None,
            system_root: PathBuf::from("/"),
            overrides: DetectionOverrides::default(),
            trace: false,
        }
    }
}

pub fn analyze(mut options: AnalysisOptions) -> Report {
    let (shell, detected_mode) = detector::detect(&options.env, &options.overrides);
    let mode = normalize_mode(detected_mode, &options.overrides);
    let home = absolutize(
        options
            .home
            .take()
            .unwrap_or_else(|| util::home_from_env(&options.env)),
    );
    let system_root = absolutize(options.system_root.clone());

    options
        .env
        .insert("HOME".to_string(), home.to_string_lossy().to_string());

    let ctx = RuleContext::new(
        home.clone(),
        system_root.clone(),
        options.env.clone(),
        mode.clone(),
    );
    let rule_set = rules_for(&shell.kind, &ctx);
    let xdg_config_home = ctx.xdg_config_home();

    let mut scan = scanner::scan_static(&rule_set, &mode, &options.env, &home, &xdg_config_home);
    let mut warnings = rule_set.warnings.clone();
    let mut trace_info = None;

    if options.trace {
        let result = trace::run_trace(&shell, &mode, &options.env);
        match &result {
            trace::TraceResult::Observed { files, info } => {
                let known_roots =
                    vec![home.clone(), system_root.join("etc"), PathBuf::from("/etc")];
                scanner::merge_trace_files(
                    &mut scan.files,
                    files,
                    shell.kind.clone(),
                    &known_roots,
                );
                trace_info = Some(info.clone());
            }
            trace::TraceResult::Unavailable(info) | trace::TraceResult::Failed(info) => {
                warnings.extend(info.warnings.clone());
                trace_info = Some(info.clone());
            }
        }
    }

    if !shell.kind.is_supported_static_mvp() {
        warnings.push(format!(
            "{} static support is conservative; bash, zsh, and fish have the MVP rule coverage.",
            shell.kind
        ));
    }

    Report {
        tool_name: "shellwhy".to_string(),
        shell,
        mode,
        files: scan.files,
        tooling: scan.tooling,
        warnings,
        trace: trace_info,
        environment: util::interesting_env(&options.env),
    }
}

fn normalize_mode(mut mode: ShellMode, overrides: &DetectionOverrides) -> ShellMode {
    if let Some(login) = overrides.login {
        mode.login = crate::model::ModeState::from_bool(login);
    }
    if let Some(interactive) = overrides.interactive {
        mode.interactive = crate::model::ModeState::from_bool(interactive);
    }
    mode
}

fn absolutize(path: PathBuf) -> PathBuf {
    if let Ok(canonical) = std::fs::canonicalize(&path) {
        return canonical;
    }

    if path.is_absolute() {
        path
    } else {
        std::env::current_dir()
            .unwrap_or_else(|_| Path::new(".").to_path_buf())
            .join(path)
    }
}

pub fn explain_text() -> &'static str {
    "Shell startup detection is non-standard because each shell has its own startup rules, and those rules depend on login vs non-login, interactive vs non-interactive, SSH, terminal launchers, distro global files, XDG variables, and user files that source other files conditionally. Static mode never executes your shell code, so it reports rule-based inference and safe source parsing only. Trace mode starts a fresh target shell and observes files opened by the process, which gives higher confidence but can run user startup code."
}
