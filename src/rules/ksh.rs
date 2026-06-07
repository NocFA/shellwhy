use super::{RuleCondition, RuleContext, ShellRuleSet, StartupFileRule};
use crate::model::ShellKind;
use std::path::PathBuf;

pub fn rules(ctx: &RuleContext, shell: ShellKind) -> ShellRuleSet {
    let mut order = 0;
    let mut rules = Vec::new();

    rules.push(StartupFileRule::load_if_present(
        shell.clone(),
        ctx.system_file("profile"),
        RuleCondition::Login,
        "ksh-style login shells commonly read /etc/profile",
        order,
    ));
    order += 1;

    rules.push(StartupFileRule::load_if_present(
        shell.clone(),
        ctx.home_file(".profile"),
        RuleCondition::Login,
        "ksh-style login shells commonly read ~/.profile",
        order,
    ));
    order += 1;

    if let Some(path) = ctx.env.get("ENV").filter(|value| !value.is_empty()) {
        rules.push(StartupFileRule::load_if_present(
            shell.clone(),
            expand_home(path, &ctx.home),
            RuleCondition::Interactive,
            "ksh expands and reads ENV for interactive shells",
            order,
        ));
    }

    ShellRuleSet {
        shell,
        rules,
        warnings: vec![
            "ksh/mksh support is conservative in this MVP; exact behavior varies by implementation."
                .to_string(),
        ],
    }
}

fn expand_home(path: &str, home: &std::path::Path) -> PathBuf {
    if path == "~" {
        home.to_path_buf()
    } else if let Some(rest) = path.strip_prefix("~/") {
        home.join(rest)
    } else {
        PathBuf::from(path)
    }
}
