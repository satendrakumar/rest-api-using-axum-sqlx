#[cfg(test)]
mod tests {
    use rest_api_using_axum_sqlx::db::create_pool;
    use rest_api_using_axum_sqlx::models::{CreateUserRequest, UpdateUserRequest};
    use rest_api_using_axum_sqlx::repositories::UserRepository;
    use sqlx::PgPool;

    async fn setup_test_pool() -> PgPool {
        let database_url = std::env::var("TEST_DATABASE_URL")
            .unwrap_or_else(|_| "postgres://postgres:postgres@localhost/test_db".to_string());

        let pool = create_pool(&database_url.as_str())
            .await
            .expect("Failed to create pool");

        sqlx::query("TRUNCATE TABLE users CASCADE")
            .execute(&pool)
            .await
            .expect("Failed to truncate");

        pool
    }

    #[tokio::test]
    async fn test_create_user() {
        let pool = setup_test_pool().await;
        let repo = UserRepository::new(pool);

        let req = CreateUserRequest {
            name: "Test User".to_string(),
            email: "tests@example.com".to_string(),
        };

        let result = repo.create(&req).await;
        assert!(result.is_ok());

        let user = result.unwrap();
        assert_eq!(user.name, "Test User");
        assert_eq!(user.email, "tests@example.com");
    }

    #[tokio::test]
    async fn test_find_by_id() {
        let pool = setup_test_pool().await;
        let repo = UserRepository::new(pool);

        let req = CreateUserRequest {
            name: "Find Me".to_string(),
            email: "findme@example.com".to_string(),
        };

        let created = repo.create(&req).await.unwrap();
        let found = repo.find_by_id(created.id).await.unwrap();

        assert!(found.is_some());
        assert_eq!(found.unwrap().id, created.id);
    }

    #[tokio::test]
    async fn test_update_user() {
        let pool = setup_test_pool().await;
        let repo = UserRepository::new(pool);

        let create_req = CreateUserRequest {
            name: "Original".to_string(),
            email: "original@example.com".to_string(),
        };

        let created = repo.create(&create_req).await.unwrap();

        let update_req = UpdateUserRequest {
            name: Some("Updated".to_string()),
            email: Some("updated@example.com".to_string()),
        };

        let updated = repo.update(created.id, &update_req).await.unwrap();
        assert!(updated.is_some());

        let user = updated.unwrap();
        assert_eq!(user.name, "Updated");
        assert_eq!(user.email, "updated@example.com");
    }

    #[tokio::test]
    async fn test_delete_user() {
        let pool = setup_test_pool().await;
        let repo = UserRepository::new(pool);

        let req = CreateUserRequest {
            name: "Delete Me".to_string(),
            email: "deleteme@example.com".to_string(),
        };

        let created = repo.create(&req).await.unwrap();
        let deleted = repo.delete(created.id).await.unwrap();

        assert!(deleted);

        let found = repo.find_by_id(created.id).await.unwrap();
        assert!(found.is_none());
    }
}
