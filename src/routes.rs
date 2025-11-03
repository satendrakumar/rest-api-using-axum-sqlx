use crate::handlers::user_handlers;
use crate::repositories::UserRepository;
use axum::{routing::get, Router};
use sqlx::PgPool;
use tower_http::trace::TraceLayer;

pub fn create_router(pool: PgPool, api_prefix: &str) -> Router {
    let repo = UserRepository::new(pool);

    let api_routes = Router::new()
        .route("/health", get(health_check))
        .route(
            "/users",
            get(user_handlers::list_users).post(user_handlers::create_user),
        )
        .route(
            "/users/{id}",
            get(user_handlers::get_user)
                .put(user_handlers::update_user)
                .delete(user_handlers::delete_user),
        );
    Router::new()
        .nest(api_prefix, api_routes)
        .layer(TraceLayer::new_for_http())
        .with_state(repo)
}

async fn health_check() -> &'static str {
    "OK"
}
