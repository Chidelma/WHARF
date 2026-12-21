use std::net::{Ipv4Addr, SocketAddr, SocketAddrV4};
use std::path::PathBuf;

use crate::{CommandLine, ServerConfig};

#[derive(Debug)]
pub struct ServerOptions {
    pub listen: SocketAddr,
    pub s3_listen: SocketAddr,
    pub web: PathBuf,
    pub hosts: Vec<String>,
    pub config: Option<PathBuf>,
}

impl ServerOptions {
    const WEB_PORT: u16 = 8080;
    const S3_PORT: u16 = 9000;

    pub fn chosen(line: CommandLine, config: &ServerConfig, config_path: PathBuf) -> Self {
        Self {
            listen: line
                .listen
                .or(config.listen)
                .unwrap_or(Self::local(Self::WEB_PORT)),
            s3_listen: line
                .s3_listen
                .or(config.s3_listen)
                .unwrap_or(Self::local(Self::S3_PORT)),
            web: line.web,
            hosts: config.hosts.iter().cloned().chain(line.hosts).collect(),
            config: Some(config_path),
        }
    }

    fn local(port: u16) -> SocketAddr {
        SocketAddr::V4(SocketAddrV4::new(Ipv4Addr::LOCALHOST, port))
    }
}
