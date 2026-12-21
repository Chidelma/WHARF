use std::fs;
use std::net::SocketAddr;
use std::path::PathBuf;
use std::sync::Arc;

use clap::Parser;
use serde_json::{Value, json};
use tempfile::TempDir;
use tokio::net::TcpListener;
use tokio::runtime::Runtime;
use wharf_accounts::{AccountStore, AppStore, ShareStore};
use wharf_cli::{CliError, CommandLine, Outcome, Program};
use wharf_server::{
    AppBoard, DriveCatalog, MachineKey, NetworkFolders, PeopleBoard, ServerConfig, ServerOptions,
    ServerState, VolumeSource, WebApp,
};
use wharf_volumes::Volume;

struct Server {
    address: String,
    folder: TempDir,
    _drive: TempDir,
    _runtime: Runtime,
}

impl Server {
    fn start() -> Self {
        let drive = TempDir::new().unwrap();
        let atlas = drive.path().join("ATLAS");
        fs::create_dir(&atlas).unwrap();
        let folder = TempDir::new().unwrap();
        let file = folder.path().join("server.json");
        fs::write(&file, "{}").unwrap();
        let options = ServerOptions {
            listen: "127.0.0.1:8080".parse().unwrap(),
            s3_listen: "127.0.0.1:9000".parse().unwrap(),
            web: PathBuf::from("."),
            hosts: Vec::new(),
            config: None,
        };
        let people = PeopleBoard::new(AccountStore::default(), ShareStore::default());
        people.accounts().from_network("Ada", &|_| Ok(())).unwrap();
        let machine_key = MachineKey::open(&file).unwrap();
        let folders = NetworkFolders::fixed(vec![atlas.clone()]);
        let catalog = DriveCatalog::new(ServerConfig::default(), folders)
            .with_file(file)
            .with_people(people);
        let volume = Volume {
            name: String::from("ATLAS"),
            path: atlas,
            space: None,
        };
        let apps = AppBoard::new(AppStore::default(), options.s3_listen);
        let state = ServerState::new(catalog, VolumeSource::fixed(vec![volume]))
            .with_machine_key(machine_key)
            .with_apps(apps);
        let state = Arc::new(state);
        let runtime = Runtime::new().unwrap();
        let web = WebApp::shared_router(&options, state)
            .into_make_service_with_connect_info::<SocketAddr>();
        let listener = runtime.block_on(TcpListener::bind("127.0.0.1:0")).unwrap();
        let address = format!("http://{}", listener.local_addr().unwrap());
        runtime.spawn(async move { axum::serve(listener, web).await });
        Self {
            address,
            folder,
            _drive: drive,
            _runtime: runtime,
        }
    }

    fn with_key(&self, words: &str, key: Option<String>) -> Result<Outcome, CliError> {
        let start = ["wharf", "--server", self.address.as_str()];
        let line = start.into_iter().chain(words.split_whitespace());
        Program::run(CommandLine::parse_from(line), key)
    }

    fn run(&self, words: &str) -> Outcome {
        self.with_key(words, self.key()).unwrap()
    }

    fn key(&self) -> Option<String> {
        fs::read_to_string(self.folder.path().join("admin.key")).ok()
    }

    fn says(&self, words: &str) -> String {
        self.run(words).lines.join("\n")
    }

    fn error(&self, words: &str) -> CliError {
        self.with_key(words, self.key()).unwrap_err()
    }

    fn file(&self, name: &str) -> String {
        self.folder.path().join(name).display().to_string()
    }

    fn settings(&self, settings: &Value) -> String {
        let file = self.file("settings.json");
        fs::write(&file, settings.to_string()).unwrap();
        file
    }

    fn with_app(self) -> Self {
        self.run("drives share ATLAS");
        let file = self.file("photos.env");
        self.run(&format!(
            "groups create photos --drive ATLAS --allow 10.42.0.0/16 --key-file {file}"
        ));
        self
    }
}

#[test]
fn a_drive_is_shared_opened_closed_and_stopped() {
    let server = Server::start();
    assert!(server.says("drives list").starts_with("ATLAS: not shared"));
    server.run("drives share ATLAS --read-only");
    assert!(server.says("drives list").contains("read-only"));
    server.run("drives open ATLAS");
    assert!(
        server
            .says("drives list")
            .contains("read-write, open for people")
    );
    server.run("drives close ATLAS");
    server.run("drives stop ATLAS");
    assert!(server.says("drives list").starts_with("ATLAS: not shared"));
}

#[test]
fn a_second_run_changes_nothing() {
    let server = Server::start().with_app();
    assert_eq!(server.says("drives share ATLAS"), "Nothing to change.");
    let again = server.run("groups create photos --drive ATLAS --allow 10.42.0.0/16");
    assert_eq!(again.data["changes"], json!([]));
    assert!(again.lines[0].contains("keeps its key"));
}

#[test]
fn a_dry_run_changes_nothing() {
    let server = Server::start();
    let plan = server.run("--dry-run drives share ATLAS");
    assert_eq!(plan.lines, ["Would do: Share the drive ATLAS read-write."]);
    assert_eq!(plan.data["dry_run"], true);
    assert!(server.says("drives list").starts_with("ATLAS: not shared"));
}

#[test]
fn the_key_of_a_group_goes_to_the_file_and_is_not_printed() {
    let server = Server::start();
    server.run("drives share ATLAS");
    let file = server.file("photos.env");
    let made = server.run(&format!(
        "groups create photos --drive ATLAS --allow 10.0.0.1 --key-file {file}"
    ));
    let kept = fs::read_to_string(&file).unwrap();
    let secret = kept
        .lines()
        .find_map(|line| line.strip_prefix("AWS_SECRET_ACCESS_KEY="))
        .unwrap();
    assert!(secret.len() > 20);
    assert!(!made.lines.join(" ").contains(secret) && !made.data.to_string().contains(secret));
    assert!(kept.contains("AWS_ENDPOINT_URL_S3=http://127.0.0.1:9000\nWHARF_BUCKET=photos\n"));
}

#[cfg(unix)]
#[test]
fn only_the_owner_may_read_the_key_file() {
    use std::os::unix::fs::PermissionsExt;
    let server = Server::start().with_app();
    let mode = fs::metadata(server.file("photos.env"))
        .unwrap()
        .permissions();
    assert_eq!(mode.mode() & 0o777, 0o600);
}

#[test]
fn a_key_file_that_is_there_already_is_kept_and_no_group_is_made() {
    let server = Server::start();
    server.run("drives share ATLAS");
    let file = server.file("photos.env");
    fs::write(&file, "mine").unwrap();
    let error = server.error(&format!(
        "groups create photos --drive ATLAS --allow 10.0.0.1 --key-file {file}"
    ));
    assert_eq!(error.exit_code(), 6);
    assert_eq!(fs::read_to_string(&file).unwrap(), "mine");
    assert_eq!(server.says("groups list"), "none");
}

#[test]
fn a_new_key_replaces_the_file() {
    let server = Server::start().with_app();
    let file = server.file("photos.env");
    let before = fs::read_to_string(&file).unwrap();
    server.run(&format!("groups new-key photos --key-file {file}"));
    assert_ne!(fs::read_to_string(&file).unwrap(), before);
}

#[test]
fn without_a_file_the_key_is_shown_once() {
    let server = Server::start();
    server.run("drives share ATLAS");
    let made = server.run("groups create photos --drive ATLAS --allow 10.0.0.1 --space 5GB");
    assert!(made.lines.join(" ").contains("Secret key: "));
    assert_eq!(made.data["keys"][0]["app"], "photos");
    assert!(server.says("groups list").contains("space 5GB"));
}

#[test]
fn a_group_gets_other_addresses_and_limits_and_is_removed() {
    let server = Server::start().with_app();
    server.run("groups limits photos --file-size 100MB");
    server.run("groups create photos --drive ATLAS --allow 192.168.1.0/24");
    let list = server.says("groups list");
    assert!(
        list.contains("allows 192.168.1.0/24 to port 9000, largest file 100MB"),
        "{list}"
    );
    server.run("groups remove photos");
    assert_eq!(server.says("groups list"), "none");
    assert_eq!(
        server.says("groups remove photos"),
        "There is no security group photos."
    );
}

#[test]
fn a_group_cannot_move_to_another_drive() {
    let server = Server::start().with_app();
    let error = server.error("groups create photos --drive HAVEN --allow 10.0.0.1");
    assert_eq!(error.exit_code(), 1);
}

#[test]
fn a_wrong_address_is_refused_before_it_is_sent() {
    let server = Server::start();
    server.run("drives share ATLAS");
    let error = server.error("groups create pods --drive ATLAS --allow my-laptop");
    assert_eq!((error.exit_code(), error.code()), (2, "bad-input"));
}

#[test]
fn people_are_changed_by_name() {
    let server = Server::start();
    assert_eq!(server.says("people list"), "Ada: person");
    server.run("people admin Ada");
    assert_eq!(server.says("people list"), "Ada: admin");
    server.run("people remove Ada");
    assert_eq!(server.says("people list"), "none");
    assert_eq!(server.error("people admin Ada").exit_code(), 4);
}

#[test]
fn the_largest_file_for_people_is_set_and_taken_away() {
    let server = Server::start();
    server.run("limits --file-size 5GB");
    assert_eq!(server.run("limits").data, json!({ "file_size": "5GB" }));
    server.run("limits --file-size none");
    assert_eq!(server.says("limits"), "Largest file: none");
}

#[test]
fn the_network_setting_is_set_and_removed() {
    let server = Server::start();
    server.run("network set --header X-VPN-User --from 10.8.0.1");
    let shown = server.says("network show");
    assert!(
        shown.contains("X-VPN-User, when it comes from 10.8.0.1/32"),
        "{shown}"
    );
    let other = server.says("network set --header X-Other --from 10.8.0.1");
    assert!(other.contains("folder of their new name"), "{other}");
    server.run("network remove");
    assert_eq!(server.says("network remove"), "Nothing to change.");
    let error = server.error("network set --header Cookie --from 10.8.0.1");
    assert_eq!(error.exit_code(), 2);
}

#[test]
fn a_settings_file_sets_everything_and_a_second_run_changes_nothing() {
    let server = Server::start();
    let file = server.settings(&json!({
        "drives": [{ "name": "ATLAS", "open": false }],
        "limits": { "file_size": "2GB" },
        "network": { "header": "X-VPN-User", "from": ["10.8.0.1"] },
        "groups": [{ "name": "photos", "drive": "ATLAS", "allow": ["10.42.0.0/16"], "space": "50GB" }]
    }));
    assert_eq!(server.error(&format!("apply {file}")).exit_code(), 2);
    assert!(server.says("drives list").contains("not shared"));
    let plan = server.run(&format!("--dry-run apply {file}"));
    assert_eq!(plan.lines.len(), 5);
    let keys = server.folder.path().display().to_string();
    let made = server.run(&format!("apply {file} --keys {keys}"));
    assert!(made.failure.is_none());
    assert!(server.folder.path().join("photos.env").exists());
    assert_eq!(server.says(&format!("apply {file}")), "Nothing to change.");
}

#[test]
fn the_shown_settings_can_be_applied_again_and_hold_no_secret() {
    let server = Server::start().with_app();
    let shown = server.run("show").data;
    let text = shown.to_string();
    assert!(!text.contains("secret") && !text.contains("access_key"));
    let file = server.settings(&shown);
    assert_eq!(server.says(&format!("apply {file}")), "Nothing to change.");
}

#[test]
fn a_file_with_a_drive_for_people_and_for_apps_changes_nothing() {
    let server = Server::start();
    let file = server.settings(&json!({
        "drives": [{ "name": "ATLAS", "open": true }],
        "groups": [{ "name": "photos", "drive": "ATLAS", "allow": ["10.42.0.0/16"] }]
    }));
    let error = server.error(&format!("apply {file}"));
    assert_eq!(error.exit_code(), 2);
    assert!(error.to_string().contains("not both"));
    assert!(server.says("drives list").contains("not shared"));
}

#[test]
fn a_group_cannot_be_made_on_a_drive_open_for_people() {
    let server = Server::start();
    server.run("drives share ATLAS");
    server.run("drives open ATLAS");
    let error = server.error("groups create photos --drive ATLAS --allow 10.42.0.0/16");
    assert!(error.to_string().contains("not both"));
    assert_eq!(server.says("groups list"), "none");
}

#[test]
fn a_drive_with_a_group_cannot_be_opened_for_people() {
    let server = Server::start().with_app();
    let error = server.error("drives open ATLAS");
    assert!(error.to_string().contains("security group photos"));
    assert!(!server.says("drives list").contains("open for people"));
}

#[test]
fn a_wrong_word_in_the_settings_file_is_named() {
    let server = Server::start();
    let file = server.settings(&json!({ "gruops": [] }));
    let error = server.error(&format!("apply {file}"));
    assert!(error.to_string().contains("gruops"));
}

#[test]
fn a_wrong_admin_key_is_refused() {
    let server = Server::start();
    let file = server.file("wrong.key");
    fs::write(&file, "wharf_wrong\n").unwrap();
    let error = server.error(&format!("--admin-key-file {file} drives list"));
    assert_eq!((error.exit_code(), error.code()), (3, "no-access"));
}

#[test]
fn the_tool_needs_the_key_that_wharf_wrote() {
    let server = Server::start();
    let without = server.with_key("drives list", None);
    assert_eq!(without.unwrap_err().exit_code(), 3);
    let file = server.file(MachineKey::FILE);
    let list = server.with_key(&format!("--admin-key-file {file} drives list"), None);
    assert!(list.is_ok());
}

#[test]
fn a_server_that_does_not_answer_is_named() {
    let line = ["wharf", "--server", "http://127.0.0.1:9", "drives", "list"];
    let error = Program::run(CommandLine::parse_from(line), None).unwrap_err();
    assert_eq!(error.exit_code(), 5);
}

#[test]
fn a_limited_key_goes_to_its_file_with_its_folder() {
    let server = Server::start().with_app();
    let file = server.file("backup.env");
    server.run(&format!(
        "groups add-key photos backup --prefix albums/ --read-only --key-file {file}"
    ));
    let kept = fs::read_to_string(&file).unwrap();
    assert!(
        kept.contains("WHARF_BUCKET=photos\nWHARF_PREFIX=albums/\n"),
        "{kept}"
    );
    let list = server.says("groups list");
    assert!(
        list.contains("more keys: backup (folder albums/, read only)"),
        "{list}"
    );
}

#[test]
fn a_limited_key_is_shown_once_with_its_folder_and_access() {
    let server = Server::start().with_app();
    let made = server.says("groups add-key photos uploader --prefix new/");
    assert!(made.contains("Folder:     new/"), "{made}");
    assert!(made.contains("Access:     read and write"), "{made}");
    assert!(made.contains("Secret key: "), "{made}");
}

#[test]
fn a_second_add_of_the_same_key_keeps_it() {
    let server = Server::start().with_app();
    server.run("groups add-key photos backup --read-only");
    let again = server.says("groups add-key photos backup --read-only");
    assert!(again.contains("has a key backup already"), "{again}");
}

#[test]
fn a_limited_key_is_removed_by_name() {
    let server = Server::start().with_app();
    server.run("groups add-key photos backup");
    server.run("groups remove-key photos backup");
    assert!(!server.says("groups list").contains("more keys"));
    assert_eq!(
        server.says("groups remove-key photos backup"),
        "The security group photos has no key backup."
    );
}

#[test]
fn a_key_for_a_missing_group_is_refused() {
    let server = Server::start().with_app();
    let error = server.error("groups add-key music backup");
    assert!(error.to_string().contains("no security group"), "{error}");
}

#[test]
fn a_key_with_a_bad_folder_is_refused_by_the_server() {
    let server = Server::start().with_app();
    let error = server.error("groups add-key photos backup --prefix ../x/");
    assert!(error.to_string().contains("plain path"), "{error}");
}

#[test]
fn the_main_key_shows_the_whole_bucket() {
    let server = Server::start();
    server.run("drives share ATLAS");
    let made = server.says("groups create photos --drive ATLAS --allow 10.0.0.1");
    assert!(made.contains("Folder:     the whole bucket"), "{made}");
}
