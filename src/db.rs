use sqlx::{postgres::PgPoolOptions, PgPool};


pub async fn create_pool(database_url: &str) -> Result<PgPool, sqlx::Error> {
    //https://github.com/launchbadge/sqlx?tab=readme-ov-file#usage
    PgPoolOptions::new()
        .max_connections(5)
        .connect(database_url)
        .await
}
