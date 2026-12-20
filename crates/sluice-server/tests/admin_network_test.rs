use std::net::IpAddr;

use sluice_accounts::AddressRange;
use sluice_server::ServerConfig;

fn inside(network: &str, address: &str) -> bool {
    AddressRange::parse(network)
        .unwrap()
        .contains(address.parse::<IpAddr>().unwrap())
}

#[test]
fn one_address_holds_itself() {
    assert!(inside("192.168.1.20", "192.168.1.20"));
}

#[test]
fn one_address_holds_no_other() {
    assert!(!inside("192.168.1.20", "192.168.1.21"));
}

#[test]
fn a_network_holds_its_addresses() {
    assert!(inside("100.64.0.0/10", "100.100.7.9"));
}

#[test]
fn a_network_holds_no_outside_address() {
    assert!(!inside("100.64.0.0/10", "100.128.0.1"));
}

#[test]
fn a_zero_network_holds_every_address() {
    assert!(inside("0.0.0.0/0", "8.8.8.8"));
}

#[test]
fn a_version_six_network_holds_its_addresses() {
    assert!(inside("fd00::/8", "fd12:3456::1"));
}

#[test]
fn a_version_four_network_holds_a_mapped_address() {
    assert!(inside("192.168.1.0/24", "::ffff:192.168.1.5"));
}

#[test]
fn a_version_four_network_holds_no_version_six_address() {
    assert!(!inside("0.0.0.0/0", "fd12::1"));
}

#[test]
fn text_that_is_not_an_address_is_refused() {
    let error = AddressRange::parse("my-laptop").unwrap_err();
    assert!(error.contains("my-laptop"));
}

#[test]
fn a_prefix_that_is_too_long_is_refused() {
    assert!(AddressRange::parse("192.168.1.0/33").is_err());
}

#[test]
fn a_prefix_that_is_not_a_number_is_refused() {
    assert!(AddressRange::parse("192.168.1.0/x").is_err());
}

#[test]
fn the_settings_file_reads_the_list() {
    let config: ServerConfig =
        serde_json::from_str(r#"{"admin_from": ["192.168.1.20", "100.64.0.0/10"]}"#).unwrap();
    assert_eq!(config.admin_from.len(), 2);
}

#[test]
fn the_settings_file_refuses_a_bad_entry() {
    let read = serde_json::from_str::<ServerConfig>(r#"{"admin_from": ["laptop"]}"#);
    assert!(read.unwrap_err().to_string().contains("laptop"));
}

#[test]
fn the_settings_file_writes_the_network_in_full() {
    let config: ServerConfig = serde_json::from_str(r#"{"admin_from": ["192.168.1.20"]}"#).unwrap();
    let text = serde_json::to_string(&config).unwrap();
    assert!(text.contains("\"192.168.1.20/32\""));
}
