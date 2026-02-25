use std::sync::Arc;

use anyhow::Context;
use axum::{
    Json, Router,
    extract::State,
    http::StatusCode,
    response::IntoResponse,
    routing::{get, post},
};
use google_cloud_spanner::client::{Client, ClientConfig};
use google_cloud_spanner::mutation::insert;
use google_cloud_spanner::statement::{Statement, ToKind};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

const DATABASE: &str =
    "projects/local-project/instances/test-instance/databases/local-database";

struct AppError(anyhow::Error);

impl IntoResponse for AppError {
    fn into_response(self) -> axum::response::Response {
        eprintln!("Error: {:?}", self.0);
        StatusCode::INTERNAL_SERVER_ERROR.into_response()
    }
}

impl From<anyhow::Error> for AppError {
    fn from(err: anyhow::Error) -> Self {
        Self(err)
    }
}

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
    spanner: Arc<Client>,
}

async fn get_users(State(state): State<AppState>) -> Result<Json<Vec<User>>, AppError> {
    let mut tx = state
        .spanner
        .single()
        .await
        .context("failed to begin spanner transaction")?;
    let stmt = Statement::new("SELECT UserId, FirstName, LastName FROM Users");
    let mut reader = tx.query(stmt).await.context("failed to query users")?;
    let mut users = Vec::new();
    while let Some(row) = reader.next().await.context("failed to read row")? {
        let id_str = row
            .column_by_name::<String>("UserId")
            .context("failed to read UserId column")?;
        let id = Uuid::parse_str(&id_str).context("failed to parse UserId as UUID")?;
        let first_name = row
            .column_by_name::<String>("FirstName")
            .context("failed to read FirstName column")?;
        let last_name = row
            .column_by_name::<String>("LastName")
            .context("failed to read LastName column")?;
        users.push(User {
            id,
            first_name,
            last_name,
        });
    }
    Ok(Json(users))
}

async fn create_user(
    State(state): State<AppState>,
    Json(req): Json<CreateUserRequest>,
) -> Result<Json<User>, AppError> {
    let id = Uuid::new_v4();
    let id_str = id.to_string();
    let m = insert(
        "Users",
        &["UserId", "FirstName", "LastName"],
        &[&id_str as &dyn ToKind, &req.first_name, &req.last_name],
    );
    state
        .spanner
        .apply(vec![m])
        .await
        .context("failed to insert user")?;
    Ok(Json(User {
        id,
        first_name: req.first_name,
        last_name: req.last_name,
    }))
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
