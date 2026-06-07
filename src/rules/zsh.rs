use super::{RuleCondition, RuleContext, ShellRuleSet, StartupFileRule};
use crate::model::ShellKind;

pub fn rules(ctx: &RuleContext) -> ShellRuleSet {
    let mut order = 0;
    let mut rules = Vec::new();
    let zdotdir = ctx.zdotdir();

    for path in [ctx.system_file("zsh/zshenv"), ctx.system_file("zshenv")] {
        rules.push(StartupFileRule::load_if_present(
            ShellKind::Zsh,
            path,
            RuleCondition::Always,
            "zsh reads zshenv for every invocation; global path is build/distribution dependent",
            order,
        ));
        order += 1;
    }

    rules.push(StartupFileRule::load_if_present(
        ShellKind::Zsh,
        zdotdir.join(".zshenv"),
        RuleCondition::Always,
        "zsh reads $ZDOTDIR/.zshenv for every invocation",
        order,
    ));
    order += 1;

    for path in [ctx.system_file("zsh/zprofile"), ctx.system_file("zprofile")] {
        rules.push(StartupFileRule::load_if_present(
            ShellKind::Zsh,
            path,
            RuleCondition::Login,
            "zsh login shells read zprofile before zshrc",
            order,
        ));
        order += 1;
    }

    rules.push(StartupFileRule::load_if_present(
        ShellKind::Zsh,
        zdotdir.join(".zprofile"),
        RuleCondition::Login,
        "zsh login shells read $ZDOTDIR/.zprofile before zshrc",
        order,
    ));
    order += 1;

    for path in [ctx.system_file("zsh/zshrc"), ctx.system_file("zshrc")] {
        rules.push(StartupFileRule::load_if_present(
            ShellKind::Zsh,
            path,
            RuleCondition::Interactive,
            "zsh interactive shells read zshrc",
            order,
        ));
        order += 1;
    }

    rules.push(StartupFileRule::load_if_present(
        ShellKind::Zsh,
        zdotdir.join(".zshrc"),
        RuleCondition::Interactive,
        "zsh interactive shells read $ZDOTDIR/.zshrc",
        order,
    ));
    order += 1;

    for path in [ctx.system_file("zsh/zlogin"), ctx.system_file("zlogin")] {
        rules.push(StartupFileRule::load_if_present(
            ShellKind::Zsh,
            path,
            RuleCondition::Login,
            "zsh login shells read zlogin after zshrc",
            order,
        ));
        order += 1;
    }

    rules.push(StartupFileRule::load_if_present(
        ShellKind::Zsh,
        zdotdir.join(".zlogin"),
        RuleCondition::Login,
        "zsh login shells read $ZDOTDIR/.zlogin after zshrc",
        order,
    ));
    order += 1;

    for path in [ctx.system_file("zsh/zlogout"), ctx.system_file("zlogout")] {
        rules.push(StartupFileRule::possible(
            ShellKind::Zsh,
            path,
            RuleCondition::Login,
            "zsh may read zlogout when a login shell exits, not at startup",
            order,
        ));
        order += 1;
    }

    rules.push(StartupFileRule::possible(
        ShellKind::Zsh,
        zdotdir.join(".zlogout"),
        RuleCondition::Login,
        "zsh may read $ZDOTDIR/.zlogout when a login shell exits, not at startup",
        order,
    ));

    ShellRuleSet {
        shell: ShellKind::Zsh,
        rules,
        warnings: vec![
            ".zshenv is read for every zsh invocation, including scripts; keep it minimal."
                .to_string(),
            ".profile is not read by zsh unless one of the zsh startup files explicitly sources it."
                .to_string(),
            "Global zsh startup paths vary by build and distribution, so shellwhy checks common locations."
                .to_string(),
        ],
    }
}
