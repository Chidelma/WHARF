pub struct InnerPath;

impl InnerPath {
    const SEPARATORS: [char; 2] = ['/', '\\'];
    const HERE: [&'static str; 2] = ["", "."];
    const UP: &'static str = "..";

    pub fn clean(name: &str) -> Option<String> {
        let parts: Vec<&str> = name
            .split(Self::SEPARATORS)
            .filter(|part| !Self::HERE.contains(part))
            .collect();
        Self::safe(&parts).then(|| parts.join("/"))
    }

    pub fn parent_and_name(path: &str) -> (&str, &str) {
        path.rsplit_once('/').unwrap_or(("", path))
    }

    fn safe(parts: &[&str]) -> bool {
        !parts.is_empty() && !parts.iter().any(|part| Self::bad(part))
    }

    fn bad(part: &str) -> bool {
        part == Self::UP || part.contains('\0')
    }
}
