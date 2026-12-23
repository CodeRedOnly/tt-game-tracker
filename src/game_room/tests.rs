use super::*;

#[test]
fn new_room_has_no_players () {
    let game_room = GameRoom::new(String::from("1234"));
    assert_eq!(0, game_room.player_count());
}

#[test]
fn can_add_new_player () {
    let mut game_room = GameRoom::new(String::from("1234"));
    let p1 = Player::new(1, String::from("Scotty"), String::from("Red"));
    game_room.add_player(p1.clone());

    assert_eq!(1, game_room.player_count());
}

#[test]
fn player_persists_after_add () {
    let mut game_room = GameRoom::new(String::from("1234"));
    let p1 = Player::new(1, String::from("Scotty"), String::from("Red"));
    game_room.add_player(p1.clone());

    assert_eq!(Some(&p1), game_room.get_current_player());
}


#[test]
fn player_indexing_works_for_get_current_player () {
    let mut game_room = GameRoom::new(String::from("1234"));
    let p1 = Player::new(1, String::from("Scotty"), String::from("Red"));
    let p2 = Player::new(2, String::from("Michael"), String::from("Blue"));
    game_room.add_player(p1.clone());
    game_room.add_player(p2.clone());

    assert_eq!(2, game_room.player_count());

    assert_eq!(Some(&p1), game_room.get_current_player());

    let mut new_index = 1usize;
    game_room.set_current_player(new_index);

    assert_eq!(Some(&p2), game_room.get_current_player());

    new_index = 0usize;
    game_room.set_current_player(new_index);

    assert_eq!(Some(&p1), game_room.get_current_player());

    new_index = 5usize;
    game_room.set_current_player(new_index);

    assert_eq!(Some(&p1), game_room.get_current_player());
}

#[test]
fn empty_rooms_dont_error () {
    let mut game_room = GameRoom::new(String::from("1234"));

    assert_eq!(0, game_room.player_count());
    assert_eq!(None, game_room.get_current_player());

    game_room.set_current_player(0);
    assert_eq!(None, game_room.get_current_player());
}
