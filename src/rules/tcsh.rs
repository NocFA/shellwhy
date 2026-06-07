use super::{RuleCondition, RuleContext, ShellRuleSet, StartupFileRule};
use crate::model::ShellKind;

pub fn rules(ctx: &RuleContext, shell: ShellKind) -> ShellRuleSet {
    let mut order = 0;
    let mut rules = Vec::new();

    for name in [".tcshrc", ".cshrc"] {
        rules.push(StartupFileRule::load_if_present(
            shell.clone(),
            ctx.home_file(name),
            RuleCondition::Always,
            "csh/tcsh startup commonly reads cshrc-style files",
            order,
        ));
        order += 1;
    }

    rules.push(StartupFileRule::load_if_present(
        shell.clone(),
        ctx.home_file(".login"),
        RuleCondition::Login,
        "csh/tcsh login shells commonly read ~/.login",
        order,
    ));
    order += 1;

    rules.push(StartupFileRule::possible(
        shell.clone(),
        ctx.home_file(".logout"),
        RuleCondition::Login,
        "csh/tcsh may read ~/.logout when a login shell exits, not at startup",
        order,
    ));

    ShellRuleSet {
        shell,
        rules,
        warnings: vec![
            "tcsh/csh support is conservative in this MVP; system paths vary by platform."
                .to_string(),
        ],
    }
}
