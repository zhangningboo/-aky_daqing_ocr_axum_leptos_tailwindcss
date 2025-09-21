use axum::{Json, extract::State};
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use leptos::prelude::*;

#[derive(Debug, Deserialize)]
pub struct CreateUser {
    pub username: String,
    pub email: String,
}

#[derive(Debug, Serialize)]
pub struct CreateUserResponse {
    pub id: u64,
    pub username: String,
    pub email: String,
}

// 处理 POST /api/user
pub async fn create_user(
    State(_state): State<LeptosOptions>, // 这里可以传全局状态，比如数据库
    Json(payload): Json<CreateUser>,
) -> Json<CreateUserResponse> {
    let resp = CreateUserResponse {
        id: 1,
        username: payload.username,
        email: payload.email,
    };
    Json(resp)
}
