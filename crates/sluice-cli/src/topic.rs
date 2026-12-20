use std::path::PathBuf;

use clap::Subcommand;

use crate::{AppsCommand, DrivesCommand, GroupsCommand, LimitsArgs, NetworkCommand, PeopleCommand};

#[derive(Debug, Subcommand)]
pub enum Topic {
    #[command(subcommand, about = "Share network drives and open them for people")]
    Drives(DrivesCommand),
    #[command(subcommand, about = "See and change the accounts of people")]
    People(PeopleCommand),
    #[command(about = "See or set the limits of every person")]
    Limits(LimitsArgs),
    #[command(
        subcommand,
        about = "Choose what names a person in requests that come through a VPN or a sign-in proxy"
    )]
    Network(NetworkCommand),
    #[command(
        subcommand,
        about = "Security groups: the addresses that apps may come from"
    )]
    Groups(GroupsCommand),
    #[command(subcommand, about = "Apps that keep files in Sluice with an S3 SDK")]
    Apps(AppsCommand),
    #[command(about = "Print all settings in the form that \"apply\" reads, without secrets")]
    Show,
    #[command(about = "Set everything that a settings file names. Nothing is ever removed")]
    Apply {
        #[arg(help = "The settings file, or - to read it from the input")]
        file: PathBuf,
        #[arg(long, help = "Folder for the key files of new apps")]
        keys: Option<PathBuf>,
    },
}
