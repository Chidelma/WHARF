use crate::record_header::RecordHeader;
use crate::record_line::RecordLine;
use crate::{RecordError, RelativePath, SyncRecord, SyncedFile};

pub struct RecordText;

impl RecordText {
    const LINE_END: &'static str = "\n";

    pub fn parse(text: &str) -> Result<SyncRecord, RecordError> {
        let mut lines = text.lines();
        let header = lines.next().ok_or(RecordError::Empty)?;
        Self::check_header(header)?;
        lines.map(Self::parse_line).collect()
    }

    pub fn render(record: &SyncRecord) -> Result<String, RecordError> {
        let mut lines = vec![serde_json::to_string(&RecordHeader::current())?];
        let entries = record
            .entries()
            .map(RecordLine::from_entry)
            .map(|line| serde_json::to_string(&line))
            .collect::<Result<Vec<String>, serde_json::Error>>()?;
        lines.extend(entries);
        lines.push(String::new());
        Ok(lines.join(Self::LINE_END))
    }

    fn check_header(line: &str) -> Result<(), RecordError> {
        let header: RecordHeader = serde_json::from_str(line)?;
        match header == RecordHeader::current() {
            true => Ok(()),
            false => Err(RecordError::UnknownFormat),
        }
    }

    fn parse_line(line: &str) -> Result<(RelativePath, SyncedFile), RecordError> {
        let line: RecordLine = serde_json::from_str(line)?;
        Ok(line.into_entry()?)
    }
}
