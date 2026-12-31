use super::*;
use uuid::uuid;

#[test]
fn new_room_has_no_players () {
    let game_room = GameRoom::new();
    assert_eq!(0, game_room.player_count());
}

#[test]
fn can_add_new_player () {
    let mut game_room = GameRoom::new();
    let p1 = Player::new(String::from("Scotty"), String::from("Red"));
    game_room.add_player(p1.clone());

    assert_eq!(1, game_room.player_count());
}

#[test]
fn player_persists_after_add () {
    let mut game_room = GameRoom::new();
    let p1 = Player::new(String::from("Scotty"), String::from("Red"));
    game_room.add_player(p1.clone());

    assert_eq!(Some(&p1), game_room.get_current_player());
}


#[test]
fn player_lookup_works_for_get_current_player () {
    let mut game_room = GameRoom::new();
    let p1 = Player::new(String::from("Scotty"), String::from("Red"));
    let p2 = Player::new(String::from("Michael"), String::from("Blue"));
    game_room.add_player(p1.clone());
    game_room.add_player(p2.clone());

    assert_eq!(2, game_room.player_count());

    assert_eq!(Some(&p1), game_room.get_current_player());

    let mut new_index = p2.get_id();
    game_room.set_current_player(new_index);

    assert_eq!(Some(&p2), game_room.get_current_player());

    new_index = p1.get_id();
    game_room.set_current_player(new_index);

    assert_eq!(Some(&p1), game_room.get_current_player());

    new_index = uuid!("67e55044-10b1-426f-9247-bb680e5fe0c8"); //This is the sample UUID from the documentation
    game_room.set_current_player(new_index);

    assert_eq!(Some(&p1), game_room.get_current_player());
}

#[test]
fn empty_rooms_dont_error () {
    let mut game_room = GameRoom::new();

    assert_eq!(0, game_room.player_count());
    assert_eq!(None, game_room.get_current_player());

    game_room.set_current_player(uuid!("67e55044-10b1-426f-9247-bb680e5fe0c8"));
    assert_eq!(None, game_room.get_current_player());
}
