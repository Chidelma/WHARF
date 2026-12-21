use std::fs;
use std::path::PathBuf;

use clap::Parser;
use tempfile::TempDir;
use wharf_server::{CommandLine, ConfigFile, ServerConfig, ServerOptions};

fn line(arguments: &[&str]) -> CommandLine {
    let start = ["wharf-server", "--web", "page"];
    CommandLine::parse_from(start.iter().chain(arguments))
}

fn config_with_addresses() -> ServerConfig {
    ServerConfig {
        listen: Some("192.168.1.20:8080".parse().unwrap()),
        s3_listen: Some("192.168.1.20:9000".parse().unwrap()),
        hosts: vec![String::from("files.home")],
        ..ServerConfig::default()
    }
}

fn chosen(arguments: &[&str], config: &ServerConfig) -> ServerOptions {
    ServerOptions::chosen(line(arguments), config, PathBuf::from("server.json"))
}

#[test]
fn without_settings_the_page_listens_on_this_computer_only() {
    let options = chosen(&[], &ServerConfig::default());
    assert_eq!(options.listen.to_string(), "127.0.0.1:8080");
}

#[test]
fn without_settings_s3_listens_on_this_computer_only() {
    let options = chosen(&[], &ServerConfig::default());
    assert_eq!(options.s3_listen.to_string(), "127.0.0.1:9000");
}

#[test]
fn the_settings_file_chooses_the_page_address() {
    let options = chosen(&[], &config_with_addresses());
    assert_eq!(options.listen.to_string(), "192.168.1.20:8080");
}

#[test]
fn the_settings_file_chooses_the_s3_address() {
    let options = chosen(&[], &config_with_addresses());
    assert_eq!(options.s3_listen.to_string(), "192.168.1.20:9000");
}

#[test]
fn the_command_line_wins_over_the_settings_file() {
    let options = chosen(&["--listen", "10.0.0.5:80"], &config_with_addresses());
    assert_eq!(options.listen.to_string(), "10.0.0.5:80");
}

#[test]
fn the_command_line_s3_address_wins_over_the_settings_file() {
    let options = chosen(&["--s3-listen", "10.0.0.5:9900"], &config_with_addresses());
    assert_eq!(options.s3_listen.to_string(), "10.0.0.5:9900");
}

#[test]
fn host_names_from_both_places_are_allowed() {
    let options = chosen(&["--host", "nas.home"], &config_with_addresses());
    assert_eq!(options.hosts, vec!["files.home", "nas.home"]);
}

#[test]
fn the_options_name_the_settings_file() {
    let options = chosen(&[], &ServerConfig::default());
    assert_eq!(options.config, Some(PathBuf::from("server.json")));
}

#[test]
fn addresses_in_the_settings_file_are_read() {
    let folder = TempDir::new().unwrap();
    let path = folder.path().join("server.json");
    fs::write(
        &path,
        "{\"shared_drives\":[],\"listen\":\"192.168.1.20:8080\",\"hosts\":[\"files.home\"]}",
    )
    .unwrap();
    let config = ConfigFile::load(&path).unwrap();
    assert_eq!(config.listen, Some("192.168.1.20:8080".parse().unwrap()));
}

#[test]
fn saving_buckets_keeps_the_addresses() {
    let folder = TempDir::new().unwrap();
    let path = folder.path().join("server.json");
    fs::write(
        &path,
        "{\"shared_drives\":[],\"listen\":\"192.168.1.20:8080\"}",
    )
    .unwrap();
    ConfigFile::save_buckets(&path, &[]).unwrap();
    let config = ConfigFile::load(&path).unwrap();
    assert_eq!(config.listen, Some("192.168.1.20:8080".parse().unwrap()));
}
