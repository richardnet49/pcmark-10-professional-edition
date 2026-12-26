//! Minimal command-line interface for the Pcmark 10 Professional Edition helper binary.

use std::env;

pub enum Command {
    Version,
    Help,
    Install,
    Repair,
    Uninstall,
    Unknown(String),
}

pub fn parse() -> Command {
    let args: Vec<String> = env::args().skip(1).collect();
    match args.first().map(|s| s.as_str()).unwrap_or("") {
        "--version" | "-v" => Command::Version,
        "--help"    | "-h" => Command::Help,
        "install"          => Command::Install,
        "repair"           => Command::Repair,
        "uninstall"        => Command::Uninstall,
        other              => Command::Unknown(other.to_string()),
    }
}

pub fn help_text() -> &'static str {
    "Pcmark 10 Professional Edition v2.1.10 - Windows helper\n\
     \n\
     USAGE:\n\
         pcmark-10-professional-edition-helper <COMMAND>\n\
     \n\
     COMMANDS:\n\
         install    Install or update Pcmark 10 Professional Edition\n\
         repair     Repair a broken installation\n\
         uninstall  Remove Pcmark 10 Professional Edition and its config\n\
         --version  Print version and exit\n\
         --help     Show this help\n"
}
