use std::net::SocketAddr;

use axum::http::uri::Authority;

pub struct HostRule {
    names: Vec<String>,
}

impl HostRule {
    const LOCAL_NAMES: [&'static str; 3] = ["localhost", "127.0.0.1", "[::1]"];

    pub fn new(listen: SocketAddr, extra_names: &[String]) -> Self {
        let mut names: Vec<String> = Self::LOCAL_NAMES.map(String::from).to_vec();
        names.push(Self::name_of(&listen.to_string()));
        names.extend(extra_names.iter().map(|name| name.to_ascii_lowercase()));
        Self { names }
    }

    pub fn allows(&self, host: &str) -> bool {
        self.names.contains(&Self::name_of(host))
    }

    fn name_of(host: &str) -> String {
        host.parse::<Authority>()
            .map(|authority| authority.host().to_ascii_lowercase())
            .unwrap_or_default()
    }
}
