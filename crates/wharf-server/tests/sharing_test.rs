use std::fs;
use std::net::SocketAddr;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

use axum::body::Body;
use axum::extract::ConnectInfo;
use axum::http::{Request, StatusCode};
use http_body_util::BodyExt;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use tempfile::TempDir;
use tower::ServiceExt;
use wharf_accounts::{AccountStore, AddressRange, ShareStore};
use wharf_server::{
    DriveAccess, DriveCatalog, DriveKey, NetworkFolders, PeopleBoard, PeopleLimits, PeopleSetup,
    PeopleSource, ServerConfig, ServerOptions, ServerState, ShareKeeper, SharedDrive, VaultKey,
    VolumeSource, WebApp,
};

const PHONE: &str = "100.64.0.9:50000";
const HEADER: &str = "x-vpn-user";

struct Fixture {
    web: axum::Router,
    state: Arc<ServerState>,
    drive: TempDir,
    second: TempDir,
    _settings: TempDir,
}

impl Fixture {
    fn new() -> Self {
        Self::with(PeopleLimits::default(), DriveAccess::ReadWrite)
    }

    fn with_file_limit(file_bytes: u64) -> Self {
        let limits = PeopleLimits {
            file_bytes: Some(file_bytes),
        };
        Self::with(limits, DriveAccess::ReadWrite)
    }

    fn with(limits: PeopleLimits, access: DriveAccess) -> Self {
        let (drive, second) = (Self::drive(), Self::drive());
        let settings = TempDir::new().unwrap();
        let config = ServerConfig {
            shared_drives: vec![
                Self::shared_drive(&drive, access),
                Self::shared_drive(&second, DriveAccess::ReadWrite),
            ],
            people: PeopleSetup {
                drives: vec![drive.path().to_path_buf(), second.path().to_path_buf()],
                limits,
            },
            people_from: Some(PeopleSource {
                header: String::from(HEADER),
                proxies: vec![AddressRange::parse("100.64.0.9").unwrap()],
            }),
            ..ServerConfig::default()
        };
        let accounts = AccountStore::open(settings.path().join("accounts.json")).unwrap();
        let shares = ShareStore::open(settings.path().join("shares.json")).unwrap();
        let catalog = DriveCatalog::new(config, NetworkFolders::fixed(vec![std::env::temp_dir()]))
            .with_people(PeopleBoard::new(accounts, shares));
        let state = Arc::new(ServerState::new(catalog, VolumeSource::fixed(Vec::new())));
        let options = ServerOptions {
            listen: "127.0.0.1:8080".parse().unwrap(),
            s3_listen: "127.0.0.1:9000".parse().unwrap(),
            web: PathBuf::from("."),
            hosts: Vec::new(),
            config: None,
        };
        Self {
            web: WebApp::shared_router(&options, Arc::clone(&state)),
            state,
            drive,
            second,
            _settings: settings,
        }
    }

    fn drive() -> TempDir {
        let drive = TempDir::new().unwrap();
        fs::create_dir(drive.path().join("Vaults")).unwrap();
        drive
    }

    fn shared_drive(drive: &TempDir, access: DriveAccess) -> SharedDrive {
        SharedDrive {
            path: drive.path().to_path_buf(),
            access,
        }
    }

    async fn join(&self, name: &str) -> String {
        let state = Arc::clone(&self.state);
        let person = name.to_string();
        let visit = move || drop(state.catalog().network_visitor(&person).unwrap());
        tokio::task::spawn_blocking(visit).await.unwrap();
        name.to_string()
    }

    async fn ask(
        &self,
        person: &str,
        method: &str,
        path: &str,
        body: impl Into<Body>,
    ) -> (StatusCode, Value) {
        let mut request = Request::builder()
            .method(method)
            .uri(path)
            .header("host", "localhost:8080")
            .header("content-type", "application/json")
            .header(HEADER, person)
            .body(body.into())
            .unwrap();
        let peer: SocketAddr = PHONE.parse().unwrap();
        request.extensions_mut().insert(ConnectInfo(peer));
        let answer = self.web.clone().oneshot(request).await.unwrap();
        let status = answer.status();
        let bytes = answer.into_body().collect().await.unwrap().to_bytes();
        let text = || Value::String(String::from_utf8_lossy(&bytes).into_owned());
        (
            status,
            serde_json::from_slice(&bytes).unwrap_or_else(|_| text()),
        )
    }

    async fn get(&self, person: &str, path: &str) -> (StatusCode, Value) {
        self.ask(person, "GET", path, Body::empty()).await
    }

    async fn post(&self, person: &str, path: &str, body: Value) -> (StatusCode, Value) {
        self.ask(person, "POST", path, body.to_string()).await
    }

    fn key(&self) -> String {
        DriveKey::of(self.drive.path())
    }

    fn mine(&self, part: &str) -> String {
        format!("/api/drives/mine-{}/{part}", self.key())
    }

    fn shared(&self, part: &str) -> String {
        format!("/api/drives/shared-{}/{part}", self.key())
    }

    fn file(&self, path: &str) -> PathBuf {
        self.drive.path().join("Vaults").join(path)
    }

    fn write(&self, path: &str, text: &str) {
        let file = self.file(path);
        fs::create_dir_all(file.parent().unwrap()).unwrap();
        fs::write(file, text).unwrap();
    }

    async fn share(&self, person: &str, path: &str, people: Value) -> (StatusCode, Value) {
        let body = json!({ "path": path, "people": people });
        self.post(person, &self.mine("sharing"), body).await
    }

    async fn two_people(level: &str) -> (Self, String, String) {
        let fixture = Self::new();
        let ada = fixture.join("Ada").await;
        let bea = fixture.join("Bea").await;
        fixture.write("Ada/Docs/Trip/plan.txt", "the plan");
        fixture.write("Ada/Docs/private.txt", "only for Ada");
        let (status, _) = fixture
            .share(&ada, "Docs/Trip", json!({ "Bea": level }))
            .await;
        assert_eq!(status, StatusCode::OK);
        (fixture, ada, bea)
    }

    async fn upload(
        &self,
        person: &str,
        place: &str,
        folder: &str,
        name: &str,
        text: &str,
        clash: &str,
    ) -> (StatusCode, Value) {
        let hash = hex::encode(Sha256::digest(text.as_bytes()));
        let size = text.len();
        let path = format!(
            "/api/drives/{place}-{}/uploads?path={folder}&name={name}&size={size}&sha256={hash}&offset=0&clash={clash}",
            self.key()
        );
        self.ask(person, "PUT", &path, text.to_string()).await
    }

    async fn settled(&self, name: &str) {
        let owner = VaultKey::of(name);
        let wait = async {
            while format!("{:?}", self.state.jobs().views(Some(&owner))).contains("Running") {
                tokio::time::sleep(Duration::from_millis(20)).await;
            }
        };
        tokio::time::timeout(Duration::from_secs(30), wait)
            .await
            .unwrap();
    }
}

fn names(folder: &Value) -> Vec<&str> {
    let items = folder["items"].as_array().unwrap().iter();
    items.map(|item| item["name"].as_str().unwrap()).collect()
}

fn message(answer: &Value) -> &str {
    answer["message"].as_str().unwrap_or_default()
}

#[tokio::test]
async fn a_shared_folder_shows_under_shared_with_its_owner_and_right() {
    let (fixture, _, bea) = Fixture::two_people("view").await;
    let (_, folder) = fixture.get(&bea, &fixture.shared("items?path=")).await;
    assert_eq!(names(&folder), ["Trip"]);
    assert_eq!(
        folder["shares"]["Trip"],
        json!({"owner": "Ada", "level": "view", "everyone": false})
    );
}

#[tokio::test]
async fn the_owner_sees_the_item_marked_in_my_files_and_not_under_shared() {
    let (fixture, ada, _) = Fixture::two_people("view").await;
    let (_, mine) = fixture.get(&ada, &fixture.mine("items?path=Docs")).await;
    let (_, shared) = fixture.get(&ada, &fixture.shared("items?path=")).await;
    assert_eq!(mine["shares"]["Trip"]["everyone"], json!(false));
    assert_eq!(names(&shared), [""; 0]);
}

#[tokio::test]
async fn a_person_who_was_not_chosen_sees_nothing() {
    let (fixture, _, _) = Fixture::two_people("view").await;
    let cleo = fixture.join("Cleo").await;
    let (_, list) = fixture.get(&cleo, &fixture.shared("items?path=")).await;
    let (status, _) = fixture.get(&cleo, &fixture.shared("items?path=Trip")).await;
    assert_eq!(names(&list), [""; 0]);
    assert_eq!(status, StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn an_item_for_everyone_is_seen_by_everyone() {
    let fixture = Fixture::new();
    let ada = fixture.join("Ada").await;
    fixture.write("Ada/menu.txt", "soup");
    let body = json!({ "path": "menu.txt", "everyone": "view" });
    fixture.post(&ada, &fixture.mine("sharing"), body).await;
    let cleo = fixture.join("Cleo").await;
    let (_, text) = fixture
        .get(&cleo, &fixture.shared("text?path=menu.txt"))
        .await;
    assert_eq!(text["text"], json!("soup"));
}

#[tokio::test]
async fn a_shared_item_shows_only_on_its_own_drive() {
    let (fixture, _, bea) = Fixture::two_people("view").await;
    let path = format!(
        "/api/drives/shared-{}/items?path=",
        DriveKey::of(fixture.second.path())
    );
    let (_, folder) = fixture.get(&bea, &path).await;
    assert_eq!(names(&folder), [""; 0]);
}

#[tokio::test]
async fn files_next_to_the_shared_folder_stay_private() {
    let (fixture, _, bea) = Fixture::two_people("edit").await;
    let paths = [
        "items?path=Docs",
        "text?path=private.txt",
        "text?path=Docs/private.txt",
        "text?path=Trip/../private.txt",
        "file?path=Trip/../private.txt",
        "zip?path=Trip/..",
        "zip?path=",
        "watch?path=Trip/..",
        "search?path=Trip/..&query=private",
    ];
    for path in paths {
        let (status, _) = fixture.get(&bea, &fixture.shared(path)).await;
        assert!(status.is_client_error(), "{path} answered {status}");
    }
}

#[cfg(unix)]
#[tokio::test]
async fn a_link_in_a_shared_folder_does_not_open_the_private_files() {
    let (fixture, _, bea) = Fixture::two_people("edit").await;
    let link = fixture.file("Ada/Docs/Trip/link");
    std::os::unix::fs::symlink(fixture.file("Ada/Docs"), link).unwrap();
    let path = fixture.shared("text?path=Trip/link/private.txt");
    let (read, _) = fixture.get(&bea, &path).await;
    let body = json!({ "path": "Trip/link", "name": "New" });
    let (made, _) = fixture.post(&bea, &fixture.shared("folders"), body).await;
    assert_eq!((read, made), (StatusCode::FORBIDDEN, StatusCode::FORBIDDEN));
    assert!(!fixture.file("Ada/Docs/New").exists());
}

#[tokio::test]
async fn a_viewer_can_read_but_not_change_anything() {
    let (fixture, _, bea) = Fixture::two_people("view").await;
    let (_, text) = fixture
        .get(&bea, &fixture.shared("text?path=Trip/plan.txt"))
        .await;
    assert_eq!(text["text"], json!("the plan"));
    let calls = [
        ("folders", json!({ "path": "Trip", "name": "New" })),
        (
            "rename",
            json!({ "path": "Trip/plan.txt", "name": "x.txt" }),
        ),
        ("trash", json!({ "paths": ["Trip/plan.txt"] })),
        (
            "transfer",
            json!({ "action": "copy", "paths": ["Trip/plan.txt"], "to": "Trip", "clash": "keep_both" }),
        ),
    ];
    for (action, body) in calls {
        let (status, answer) = fixture.post(&bea, &fixture.shared(action), body).await;
        assert_eq!(status, StatusCode::FORBIDDEN, "{action}: {answer}");
    }
    let (sent, _) = fixture
        .upload(&bea, "shared", "Trip", "new.txt", "hello", "ask")
        .await;
    assert_eq!(sent, StatusCode::FORBIDDEN);
    assert_eq!(
        fs::read_dir(fixture.file("Ada/Docs/Trip")).unwrap().count(),
        1
    );
}

#[tokio::test]
async fn a_folder_that_can_only_be_viewed_is_read_only() {
    let (fixture, _, bea) = Fixture::two_people("view").await;
    let (_, folder) = fixture.get(&bea, &fixture.shared("items?path=Trip")).await;
    assert_eq!(
        (&folder["read_only"], &folder["path"]),
        (&json!(true), &json!("Trip"))
    );
}

#[tokio::test]
async fn an_editor_can_add_and_change_files() {
    let (fixture, _, bea) = Fixture::two_people("edit").await;
    let (sent, _) = fixture
        .upload(&bea, "shared", "Trip", "new.txt", "hello", "ask")
        .await;
    let body = json!({ "path": "Trip/plan.txt", "name": "final.txt" });
    let (_, renamed) = fixture.post(&bea, &fixture.shared("rename"), body).await;
    assert_eq!(sent, StatusCode::OK);
    assert_eq!(renamed["paths"], json!(["Trip/final.txt"]));
    assert!(fixture.file("Ada/Docs/Trip/new.txt").is_file());
    assert!(fixture.file("Ada/Docs/Trip/final.txt").is_file());
}

#[tokio::test]
async fn what_an_editor_deletes_goes_to_the_trash_of_the_owner() {
    let (fixture, ada, bea) = Fixture::two_people("edit").await;
    let body = json!({ "paths": ["Trip/plan.txt"] });
    let (_, gone) = fixture.post(&bea, &fixture.shared("trash"), body).await;
    let (_, trash) = fixture.get(&ada, &fixture.mine("trash")).await;
    assert_eq!(gone["paths"], json!(["Trip/plan.txt"]));
    assert_eq!(trash[0]["path"], json!("Docs/Trip/plan.txt"));
}

#[tokio::test]
async fn an_editor_cannot_rename_move_or_delete_the_shared_folder_itself() {
    let (fixture, _, bea) = Fixture::two_people("edit").await;
    let rename = json!({ "path": "Trip", "name": "Mine now" });
    let trash = json!({ "paths": ["Trip"] });
    let (renamed, _) = fixture.post(&bea, &fixture.shared("rename"), rename).await;
    let (deleted, _) = fixture.post(&bea, &fixture.shared("trash"), trash).await;
    let from = format!("shared-{}", fixture.key());
    let take = json!({ "action": "move", "from": from, "paths": ["Trip"], "to": "" });
    let (moved, _) = fixture.post(&bea, &fixture.mine("transfer"), take).await;
    assert_eq!([renamed, deleted, moved], [StatusCode::FORBIDDEN; 3]);
    assert!(fixture.file("Ada/Docs/Trip/plan.txt").is_file());
}

#[tokio::test]
async fn an_editor_cannot_open_or_empty_the_trash_of_the_owner() {
    let (fixture, _, bea) = Fixture::two_people("edit").await;
    let path = fixture.shared("trash");
    let (seen, _) = fixture.get(&bea, &path).await;
    let (emptied, _) = fixture.ask(&bea, "DELETE", &path, Body::empty()).await;
    assert_eq!([seen, emptied], [StatusCode::FORBIDDEN; 2]);
}

#[tokio::test]
async fn an_editor_cannot_share_the_files_of_the_owner_with_others() {
    let (fixture, _, bea) = Fixture::two_people("edit").await;
    let body = json!({ "path": "Trip", "everyone": "view" });
    let (status, _) = fixture.post(&bea, &fixture.shared("sharing"), body).await;
    assert_eq!(status, StatusCode::FORBIDDEN);
}

#[tokio::test]
async fn a_viewer_can_make_a_copy_in_my_files() {
    let (fixture, _, bea) = Fixture::two_people("view").await;
    let from = format!("shared-{}", fixture.key());
    let body = json!({ "action": "copy", "from": from, "paths": ["Trip"], "to": "" });
    let (status, _) = fixture.post(&bea, &fixture.mine("transfer"), body).await;
    fixture.settled("Bea").await;
    assert_eq!(status, StatusCode::ACCEPTED);
    assert!(fixture.file("Bea/Trip/plan.txt").is_file());
}

#[tokio::test]
async fn nothing_can_be_added_next_to_the_shared_items() {
    let (fixture, _, bea) = Fixture::two_people("edit").await;
    let (sent, answer) = fixture
        .upload(&bea, "shared", "", "new.txt", "hello", "ask")
        .await;
    let body = json!({ "path": "", "name": "New" });
    let (made, _) = fixture.post(&bea, &fixture.shared("folders"), body).await;
    assert_eq!([sent, made], [StatusCode::FORBIDDEN; 2]);
    assert!(message(&answer).contains("Open one of the shared folders"));
}

#[tokio::test]
async fn an_editor_can_replace_a_shared_file_with_a_new_version() {
    let fixture = Fixture::new();
    let ada = fixture.join("Ada").await;
    let bea = fixture.join("Bea").await;
    fixture.write("Ada/Docs/plan.txt", "old");
    fixture
        .share(&ada, "Docs/plan.txt", json!({ "Bea": "edit" }))
        .await;
    let (asked, _) = fixture
        .upload(&bea, "shared", "", "plan.txt", "new", "ask")
        .await;
    let (second, _) = fixture
        .upload(&bea, "shared", "", "plan.txt", "new", "keep_both")
        .await;
    let (replaced, _) = fixture
        .upload(&bea, "shared", "", "plan.txt", "new", "replace")
        .await;
    assert_eq!([asked, replaced], [StatusCode::CONFLICT, StatusCode::OK]);
    assert_eq!(second, StatusCode::FORBIDDEN);
    assert_eq!(
        fs::read_to_string(fixture.file("Ada/Docs/plan.txt")).unwrap(),
        "new"
    );
    let (_, list) = fixture.get(&bea, &fixture.shared("items?path=")).await;
    assert_eq!(names(&list), ["plan.txt"]);
}

#[tokio::test]
async fn taking_the_right_away_closes_the_folder_at_once() {
    let (fixture, ada, bea) = Fixture::two_people("edit").await;
    fixture.share(&ada, "Docs/Trip", json!({})).await;
    let (status, _) = fixture.get(&bea, &fixture.shared("items?path=Trip")).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn a_renamed_folder_stays_shared_under_its_new_name() {
    let (fixture, ada, bea) = Fixture::two_people("view").await;
    let body = json!({ "path": "Docs/Trip", "name": "Summer" });
    fixture.post(&ada, &fixture.mine("rename"), body).await;
    let (_, text) = fixture
        .get(&bea, &fixture.shared("text?path=Summer/plan.txt"))
        .await;
    assert_eq!(text["text"], json!("the plan"));
}

#[tokio::test]
async fn a_moved_folder_stays_shared() {
    let (fixture, ada, bea) = Fixture::two_people("view").await;
    let body = json!({ "action": "move", "paths": ["Docs/Trip"], "to": "" });
    fixture.post(&ada, &fixture.mine("transfer"), body).await;
    fixture.settled("Ada").await;
    let (_, text) = fixture
        .get(&bea, &fixture.shared("text?path=Trip/plan.txt"))
        .await;
    assert!(fixture.file("Ada/Trip/plan.txt").is_file());
    assert_eq!(text["text"], json!("the plan"));
}

async fn replace_the_shared_folder(action: &str) {
    let (fixture, ada, bea) = Fixture::two_people("view").await;
    fixture.write("Ada/Trip/secret.txt", "only for Ada");
    let body = json!({ "action": action, "paths": ["Trip"], "to": "Docs", "clash": "replace" });
    fixture.post(&ada, &fixture.mine("transfer"), body).await;
    fixture.settled("Ada").await;
    let (_, list) = fixture.get(&bea, &fixture.shared("items?path=")).await;
    assert!(fixture.file("Ada/Docs/Trip/secret.txt").is_file());
    assert_eq!(names(&list), [""; 0]);
}

#[tokio::test]
async fn a_private_item_moved_over_a_shared_one_stays_private() {
    replace_the_shared_folder("move").await;
}

#[tokio::test]
async fn a_private_item_copied_over_a_shared_one_stays_private() {
    replace_the_shared_folder("copy").await;
}

#[tokio::test]
async fn new_items_do_not_take_over_a_share_of_something_that_is_gone() {
    let (fixture, ada, bea) = Fixture::two_people("view").await;
    fs::remove_dir_all(fixture.file("Ada/Docs/Trip")).unwrap();
    let body = json!({ "path": "Docs", "name": "Trip" });
    fixture.post(&ada, &fixture.mine("folders"), body).await;
    let (_, list) = fixture.get(&bea, &fixture.shared("items?path=")).await;
    assert!(fixture.file("Ada/Docs/Trip").is_dir());
    assert_eq!(names(&list), [""; 0]);
}

#[tokio::test]
async fn an_upload_does_not_take_over_a_share_of_a_file_that_is_gone() {
    let fixture = Fixture::new();
    let ada = fixture.join("Ada").await;
    let bea = fixture.join("Bea").await;
    fixture.write("Ada/plan.txt", "old");
    fixture
        .share(&ada, "plan.txt", json!({ "Bea": "view" }))
        .await;
    fs::remove_file(fixture.file("Ada/plan.txt")).unwrap();
    fixture
        .upload(&ada, "mine", "", "plan.txt", "private", "ask")
        .await;
    let (_, list) = fixture.get(&bea, &fixture.shared("items?path=")).await;
    assert!(fixture.file("Ada/plan.txt").is_file());
    assert_eq!(names(&list), [""; 0]);
}

#[tokio::test]
async fn a_folder_renamed_to_its_own_name_stays_shared() {
    let (fixture, ada, bea) = Fixture::two_people("view").await;
    let body = json!({ "path": "Docs/Trip", "name": "Trip" });
    fixture.post(&ada, &fixture.mine("rename"), body).await;
    let (_, list) = fixture.get(&bea, &fixture.shared("items?path=")).await;
    assert_eq!(names(&list), ["Trip"]);
}

#[tokio::test]
async fn a_deleted_folder_is_not_shared_any_more_even_when_it_comes_back() {
    let (fixture, ada, bea) = Fixture::two_people("view").await;
    let body = json!({ "paths": ["Docs/Trip"] });
    fixture.post(&ada, &fixture.mine("trash"), body).await;
    let (_, trash) = fixture.get(&ada, &fixture.mine("trash")).await;
    let body = json!({ "ids": [trash[0]["id"]] });
    fixture.post(&ada, &fixture.mine("restore"), body).await;
    let (_, list) = fixture.get(&bea, &fixture.shared("items?path=")).await;
    assert!(fixture.file("Ada/Docs/Trip").is_dir());
    assert_eq!(names(&list), [""; 0]);
}

#[tokio::test]
async fn the_share_window_lists_the_other_people() {
    let (fixture, ada, _) = Fixture::two_people("edit").await;
    let (_, view) = fixture
        .get(&ada, &fixture.mine("sharing?path=Docs/Trip"))
        .await;
    assert_eq!(
        view,
        json!({ "everyone": null, "people": { "Bea": "edit" }, "names": ["Bea"], "mixed": false })
    );
}

#[tokio::test]
async fn a_name_without_an_account_cannot_be_chosen() {
    let (fixture, ada, _) = Fixture::two_people("edit").await;
    let (status, _) = fixture
        .share(&ada, "Docs/Trip", json!({ "Nobody": "view" }))
        .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
}

#[tokio::test]
async fn an_item_that_is_not_there_cannot_be_shared() {
    let (fixture, ada, _) = Fixture::two_people("edit").await;
    for path in ["Nothing", "", "../Bea"] {
        let (status, _) = fixture.share(&ada, path, json!({ "Bea": "view" })).await;
        assert!(status.is_client_error(), "{path} answered {status}");
    }
}

#[tokio::test]
async fn a_removed_owner_shares_nothing_any_more() {
    let (fixture, _, bea) = Fixture::two_people("view").await;
    let people = fixture.state.catalog().people();
    people.remove(&VaultKey::of("Ada")).unwrap();
    let (_, list) = fixture.get(&bea, &fixture.shared("items?path=")).await;
    assert_eq!(names(&list), [""; 0]);
}

#[tokio::test]
async fn search_under_shared_finds_shared_files_only() {
    let (fixture, _, bea) = Fixture::two_people("view").await;
    let path = fixture.shared("search?path=&query=p");
    let (_, found) = fixture.get(&bea, &path).await;
    let text = found.as_str().unwrap();
    assert!(text.contains("plan.txt"));
    assert!(!text.contains("private.txt"));
}

#[tokio::test]
async fn recent_shows_own_and_shared_files_of_one_drive() {
    let (fixture, _, bea) = Fixture::two_people("view").await;
    fixture.write("Bea/notes.txt", "mine");
    let second = fixture.second.path().join("Vaults/Bea/song.txt");
    fs::write(second, "la").unwrap();
    let path = format!("/api/recent?drive={}", fixture.key());
    let (_, files) = fixture.get(&bea, &path).await;
    let files = files.as_array().unwrap();
    let mut found: Vec<(&str, &str)> = files
        .iter()
        .map(|file| (file["place"].as_str(), file["item"]["name"].as_str()))
        .map(|(place, name)| (place.unwrap(), name.unwrap()))
        .collect();
    found.sort_unstable();
    assert_eq!(found, [("My files", "notes.txt"), ("Shared", "plan.txt")]);
}

#[tokio::test]
async fn a_file_over_the_limit_is_refused_before_any_byte_is_kept() {
    let fixture = Fixture::with_file_limit(4);
    let ada = fixture.join("Ada").await;
    let (small, _) = fixture
        .upload(&ada, "mine", "", "small.txt", "1234", "ask")
        .await;
    let (large, answer) = fixture
        .upload(&ada, "mine", "", "large.txt", "12345", "ask")
        .await;
    assert_eq!(
        [small, large],
        [StatusCode::OK, StatusCode::PAYLOAD_TOO_LARGE]
    );
    assert!(message(&answer).contains("The largest file allowed here is 4 bytes"));
    assert_eq!(fs::read_dir(fixture.file("Ada")).unwrap().count(), 1);
}

#[tokio::test]
async fn on_a_read_only_drive_nobody_can_change_anything() {
    let fixture = Fixture::with(PeopleLimits::default(), DriveAccess::ReadOnly);
    let ada = fixture.join("Ada").await;
    let (_, drives) = fixture.get(&ada, "/api/drives").await;
    let (status, _) = fixture
        .upload(&ada, "mine", "", "a.txt", "1234", "ask")
        .await;
    let (_, folder) = fixture.get(&ada, &fixture.mine("items?path=")).await;
    assert_eq!(drives[0]["writable"], json!(false));
    assert_eq!(folder["read_only"], json!(true));
    assert_eq!(status, StatusCode::FORBIDDEN);
}

#[tokio::test]
async fn a_drive_that_is_closed_for_people_disappears() {
    let (fixture, _, bea) = Fixture::two_people("view").await;
    let other = Path::new("/nothing");
    let path = format!("/api/drives/mine-{}/items?path=", DriveKey::of(other));
    let (status, _) = fixture.get(&bea, &path).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
}

async fn moved_out_by_the_editor() -> (Fixture, String, String) {
    let (fixture, ada, bea) = Fixture::two_people("edit").await;
    let body = json!({
        "action": "move",
        "from": format!("shared-{}", fixture.key()),
        "paths": ["Trip/plan.txt"],
        "to": ""
    });
    let (status, _) = fixture.post(&bea, &fixture.mine("transfer"), body).await;
    assert_eq!(status, StatusCode::ACCEPTED);
    fixture.settled("Bea").await;
    (fixture, ada, bea)
}

#[tokio::test]
async fn what_an_editor_moves_out_stays_in_the_trash_of_the_owner() {
    let (fixture, ada, _) = moved_out_by_the_editor().await;
    let (_, trash) = fixture.get(&ada, &fixture.mine("trash")).await;
    assert_eq!(trash[0]["path"], "Docs/Trip/plan.txt");
}

#[tokio::test]
async fn what_an_editor_moves_out_arrives_in_my_files() {
    let (fixture, _, _) = moved_out_by_the_editor().await;
    let text = fs::read_to_string(fixture.file("Bea/plan.txt")).unwrap();
    assert_eq!(text, "the plan");
}

#[tokio::test]
async fn two_items_with_one_name_never_write_over_each_other() {
    let (fixture, _, bea) = Fixture::two_people("edit").await;
    fixture.write("Ada/Docs/Trip/a/x.txt", "first");
    fixture.write("Ada/Docs/Trip/b/x.txt", "second");
    fixture.write("Ada/Docs/Trip/c/other.txt", "other");
    let body =
        json!({ "action": "move", "paths": ["Trip/a/x.txt", "Trip/b/x.txt"], "to": "Trip/c" });
    let (status, _) = fixture.post(&bea, &fixture.shared("transfer"), body).await;
    assert_eq!(status, StatusCode::CONFLICT);
}

async fn asked_for(name: &str) -> (StatusCode, Value) {
    let (fixture, _, bea) = Fixture::two_people("edit").await;
    let body = json!({ "path": "", "name": name, "size": 1, "sha256": "0".repeat(64) });
    let path = fixture.shared("uploads/check");
    fixture.post(&bea, &path, body).await
}

#[tokio::test]
async fn an_editor_cannot_find_out_which_private_files_exist() {
    let there = asked_for("Trip/../private.txt").await;
    let missing = asked_for("Trip/../nothing.txt").await;
    assert_eq!(there, missing);
}

#[tokio::test]
async fn a_folder_deleted_with_an_item_inside_it_is_not_shared_any_more() {
    let (fixture, ada, bea) = Fixture::two_people("view").await;
    let body = json!({ "paths": ["Docs/Trip", "Docs/Trip/plan.txt"] });
    fixture.post(&ada, &fixture.mine("trash"), body).await;
    fixture.write("Ada/Docs/Trip/secret.txt", "only for Ada");
    let (status, _) = fixture.get(&bea, &fixture.shared("items?path=Trip")).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn an_item_that_comes_back_does_not_take_over_an_old_share() {
    let (fixture, ada, bea) = Fixture::two_people("view").await;
    let trash = fixture.mine("trash");
    let private = json!({ "paths": ["Docs/private.txt"] });
    fixture.post(&ada, &trash, private).await;
    fixture.write("Ada/Docs/private.txt", "for Bea");
    let chosen = json!({ "Bea": "view" });
    fixture.share(&ada, "Docs/private.txt", chosen).await;
    fs::remove_file(fixture.file("Ada/Docs/private.txt")).unwrap();
    let (_, records) = fixture.get(&ada, &trash).await;
    let body = json!({ "ids": [records[0]["id"]] });
    let (status, _) = fixture.post(&ada, &fixture.mine("restore"), body).await;
    assert_eq!(status, StatusCode::OK);
    let (_, shared) = fixture.get(&bea, &fixture.shared("items")).await;
    assert_eq!(names(&shared), ["Trip"]);
}

#[tokio::test]
async fn a_copy_of_a_file_over_the_limit_is_refused() {
    let fixture = Fixture::with_file_limit(10);
    let ada = fixture.join("Ada").await;
    fixture.write("Ada/big.txt", "more than ten bytes");
    fs::create_dir(fixture.file("Ada/Docs")).unwrap();
    let body = json!({ "action": "copy", "paths": ["big.txt"], "to": "Docs" });
    let (status, _) = fixture.post(&ada, &fixture.mine("transfer"), body).await;
    assert_eq!(status, StatusCode::PAYLOAD_TOO_LARGE);
}

#[tokio::test]
async fn a_vaults_folder_that_is_gone_ends_all_shares_on_its_drive() {
    let (fixture, _, _) = Fixture::two_people("view").await;
    let catalog = fixture.state.catalog();
    let keeper = ShareKeeper::new(
        catalog.people(),
        vec![(fixture.key(), fixture.drive.path().to_path_buf())],
    );
    keeper.gone(&fixture.file("")).unwrap();
    assert!(catalog.people().shares().book().shares.is_empty());
}

#[tokio::test]
async fn the_clean_up_of_the_trash_removes_old_unfinished_uploads() {
    let fixture = Fixture::new();
    let ada = fixture.join("Ada").await;
    let part = "Ada/Docs/.0123456789abcdef0123456789abcdef.wharf-upload";
    fixture.write(part, "half");
    let old = std::time::SystemTime::now() - Duration::from_secs(200_000);
    let file = fs::File::options()
        .write(true)
        .open(fixture.file(part))
        .unwrap();
    file.set_modified(old).unwrap();
    let path = fixture.mine("trash");
    let (status, _) = fixture.ask(&ada, "DELETE", &path, Body::empty()).await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    assert!(!fixture.file(part).exists());
}

async fn share_many(fixture: &Fixture, person: &str, body: Value) -> (StatusCode, Value) {
    fixture
        .post(person, &fixture.mine("sharing/many"), body)
        .await
}

async fn look(fixture: &Fixture, person: &str, paths: Value) -> (StatusCode, Value) {
    let body = json!({ "paths": paths });
    fixture
        .post(person, &fixture.mine("sharing/look"), body)
        .await
}

async fn ada_with_three_files() -> (Fixture, String, String) {
    let fixture = Fixture::new();
    let ada = fixture.join("Ada").await;
    let bea = fixture.join("Bea").await;
    fixture.write("Ada/Docs/a.txt", "a");
    fixture.write("Ada/Docs/b.txt", "b");
    fixture.write("Ada/Docs/c.txt", "c");
    (fixture, ada, bea)
}

#[tokio::test]
async fn many_items_are_shared_at_once() {
    let (fixture, ada, bea) = ada_with_three_files().await;
    let body = json!({ "paths": ["Docs/a.txt", "Docs/b.txt"], "people": { "Bea": "view" } });
    let (status, _) = share_many(&fixture, &ada, body).await;
    let (_, list) = fixture.get(&bea, &fixture.shared("items?path=")).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(names(&list), ["a.txt", "b.txt"]);
}

#[tokio::test]
async fn sharing_many_items_answers_with_their_common_setting() {
    let (fixture, ada, _) = ada_with_three_files().await;
    let body = json!({ "paths": ["Docs/a.txt", "Docs/b.txt"], "everyone": "edit" });
    let (_, view) = share_many(&fixture, &ada, body).await;
    assert_eq!(
        view,
        json!({ "everyone": "edit", "people": {}, "names": ["Bea"], "mixed": false })
    );
}

#[tokio::test]
async fn items_shared_the_same_way_look_the_same() {
    let (fixture, ada, _) = ada_with_three_files().await;
    let body = json!({ "paths": ["Docs/a.txt", "Docs/b.txt"], "people": { "Bea": "edit" } });
    share_many(&fixture, &ada, body).await;
    let (_, view) = look(&fixture, &ada, json!(["Docs/a.txt", "Docs/b.txt"])).await;
    assert_eq!(view["people"], json!({ "Bea": "edit" }));
    assert_eq!(view["mixed"], json!(false));
}

#[tokio::test]
async fn items_shared_in_different_ways_are_marked_mixed() {
    let (fixture, ada, _) = ada_with_three_files().await;
    fixture
        .share(&ada, "Docs/a.txt", json!({ "Bea": "view" }))
        .await;
    let (status, view) = look(&fixture, &ada, json!(["Docs/a.txt", "Docs/b.txt"])).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(
        view,
        json!({ "everyone": null, "people": {}, "names": ["Bea"], "mixed": true })
    );
}

#[tokio::test]
async fn one_missing_item_shares_nothing() {
    let (fixture, ada, bea) = ada_with_three_files().await;
    let body = json!({ "paths": ["Docs/a.txt", "Docs/gone.txt"], "people": { "Bea": "view" } });
    let (status, _) = share_many(&fixture, &ada, body).await;
    let (_, list) = fixture.get(&bea, &fixture.shared("items?path=")).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    assert_eq!(names(&list), [""; 0]);
}

#[tokio::test]
async fn one_bad_path_shares_nothing() {
    let (fixture, ada, bea) = ada_with_three_files().await;
    let body = json!({ "paths": ["Docs/a.txt", "../Bea"], "people": { "Bea": "view" } });
    let (status, _) = share_many(&fixture, &ada, body).await;
    let (_, list) = fixture.get(&bea, &fixture.shared("items?path=")).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_eq!(names(&list), [""; 0]);
}

#[tokio::test]
async fn a_name_without_an_account_shares_nothing_of_many() {
    let (fixture, ada, bea) = ada_with_three_files().await;
    let body = json!({ "paths": ["Docs/a.txt", "Docs/b.txt"], "people": { "Nobody": "view" } });
    let (status, _) = share_many(&fixture, &ada, body).await;
    let (_, list) = fixture.get(&bea, &fixture.shared("items?path=")).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_eq!(names(&list), [""; 0]);
}

#[tokio::test]
async fn sharing_no_items_is_refused() {
    let (fixture, ada, _) = ada_with_three_files().await;
    let (status, _) = share_many(&fixture, &ada, json!({ "paths": [] })).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
}

#[tokio::test]
async fn sharing_too_many_items_is_refused() {
    let (fixture, ada, _) = ada_with_three_files().await;
    let paths: Vec<String> = (0..10_001)
        .map(|index| format!("Docs/{index}.txt"))
        .collect();
    let (status, _) = share_many(&fixture, &ada, json!({ "paths": paths })).await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
}

#[tokio::test]
async fn the_same_item_twice_is_shared_once() {
    let (fixture, ada, bea) = ada_with_three_files().await;
    let body = json!({ "paths": ["Docs/a.txt", "Docs/a.txt"], "people": { "Bea": "view" } });
    share_many(&fixture, &ada, body).await;
    let (_, list) = fixture.get(&bea, &fixture.shared("items?path=")).await;
    assert_eq!(names(&list), ["a.txt"]);
}

#[tokio::test]
async fn items_shared_with_me_cannot_be_shared_again() {
    let (fixture, _, bea) = Fixture::two_people("edit").await;
    let path = format!("/api/drives/shared-{}/sharing/many", fixture.key());
    let body = json!({ "paths": ["Trip"], "people": { "Ada": "view" } });
    let (status, _) = fixture.post(&bea, &path, body).await;
    assert_ne!(status, StatusCode::OK);
}

#[tokio::test]
async fn sharing_many_from_another_site_is_refused() {
    let (fixture, ada, _) = ada_with_three_files().await;
    let body = json!({ "paths": ["Docs/a.txt"], "everyone": "view" });
    let mut request = Request::post(fixture.mine("sharing/many"))
        .header("host", "localhost:8080")
        .header("origin", "https://other.example")
        .header("content-type", "application/json")
        .header(HEADER, ada.as_str())
        .body(Body::from(body.to_string()))
        .unwrap();
    let peer: SocketAddr = PHONE.parse().unwrap();
    request.extensions_mut().insert(ConnectInfo(peer));
    let answer = fixture.web.clone().oneshot(request).await.unwrap();
    assert_eq!(answer.status(), StatusCode::FORBIDDEN);
}
