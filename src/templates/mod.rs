use askama::Template;
use crate::player::Player;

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
    pub code: &'a String,
    pub players: &'a Vec<Player>,
    pub join_action: String
}
