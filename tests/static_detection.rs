use shellwhy::analyzer::AnalysisOptions;
use shellwhy::detector::DetectionOverrides;
use shellwhy::model::{Confidence, ShellKind};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

fn fixture_path(relative: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join(relative)
}

fn env_for(home: &Path) -> BTreeMap<String, String> {
    BTreeMap::from([
        ("HOME".to_string(), home.display().to_string()),
        ("PATH".to_string(), "/usr/bin:/bin".to_string()),
        ("SHELL".to_string(), "bash".to_string()),
    ])
}

fn analyze_fixture(shell: &str, login: bool, interactive: bool) -> shellwhy::model::Report {
    let home = fixture_path("tests/fixtures/sample-home");
    let system_root = fixture_path("tests/fixtures/sample-system");
    let mut env = env_for(&home);
    env.insert("SHELL".to_string(), shell.to_string());

    shellwhy::analyze(AnalysisOptions {
        env,
        home: Some(home),
        system_root,
        overrides: DetectionOverrides {
            shell: Some(shell.to_string()),
            login: Some(login),
            interactive: Some(interactive),
        },
        trace: false,
    })
}

#[test]
fn bash_login_interactive_marks_first_profile_and_sourced_bashrc() {
    let report = analyze_fixture("bash", true, true);
    assert_eq!(report.shell.kind, ShellKind::Bash);

    let bash_profile = report
        .files
        .iter()
        .find(|finding| finding.path.ends_with(".bash_profile"))
        .expect(".bash_profile finding");
    assert_eq!(bash_profile.confidence, Confidence::Inferred);

    let profile = report
        .files
        .iter()
        .find(|finding| finding.path.ends_with(".profile"))
        .expect(".profile finding");
    assert_eq!(profile.confidence, Confidence::Skipped);

    assert!(
        report
            .files
            .iter()
            .any(|finding| finding.path.ends_with(".bashrc")
                && finding.confidence == Confidence::Inferred)
    );
    assert!(
        report
            .tooling
            .iter()
            .any(|finding| finding.name == "starship")
    );
    assert!(
        report
            .tooling
            .iter()
            .any(|finding| finding.name == "direnv")
    );
    assert!(report.tooling.iter().any(|finding| finding.name == "nvm"));
}

#[test]
fn zsh_login_interactive_includes_zshenv_zprofile_zshrc_and_frameworks() {
    let report = analyze_fixture("zsh", true, true);
    assert_eq!(report.shell.kind, ShellKind::Zsh);

    for file in [".zshenv", ".zprofile", ".zshrc"] {
        assert!(
            report
                .files
                .iter()
                .any(|finding| finding.path.ends_with(file)
                    && finding.confidence == Confidence::Inferred),
            "missing inferred finding for {file}"
        );
    }

    assert!(
        report
            .files
            .iter()
            .any(|finding| finding.path.ends_with(".zprofile.extra")
                && finding.confidence == Confidence::Inferred)
    );
    assert!(
        report
            .tooling
            .iter()
            .any(|finding| finding.name == "oh-my-zsh")
    );
    assert!(report.tooling.iter().any(|finding| finding.name == "zinit"));
    assert!(report.tooling.iter().any(|finding| finding.name == "pyenv"));
}

#[test]
fn fish_static_detection_reads_config_conf_d_and_plugins() {
    let report = analyze_fixture("fish", false, true);
    assert_eq!(report.shell.kind, ShellKind::Fish);

    assert!(
        report
            .files
            .iter()
            .any(|finding| finding.path.ends_with("config.fish")
                && finding.confidence == Confidence::Inferred)
    );
    assert!(
        report
            .files
            .iter()
            .any(|finding| finding.path.ends_with("tide.fish")
                && finding.confidence == Confidence::Inferred)
    );
    assert!(
        report
            .tooling
            .iter()
            .any(|finding| finding.name == "fisher")
    );
    assert!(report.tooling.iter().any(|finding| finding.name == "tide"));
    assert!(report.tooling.iter().any(|finding| finding.name == "fnm"));
}

#[test]
fn json_output_serializes_report() {
    let report = analyze_fixture("bash", true, true);
    let json = shellwhy::formatter::format_json(&report).expect("json");
    assert!(json.contains("\"tool_name\": \"shellwhy\""));
    assert!(json.contains("\"bash\""));
}
