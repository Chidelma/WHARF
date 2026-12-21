use std::net::IpAddr;

use wharf_server::AddressRule;

fn allowed(address: &str) -> bool {
    AddressRule::check(address.parse::<IpAddr>().unwrap()).is_ok()
}

#[test]
fn loopback_is_allowed() {
    assert!(allowed("127.0.0.1"));
}

#[test]
fn home_network_is_allowed() {
    assert!(allowed("192.168.1.20"));
}

#[test]
fn office_network_is_allowed() {
    assert!(allowed("10.0.4.7"));
}

#[test]
fn middle_private_range_is_allowed() {
    assert!(allowed("172.20.0.3"));
}

#[test]
fn vpn_range_start_is_allowed() {
    assert!(allowed("100.64.0.1"));
}

#[test]
fn vpn_range_end_is_allowed() {
    assert!(allowed("100.127.255.254"));
}

#[test]
fn address_after_vpn_range_is_refused() {
    assert!(!allowed("100.128.0.1"));
}

#[test]
fn public_address_is_refused() {
    assert!(!allowed("8.8.8.8"));
}

#[test]
fn every_address_is_refused() {
    assert!(!allowed("0.0.0.0"));
}

#[test]
fn loopback_version_six_is_allowed() {
    assert!(allowed("::1"));
}

#[test]
fn unique_local_version_six_is_allowed() {
    assert!(allowed("fd12:3456::1"));
}

#[test]
fn public_version_six_is_refused() {
    assert!(!allowed("2001:db8::1"));
}

#[test]
fn every_version_six_address_is_refused() {
    assert!(!allowed("::"));
}

#[test]
fn refusal_names_the_address() {
    let error = AddressRule::check("8.8.4.4".parse().unwrap()).unwrap_err();
    assert!(error.to_string().contains("8.8.4.4"));
}

fn allowed_in_container(address: &str) -> bool {
    AddressRule::check_in_container(address.parse::<IpAddr>().unwrap()).is_ok()
}

#[test]
fn a_container_may_listen_on_every_version_four_address() {
    assert!(allowed_in_container("0.0.0.0"));
}

#[test]
fn a_container_may_listen_on_every_version_six_address() {
    assert!(allowed_in_container("::"));
}

#[test]
fn a_container_may_still_use_a_private_address() {
    assert!(allowed_in_container("192.168.1.10"));
}

#[test]
fn a_container_may_not_use_a_public_address() {
    assert!(!allowed_in_container("8.8.4.4"));
}
