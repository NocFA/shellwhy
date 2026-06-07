use crate::analyzer;
use crate::model::{Confidence, Report};
use crate::reporter;
use crate::util;

pub fn format_json(report: &Report) -> Result<String, serde_json::Error> {
    serde_json::to_string_pretty(report)
}

pub fn format_pretty(report: &Report) -> String {
    let mut out = String::new();
    let version = report
        .shell
        .version
        .as_deref()
        .map(|value| format!(" ({value})"))
        .unwrap_or_default();

    out.push_str(&format!(
        "Shell: {}{}\n",
        report.shell.kind.display_name(),
        version
    ));
    if let Some(path) = &report.shell.path {
        out.push_str(&format!("Shell path: {}\n", path.display()));
    }
    out.push_str(&format!("Mode: {}\n", report.mode.label()));
    out.push_str(&format!(
        "Confidence: inferred from {}\n",
        report.shell.detection_notes.join("; ")
    ));

    if let Some(parent) = &report.shell.parent_process {
        out.push_str(&format!("Parent: {} ({})\n", parent.pid, parent.command));
    }

    if let Some(trace) = &report.trace {
        let backend = trace.backend.as_deref().unwrap_or("none");
        out.push_str(&format!(
            "Trace: {} ({})\n",
            if trace.available {
                "available"
            } else {
                "unavailable"
            },
            backend
        ));
        if !trace.command.is_empty() {
            out.push_str(&format!(
                "Trace command: {}\n",
                util::display_command(&trace.command)
            ));
        }
    }

    push_file_section(
        &mut out,
        "\nConfirmed / likely startup files:",
        report,
        &[Confidence::Confirmed, Confidence::Inferred],
    );
    push_file_section(
        &mut out,
        "\nPossible but not proven:",
        report,
        &[Confidence::ExistsMayNotLoad, Confidence::Unknown],
    );
    push_file_section(
        &mut out,
        "\nSkipped / not present:",
        report,
        &[Confidence::Skipped, Confidence::NotFound],
    );

    push_tooling_section(
        &mut out,
        "\nDetected shell tooling:",
        report,
        &[
            Confidence::Confirmed,
            Confidence::Inferred,
            Confidence::ExistsMayNotLoad,
        ],
    );

    if !report.warnings.is_empty() {
        out.push_str("\nWarnings:\n");
        for warning in &report.warnings {
            out.push_str(&format!("- {warning}\n"));
        }
    }

    out
}

pub fn format_plain(report: &Report) -> String {
    let mut out = String::new();
    out.push_str(&format!("shell\t{}\n", report.shell.kind.display_name()));
    out.push_str(&format!("mode\t{}\n", report.mode.label()));

    for finding in &report.files {
        out.push_str(&format!(
            "file\t{}\t{}\t{}\n",
            finding.confidence.label(),
            finding.path.display(),
            finding.reason
        ));
    }

    for finding in &report.tooling {
        out.push_str(&format!(
            "tool\t{}\t{}\t{}\n",
            finding.confidence.label(),
            finding.name,
            finding.evidence
        ));
    }

    for warning in &report.warnings {
        out.push_str(&format!("warning\t{warning}\n"));
    }

    out
}

pub fn format_explain(json: bool) -> String {
    if json {
        serde_json::json!({
            "tool_name": "shellwhy",
            "explanation": analyzer::explain_text()
        })
        .to_string()
    } else {
        format!("{}\n", analyzer::explain_text())
    }
}

fn push_file_section(out: &mut String, title: &str, report: &Report, confidences: &[Confidence]) {
    let files = reporter::files_by_confidence(report, confidences);
    if files.is_empty() {
        return;
    }

    out.push_str(title);
    out.push('\n');
    for finding in files {
        out.push_str(&format!(
            "[{:<9}] {} - {}\n",
            finding.confidence.label(),
            finding.path.display(),
            finding.reason
        ));
    }
}

fn push_tooling_section(
    out: &mut String,
    title: &str,
    report: &Report,
    confidences: &[Confidence],
) {
    let tooling = reporter::tooling_by_confidence(report, confidences);
    if tooling.is_empty() {
        return;
    }

    out.push_str(title);
    out.push('\n');
    for finding in tooling {
        let path = finding
            .path
            .as_ref()
            .map(|path| format!(" ({})", path.display()))
            .unwrap_or_default();
        out.push_str(&format!(
            "[{:<9}] {}{} - {}\n",
            finding.confidence.label(),
            finding.name,
            path,
            finding.evidence
        ));
    }
}
