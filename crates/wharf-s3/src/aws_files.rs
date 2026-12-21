use std::collections::BTreeSet;
use std::env;
use std::fs;
use std::path::{Path, PathBuf};

use aws_runtime::env_config::file::{Builder, EnvConfigFileKind, EnvConfigFiles};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AwsFiles {
    pub credentials: PathBuf,
    pub config: PathBuf,
}

impl AwsFiles {
    const CREDENTIALS_VARIABLE: &'static str = "AWS_SHARED_CREDENTIALS_FILE";
    const CONFIG_VARIABLE: &'static str = "AWS_CONFIG_FILE";
    const FOLDER: &'static str = ".aws";
    const CREDENTIALS_NAME: &'static str = "credentials";
    const CONFIG_NAME: &'static str = "config";
    const PROFILE_WORD: &'static str = "profile ";
    const DEFAULT_PROFILE: &'static str = "default";
    const NO_CONTENTS: &'static str = "";
    const EQUALS: char = '=';

    pub fn usual() -> Self {
        let folder = dirs::home_dir().unwrap_or_default().join(Self::FOLDER);
        Self {
            credentials: Self::chosen(
                Self::CREDENTIALS_VARIABLE,
                folder.join(Self::CREDENTIALS_NAME),
            ),
            config: Self::chosen(Self::CONFIG_VARIABLE, folder.join(Self::CONFIG_NAME)),
        }
    }

    pub fn in_folder(folder: &Path) -> Self {
        Self {
            credentials: folder.join(Self::CREDENTIALS_NAME),
            config: folder.join(Self::CONFIG_NAME),
        }
    }

    pub fn profile_names(&self) -> Vec<String> {
        let from_credentials = Self::sections(&self.credentials);
        let from_config = Self::sections(&self.config)
            .into_iter()
            .filter_map(Self::config_profile);
        let names: BTreeSet<String> = from_credentials.into_iter().chain(from_config).collect();
        names.into_iter().collect()
    }

    pub fn setting(&self, profile: &str, key: &str) -> Option<String> {
        let text = fs::read_to_string(&self.config).unwrap_or_default();
        Self::section_lines(&text, profile)
            .into_iter()
            .find_map(|line| Self::value_of(line, key))
    }

    fn section_lines<'a>(text: &'a str, profile: &str) -> Vec<&'a str> {
        text.lines()
            .skip_while(|line| !Self::is_header_of(line, profile))
            .skip(1)
            .take_while(|line| Self::section_of(line).is_none())
            .collect()
    }

    fn is_header_of(line: &str, profile: &str) -> bool {
        Self::section_of(line).and_then(Self::config_profile) == Some(profile.to_string())
    }

    fn value_of(line: &str, key: &str) -> Option<String> {
        let (name, value) = line.split_once(Self::EQUALS)?;
        Self::kept_value(name.trim_end(), key, value.trim())
    }

    fn kept_value(name: &str, key: &str, value: &str) -> Option<String> {
        (name == key && !value.is_empty()).then(|| value.to_string())
    }

    pub fn has_profile(&self, name: &str) -> bool {
        self.profile_names().contains(&name.to_string())
    }

    pub fn profile_files(&self) -> EnvConfigFiles {
        let builder = EnvConfigFiles::builder();
        let builder =
            Self::with_existing(builder, EnvConfigFileKind::Credentials, &self.credentials);
        Self::with_existing(builder, EnvConfigFileKind::Config, &self.config).build()
    }

    fn with_existing(builder: Builder, kind: EnvConfigFileKind, path: &Path) -> Builder {
        match path.is_file() {
            true => builder.with_file(kind, path),
            false => builder.with_contents(kind, Self::NO_CONTENTS),
        }
    }

    fn chosen(variable: &str, usual: PathBuf) -> PathBuf {
        env::var_os(variable).map(PathBuf::from).unwrap_or(usual)
    }

    fn sections(path: &Path) -> Vec<String> {
        fs::read_to_string(path)
            .unwrap_or_default()
            .lines()
            .filter_map(Self::section_of)
            .collect()
    }

    fn section_of(line: &str) -> Option<String> {
        let inside = line.trim().strip_prefix('[')?.strip_suffix(']')?;
        Some(inside.trim().to_string())
    }

    fn config_profile(section: String) -> Option<String> {
        let named = section
            .strip_prefix(Self::PROFILE_WORD)
            .map(|name| name.trim().to_string());
        named.or_else(|| Self::default_only(section))
    }

    fn default_only(section: String) -> Option<String> {
        (section == Self::DEFAULT_PROFILE).then_some(section)
    }
}
