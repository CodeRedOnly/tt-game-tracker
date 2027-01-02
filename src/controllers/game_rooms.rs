use axum::extract::{State, Request, Path};
use axum::extract::ws::{WebSocketUpgrade, WebSocket, Message};
use axum::response::{Html, Response, IntoResponse};
use axum::middleware::{from_fn, Next};
use std::collections::HashMap;

use askama::Template;
use tower_sessions::Session;
use uuid::Uuid;

use crate::RoomsState;
use crate::templates::rooms::{CreatePage, RoomPage, RunPage};

use axum::{response::Redirect, Router, Form};
use axum_extra::routing::{RouterExt, TypedPath};
use serde::Deserialize;

use tokio::sync::broadcast;
use tokio;

#[derive(TypedPath, Deserialize)]
#[typed_path("/rooms/new")]
pub struct CreatePath;

#[derive(TypedPath, Deserialize)]
#[typed_path("/rooms/{code}")]
pub struct RoomPath {
    code: String
}

#[derive(TypedPath, Deserialize)]
#[typed_path("/rooms/{code}/leave")]
pub struct LeavePath {
    code: String
}

#[derive(TypedPath, Deserialize)]
#[typed_path("/rooms/{code}/start")]
pub struct StartPath {
    code: String
}

#[derive(TypedPath, Deserialize)]
#[typed_path("/rooms/{code}/run")]
pub struct RunPath {
    code: String
}

#[derive(TypedPath, Deserialize)]
#[typed_path("/rooms/{code}/ws")]
pub struct WsPath {
    code: String
}

#[derive(Deserialize)]
pub struct JoinForm {
    name: String,
    color: String
}

pub fn router () -> Router<RoomsState> {
    Router::new()
        .typed_post(leave_room)
        .typed_post(start_game)
        .typed_get(run_page)
        .typed_get(connect_room_socket)
        .route_layer(from_fn(force_room_membership))
        .typed_get(make_room)
        .typed_get(room_index)
        .typed_post(join_room)

}

async fn force_room_membership (
    Path(params): Path<HashMap<String, String>>,
    session: Session, 
    request: Request, 
    next: Next) -> Response {
    let Some(player_session_room) = session.get("player_room").await.unwrap() else {
        return Redirect::to("/").into_response();
    };

    if let Some(code) = params.get("code") {
        if player_session_room != *code {
            let path = RoomPath { code: player_session_room };
            return Redirect::to(&path.to_uri().to_string()).into_response();
        }
    };

    if session.get::<Uuid>("player_uuid").await.unwrap().is_none() {
        return Redirect::to("/").into_response();
    };

    return next.run(request).await;
}

pub async fn make_room(_: CreatePath, State(room_state): State<RoomsState>) -> Html<String> {
    let mut locked_manager = room_state.manager.lock().unwrap();
    let room_code = locked_manager.init_room();
    let other_codes = locked_manager.admin_get_all_room_codes();
    
    let create = CreatePage {room_code, other_codes};

    drop(locked_manager);
    
    return Html(create.render().unwrap());
}

pub async fn room_index (
    RoomPath { code }: RoomPath, 
    session: Session, 
    State(room_state): State<RoomsState>) -> Result<Html<String>, Redirect> {

    let session_code = session.get("player_room").await.unwrap().unwrap_or(String::from(""));

    if !session_code.is_empty() && session_code != code {
        return Err(Redirect::to(&RoomPath { code: session_code }.to_uri().to_string()));
    }

    let locked_manager = room_state.manager.lock().unwrap();
    let room_option = locked_manager.get_room_by_code(&code);
    
    let Some(room) = room_option else {
        return Err(Redirect::to("/"));
    };

    let path = RoomPath{ code: code.clone() };
    let join_action = path.to_uri().to_string();
    let leave_action = LeavePath{ code: code.clone() }.to_uri().to_string();
    let start_action = StartPath{ code: code.clone() }.to_uri().to_string();
    let room_link = RoomPath { code: code.clone() }.to_uri().to_string();

    let index_page = RoomPage{ 
        code: &path.code, 
        players: room.get_players(), 
        join_action,
        leave_action,
        start_action,
        session_code,
        room_link
    };

    return Ok(Html(index_page.render().unwrap()));
}

pub async fn join_room(
    RoomPath { code }: RoomPath, 
    session: Session,
    State(room_state): State<RoomsState>, 
    Form(form_data): Form<JoinForm>) -> Redirect {

    if let Some(session_code) = session.get("player_room").await.unwrap() && session_code != code {
        return Redirect::to(&RoomPath { code: session_code }.to_uri().to_string());
    }

    let player_id: Uuid = 'id: {
        let mut locked_manager = room_state.manager.lock().unwrap();
        let room_option = locked_manager.get_mut_room_by_code(&code);

        let Some(room) = room_option else {
            return Redirect::to("/");
        };

        let new_player = crate::player::Player::new(form_data.name, form_data.color);
        let player_id = new_player.get_id();
        room.add_player(new_player);

        break 'id player_id;
    };

    session.insert("player_uuid", player_id).await.unwrap();
    session.insert("player_room", code.clone()).await.unwrap();

    return Redirect::to(&RoomPath{ code }.to_uri().to_string());
}


pub async fn leave_room (    
    LeavePath { code }: LeavePath, 
    session: Session,
    State(room_state): State<RoomsState>) -> Redirect {

    let Some(player_session_id) = session.get("player_uuid").await.unwrap() else {
        return Redirect::to("/");
    };

    {
        let mut locked_manager = room_state.manager.lock().unwrap();
        let room_option = locked_manager.get_mut_room_by_code(&code);

        let Some(room) = room_option else {
            return Redirect::to("/");
        };
            
        room.remove_player(&player_session_id);
    }

    session.clear().await;

    return Redirect::to("/");
}

pub async fn start_game (    
    StartPath { code }: StartPath, 
    State(room_state): State<RoomsState>) -> Redirect {

    let mut locked_manager = room_state.manager.lock().unwrap();
    if let Some(room) = locked_manager.get_mut_room_by_code(&code) {
        room.start_game();
    }

    let path = RunPath { code };

    return Redirect::to(&path.to_uri().to_string());
}

pub async fn run_page (
    RunPath { code }: RunPath, 
    State(room_state): State<RoomsState>
) -> Result<Html<String>, Redirect> {

    let locked_manager = room_state.manager.lock().unwrap();
    let Some(room) = locked_manager.get_room_by_code(&code) else {
        return Err(Redirect::to("/"));
    };

    let fail_redirect = |code: String| {Err(Redirect::to(&RoomPath { code }.to_uri().to_string()))};

    if !room.is_running() {
        return fail_redirect(code);
    }

    let players = room.get_players();
    let order = room.get_order();
    let current_player = room.get_current_player().unwrap();
    let socket_uri = WsPath { code: code.clone() }.to_uri().to_string();


    let page = RunPage {
        code: &code,
        players,
        order, 
        current_player,
        time: 0u64,
        socket_uri
    };

    return Ok(Html(page.render().unwrap()));
}

async fn connect_room_socket (
    WsPath { code }: WsPath,
    State(room_state): State<RoomsState>,
    session: Session,
    ws: WebSocketUpgrade
) -> Response {
    let receiver = 'rec: {
        let locked_manager = room_state.manager.lock().unwrap();
        let Some(receiver) = locked_manager.subscribe_to_channel_by_code(&code) else {
            panic!("Couldn't find channel!");
        };
        break 'rec receiver;
    };
    return ws.on_upgrade(| socket: WebSocket | ws_response(socket, receiver, code, session, room_state));
}

async fn ws_response ( 
    mut socket: WebSocket, 
    mut receiver: broadcast::Receiver<String>,
    code: String,
    session: Session,
    room_state: RoomsState ) {

    loop {
        tokio::select! {
            message = socket.recv() => {
                let Some(Ok(message)) = message else {
                    return;
                };

                match message {
                    Message::Text(text) => {
                        if text.as_str() == "End Turn" {
                            let Ok(uuid_option) = session.get::<Uuid>("player_uuid").await else {return; };
                         
                            let mut locked_manager = room_state.manager.lock().unwrap();
                            let Some(room) = locked_manager.get_mut_room_by_code(&code) else {
                                return;
                            };

                            if uuid_option.is_none_or(|uuid| !room.is_current_player(&uuid)) { continue; }

                            room.advance_player();

                            locked_manager.broadcast_state_to_channel_by_code(&code);                                
                        }
                    },
                    _ => {}
                };
            }
            event = receiver.recv() => {
                let Ok(message) = event else { return; };
                if socket.send(message.into()).await.is_err() { return; }
            }
        }
    }
}
