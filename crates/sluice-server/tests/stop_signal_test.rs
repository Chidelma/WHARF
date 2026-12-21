#[cfg(unix)]
use std::io::{BufRead, BufReader};
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::mpsc;
use std::time::Duration;

use clap::Parser;
use sluice_server::{CommandLine, ServerProgram, StopSignal};
use tempfile::TempDir;

#[tokio::test]
async fn waiting_ends_after_a_stop() {
    let stop = StopSignal::new();
    let waiting = tokio::spawn(stop.clone().wait());
    stop.stop();
    assert!(
        tokio::time::timeout(Duration::from_secs(5), waiting)
            .await
            .is_ok()
    );
}

#[tokio::test]
async fn a_stop_before_waiting_is_kept() {
    let stop = StopSignal::new();
    stop.stop();
    assert!(
        tokio::time::timeout(Duration::from_secs(5), stop.wait())
            .await
            .is_ok()
    );
}

#[test]
fn the_old_service_option_is_refused() {
    let line = CommandLine::try_parse_from(["sluice-server", "--web", "page", "--service"]);
    assert!(line.is_err());
}

#[test]
fn a_running_server_stops_when_asked() {
    let folder = TempDir::new().unwrap();
    let config = folder.path().join("server.json");
    let line = CommandLine::parse_from([
        "sluice-server",
        "--web",
        folder.path().to_str().unwrap(),
        "--config",
        config.to_str().unwrap(),
        "--listen",
        "127.0.0.1:0",
        "--s3-listen",
        "127.0.0.1:0",
    ]);
    let stop = StopSignal::new();
    let server_stop = stop.clone();
    let (done, finished) = mpsc::channel();
    std::thread::spawn(move || done.send(ServerProgram::serve(line, server_stop).is_ok()));
    std::thread::sleep(Duration::from_millis(500));
    stop.stop();
    assert_eq!(finished.recv_timeout(Duration::from_secs(10)), Ok(true));
}

#[test]
fn a_server_stops_while_a_page_is_open() {
    let folder = TempDir::new().unwrap();
    let config = folder.path().join("server.json");
    std::fs::write(&config, r#"{"admin_from": ["127.0.0.1"]}"#).unwrap();
    let address = TcpListener::bind("127.0.0.1:0")
        .unwrap()
        .local_addr()
        .unwrap()
        .to_string();
    let line = CommandLine::parse_from([
        "sluice-server",
        "--web",
        folder.path().to_str().unwrap(),
        "--config",
        config.to_str().unwrap(),
        "--listen",
        &address,
        "--s3-listen",
        "127.0.0.1:0",
    ]);
    let stop = StopSignal::new();
    let server_stop = stop.clone();
    let (done, finished) = mpsc::channel();
    std::thread::spawn(move || done.send(ServerProgram::serve(line, server_stop).is_ok()));
    std::thread::sleep(Duration::from_millis(1500));
    let mut page = TcpStream::connect(&address).unwrap();
    write!(
        page,
        "GET /api/mirrors/watch HTTP/1.1\r\nHost: {address}\r\n\r\n"
    )
    .unwrap();
    let mut start = [0; 15];
    page.read_exact(&mut start).unwrap();
    stop.stop();
    assert_eq!(
        (start, finished.recv_timeout(Duration::from_secs(20))),
        (*b"HTTP/1.1 200 OK", Ok(true))
    );
}

#[cfg(unix)]
#[test]
fn the_server_stops_cleanly_on_a_terminate_signal() {
    let folder = TempDir::new().unwrap();
    let config = folder.path().join("server.json");
    let mut child = std::process::Command::new(env!("CARGO_BIN_EXE_sluice-server"))
        .args(["--web", folder.path().to_str().unwrap()])
        .args(["--config", config.to_str().unwrap()])
        .args(["--listen", "127.0.0.1:0", "--s3-listen", "127.0.0.1:0"])
        .stderr(std::process::Stdio::piped())
        .spawn()
        .unwrap();
    let mut messages = BufReader::new(child.stderr.take().unwrap()).lines();
    assert!(messages.next().unwrap().unwrap().contains("open http://"));
    assert!(messages.next().unwrap().unwrap().contains("S3 at"));
    let sent = std::process::Command::new("kill")
        .args(["-TERM", &child.id().to_string()])
        .status()
        .unwrap();
    assert!(sent.success());
    let (done, finished) = mpsc::channel();
    std::thread::spawn(move || done.send(child.wait().map(|status| status.success())));
    assert!(matches!(
        finished.recv_timeout(Duration::from_secs(10)),
        Ok(Ok(true))
    ));
}
