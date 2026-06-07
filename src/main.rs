use clap::{Parser, Subcommand};
use shellwhy::analyzer::{AnalysisOptions, explain_text};
use shellwhy::detector::DetectionOverrides;
use shellwhy::formatter;
use std::path::PathBuf;

#[derive(Debug, Parser)]
#[command(name = "shellwhy")]
#[command(version)]
#[command(about = "Explain which shell startup files control a shell session.")]
struct Cli {
    #[command(subcommand)]
    command: Option<Command>,

    #[arg(
        long,
        global = true,
        help = "Target shell name or path, e.g. bash, zsh, fish"
    )]
    shell: Option<String>,

    #[arg(
        long,
        global = true,
        conflicts_with = "non_login",
        help = "Inspect as a login shell"
    )]
    login: bool,

    #[arg(
        long = "non-login",
        global = true,
        conflicts_with = "login",
        help = "Inspect as a non-login shell"
    )]
    non_login: bool,

    #[arg(
        long,
        global = true,
        conflicts_with = "non_interactive",
        help = "Inspect as an interactive shell"
    )]
    interactive: bool,

    #[arg(
        long = "non-interactive",
        global = true,
        conflicts_with = "interactive",
        help = "Inspect as a non-interactive shell"
    )]
    non_interactive: bool,

    #[arg(
        long,
        global = true,
        help = "Override HOME for static analysis and tests"
    )]
    home: Option<PathBuf>,

    #[arg(
        long = "system-root",
        global = true,
        default_value = "/",
        help = "Root containing etc/ for system config checks"
    )]
    system_root: PathBuf,

    #[arg(
        long,
        global = true,
        conflicts_with = "plain",
        help = "Print JSON output"
    )]
    json: bool,

    #[arg(
        long,
        global = true,
        conflicts_with = "json",
        help = "Print tab-separated plain output"
    )]
    plain: bool,
}

#[derive(Debug, Subcommand)]
enum Command {
    #[command(about = "Launch a fresh shell under syscall tracing and merge observed files")]
    Trace,
    #[command(about = "Explain why shell startup detection is non-standard")]
    Explain,
}

fn main() {
    let cli = Cli::parse();

    if matches!(cli.command, Some(Command::Explain)) {
        if cli.json {
            println!("{}", formatter::format_explain(true));
        } else {
            println!("{}", explain_text());
        }
        return;
    }

    let options = AnalysisOptions {
        env: shellwhy::util::env_snapshot(),
        home: cli.home,
        system_root: cli.system_root,
        overrides: DetectionOverrides {
            shell: cli.shell,
            login: flag_pair(cli.login, cli.non_login),
            interactive: flag_pair(cli.interactive, cli.non_interactive),
        },
        trace: matches!(cli.command, Some(Command::Trace)),
    };

    let report = shellwhy::analyze(options);
    if cli.json {
        match formatter::format_json(&report) {
            Ok(json) => println!("{json}"),
            Err(error) => {
                eprintln!("failed to serialize report as JSON: {error}");
                std::process::exit(2);
            }
        }
    } else if cli.plain {
        print!("{}", formatter::format_plain(&report));
    } else {
        print!("{}", formatter::format_pretty(&report));
    }
}

fn flag_pair(positive: bool, negative: bool) -> Option<bool> {
    match (positive, negative) {
        (true, false) => Some(true),
        (false, true) => Some(false),
        _ => None,
    }
}
