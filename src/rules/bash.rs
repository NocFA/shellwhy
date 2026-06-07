use super::{RuleCondition, RuleContext, ShellRuleSet, StartupFileRule};
use crate::model::ShellKind;
use std::path::PathBuf;

pub fn rules(ctx: &RuleContext) -> ShellRuleSet {
    let mut order = 0;
    let mut rules = Vec::new();

    rules.push(StartupFileRule::load_if_present(
        ShellKind::Bash,
        ctx.system_file("profile"),
        RuleCondition::Login,
        "bash login shells read /etc/profile before user login files",
        order,
    ));
    order += 1;

    for file in ctx.profile_d_files() {
        rules.push(StartupFileRule::load_if_present(
            ShellKind::Bash,
            file,
            RuleCondition::Login,
            "commonly sourced by /etc/profile on Linux distributions",
            order,
        ));
        order += 1;
    }

    for name in [".bash_profile", ".bash_login", ".profile"] {
        rules.push(StartupFileRule::first_existing(
            ShellKind::Bash,
            ctx.home_file(name),
            RuleCondition::Login,
            "bash-user-login-profile",
            "bash reads the first existing user login file in this order",
            order,
        ));
        order += 1;
    }

    rules.push(StartupFileRule::load_if_present(
        ShellKind::Bash,
        ctx.system_file("bash.bashrc"),
        RuleCondition::Interactive,
        "common distro-level bashrc for interactive non-login shells",
        order,
    ));
    order += 1;

    rules.push(StartupFileRule::load_if_present(
        ShellKind::Bash,
        ctx.home_file(".bashrc"),
        RuleCondition::Interactive,
        "bash reads ~/.bashrc for interactive non-login shells; login profiles may source it explicitly",
        order,
    ));
    order += 1;

    if let Some(path) = ctx.env.get("BASH_ENV").filter(|value| !value.is_empty()) {
        rules.push(StartupFileRule::load_if_present(
            ShellKind::Bash,
            expand_home(path, &ctx.home),
            RuleCondition::NonInteractive,
            "bash expands and reads BASH_ENV for non-interactive shells",
            order,
        ));
        order += 1;
    }

    rules.push(StartupFileRule::possible(
        ShellKind::Bash,
        ctx.home_file(".bash_logout"),
        RuleCondition::Login,
        "bash may read this when an interactive login shell exits, not at startup",
        order,
    ));

    ShellRuleSet {
        shell: ShellKind::Bash,
        rules,
        warnings: vec![
            "bash login shells read only the first existing ~/.bash_profile, ~/.bash_login, or ~/.profile."
                .to_string(),
            "~/.bashrc is not automatically read by bash login shells unless a login file sources it."
                .to_string(),
            "BASH_ENV affects non-interactive bash and can surprise scripts.".to_string(),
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
