pub struct CrossNames;

impl CrossNames {
    const SEPARATOR: char = '/';

    pub fn last_part(path: &str) -> &str {
        path.trim_end_matches(Self::SEPARATOR)
            .rsplit(Self::SEPARATOR)
            .next()
            .unwrap_or(path)
    }

    pub fn join(folder: &str, name: &str) -> String {
        match [folder.trim_matches(Self::SEPARATOR), name] {
            ["", only] | [only, ""] => only.to_string(),
            [folder, name] => format!("{folder}{}{name}", Self::SEPARATOR),
        }
    }

    pub fn title(paths: &[String], place: &str) -> String {
        match paths {
            [one] => format!("Copy {} to {place}", Self::last_part(one)),
            _ => format!("Copy {} items to {place}", paths.len()),
        }
    }
}
