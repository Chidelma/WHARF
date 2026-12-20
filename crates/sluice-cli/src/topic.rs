use std::path::PathBuf;

use clap::Subcommand;

use crate::{DrivesCommand, GroupsCommand, NetworkCommand, PeopleCommand, Size};

#[derive(Debug, Subcommand)]
pub enum Topic {
    #[command(subcommand, about = "Share network drives and open them for people")]
    Drives(DrivesCommand),
    #[command(subcommand, about = "See and change the accounts of people")]
    People(PeopleCommand),
    #[command(about = "See or set the largest file that a person may upload")]
    Limits {
        #[arg(long, help = "Largest file, such as 5GB, or none")]
        file_size: Option<Size>,
    },
    #[command(
        subcommand,
        about = "Choose what names a person in requests that come through a VPN or a sign-in proxy"
    )]
    Network(NetworkCommand),
    #[command(
        subcommand,
        about = "Security groups: one for each app that keeps files in Sluice with an S3 SDK, with its folder, its key, the addresses it may come from and its limits"
    )]
    Groups(GroupsCommand),
    #[command(about = "Print all settings in the form that \"apply\" reads, without secrets")]
    Show,
    #[command(about = "Set everything that a settings file names. Nothing is ever removed")]
    Apply {
        #[arg(help = "The settings file, or - to read it from the input")]
        file: PathBuf,
        #[arg(long, help = "Folder for the key files of new security groups")]
        keys: Option<PathBuf>,
    },
}
