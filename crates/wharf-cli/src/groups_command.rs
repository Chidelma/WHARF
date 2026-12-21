use std::path::PathBuf;

use clap::Subcommand;

use crate::LimitsArgs;

#[derive(Debug, Subcommand)]
pub enum GroupsCommand {
    #[command(about = "List the security groups and the last refused address of each")]
    List,
    #[command(
        about = "Make a security group for an app, with its own folder and key, or replace the addresses of one"
    )]
    Create {
        #[arg(help = "The name of the app")]
        group: String,
        #[arg(long, help = "The drive that holds the folder of the app")]
        drive: String,
        #[arg(
            long,
            required = true,
            help = "Address or network the app may come from, such as 10.42.0.0/16"
        )]
        allow: Vec<String>,
        #[command(flatten)]
        limits: LimitsArgs,
        #[arg(
            long,
            help = "Write the key to this file, and do not print it. Only you can read the file"
        )]
        key_file: Option<PathBuf>,
    },
    #[command(about = "Set the limits of a security group")]
    Limits {
        group: String,
        #[command(flatten)]
        limits: LimitsArgs,
    },
    #[command(about = "Make a new key. The old key stops working at once")]
    NewKey {
        group: String,
        #[arg(
            long,
            help = "Write the key to this file, and do not print it. Only you can read the file"
        )]
        key_file: Option<PathBuf>,
    },
    #[command(about = "Remove a security group and its key. The files stay")]
    Remove { group: String },
}
