use super::{RuleCondition, RuleContext, ShellRuleSet, StartupFileRule};
use crate::model::ShellKind;

pub fn rules(ctx: &RuleContext) -> ShellRuleSet {
    let config_home = ctx.xdg_config_home().join("nushell");
    let rules = vec![
        StartupFileRule::load_if_present(
            ShellKind::Nu,
            config_home.join("env.nu"),
            RuleCondition::Always,
            "nushell commonly reads env.nu during startup",
            0,
        ),
        StartupFileRule::load_if_present(
            ShellKind::Nu,
            config_home.join("config.nu"),
            RuleCondition::Always,
            "nushell commonly reads config.nu during startup",
            1,
        ),
    ];

    ShellRuleSet {
        shell: ShellKind::Nu,
        rules,
        warnings: vec![
            "nushell support is preliminary; use trace mode where available for higher confidence."
                .to_string(),
        ],
    }
}
