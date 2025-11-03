use crate::error::ApiError;
use crate::models::{CreateUserRequest, UpdateUserRequest, User, UserResponse};
use crate::repositories::UserRepository;

use axum::{
    extract::{Path, State},
    http::StatusCode,
    Json,
};
use uuid::Uuid;
use validator::Validate;

pub async fn list_users(
    State(repo): State<UserRepository>,
) -> Result<Json<Vec<UserResponse>>, ApiError> {
    let users:Vec<User> = repo.find_all().await?;
    let response: Vec<UserResponse> = users.into_iter().map(UserResponse::from).collect();
    Ok(Json(response))
}

pub async fn get_user(
    State(repo): State<UserRepository>,
    Path(id): Path<Uuid>,
) -> Result<Json<UserResponse>, ApiError> {
    let user = repo
        .find_by_id(id).await?
        .ok_or(ApiError::NotFound)?;
    Ok(Json(UserResponse::from(user)))
}

pub async fn create_user(
    State(repo): State<UserRepository>,
    Json(payload): Json<CreateUserRequest>,
) -> Result<(StatusCode, Json<UserResponse>), ApiError> {
    payload
        .validate()
        .map_err(|e| ApiError::Validation(e.to_string()))?;

    let user = repo.create(&payload).await?;
    Ok((StatusCode::CREATED, Json(UserResponse::from(user))))
}

pub async fn update_user(
    State(repo): State<UserRepository>,
    Path(id): Path<Uuid>,
    Json(payload): Json<UpdateUserRequest>,
) -> Result<Json<UserResponse>, ApiError> {
    payload
        .validate()
        .map_err(|e| ApiError::Validation(e.to_string()))?;

    let user = repo
        .update(id, &payload)
        .await?
        .ok_or(ApiError::NotFound)?;

    Ok(Json(UserResponse::from(user)))
}

pub async fn delete_user(
    State(repo): State<UserRepository>,
    Path(id): Path<Uuid>,
) -> Result<StatusCode, ApiError> {
    let deleted = repo.delete(id).await?;

    if deleted {
        Ok(StatusCode::NO_CONTENT)
    } else {
        Err(ApiError::NotFound)
    }
}