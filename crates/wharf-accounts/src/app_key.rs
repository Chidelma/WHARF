use uuid::Uuid;

use crate::SessionToken;

pub struct AppKey;

impl AppKey {
    const START: &'static str = "WH";
    const LENGTH: usize = 20;

    pub fn access() -> String {
        let letters = Uuid::new_v4().simple().to_string().to_uppercase();
        let mut key = format!("{}{letters}", Self::START);
        key.truncate(Self::LENGTH);
        key
    }

    pub fn secret() -> String {
        SessionToken::fresh()
    }
}
