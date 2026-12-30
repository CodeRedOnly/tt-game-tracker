use axum::{Router, routing::get};

use crate::{index, RoomsState};
use crate::controllers;


pub fn router () -> Router<RoomsState> {
    Router::new()
        .route("/", get(index))
        .merge(controllers::game_rooms::router())
}
