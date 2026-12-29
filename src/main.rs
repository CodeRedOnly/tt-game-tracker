mod game_room;
mod player;
mod rooms_manager;
mod templates;

use crate::game_room::GameRoom;
use crate::player::Player;
use crate::rooms_manager::RoomsManager;
use crate::templates::{IndexPage, CreatePage, JoinPage};

use axum::{Router, routing::get};
use axum::extract::{State, Path};
use axum::response::Html;
use askama::Template;
use std::sync::{Arc, Mutex};

#[derive(Clone)]
struct RoomsState {
    manager: Arc<Mutex<RoomsManager>>
}

async fn index () -> Html<String> {
    let index = IndexPage{};

    return Html(index.render().unwrap());
}

async fn make_room(State(room_state): State<RoomsState>) -> Html<String> {
    let mut locked_manager = room_state.manager.lock().unwrap();
    let room_code = locked_manager.init_room();
    let other_codes = locked_manager.admin_get_all_room_codes();
    
    let create = CreatePage {room_code, other_codes};

    drop(locked_manager);
    
    return Html(create.render().unwrap());
}

async fn join_room(State(room_state): State<RoomsState>, Path(code): Path<String>) -> Html<String> {
    let locked_manager = room_state.manager.lock().unwrap();
    let join_page = JoinPage{ room: locked_manager.get_room_by_code(&code) };

    return Html(join_page.render().unwrap());
}

#[tokio::main]
async fn main() {
    let state = RoomsState{manager: Arc::new(Mutex::new(RoomsManager::new())) };

    let router = Router::new()
                        .route("/", get(index))
                        .route("/rooms/new", get(make_room))
                        .route("/rooms/{code}/join", get(join_room))
                        .with_state(state);

    let listener = tokio::net::TcpListener::bind("127.0.0.1:3000")
                            .await
                            .unwrap();

    axum::serve(listener, router).await.unwrap();
}
