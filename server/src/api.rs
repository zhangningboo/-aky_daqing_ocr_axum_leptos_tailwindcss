use axum::{
    Json,
    http::StatusCode,
    extract::{
        Multipart,
        State,
    }};
use serde::{Deserialize, Serialize};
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

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OCRModel {
    pub dev_id: u32,
    pub model_file: String,
    pub dict_file: String,
}

pub async fn ocr_rec_model_test(
    State(_state): State<LeptosOptions>,
    mut multipart: Multipart,
) -> Json<CreateUserResponse> {

    let mut user: Option<CreateUser> = None;

    while let Some(field) = multipart.next_field().await.map_err(|_| StatusCode::BAD_REQUEST)? {
        let name = field.name().unwrap_or_default();

        match name {
            "file" => {
                let file_name = field.file_name().unwrap_or("upload_file");
                let data = field.bytes().await.map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
                tokio::fs::create_dir_all("./uploads").await.unwrap();
                tokio::fs::write(format!("./uploads/{}", file_name), &data)
                    .await
                    .unwrap();
                println!("Saved file: {}", file_name);
            }
            "username" | "email" => {
                let value = field.text().await.map_err(|_| StatusCode::BAD_REQUEST)?;
                if user.is_none() {
                    user = Some(CreateUser {
                        username: "".to_string(),
                        email: "".to_string(),
                    });
                }
                if let Some(ref mut u) = user {
                    if name == "username" {
                        u.username = value;
                    } else {
                        u.email = value;
                    }
                }
            }
            _ => {}
        }
    }

    if let Some(u) = user {
        let resp = CreateUserResponse {
            id: 1,
            username: u.username,
            email: u.email,
        };
        Json(resp)
    } else {
        (StatusCode::BAD_REQUEST, "Missing user data").into_response()
    }



    let resp = CreateUserResponse {
        id: 1,
        username: model.model_file.clone(),
        email: model.dict_file.clone(),
    };
    // use crate::ffi::ocr::OCREngine;
    // let engine = OCREngine::new(model.dev_id, &model.model_file, &model.dict_file);
    // OCREngine::destroy_engine(engine);

    Json(resp)
}