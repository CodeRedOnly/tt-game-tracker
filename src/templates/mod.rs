pub mod rooms;

use askama::Template;

#[derive(Template)]
#[template(path = "template.html")]
pub struct IndexPage {}

