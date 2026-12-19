use std::ops::Range;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ByteRange {
    pub part: Range<u64>,
    pub size: u64,
    pub asked: bool,
}

impl ByteRange {
    const UNIT: &'static str = "bytes=";

    pub fn of(header: Option<&str>, size: u64) -> Self {
        let part = header.and_then(|text| Self::parse(text, size));
        Self {
            asked: part.is_some(),
            part: part.unwrap_or(0..size),
            size,
        }
    }

    pub fn length(&self) -> u64 {
        self.part.end - self.part.start
    }

    pub fn content_range(&self) -> Option<String> {
        let last = self.part.end.saturating_sub(1);
        self.asked
            .then(|| format!("bytes {}-{last}/{}", self.part.start, self.size))
    }

    fn parse(text: &str, size: u64) -> Option<Range<u64>> {
        let (first, last) = text.strip_prefix(Self::UNIT)?.split_once('-')?;
        let part = match first.is_empty() {
            true => size.saturating_sub(last.parse().ok()?)..size,
            false => first.parse().ok()?..Self::end(last, size)?,
        };
        (part.start < part.end).then_some(part)
    }

    fn end(last: &str, size: u64) -> Option<u64> {
        match last.is_empty() {
            true => Some(size),
            false => last
                .parse::<u64>()
                .ok()
                .map(|last| last.saturating_add(1).min(size)),
        }
    }
}
