use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, MutexGuard};

use crate::{
    BrowseError, BucketName, ConnectedBucket, PeoplePlaces, PeopleSource, ServerConfig,
    ServerError, SharedDrive,
};

pub struct ConfigFile;

impl ConfigFile {
    const FOLDER: &'static str = "Sluice";
    const NAME: &'static str = "server.json";

    pub fn usual_path() -> PathBuf {
        dirs::config_dir()
            .unwrap_or_default()
            .join(Self::FOLDER)
            .join(Self::NAME)
    }

    pub fn load(path: &Path) -> Result<ServerConfig, ServerError> {
        let text = Self::text_of(path)?;
        let config = Self::parse(path, &text)?;
        config
            .shared_drives
            .iter()
            .try_for_each(|drive| BucketName::check(&drive.bucket))?;
        config
            .people_from
            .as_ref()
            .map_or(Ok(()), PeopleSource::check)?;
        Ok(config)
    }

    pub fn save_buckets(path: &Path, buckets: &[ConnectedBucket]) -> Result<(), BrowseError> {
        Self::change(path, |config| config.connected_buckets = buckets.to_vec())
    }

    pub fn save_vaults(path: &Path, places: &PeoplePlaces) -> Result<(), BrowseError> {
        Self::change(path, |config| {
            config.vaults_folder.clone_from(&places.vaults);
            config.shared_folder.clone_from(&places.shared);
        })
    }

    pub fn change_drives(
        path: &Path,
        change: &dyn Fn(&mut Vec<SharedDrive>),
    ) -> Result<(), BrowseError> {
        Self::change(path, |config| change(&mut config.shared_drives))
    }

    fn change(path: &Path, change: impl FnOnce(&mut ServerConfig)) -> Result<(), BrowseError> {
        let _turn = Self::turn();
        let mut config = Self::load(path).map_err(Self::not_saved)?;
        change(&mut config);
        let text = serde_json::to_string_pretty(&config).map_err(Self::not_saved)?;
        Self::write_whole(path, &text).map_err(Self::not_saved)
    }

    fn turn() -> MutexGuard<'static, ()> {
        static TURN: Mutex<()> = Mutex::new(());
        TURN.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
    }

    fn not_saved(error: impl std::fmt::Display) -> BrowseError {
        BrowseError::BadSetting(format!("the settings file cannot be saved: {error}"))
    }

    fn write_whole(path: &Path, text: &str) -> std::io::Result<()> {
        let folder = path.parent().unwrap_or(Path::new("."));
        fs::create_dir_all(folder)?;
        let work = folder.join(format!(".{}.{}", Self::NAME, uuid::Uuid::new_v4().simple()));
        fs::write(&work, text)?;
        fs::rename(&work, path)
    }

    fn text_of(path: &Path) -> Result<Option<String>, ServerError> {
        match fs::read_to_string(path) {
            Ok(text) => Ok(Some(text)),
            Err(error) if error.kind() == ErrorKind::NotFound => Ok(None),
            Err(source) => Err(ServerError::ConfigRead {
                path: path.to_path_buf(),
                source,
            }),
        }
    }

    fn parse(path: &Path, text: &Option<String>) -> Result<ServerConfig, ServerError> {
        text.as_deref()
            .map(serde_json::from_str::<ServerConfig>)
            .unwrap_or_else(|| Ok(ServerConfig::default()))
            .map_err(|error| ServerError::ConfigFormat {
                path: path.to_path_buf(),
                message: error.to_string(),
            })
    }
}
