use std::{collections::HashMap, sync::Arc};
mod connection_manager;
mod db;
use crate::connection_manager::ConnectionManager;
use crate::db::{DB, InMemoryDb, User};
use axum::body::Body;
use axum::debug_handler;
use axum::extract::ws::WebSocket;
use axum::extract::{State, WebSocketUpgrade};
use axum::http::StatusCode;
use axum::response::IntoResponse;
use axum::routing::{any, delete, post};
use axum::{Json, extract::Query, response::Response, routing::get};
use futures_util::{
    sink::SinkExt,
    stream::{SplitSink, SplitStream, StreamExt},
};
use serde::Deserialize;
use serde_json::json;
use tokio::sync::Mutex;

struct AppState<T = InMemoryDb<User>>
where
    T: DB<User, u64>,
{
    manager: ConnectionManager,
    db: T,
}

#[tokio::main]
async fn main() {
    let app_state = Arc::new(Mutex::new(AppState {
        manager: Default::default(),
        db: InMemoryDb::default(),
    }));
    let app = axum::Router::new()
        .route("/", get(hello_world))
        .route("/users", get(list_user))
        .route("/users", post(add_user))
        .route("/users", delete(remove_user))
        .route("/chat", any(add_to_party))
        .with_state(app_state);
    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000")
        .await
        .expect("Failed to get listener");
    axum::serve(listener, app).await.unwrap();
}

async fn hello_world(Query(params): Query<HashMap<String, String>>) -> Json<serde_json::Value> {
    let str = params
        .iter()
        .map(|f| format!("{} : {}", f.0, f.1))
        .fold(String::new(), |acc, f| format!("{}{}", acc, f));

    Json(json! ({
        "params" : str
    }))
}
#[derive(Deserialize, Debug)]
struct CreateUserReq {
    username: String,
}
#[axum::debug_handler]
async fn add_user(
    State(state): State<Arc<Mutex<AppState>>>,
    Json(req): Json<CreateUserReq>,
) -> impl IntoResponse {
    let username = req.username;
    let db = &mut state.lock().await.db;

    match db.add_user(&username) {
        Ok(id) => Json(json!( {
            "code": StatusCode::CREATED.as_u16(),
            "id": id
        })),
        Err(_) => Json(json! ({
            "code": StatusCode::INTERNAL_SERVER_ERROR.as_u16(),
            "message": "User Already Exists"
        })),
    }
}
async fn list_user(State(state): State<Arc<Mutex<AppState>>>) -> impl IntoResponse {
    let db = &state.lock().await.db;
    let users = db.list_users();
    serde_json::to_string_pretty(&users).expect("Failed to serialize list")
}

async fn remove_user(
    Query(query): Query<HashMap<String, String>>,
    State(state): State<Arc<Mutex<AppState>>>,
) -> StatusCode {
    let db = &mut state.lock().await.db;
    match query.get("id").and_then(|f| f.parse::<u64>().ok()) {
        Some(item) => match db.remove_user(item) {
            Ok(_) => StatusCode::NO_CONTENT,
            Err(_) => StatusCode::NOT_FOUND,
        },
        None => StatusCode::BAD_REQUEST,
    }
}

async fn add_to_party(
    ws: WebSocketUpgrade,
    State(state): State<Arc<Mutex<AppState>>>,
) -> impl IntoResponse {
    ws.on_upgrade(move |ws| handle_socket(ws, state))
}

struct SubscribeToParty {}
async fn handle_socket(mut socket: WebSocket, state: Arc<Mutex<AppState>>) {
    let (mut sender, mut receiver) = socket.split();

    //echo everything
    //

    let joinHandle = tokio::spawn(async move {
        while let Some(text) = receiver
            .next()
            .await
            .and_then(Result::ok)
            .and_then(|msg| msg.into_text().ok())
        {
            let text = text.as_str();

            match sender.send(text.into()).await {
                Ok(_) => println!("Sent Back {text}"),
                Err(error) => println!("Error with sending back: {error}"),
            };
        }
    });
    joinHandle.await.unwrap()
}
