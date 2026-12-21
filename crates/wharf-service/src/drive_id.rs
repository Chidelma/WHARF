use uuid::Uuid;

pub struct DriveId;

impl DriveId {
    pub fn new_text() -> String {
        Uuid::new_v4().simple().to_string()
    }
}
