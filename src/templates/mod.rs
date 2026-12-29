use askama::Template;
use crate::game_room::GameRoom;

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
#[template(path = "join.html")]
pub struct JoinPage<'a> {
    pub room: Option<&'a GameRoom>
}
