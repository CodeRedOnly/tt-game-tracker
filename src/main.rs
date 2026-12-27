mod game_room;
mod player;
mod rooms_manager;

use crate::game_room::GameRoom;
use crate::player::Player;

use axum::{Router, routing::get};

async fn index () -> &'static str {
    "Table Timer"
}

#[tokio::main]
async fn main() {
    let router = Router::new().route("/", get(index));
    
    let listener = tokio::net::TcpListener::bind("127.0.0.1:3000")
                            .await
                            .unwrap();

    axum::serve(listener, router).await.unwrap();
}
