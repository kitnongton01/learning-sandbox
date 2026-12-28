use axum::http::HeaderValue;
use axum::{
    Json, Router,
    extract::{Path, Query, State},
    http::StatusCode,
    routing::{get, patch},
};
use serde::{Deserialize, Serialize};
use std::sync::{Arc, Mutex};
use tower_http::cors::{Any, CorsLayer};

const ALLOWED_STATUSES: [&str; 3] = ["รอตรวจ", "ส่งกลับ", "รับรองแล้ว"];

#[derive(Clone, Serialize)]
struct Case {
    id: u32,
    student_name: String,
    grade: String,
    status: String,
}

#[derive(Serialize)]
struct Health {
    status: &'static str,
}

#[derive(Deserialize)]
struct CaseCreate {
    student_name: String,
    grade: String,
}

#[derive(Deserialize)]
struct StatusUpdate {
    status: String,
}

#[derive(Deserialize)]
struct CaseFilter {
    status: Option<String>,
}

type AppState = Arc<Mutex<Vec<Case>>>;

#[tokio::main]
async fn main() {
    let state: AppState = Arc::new(Mutex::new(vec![
        Case {
            id: 1,
            student_name: "สมชาย ใจดี".to_string(),
            grade: "ม.1".to_string(),
            status: "รอตรวจ".to_string(),
        },
        Case {
            id: 2,
            student_name: "สมหญิง รักเรียน".to_string(),
            grade: "ป.5".to_string(),
            status: "ส่งกลับ".to_string(),
        },
        Case {
            id: 3,
            student_name: "วิชัย มานะ".to_string(),
            grade: "ม.3".to_string(),
            status: "รับรองแล้ว".to_string(),
        },
    ]));

    let cors = CorsLayer::new()
        .allow_origin("http://localhost:5173".parse::<HeaderValue>().unwrap())
        .allow_methods(Any)
        .allow_headers(Any);

    let app = Router::new()
        .route("/health", get(health))
        .route("/cases", get(list_cases).post(create_case))
        .route("/cases/{id}", get(get_case).delete(delete_case))
        .route("/cases/{id}/status", patch(update_status))
        .with_state(state)
        .layer(cors);

    let listener = tokio::net::TcpListener::bind("127.0.0.1:8000")
        .await
        .unwrap();
    println!("API พร้อมแล้วที่ http://localhost:8000");
    axum::serve(listener, app).await.unwrap();
}

async fn health() -> Json<Health> {
    Json(Health { status: "ok" })
}

async fn list_cases(
    State(state): State<AppState>,
    Query(filter): Query<CaseFilter>,
) -> Json<Vec<Case>> {
    let cases = state.lock().unwrap();
    let result: Vec<Case> = match filter.status {
        Some(status) => cases
            .iter()
            .filter(|c| c.status == status)
            .cloned()
            .collect(),
        None => cases.clone(),
    };
    Json(result)
}

async fn get_case(
    State(state): State<AppState>,
    Path(id): Path<u32>,
) -> Result<Json<Case>, StatusCode> {
    let cases = state.lock().unwrap();
    cases
        .iter()
        .find(|c| c.id == id)
        .cloned()
        .map(Json)
        .ok_or(StatusCode::NOT_FOUND)
}

async fn create_case(
    State(state): State<AppState>,
    Json(payload): Json<CaseCreate>,
) -> Result<(StatusCode, Json<Case>), StatusCode> {
    let name = payload.student_name.trim();
    let grade = payload.grade.trim();
    if name.is_empty() || grade.is_empty() {
        return Err(StatusCode::UNPROCESSABLE_ENTITY);
    }

    let mut cases = state.lock().unwrap();
    let new_id = cases.iter().map(|c| c.id).max().unwrap_or(0) + 1;
    let new_case = Case {
        id: new_id,
        student_name: name.to_string(),
        grade: grade.to_string(),
        status: "รอตรวจ".to_string(),
    };
    cases.push(new_case.clone());

    Ok((StatusCode::CREATED, Json(new_case)))
}

async fn update_status(
    State(state): State<AppState>,
    Path(id): Path<u32>,
    Json(payload): Json<StatusUpdate>,
) -> Result<Json<Case>, StatusCode> {
    if !ALLOWED_STATUSES.contains(&payload.status.as_str()) {
        return Err(StatusCode::UNPROCESSABLE_ENTITY);
    }

    let mut cases = state.lock().unwrap();
    let case = cases
        .iter_mut()
        .find(|c| c.id == id)
        .ok_or(StatusCode::NOT_FOUND)?;
    case.status = payload.status;
    Ok(Json(case.clone()))
}

async fn delete_case(State(state): State<AppState>, Path(id): Path<u32>) -> StatusCode {
    let mut cases = state.lock().unwrap();
    match cases.iter().position(|c| c.id == id) {
        Some(index) => {
            cases.remove(index);
            StatusCode::NO_CONTENT
        }
        None => StatusCode::NOT_FOUND,
    }
}
