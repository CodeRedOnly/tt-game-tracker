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
fn players_cannot_be_added_twice () {
    let mut game_room = GameRoom::new();
    let p1 = Player::new(String::from("Scotty"), String::from("Red"));

    game_room.add_player(p1.clone());
    game_room.add_player(p1.clone());

    assert_eq!(1, game_room.player_count());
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

    game_room.set_current_player(1usize);

    assert_eq!(Some(&p2), game_room.get_current_player());

    game_room.set_current_player(0usize);

    assert_eq!(Some(&p1), game_room.get_current_player());

    game_room.set_current_player(6usize);

    assert_eq!(Some(&p1), game_room.get_current_player());
}

#[test]
fn empty_rooms_dont_error () {
    let mut game_room = GameRoom::new();

    assert_eq!(0, game_room.player_count());
    assert_eq!(None, game_room.get_current_player());

    game_room.set_current_player(1usize);
    assert_eq!(None, game_room.get_current_player());
}

#[test]
fn players_cannot_add_when_running () {
    let mut game_room = GameRoom::new();
    let p1 = Player::new(String::from("Scotty"), String::from("Red"));
    let p2 = Player::new(String::from("Michael"), String::from("Blue"));

    game_room.add_player(p1);
    game_room.start_game();
    game_room.add_player(p2);

    assert_eq!(1, game_room.player_count());
}

#[test]
fn remove_players_while_not_running () {
    let mut game_room = GameRoom::new();

    let p1 = Player::new(String::from("Scotty"), String::from("Red"));
    let p2 = Player::new(String::from("Michael"), String::from("Blue"));

    game_room.add_player(p1.clone());
    game_room.add_player(p2.clone());
    assert_eq!(2, game_room.player_count());

    game_room.remove_player(&p1.get_id());
    assert_eq!(1, game_room.player_count());
    assert!(game_room.get_players().get(&p2.get_id()).is_some());
    assert!(game_room.get_players().get(&p1.get_id()).is_none());

    game_room.remove_player(&p2.get_id());
    assert_eq!(0, game_room.player_count());
    assert!(game_room.get_players().is_empty());
}

