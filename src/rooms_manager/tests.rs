use super::*;

#[test]
fn initial_manager_is_empty () {
    let manager = RoomsManager::new();

    assert_eq!(manager.get_room_count(), 0);
}

#[test]
fn can_make_a_room () {
    let mut manager = RoomsManager::new();

    manager.init_room();

    assert_eq!(manager.get_room_count(), 1);

    manager.init_room();

    assert_eq!(manager.get_room_count(), 2);
}

#[test]
fn can_retrieve_room () {
    let mut manager = RoomsManager::new();

    let room_code = manager.init_room();

    //I'm inside the module, so I *should* be able to do this I think?
    assert_eq!(manager.get_room_by_code(&room_code), manager.active_rooms.get(&room_code));
    assert!(manager.get_room_by_code(&room_code).is_some());
}

#[test]
fn retrieving_wrong_rooms_doesnt_crash () {
    let mut manager = RoomsManager::new();

    assert_eq!(manager.get_room_by_code(&String::from("1234")), None);

    manager.init_room();

    let wrong_room_code = loop {
        let temp_room_code = RoomsManager::generate_room_code();

        if !manager.active_rooms.contains_key(&temp_room_code) {
            break temp_room_code;
        }
    };

    assert_eq!(manager.get_room_by_code(&wrong_room_code), None);
}

#[test]
fn can_retrieve_mutable_room () {
    let mut manager = RoomsManager::new();

    let room_code = manager.init_room();

    assert!(manager.get_mut_room_by_code(&room_code).is_some());
}

#[test]
fn retrieving_wrong_rooms_doesnt_crash_mutably () {
    let mut manager = RoomsManager::new();

    assert_eq!(manager.get_mut_room_by_code(&String::from("1234")), None);

    manager.init_room();

    let wrong_room_code = loop {
        let temp_room_code = RoomsManager::generate_room_code();

        if !manager.active_rooms.contains_key(&temp_room_code) {
            break temp_room_code;
        }
    };

    assert_eq!(manager.get_mut_room_by_code(&wrong_room_code), None);
}

#[test]
fn can_delete_rooms () {
    let mut manager = RoomsManager::new();
    let room_code = manager.init_room();

    assert!(manager.get_room_by_code(&room_code).is_some());
    assert!(manager.destroy_room(&room_code).is_ok());
    assert!(!manager.get_room_by_code(&room_code).is_some());
}

#[test]
fn gracefully_fail_deleting_non_existant_rooms () {
    let mut manager = RoomsManager::new();

    assert_eq!(manager.destroy_room(&String::from("1234")).unwrap_err(), FAIL_DELETE_STRING);

}

#[test]
fn removing_rooms_decreases_active_count () {
    let mut manager = RoomsManager::new();

    assert_eq!(manager.get_room_count(), 0);

    let room_code = manager.init_room();

    assert_eq!(manager.get_room_count(), 1);

    let room_code_2 = manager.init_room();

    assert_eq!(manager.get_room_count(), 2);

    manager.destroy_room(&room_code).unwrap();

    assert_eq!(manager.get_room_count(), 1);

    manager.destroy_room(&room_code_2).unwrap();

    assert_eq!(manager.get_room_count(), 0);
}
