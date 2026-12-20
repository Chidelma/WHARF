use clap::Subcommand;

#[derive(Debug, Subcommand)]
pub enum NetworkCommand {
    #[command(
        about = "Show the setting, and the headers of the last visit that came through the network"
    )]
    Show,
    #[command(
        about = "Name the header that is unique for each person. Each new name gets its own folder"
    )]
    Set {
        #[arg(long, help = "Such as Tailscale-User-Login or X-Forwarded-Email")]
        header: String,
        #[arg(
            long = "from",
            required = true,
            help = "Address or network of the VPN proxy that sets the header. Visits from other addresses cannot use it"
        )]
        from: Vec<String>,
    },
    #[command(about = "Stop using a header. People sign in with a name and a password")]
    Remove,
}
