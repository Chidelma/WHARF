use std::path::PathBuf;

use crate::{
    AccountError, AddressRange, App, AppBook, AppKey, AppName, AppPass, KeptBook, KeyLimit,
    LimitedKey,
};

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

    pub fn with_key(&self, access_key: &str) -> Option<App> {
        self.kept.book().with_key(access_key).cloned()
    }

    pub fn pass_for(&self, access_key: &str) -> Option<AppPass> {
        self.kept.book().pass_for(access_key)
    }

    pub fn add(
        &self,
        name: &str,
        drive: PathBuf,
        allow: Vec<AddressRange>,
        prepare: &dyn Fn(&str) -> Result<(), AccountError>,
    ) -> Result<App, AccountError> {
        let app = App {
            name: AppName::check(name)?,
            drive,
            access_key: AppKey::access(),
            secret_key: AppKey::secret(),
            file_bytes: None,
            space_bytes: None,
            allow,
            keys: Vec::new(),
        };
        self.kept.change(|book| {
            Self::check_free(book, &app.name)?;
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

    pub fn set_allow(&self, name: &str, allow: Vec<AddressRange>) -> Result<(), AccountError> {
        self.kept
            .change(|book| book.change(name, &|app| app.allow.clone_from(&allow)))
    }

    pub fn add_key(
        &self,
        name: &str,
        key_name: &str,
        limit: KeyLimit,
    ) -> Result<LimitedKey, AccountError> {
        limit.check()?;
        let key = LimitedKey {
            name: AppName::check(key_name)?,
            access_key: AppKey::access(),
            secret_key: AppKey::secret(),
            limit,
        };
        self.kept.change(|book| {
            let app = book.app(name).ok_or(AccountError::NoSuchApp)?;
            Self::check_key_free(app, &key.name)?;
            book.change(name, &|app| app.keys.push(key.clone()))
        })?;
        Ok(key)
    }

    pub fn remove_key(&self, name: &str, key_name: &str) -> Result<(), AccountError> {
        self.kept.change(|book| {
            let app = book.app(name).ok_or(AccountError::NoSuchApp)?;
            app.limited_key(key_name).ok_or(AccountError::NoSuchKey)?;
            book.change(name, &|app| app.keys.retain(|key| key.name != key_name))
        })
    }

    pub fn remove(&self, name: &str) -> Result<(), AccountError> {
        self.kept.change(|book| {
            book.change(name, &|_| ())?;
            book.apps.retain(|app| app.name != name);
            Ok(())
        })
    }

    fn check_key_free(app: &App, key_name: &str) -> Result<(), AccountError> {
        let taken = app.name == key_name || app.limited_key(key_name).is_some();
        match taken {
            true => Err(AccountError::NameTaken),
            false => Ok(()),
        }
    }

    fn check_free(book: &AppBook, name: &str) -> Result<(), AccountError> {
        match book.app(name) {
            Some(_) => Err(AccountError::NameTaken),
            None => Ok(()),
        }
    }
}
