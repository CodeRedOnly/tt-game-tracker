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
    let router = routes::router().with_state(state);

    let listener = tokio::net::TcpListener::bind("127.0.0.1:3000")
                            .await
                            .unwrap();

    axum::serve(listener, router).await.unwrap();
}
