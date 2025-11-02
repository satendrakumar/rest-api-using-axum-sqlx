use crate::models::{CreateUserRequest, UpdateUserRequest, User};
use sqlx::PgPool;
use uuid::Uuid;

#[derive(Clone)]
pub struct UserRepository {
    pool: PgPool,
}

impl UserRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    pub async fn find_all(&self) -> Result<Vec<User>, sqlx::Error> {
        sqlx::query_as::<_, User>(
            "SELECT id, name, email, created_at, updated_at FROM users ORDER BY created_at DESC"
        )
            .fetch_all(&self.pool)
            .await
    }

    pub async fn find_by_id(&self, id: Uuid) -> Result<Option<User>, sqlx::Error> {
        sqlx::query_as::<_, User>(
            "SELECT id, name, email, created_at, updated_at FROM users WHERE id = $1"
        )
            .bind(id)
            .fetch_optional(&self.pool)
            .await
    }

    pub async fn create(&self, req: &CreateUserRequest) -> Result<User, sqlx::Error> {
        sqlx::query_as::<_, User>(
            "INSERT INTO users (id, name, email) VALUES ($1, $2, $3)
             RETURNING id, name, email, created_at, updated_at"
        )
            .bind(Uuid::new_v4())
            .bind(&req.name)
            .bind(&req.email)
            .fetch_one(&self.pool)
            .await
    }

    pub async fn update(&self, id: Uuid, req: &UpdateUserRequest) -> Result<Option<User>, sqlx::Error> {
        let user = self.find_by_id(id).await?;

        if let Some(existing_user) = user {
            let updated = sqlx::query_as::<_, User>(
                "UPDATE users SET name = $1, email = $2, updated_at = NOW()
                 WHERE id = $3 RETURNING id, name, email, created_at, updated_at"
            )
                .bind(req.name.as_ref().unwrap_or(&existing_user.name))
                .bind(req.email.as_ref().unwrap_or(&existing_user.email))
                .bind(id)
                .fetch_one(&self.pool)
                .await?;

            Ok(Some(updated))
        } else {
            Ok(None)
        }
    }

    pub async fn delete(&self, id: Uuid) -> Result<bool, sqlx::Error> {
        let result = sqlx::query("DELETE FROM users WHERE id = $1")
            .bind(id)
            .execute(&self.pool)
            .await?;

        Ok(result.rows_affected() > 0)
    }
}