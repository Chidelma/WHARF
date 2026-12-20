use clap::Subcommand;

#[derive(Debug, Subcommand)]
pub enum DrivesCommand {
    #[command(about = "List the network drives of the server")]
    List,
    #[command(about = "Share a drive with the admins")]
    Share {
        drive: String,
        #[arg(long)]
        read_only: bool,
    },
    #[command(about = "Stop sharing a drive. The files stay")]
    Stop { drive: String },
    #[command(about = "Open a drive for people: each person gets My files and Shared there")]
    Open { drive: String },
    #[command(about = "Close a drive for people. The files stay")]
    Close { drive: String },
}
