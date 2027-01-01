use askama::Template;
use crate::player::Player;
use std::collections::HashMap;
use uuid::Uuid;

#[derive(Template)]
#[template(path = "template.html")]
pub struct IndexPage {}

#[derive(Template)]
#[template(path = "create.html")]
pub struct CreatePage {
    pub room_code: String,
    pub other_codes: String
}

#[derive(Template)]
#[template(path = "room.html")]
pub struct RoomPage<'a> {
    pub code: &'a String,
    pub players: &'a HashMap<Uuid, Player>,
    pub join_action: String,
    pub leave_action: String,
    pub session_code: String
}
