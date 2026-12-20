use std::net::IpAddr;
use std::path::PathBuf;

use crate::{AccountError, App, AppBook, AppKey, AppName, Group, GroupName, GroupRule, KeptBook};

#[derive(Default)]
pub struct AppStore {
    kept: KeptBook<AppBook>,
}

impl AppStore {
    pub fn open(path: PathBuf) -> std::io::Result<Self> {
        Ok(Self {
            kept: KeptBook::open(path)?,
        })
    }

    pub fn book(&self) -> AppBook {
        self.kept.book()
    }

    pub fn admits(&self, app: &App, address: IpAddr, port: u16) -> bool {
        self.kept.book().admits(app, address, port)
    }

    pub fn with_key(&self, access_key: &str) -> Option<App> {
        self.kept.book().with_key(access_key).cloned()
    }

    pub fn add(
        &self,
        name: &str,
        drive: PathBuf,
        groups: &[String],
        prepare: &dyn Fn(&str) -> Result<(), AccountError>,
    ) -> Result<App, AccountError> {
        let mut app = App {
            name: AppName::check(name)?,
            drive,
            access_key: AppKey::access(),
            secret_key: AppKey::secret(),
            file_bytes: None,
            space_bytes: None,
            groups: Vec::new(),
        };
        self.kept.change(|book| {
            Self::check_free(book, &app.name)?;
            app.groups = book.known_groups(groups)?;
            prepare(&app.name)?;
            book.apps.push(app.clone());
            Ok(())
        })?;
        Ok(app)
    }

    pub fn renew_key(&self, name: &str) -> Result<App, AccountError> {
        let (access_key, secret_key) = (AppKey::access(), AppKey::secret());
        self.kept.change(|book| {
            book.change(name, &|app| {
                app.access_key.clone_from(&access_key);
                app.secret_key.clone_from(&secret_key);
            })
        })?;
        self.with_key(&access_key).ok_or(AccountError::NoSuchApp)
    }

    pub fn set_limits(
        &self,
        name: &str,
        file_bytes: Option<u64>,
        space_bytes: Option<u64>,
    ) -> Result<(), AccountError> {
        self.kept.change(|book| {
            book.change(name, &|app| {
                app.file_bytes = file_bytes;
                app.space_bytes = space_bytes;
            })
        })
    }

    pub fn set_groups(&self, name: &str, groups: &[String]) -> Result<(), AccountError> {
        self.kept.change(|book| {
            let groups = book.known_groups(groups)?;
            book.change(name, &|app| app.groups.clone_from(&groups))
        })
    }

    pub fn save_group(&self, name: &str, rules: Vec<GroupRule>) -> Result<(), AccountError> {
        let name = GroupName::check(name)?;
        self.kept.change(|book| {
            book.groups.retain(|group| group.name != name);
            book.groups.push(Group { name, rules });
            book.groups.sort_by(|one, other| one.name.cmp(&other.name));
            Ok(())
        })
    }

    pub fn remove_group(&self, name: &str) -> Result<(), AccountError> {
        self.kept.change(|book| {
            book.known_groups(&[name.to_string()])?;
            Self::check_unused(name, &book.users_of(name))?;
            book.groups.retain(|group| group.name != name);
            Ok(())
        })
    }

    pub fn remove(&self, name: &str) -> Result<(), AccountError> {
        self.kept.change(|book| {
            book.change(name, &|_| ())?;
            book.apps.retain(|app| app.name != name);
            Ok(())
        })
    }

    fn check_unused(group: &str, apps: &[String]) -> Result<(), AccountError> {
        match apps.is_empty() {
            true => Ok(()),
            false => Err(AccountError::GroupInUse {
                group: group.to_string(),
                apps: apps.join(", "),
            }),
        }
    }

    fn check_free(book: &AppBook, name: &str) -> Result<(), AccountError> {
        match book.app(name) {
            Some(_) => Err(AccountError::NameTaken),
            None => Ok(()),
        }
    }
}
