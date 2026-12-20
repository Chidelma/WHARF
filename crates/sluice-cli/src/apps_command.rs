use std::path::PathBuf;

use clap::Subcommand;

use crate::LimitsArgs;

#[derive(Debug, Subcommand)]
pub enum AppsCommand {
    #[command(about = "List the apps, their groups and the last refused address")]
    List,
    #[command(about = "Add an app with its own folder and its own key")]
    Add {
        app: String,
        #[arg(long)]
        drive: String,
        #[arg(long, help = "Security group. Without one, every request is refused")]
        group: Vec<String>,
        #[command(flatten)]
        limits: LimitsArgs,
        #[arg(
            long,
            help = "Write the key to this file, and do not print it. Only you can read the file"
        )]
        key_file: Option<PathBuf>,
    },
    #[command(about = "Choose the security groups of an app. Without --group, it has none")]
    Groups {
        app: String,
        #[arg(long)]
        group: Vec<String>,
    },
    #[command(about = "Set the limits of an app")]
    Limits {
        app: String,
        #[command(flatten)]
        limits: LimitsArgs,
    },
    #[command(about = "Make a new key. The old key stops working at once")]
    NewKey {
        app: String,
        #[arg(
            long,
            help = "Write the key to this file, and do not print it. Only you can read the file"
        )]
        key_file: Option<PathBuf>,
    },
    #[command(about = "Remove an app and its key. The files stay")]
    Remove { app: String },
}
