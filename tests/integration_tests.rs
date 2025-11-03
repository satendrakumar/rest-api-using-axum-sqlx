
#[cfg(test)]
mod tests {
    use axum::{
        body::Body,
        http::{Request, StatusCode},
    };
    use http_body_util::BodyExt;
    use serde_json::{json, Value};
    use sqlx::PgPool;
    use tower::ServiceExt;

    use uuid::Uuid;
    use rest_api_using_axum_sqlx::db::create_pool;
    use rest_api_using_axum_sqlx::routes::create_router;

    async fn setup_test_db() -> PgPool {
        let database_url = std::env::var("TEST_DATABASE_URL")
            .unwrap_or_else(|_| "postgres://postgres:postgres@localhost/test_db".to_string());

        let pool = create_pool(&database_url.as_str()).await.expect("Failed to create pool");

        sqlx::query("TRUNCATE TABLE users CASCADE")
            .execute(&pool)
            .await
            .expect("Failed to truncate users table");

        pool
    }

    #[tokio::test]
    async fn test_create_user() {
        let pool = setup_test_db().await;
        let app = create_router(pool);

        let response = app
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/users")
                    .header("content-type", "application/json")
                    .body(Body::from(
                        json!({
                            "name": "John Doe",
                            "email": "john@example.com"
                        })
                            .to_string(),
                    ))
                    .unwrap(),
            )
            .await
            .unwrap();

        assert_eq!(response.status(), StatusCode::CREATED);

        let body = response.into_body().collect().await.unwrap().to_bytes();
        let user: Value = serde_json::from_slice(&body).unwrap();

        assert_eq!(user["name"], "John Doe");
        assert_eq!(user["email"], "john@example.com");
    }

    #[tokio::test]
    async fn test_list_users() {
        let pool = setup_test_db().await;
        let app = create_router(pool.clone());

        // Create a user first
        sqlx::query("INSERT INTO users (id, name, email) VALUES ($1, $2, $3)")
            .bind(Uuid::new_v4())
            .bind("Jane Doe")
            .bind("jane@example.com")
            .execute(&pool)
            .await
            .unwrap();

        let response = app
            .oneshot(Request::builder().uri("/users").body(Body::empty()).unwrap())
            .await
            .unwrap();

        assert_eq!(response.status(), StatusCode::OK);

        let body = response.into_body().collect().await.unwrap().to_bytes();
        let users: Vec<Value> = serde_json::from_slice(&body).unwrap();

        assert!(!users.is_empty());
    }

    #[tokio::test]
    async fn test_get_user_not_found() {
        let pool = setup_test_db().await;
        let app = create_router(pool);

        let fake_id = Uuid::new_v4();
        let response = app
            .oneshot(
                Request::builder()
                    .uri(&format!("/users/{}", fake_id))
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();

        assert_eq!(response.status(), StatusCode::NOT_FOUND);
    }

    #[tokio::test]
    async fn test_update_user() {
        let pool = setup_test_db().await;
        let app = create_router(pool.clone());

        // Create a user first
        let user_id = Uuid::new_v4();
        sqlx::query("INSERT INTO users (id, name, email) VALUES ($1, $2, $3)")
            .bind(user_id)
            .bind("Old Name")
            .bind("old@example.com")
            .execute(&pool)
            .await
            .unwrap();

        let response = app
            .oneshot(
                Request::builder()
                    .method("PUT")
                    .uri(&format!("/users/{}", user_id))
                    .header("content-type", "application/json")
                    .body(Body::from(
                        json!({
                            "name": "New Name",
                            "email": "new@example.com"
                        })
                            .to_string(),
                    ))
                    .unwrap(),
            )
            .await
            .unwrap();

        assert_eq!(response.status(), StatusCode::OK);

        let body = response.into_body().collect().await.unwrap().to_bytes();
        let user: Value = serde_json::from_slice(&body).unwrap();

        assert_eq!(user["name"], "New Name");
        assert_eq!(user["email"], "new@example.com");
    }

    #[tokio::test]
    async fn test_delete_user() {
        let pool = setup_test_db().await;
        let app = create_router(pool.clone());

        // Create a user first
        let user_id = Uuid::new_v4();
        sqlx::query("INSERT INTO users (id, name, email) VALUES ($1, $2, $3)")
            .bind(user_id)
            .bind("To Delete")
            .bind("delete@example.com")
            .execute(&pool)
            .await
            .unwrap();

        let response = app
            .oneshot(
                Request::builder()
                    .method("DELETE")
                    .uri(&format!("/users/{}", user_id))
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();

        assert_eq!(response.status(), StatusCode::NO_CONTENT);
    }
}

mod test_user_repository;