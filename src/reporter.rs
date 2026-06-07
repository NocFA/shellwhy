use crate::model::{Confidence, FileFinding, Report, ToolFinding};

pub fn files_by_confidence<'a>(
    report: &'a Report,
    confidences: &[Confidence],
) -> Vec<&'a FileFinding> {
    report
        .files
        .iter()
        .filter(|finding| confidences.contains(&finding.confidence))
        .collect()
}

pub fn tooling_by_confidence<'a>(
    report: &'a Report,
    confidences: &[Confidence],
) -> Vec<&'a ToolFinding> {
    report
        .tooling
        .iter()
        .filter(|finding| confidences.contains(&finding.confidence))
        .collect()
}
