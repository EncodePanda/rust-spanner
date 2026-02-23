use std::sync::Arc;

use axum::{
    extract::State,
    routing::{get, post},
    Json, Router,
};
use google_cloud_spanner::client::{Client, ClientConfig};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

const DATABASE: &str =
    "projects/local-project/instances/test-instance/databases/local-database";

#[derive(Debug, Serialize)]
struct User {
    id: Uuid,
    first_name: String,
    last_name: String,
}

#[derive(Debug, Deserialize)]
struct CreateUserRequest {
    first_name: String,
    last_name: String,
}

#[derive(Clone)]
struct AppState {
    #[allow(dead_code)]
    spanner: Arc<Client>,
}

async fn get_users() -> Json<Vec<User>> {
    println!("GET /user called");
    Json(vec![User {
        id: Uuid::new_v4(),
        first_name: "Stub".to_string(),
        last_name: "User".to_string(),
    }])
}

async fn create_user(
    State(_state): State<AppState>,
    Json(req): Json<CreateUserRequest>,
) -> Json<User> {
    println!("POST /user called with: {:?}", req);
    Json(User {
        id: Uuid::new_v4(),
        first_name: req.first_name,
        last_name: req.last_name,
    })
}

#[tokio::main]
async fn main() {
    let config = ClientConfig::default();
    let client = Client::new(DATABASE, config).await.unwrap();
    println!("Connected to Spanner successfully.");

    let state = AppState {
        spanner: Arc::new(client),
    };

    let app = Router::new()
        .route("/user", get(get_users))
        .route("/user", post(create_user))
        .with_state(state);

    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await.unwrap();
    println!("Listening on 0.0.0.0:3000");
    axum::serve(listener, app).await.unwrap();
}
