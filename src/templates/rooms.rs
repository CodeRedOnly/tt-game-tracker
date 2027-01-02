use askama::Template;
use crate::player::Player;
use std::collections::HashMap;
use uuid::Uuid;

#[derive(Template)]
#[template(path = "room/create.html")]
pub struct CreatePage {
    pub room_code: String,
    pub other_codes: String
}

#[derive(Template)]
#[template(path = "room/room.html")]
pub struct RoomPage<'a> {
    pub code: &'a String,
    pub players: &'a HashMap<Uuid, Player>,
    pub join_action: String,
    pub leave_action: String,
    pub start_action: String,
    pub session_code: String,
    pub room_link: String
}

#[derive(Template)]
#[template(path = "room/game.html")]
pub struct RunPage<'a> {
    pub code: &'a String,
    pub players: &'a HashMap<Uuid, Player>,
    pub order: &'a Vec<Uuid>,
    pub current_player: &'a Player,
    pub time: u64,
    pub socket_uri: String
}
