use clap::Subcommand;

#[derive(Debug, Subcommand)]
pub enum GroupsCommand {
    #[command(about = "List the security groups")]
    List,
    #[command(about = "Make a security group, or replace the addresses of one")]
    Create {
        group: String,
        #[arg(
            long,
            required = true,
            help = "Address or network, such as 10.42.0.0/16"
        )]
        allow: Vec<String>,
        #[arg(long, help = "The S3 port of Sluice. It may be left out")]
        port: Option<u16>,
    },
    #[command(about = "Remove a security group that no app uses")]
    Remove { group: String },
}
