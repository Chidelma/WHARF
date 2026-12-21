use clap::Subcommand;

#[derive(Debug, Subcommand)]
pub enum PeopleCommand {
    #[command(about = "List the people the VPN has named")]
    List,
    #[command(about = "Make a person an admin")]
    Admin {
        person: String,
        #[arg(long, help = "Take the admin right away")]
        off: bool,
    },
    #[command(about = "Remove a person. The files stay")]
    Remove { person: String },
}
