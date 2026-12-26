use std::sync::{Arc, Mutex};

use axum::{
    extract::{Path, State},
    http::StatusCode,
    routing::get,
    Json, Router,
};
use serde::Serialize;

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

// ข้อมูลเก็บใน Vec ในหน่วยความจำ — ปิดเซิร์ฟเวอร์แล้วหาย (ยังไม่มีฐานข้อมูล)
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

    let app = Router::new()
        .route("/health", get(health))
        .route("/cases", get(list_cases))
        .route("/cases/{id}", get(get_case))
        .with_state(state);

    let listener = tokio::net::TcpListener::bind("127.0.0.1:8000")
        .await
        .unwrap();
    println!("API พร้อมแล้วที่ http://localhost:8000");
    axum::serve(listener, app).await.unwrap();
}

async fn health() -> Json<Health> {
    Json(Health { status: "ok" })
}

async fn list_cases(State(state): State<AppState>) -> Json<Vec<Case>> {
    let cases = state.lock().unwrap();
    Json(cases.clone())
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
// s``