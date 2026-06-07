use crate::model::{Confidence, FileFinding, FindingSource, ShellKind, ShellMode, ToolFinding};
use crate::rules::{RuleCondition, RuleLoad, RuleMatch, ShellRuleSet, StartupFileRule};
use crate::source_parser;
use crate::util;
use std::collections::{BTreeMap, HashMap, HashSet, VecDeque};
use std::path::{Path, PathBuf};

#[derive(Debug, Clone)]
pub struct ScanResult {
    pub files: Vec<FileFinding>,
    pub tooling: Vec<ToolFinding>,
}

pub fn scan_static(
    rule_set: &ShellRuleSet,
    mode: &ShellMode,
    env: &BTreeMap<String, String>,
    home: &Path,
    xdg_config_home: &Path,
) -> ScanResult {
    let mut files = scan_rule_files(&rule_set.rules, mode);
    let mut tooling = Vec::new();

    let mut parse_queue = VecDeque::new();
    let mut queued = HashSet::new();

    for finding in &files {
        if should_parse(finding.confidence) && finding.path.is_file() {
            let key = finding.path.to_string_lossy().to_string();
            queued.insert(key);
            parse_queue.push_back(finding.path.clone());
        }
    }

    let mut order = files.len() + 100;
    while let Some(path) = parse_queue.pop_front() {
        let Some(content) = util::read_to_string_if_file(&path) else {
            continue;
        };

        tooling.extend(source_parser::detect_tooling_in_file(
            &content, &path, env, home,
        ));

        for reference in source_parser::parse_source_references(&content, &path, env, home) {
            let key = reference.target.to_string_lossy().to_string();
            if queued.contains(&key) {
                continue;
            }

            let confidence = if reference.target.exists() {
                Confidence::Inferred
            } else {
                Confidence::NotFound
            };

            files.push(FileFinding {
                path: reference.target.clone(),
                confidence,
                reason: format!(
                    "source statement in {}:{} ({})",
                    path.display(),
                    reference.line,
                    reference.raw
                ),
                shell: rule_set.shell.clone(),
                source: FindingSource::SourceStatement { from: path.clone() },
                order,
            });
            order += 1;

            queued.insert(key);
            if should_parse(confidence) && reference.target.is_file() {
                parse_queue.push_back(reference.target);
            }
        }
    }

    tooling.extend(source_parser::detect_possible_tooling(
        env,
        home,
        xdg_config_home,
        &rule_set.shell,
    ));
    tooling = dedupe_tooling(tooling);
    files = dedupe_files(files);
    files.sort_by_key(|finding| finding.order);

    ScanResult { files, tooling }
}

fn scan_rule_files(rules: &[StartupFileRule], mode: &ShellMode) -> Vec<FileFinding> {
    let mut findings = Vec::new();
    let mut precedence_winner: HashMap<&'static str, Option<PathBuf>> = HashMap::new();

    for rule in rules {
        if matches!(rule.load, RuleLoad::FirstExistingInGroup) {
            let group = rule.precedence_group.expect("precedence group is set");
            precedence_winner.entry(group).or_insert_with(|| {
                rules
                    .iter()
                    .filter(|candidate| candidate.precedence_group == Some(group))
                    .find(|candidate| {
                        candidate.condition.evaluate(mode) == RuleMatch::Applies
                            && candidate.path.exists()
                    })
                    .map(|candidate| candidate.path.clone())
            });
        }
    }

    for rule in rules {
        let condition = rule.condition.evaluate(mode);
        let exists = rule.path.exists();
        let (confidence, reason) = match (condition, rule.load) {
            (RuleMatch::DoesNotApply, _) => (
                Confidence::Skipped,
                format!(
                    "not considered because this rule applies to {} ({})",
                    rule.condition.label(),
                    rule.reason
                ),
            ),
            (RuleMatch::Unknown, RuleLoad::LoadIfPresent | RuleLoad::FirstExistingInGroup) => {
                if exists {
                    (
                        Confidence::ExistsMayNotLoad,
                        format!("mode is unknown; {}", rule.reason),
                    )
                } else {
                    (
                        Confidence::NotFound,
                        format!("not present; mode is unknown; {}", rule.reason),
                    )
                }
            }
            (RuleMatch::Unknown, RuleLoad::PossibleIfPresent) => {
                if exists {
                    (
                        Confidence::ExistsMayNotLoad,
                        format!("possible optional file; mode is unknown; {}", rule.reason),
                    )
                } else {
                    (
                        Confidence::NotFound,
                        format!("not present; {}", rule.reason),
                    )
                }
            }
            (RuleMatch::Applies, RuleLoad::LoadIfPresent) => {
                if exists {
                    (Confidence::Inferred, rule.reason.clone())
                } else {
                    (
                        Confidence::NotFound,
                        format!("not present; {}", rule.reason),
                    )
                }
            }
            (RuleMatch::Applies, RuleLoad::PossibleIfPresent) => {
                if exists {
                    (Confidence::ExistsMayNotLoad, rule.reason.clone())
                } else {
                    (
                        Confidence::NotFound,
                        format!("not present; {}", rule.reason),
                    )
                }
            }
            (RuleMatch::Applies, RuleLoad::FirstExistingInGroup) => {
                let winner = rule
                    .precedence_group
                    .and_then(|group| precedence_winner.get(group))
                    .and_then(Clone::clone);

                match (exists, winner) {
                    (true, Some(winner)) if winner == rule.path => {
                        (Confidence::Inferred, rule.reason.clone())
                    }
                    (true, Some(winner)) => (
                        Confidence::Skipped,
                        format!("skipped because {} takes precedence", winner.display()),
                    ),
                    (true, None) => (Confidence::Inferred, rule.reason.clone()),
                    (false, _) => (
                        Confidence::NotFound,
                        format!("not present; {}", rule.reason),
                    ),
                }
            }
        };

        findings.push(FileFinding {
            path: rule.path.clone(),
            confidence,
            reason,
            shell: rule.shell.clone(),
            source: FindingSource::ShellRule,
            order: rule.order,
        });
    }

    findings
}

pub fn merge_trace_files(
    files: &mut Vec<FileFinding>,
    observed: &[PathBuf],
    shell: ShellKind,
    known_roots: &[PathBuf],
) {
    let mut max_order = files.iter().map(|finding| finding.order).max().unwrap_or(0) + 1000;
    for observed_path in observed {
        if !is_shell_configish(observed_path, known_roots) {
            continue;
        }

        if let Some(existing) = files
            .iter_mut()
            .find(|finding| finding.path == *observed_path)
        {
            existing.confidence = Confidence::Confirmed;
            existing.source = FindingSource::Trace;
            existing.reason = "observed opened/read by trace backend".to_string();
            continue;
        }

        files.push(FileFinding {
            path: observed_path.clone(),
            confidence: Confidence::Confirmed,
            reason: "observed opened/read by trace backend".to_string(),
            shell: shell.clone(),
            source: FindingSource::Trace,
            order: max_order,
        });
        max_order += 1;
    }
    files.sort_by_key(|finding| finding.order);
}

fn should_parse(confidence: Confidence) -> bool {
    matches!(
        confidence,
        Confidence::Confirmed | Confidence::Inferred | Confidence::ExistsMayNotLoad
    )
}

fn dedupe_files(files: Vec<FileFinding>) -> Vec<FileFinding> {
    let mut by_path: HashMap<String, FileFinding> = HashMap::new();
    for finding in files {
        let key = finding.path.to_string_lossy().to_string();
        match by_path.get(&key) {
            Some(existing)
                if rank_confidence(existing.confidence) >= rank_confidence(finding.confidence) => {}
            _ => {
                by_path.insert(key, finding);
            }
        }
    }

    by_path.into_values().collect()
}

fn dedupe_tooling(findings: Vec<ToolFinding>) -> Vec<ToolFinding> {
    let stronger_names: HashSet<String> = findings
        .iter()
        .filter(|finding| {
            matches!(
                finding.confidence,
                Confidence::Confirmed | Confidence::Inferred
            )
        })
        .map(|finding| finding.name.clone())
        .collect();

    let mut by_key: HashMap<String, ToolFinding> = HashMap::new();
    for finding in findings {
        if finding.confidence == Confidence::ExistsMayNotLoad
            && stronger_names.contains(&finding.name)
        {
            continue;
        }

        let key = format!(
            "{}:{}",
            finding.name,
            finding
                .path
                .as_ref()
                .map(|p| p.to_string_lossy().to_string())
                .unwrap_or_default()
        );

        match by_key.get(&key) {
            Some(existing)
                if rank_confidence(existing.confidence) >= rank_confidence(finding.confidence) => {}
            _ => {
                by_key.insert(key, finding);
            }
        }
    }

    let mut out: Vec<_> = by_key.into_values().collect();
    out.sort_by(|a, b| a.name.cmp(&b.name).then(a.evidence.cmp(&b.evidence)));
    out
}

fn rank_confidence(confidence: Confidence) -> u8 {
    match confidence {
        Confidence::Confirmed => 5,
        Confidence::Inferred => 4,
        Confidence::ExistsMayNotLoad => 3,
        Confidence::Unknown => 2,
        Confidence::NotFound => 1,
        Confidence::Skipped => 0,
    }
}

fn is_shell_configish(path: &Path, known_roots: &[PathBuf]) -> bool {
    let path_string = path.to_string_lossy();

    if known_roots.iter().any(|root| path.starts_with(root)) {
        return true;
    }

    let file = path
        .file_name()
        .and_then(|name| name.to_str())
        .unwrap_or("");
    matches!(
        file,
        ".profile"
            | ".bash_profile"
            | ".bash_login"
            | ".bashrc"
            | ".bash_logout"
            | ".zshenv"
            | ".zprofile"
            | ".zshrc"
            | ".zlogin"
            | ".zlogout"
            | "config.fish"
            | "fish_plugins"
            | "fish_variables"
    ) || path_string.starts_with("/etc/profile")
        || path_string.starts_with("/etc/bash")
        || path_string.starts_with("/etc/zsh")
        || path_string.starts_with("/etc/fish")
}

#[allow(dead_code)]
fn _condition_used_for_exhaustiveness(_: RuleCondition) {}
