use wharf_server::{HostRule, OriginRule};

fn rule() -> HostRule {
    HostRule::new(
        "100.70.1.2:8080".parse().unwrap(),
        &[String::from("NAS.Local")],
    )
}

#[test]
fn localhost_with_port_is_allowed() {
    assert!(rule().allows("localhost:8080"));
}

#[test]
fn loopback_version_six_is_allowed() {
    assert!(rule().allows("[::1]:8080"));
}

#[test]
fn listen_address_is_allowed() {
    assert!(rule().allows("100.70.1.2:8080"));
}

#[test]
fn extra_name_is_allowed_in_any_case() {
    assert!(rule().allows("nas.local:8080"));
}

#[test]
fn host_without_port_is_allowed() {
    assert!(rule().allows("localhost"));
}

#[test]
fn other_name_is_refused() {
    assert!(!rule().allows("attacker.example:8080"));
}

#[test]
fn empty_host_is_refused() {
    assert!(!rule().allows(""));
}

#[test]
fn missing_origin_is_allowed() {
    assert!(OriginRule::allows(None, "localhost:8080"));
}

#[test]
fn same_origin_is_allowed() {
    assert!(OriginRule::allows(
        Some("http://localhost:8080"),
        "localhost:8080"
    ));
}

#[test]
fn other_origin_is_refused() {
    assert!(!OriginRule::allows(
        Some("http://attacker.example"),
        "localhost:8080"
    ));
}

#[test]
fn other_port_is_refused() {
    assert!(!OriginRule::allows(
        Some("http://localhost:3000"),
        "localhost:8080"
    ));
}

#[test]
fn null_origin_is_refused() {
    assert!(!OriginRule::allows(Some("null"), "localhost:8080"));
}
