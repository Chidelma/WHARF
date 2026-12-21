use std::net::SocketAddr;
use std::path::PathBuf;

use clap::Parser;

#[derive(Debug, Parser)]
#[command(
    name = "wharf-server",
    version,
    about = "Shows the drives of this machine in a web browser"
)]
pub struct CommandLine {
    #[arg(
        long,
        help = "Web page address (default: \"listen\" in server.json, else 127.0.0.1:8080)"
    )]
    pub listen: Option<SocketAddr>,
    #[arg(
        long = "s3-listen",
        help = "S3 address (default: \"s3_listen\" in server.json, else 127.0.0.1:9000)"
    )]
    pub s3_listen: Option<SocketAddr>,
    #[arg(long)]
    pub web: PathBuf,
    #[arg(
        long = "host",
        help = "Another host name for the web page and S3; adds to \"hosts\" in server.json"
    )]
    pub hosts: Vec<String>,
    #[arg(long)]
    pub config: Option<PathBuf>,
}
