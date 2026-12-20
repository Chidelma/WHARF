use std::sync::Arc;

use axum::Router;
use axum::extract::DefaultBodyLimit;
use axum::http::HeaderValue;
use axum::http::header::{CACHE_CONTROL, REFERRER_POLICY, X_CONTENT_TYPE_OPTIONS, X_FRAME_OPTIONS};
use axum::middleware::from_fn_with_state;
use axum::routing::{delete, get, post, put};
use tower_http::services::ServeDir;
use tower_http::set_header::SetResponseHeaderLayer;

use crate::{
    AppRoutes, BucketRoutes, CrossRoutes, FileRoutes, HealthReport, HostRule, KeyRoutes,
    MirrorRoutes, NetworkRoutes, PeopleRoutes, PreviewRoutes, RecentRoutes, RequestGuard,
    SearchRoutes, ServerOptions, ServerState, SessionRoutes, ShareRoutes, SharingRoutes,
    UploadRoutes, VisitorGuard, ZipRoutes,
};

pub struct WebApp;

impl WebApp {
    pub fn router(options: &ServerOptions, state: ServerState) -> Router {
        Self::shared_router(options, Arc::new(state))
    }

    pub fn shared_router(options: &ServerOptions, state: Arc<ServerState>) -> Router {
        let guard = Arc::new(RequestGuard::new(HostRule::new(
            options.listen,
            &options.hosts,
        )));
        let files = ServeDir::new(&options.web)
            .precompressed_br()
            .precompressed_gzip();
        Router::new()
            .route("/api/health", get(HealthReport::answer))
            .route(
                "/api/session",
                get(SessionRoutes::view)
                    .post(SessionRoutes::sign_in)
                    .delete(SessionRoutes::sign_out),
            )
            .route(
                "/api/session/password",
                post(SessionRoutes::change_password),
            )
            .route("/api/people", post(SessionRoutes::join))
            .route("/api/drives", get(ServerState::drives))
            .route("/api/recent", get(RecentRoutes::list))
            .route(
                "/api/drives/{id}/share",
                post(ShareRoutes::share).delete(ShareRoutes::stop),
            )
            .route(
                "/api/drives/{id}/sharing",
                get(SharingRoutes::view).post(SharingRoutes::save),
            )
            .route("/api/drives/{id}/space", get(SharingRoutes::space))
            .route("/api/drives/{id}/items", get(ServerState::items))
            .route("/api/drives/{id}/watch", get(ServerState::watch))
            .route("/api/drives/{id}/file", get(PreviewRoutes::file))
            .route("/api/drives/{id}/text", get(PreviewRoutes::text))
            .route("/api/drives/{id}/folders", post(FileRoutes::new_folder))
            .route("/api/drives/{id}/rename", post(FileRoutes::rename))
            .route(
                "/api/drives/{id}/trash",
                post(FileRoutes::trash)
                    .get(FileRoutes::trash_list)
                    .delete(FileRoutes::empty_trash),
            )
            .route("/api/drives/{id}/restore", post(FileRoutes::restore))
            .route("/api/drives/{id}/transfer", post(FileRoutes::transfer))
            .route(
                "/api/drives/{id}/uploads",
                put(UploadRoutes::send).layer(DefaultBodyLimit::disable()),
            )
            .route("/api/drives/{id}/uploads/check", post(UploadRoutes::check))
            .route("/api/drives/{id}/zip", get(ZipRoutes::folder))
            .route("/api/drives/{id}/search", get(SearchRoutes::search))
            .route(
                "/api/buckets",
                get(BucketRoutes::list).post(BucketRoutes::add),
            )
            .route("/api/buckets/settings", get(BucketRoutes::settings))
            .route("/api/buckets/refresh", post(BucketRoutes::refresh))
            .route("/api/buckets/{id}", delete(BucketRoutes::remove))
            .route("/api/copy", post(CrossRoutes::copy))
            .route(
                "/api/mirrors",
                get(MirrorRoutes::list).post(MirrorRoutes::add),
            )
            .route("/api/mirrors/watch", get(MirrorRoutes::watch))
            .route("/api/mirrors/{id}", delete(MirrorRoutes::remove))
            .route("/api/mirrors/{id}/sync", post(MirrorRoutes::sync))
            .route(
                "/api/mirrors/{id}/allow-deletes",
                post(MirrorRoutes::allow_deletes),
            )
            .route("/api/mirrors/{id}/use-drive", post(MirrorRoutes::use_drive))
            .route("/api/mirrors/{id}/pause", post(MirrorRoutes::pause))
            .route("/api/mirrors/{id}/restore", post(MirrorRoutes::restore))
            .route("/api/settings", get(PeopleRoutes::report))
            .route("/api/settings/drives/{id}", post(PeopleRoutes::set_drive))
            .route("/api/settings/limits", post(PeopleRoutes::set_limits))
            .route("/api/settings/people/{id}", delete(PeopleRoutes::remove))
            .route(
                "/api/settings/people/{id}/admin",
                post(PeopleRoutes::set_admin),
            )
            .route(
                "/api/settings/people/{id}/password",
                post(PeopleRoutes::set_password),
            )
            .route(
                "/api/settings/apps",
                get(AppRoutes::report).post(AppRoutes::add),
            )
            .route("/api/settings/apps/{name}", delete(AppRoutes::remove))
            .route("/api/settings/apps/{name}/key", post(AppRoutes::renew_key))
            .route(
                "/api/settings/apps/{name}/limits",
                post(AppRoutes::set_limits),
            )
            .route(
                "/api/settings/apps/{name}/groups",
                post(AppRoutes::set_groups),
            )
            .route(
                "/api/settings/groups/{name}",
                post(AppRoutes::save_group).delete(AppRoutes::remove_group),
            )
            .route(
                "/api/settings/keys",
                get(KeyRoutes::list).post(KeyRoutes::add),
            )
            .route("/api/settings/keys/{name}", delete(KeyRoutes::remove))
            .route(
                "/api/settings/network",
                get(NetworkRoutes::view)
                    .post(NetworkRoutes::save)
                    .delete(NetworkRoutes::remove),
            )
            .route("/api/jobs", get(FileRoutes::jobs))
            .route("/api/jobs/watch", get(FileRoutes::watch_jobs))
            .route("/api/jobs/clear", post(FileRoutes::clear))
            .route("/api/jobs/{job}", delete(FileRoutes::cancel))
            .with_state(Arc::clone(&state))
            .fallback_service(files)
            .layer(from_fn_with_state(state, VisitorGuard::check))
            .layer(from_fn_with_state(guard, RequestGuard::check))
            .layer(Self::header(X_CONTENT_TYPE_OPTIONS, "nosniff"))
            .layer(SetResponseHeaderLayer::if_not_present(
                X_FRAME_OPTIONS,
                HeaderValue::from_static("DENY"),
            ))
            .layer(Self::header(REFERRER_POLICY, "no-referrer"))
            .layer(SetResponseHeaderLayer::if_not_present(
                CACHE_CONTROL,
                HeaderValue::from_static("no-cache"),
            ))
    }

    fn header(
        name: axum::http::HeaderName,
        value: &'static str,
    ) -> SetResponseHeaderLayer<HeaderValue> {
        SetResponseHeaderLayer::overriding(name, HeaderValue::from_static(value))
    }
}
