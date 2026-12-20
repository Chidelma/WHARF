use std::path::PathBuf;

use clap::Parser;

use crate::Topic;

#[derive(Debug, Parser)]
#[command(
    name = "sluice",
    version,
    about = "Changes the settings of a Sluice server",
    after_help = "Exit codes: 0 done, 1 refused, 2 wrong input, 3 no access, 4 not found, 5 no answer from the server, 6 a key file cannot be written.\nEvery command is safe to run twice."
)]
pub struct CommandLine {
    #[arg(
        long,
        global = true,
        env = "SLUICE_SERVER",
        default_value = "http://127.0.0.1:8080",
        help = "Address of the web page of Sluice"
    )]
    pub server: String,
    #[arg(
        long,
        global = true,
        env = "SLUICE_KEY_FILE",
        help = "The file admin.key that Sluice writes next to its settings file. Only the user that runs Sluice can read it. SLUICE_KEY may hold the key itself"
    )]
    pub admin_key_file: Option<PathBuf>,
    #[arg(long, global = true, help = "Answer in JSON, for programs")]
    pub json: bool,
    #[arg(
        long,
        global = true,
        help = "Show what would change, and change nothing"
    )]
    pub dry_run: bool,
    #[command(subcommand)]
    pub topic: Topic,
}
