use crate::{ItemKind, ItemView, SearchQuery};

pub struct SearchFilter {
    words: Vec<String>,
    kind: Option<ItemKind>,
    extensions: Vec<String>,
    after: u64,
    min_bytes: u64,
    max_bytes: u64,
}

impl SearchFilter {
    const FOLDER: &'static str = "folder";
    const FILE: &'static str = "file";
    const LIST_SEPARATOR: char = ',';
    const MOST_QUERY_BYTES: usize = 255;

    pub fn of(query: &SearchQuery) -> Self {
        Self {
            words: Self::words_of(&query.query),
            kind: Self::kind_of(&query.kind),
            extensions: Self::extensions_of(&query.extensions),
            after: query.after,
            min_bytes: query.min_bytes,
            max_bytes: query.max_bytes,
        }
    }

    pub fn is_empty(&self) -> bool {
        self.words.is_empty()
    }

    pub fn matches(&self, item: &ItemView) -> bool {
        self.name_fits(&item.name)
            && self.kind_fits(item.kind)
            && self.extension_fits(item)
            && self.date_fits(item.modified_seconds)
            && self.size_fits(item)
    }

    fn words_of(query: &str) -> Vec<String> {
        let limited: String = query.chars().take(Self::MOST_QUERY_BYTES).collect();
        limited
            .to_lowercase()
            .split_whitespace()
            .map(String::from)
            .collect()
    }

    fn kind_of(kind: &str) -> Option<ItemKind> {
        match kind {
            Self::FOLDER => Some(ItemKind::Folder),
            Self::FILE => Some(ItemKind::File),
            _ => None,
        }
    }

    fn extensions_of(list: &str) -> Vec<String> {
        list.split(Self::LIST_SEPARATOR)
            .map(|extension| extension.trim().to_lowercase())
            .filter(|extension| !extension.is_empty())
            .collect()
    }

    fn name_fits(&self, name: &str) -> bool {
        let lower = name.to_lowercase();
        self.words.iter().all(|word| lower.contains(word.as_str()))
    }

    fn kind_fits(&self, kind: ItemKind) -> bool {
        self.kind.is_none_or(|wanted| wanted == kind)
    }

    fn extension_fits(&self, item: &ItemView) -> bool {
        self.extensions.is_empty()
            || (item.kind == ItemKind::File
                && self.extensions.contains(&Self::extension(&item.name)))
    }

    fn extension(name: &str) -> String {
        name.rsplit_once('.')
            .filter(|(stem, _)| !stem.is_empty())
            .map(|(_, extension)| extension.to_lowercase())
            .unwrap_or_default()
    }

    fn date_fits(&self, modified: Option<u64>) -> bool {
        self.after == 0 || modified.is_some_and(|seconds| seconds >= self.after)
    }

    fn size_fits(&self, item: &ItemView) -> bool {
        let size = item.size_bytes;
        let sized = item.kind == ItemKind::File;
        (self.min_bytes == 0 || (sized && size >= self.min_bytes))
            && (self.max_bytes == 0 || (sized && size <= self.max_bytes))
    }
}
