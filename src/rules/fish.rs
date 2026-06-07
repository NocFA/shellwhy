use super::{RuleCondition, RuleContext, ShellRuleSet, StartupFileRule};
use crate::model::ShellKind;
use crate::util;

pub fn rules(ctx: &RuleContext) -> ShellRuleSet {
    let mut order = 0;
    let mut rules = Vec::new();
    let config_home = ctx.xdg_config_home();
    let fish_home = config_home.join("fish");

    for file in util::sorted_files_with_extension(&ctx.system_file("fish/conf.d"), "fish") {
        rules.push(StartupFileRule::load_if_present(
            ShellKind::Fish,
            file,
            RuleCondition::Always,
            "fish reads system conf.d snippets during startup",
            order,
        ));
        order += 1;
    }

    rules.push(StartupFileRule::load_if_present(
        ShellKind::Fish,
        ctx.system_file("fish/config.fish"),
        RuleCondition::Always,
        "fish reads the system config.fish during startup when present",
        order,
    ));
    order += 1;

    for file in util::sorted_files_with_extension(&fish_home.join("conf.d"), "fish") {
        rules.push(StartupFileRule::load_if_present(
            ShellKind::Fish,
            file,
            RuleCondition::Always,
            "fish reads user conf.d snippets before config.fish",
            order,
        ));
        order += 1;
    }

    rules.push(StartupFileRule::load_if_present(
        ShellKind::Fish,
        fish_home.join("config.fish"),
        RuleCondition::Always,
        "fish reads user config.fish during startup when present",
        order,
    ));
    order += 1;

    rules.push(StartupFileRule::possible(
        ShellKind::Fish,
        fish_home.join("fish_variables"),
        RuleCondition::Always,
        "fish universal variables are stored here; this is state, not shell code",
        order,
    ));
    order += 1;

    rules.push(StartupFileRule::possible(
        ShellKind::Fish,
        fish_home.join("fish_plugins"),
        RuleCondition::Always,
        "fisher records plugin names here; plugins may create conf.d or function files",
        order,
    ));

    ShellRuleSet {
        shell: ShellKind::Fish,
        rules,
        warnings: vec![
            "fish syntax is not POSIX shell syntax; bash/zsh source rules do not apply."
                .to_string(),
            "fish function files are autoloaded on demand and are not necessarily startup files."
                .to_string(),
            "Use status --is-interactive guards in config.fish for interactive-only behavior."
                .to_string(),
        ],
    }
}
