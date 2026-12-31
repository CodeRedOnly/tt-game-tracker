mod game_room;
mod player;
mod rooms_manager;
mod templates;
mod routes;
mod controllers;

use crate::rooms_manager::RoomsManager;
use crate::templates::IndexPage;

use axum::response::Html;
use askama::Template;
use tower_sessions::{MemoryStore, SessionManagerLayer};
use std::sync::{Arc, Mutex};

#[derive(Clone)]
pub struct RoomsState {
    manager: Arc<Mutex<RoomsManager>>
}

async fn index () -> Html<String> {
    let index = IndexPage{};

    return Html(index.render().unwrap());
}


#[tokio::main]
async fn main() {
    let state = RoomsState{manager: Arc::new(Mutex::new(RoomsManager::new())) };
    let store = MemoryStore::default();
    let session_layer = SessionManagerLayer::new(store).with_secure(false);
    let router = routes::router().with_state(state).layer(session_layer);

    let listener = tokio::net::TcpListener::bind("127.0.0.1:3000")
                            .await
                            .unwrap();

    axum::serve(listener, router).await.unwrap();
}
