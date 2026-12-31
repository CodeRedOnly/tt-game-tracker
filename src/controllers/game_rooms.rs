use axum::extract::State;
use axum::response::Html;
use askama::Template;
use tower_sessions::Session;
use uuid::Uuid;

use crate::RoomsState;
use crate::templates::{CreatePage, JoinPage};

use axum::{response::Redirect, Router, Form};
use axum_extra::routing::{RouterExt, TypedPath};
use serde::Deserialize;

#[derive(TypedPath, Deserialize)]
#[typed_path("/rooms/new")]
pub struct CreatePath;

#[derive(TypedPath, Deserialize)]
#[typed_path("/rooms/{code}/join")]
pub struct JoinPath {
    code: String
}

#[derive(TypedPath, Deserialize)]
#[typed_path("/rooms/{code}/leave")]
pub struct LeavePath {
    code: String
}

#[derive(Deserialize)]
pub struct JoinForm {
    name: String,
    color: String
}

pub fn router () -> Router<RoomsState> {
    Router::new()
        .typed_get(make_room)
        .typed_get(room_index)
        .typed_post(join_room)
        .typed_post(leave_room)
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
    JoinPath { code }: JoinPath, 
    session: Session, 
    State(room_state): State<RoomsState>) -> Result<Html<String>, Redirect> {

    let session_code = session.get("player_room").await.unwrap().unwrap_or(String::from(""));

    if !session_code.is_empty() && session_code != code {
        return Err(Redirect::to(&JoinPath { code: session_code }.to_uri().to_string()));
    }

    let locked_manager = room_state.manager.lock().unwrap();
    let room_option = locked_manager.get_room_by_code(&code);
    
    let Some(room) = room_option else {
        return Err(Redirect::to("/"));
    };

    let path = JoinPath{ code: code.clone() };
    let join_action = path.to_uri().to_string();
    let leave_action = LeavePath{ code: code.clone() }.to_uri().to_string();

    let join_page = JoinPage{ 
        code: &path.code, 
        players: room.get_players(), 
        join_action,
        leave_action,
        session_code
    };

    return Ok(Html(join_page.render().unwrap()));
}

pub async fn join_room(
    JoinPath { code }: JoinPath, 
    session: Session,
    State(room_state): State<RoomsState>, 
    Form(form_data): Form<JoinForm>) -> Redirect {

    if let Some(session_code) = session.get("player_room").await.unwrap() && session_code != code {
        return Redirect::to(&JoinPath { code: session_code }.to_uri().to_string());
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

    return Redirect::to(&JoinPath{ code }.to_uri().to_string());
}


pub async fn leave_room (    
    LeavePath { code }: LeavePath, 
    session: Session,
    State(room_state): State<RoomsState>) -> Redirect {

    let Some(player_session_room) = session.get("player_room").await.unwrap() else {
        return Redirect::to("/");
    };

    if player_session_room != code {
        let path = JoinPath { code: player_session_room };
        return Redirect::to(&path.to_uri().to_string());
    }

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
