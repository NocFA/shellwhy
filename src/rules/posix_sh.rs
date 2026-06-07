use super::{RuleCondition, RuleContext, ShellRuleSet, StartupFileRule};
use crate::model::ShellKind;

pub fn rules(ctx: &RuleContext, shell: ShellKind) -> ShellRuleSet {
    let mut order = 0;
    let mut rules = Vec::new();

    rules.push(StartupFileRule::load_if_present(
        shell.clone(),
        ctx.system_file("profile"),
        RuleCondition::Login,
        "POSIX-style login shells commonly read /etc/profile",
        order,
    ));
    order += 1;

    for file in ctx.profile_d_files() {
        rules.push(StartupFileRule::load_if_present(
            shell.clone(),
            file,
            RuleCondition::Login,
            "commonly sourced by /etc/profile on Linux distributions",
            order,
        ));
        order += 1;
    }

    rules.push(StartupFileRule::load_if_present(
        shell.clone(),
        ctx.home_file(".profile"),
        RuleCondition::Login,
        "POSIX-style login shells commonly read ~/.profile",
        order,
    ));

    ShellRuleSet {
        shell,
        rules,
        warnings: vec![
            "Generic sh/dash support is intentionally conservative in this MVP.".to_string(),
            "Interactive non-login startup for POSIX shells is implementation-specific and often uses ENV."
                .to_string(),
        ],
    }
}
