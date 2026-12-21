use crate::{App, KeyLimit, LimitedKey};

#[derive(Clone)]
pub struct AppPass {
    pub app: App,
    pub secret_key: String,
    pub limit: KeyLimit,
}

impl AppPass {
    pub fn whole(app: &App) -> Self {
        Self {
            app: app.clone(),
            secret_key: app.secret_key.clone(),
            limit: KeyLimit::default(),
        }
    }

    pub fn limited(app: &App, key: &LimitedKey) -> Self {
        Self {
            app: app.clone(),
            secret_key: key.secret_key.clone(),
            limit: key.limit.clone(),
        }
    }
}
