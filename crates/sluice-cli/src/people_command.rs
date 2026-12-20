use std::path::PathBuf;

use clap::Subcommand;

#[derive(Debug, Subcommand)]
pub enum PeopleCommand {
    #[command(about = "List the accounts")]
    List,
    #[command(about = "Make a person an admin")]
    Admin {
        person: String,
        #[arg(long, help = "Take the admin right away")]
        off: bool,
    },
    #[command(about = "Give a person a new password")]
    Password {
        person: String,
        #[arg(long, help = "File that holds the new password")]
        password_file: PathBuf,
    },
    #[command(about = "Remove an account. The files stay")]
    Remove { person: String },
}
