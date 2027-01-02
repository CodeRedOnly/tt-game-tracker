use std::collections::HashMap;
use rand::Rng;
use rand::prelude::IndexedRandom;
use tokio::sync::broadcast;

use crate::game_room::GameRoom;

const ALPHABET: &[u8] = b"ABCDEFGHJKLMNPQRSTUVWXYZ23456789";
const ROOM_CODE_LENGTH: usize = 4;
const SUCCESS_DELETE_STRING: &str = "Success";
const FAIL_DELETE_STRING: &str = "Game code not found";

#[derive(Clone)]
pub struct RoomsManager {
    active_rooms: HashMap<String, GameRoom>,
    broadcast_channels: HashMap<String, broadcast::Sender<String>>
}

impl RoomsManager {
    pub fn new () -> RoomsManager {
        Self { 
            active_rooms: HashMap::new(),
            broadcast_channels: HashMap::new()
        }
    }

    pub fn get_room_count (&self) -> usize {
        return self.active_rooms.len();
    }

    //Pre:  None
    //Post: Returns a randomly generated String that *could* be used in active_rooms
    pub fn generate_room_code () -> String {
        let mut rng = rand::rng();
        let mut room_code: String = String::new();

        for _ in 0..ROOM_CODE_LENGTH {
            room_code.push(*ALPHABET.choose(&mut rng).unwrap() as char);
        }

        return room_code;
    }

    pub fn init_room (&mut self) -> String {
        let room_code = loop {
            let trial_code = RoomsManager::generate_room_code();

            if !self.active_rooms.contains_key(&trial_code) {
                break trial_code;
            }
        };

        let game_room = GameRoom::new();
        self.active_rooms.insert(room_code.clone(), game_room);

        let (sender, _) = broadcast::channel::<String>(32);
        self.broadcast_channels.insert(room_code.clone(), sender);

        return room_code;
    }

    pub fn get_room_by_code (&self, room_code: &String) -> Option<&GameRoom> {
        self.active_rooms.get(room_code)
    }

    pub fn get_mut_room_by_code (&mut self, room_code: &String) -> Option<&mut GameRoom> {
        self.active_rooms.get_mut(room_code)
    }

    pub fn subscribe_to_channel_by_code(&self, room_code: &String) -> Option<broadcast::Receiver<String>> {
        match self.broadcast_channels.get(room_code) {
            Some(sender) => {
                return Some(sender.subscribe());
            },
            None => { return None }
        }
    }

    pub fn broadcast_state_to_channel_by_code(&self, room_code: &String) -> bool {
        match (
            self.active_rooms.get(room_code),
            self.broadcast_channels.get(room_code)
         ) {
            (Some(room), Some(sender)) => {
                if let Ok(state_string) = room.get_state_json() {
                    return sender.send(state_string).is_ok();
                } else { return false;}
            },
            _ => { return false; }
        }
    }

    pub fn destroy_room(&mut self, room_code: &String) -> Result <(), &str> {
        match self.active_rooms.remove(room_code) {
            Some(_) => Ok(()),
            None => Err(FAIL_DELETE_STRING)
        }
    }

    pub fn admin_get_all_room_codes (&self) -> String {
        let keys: Vec<String> = self.active_rooms.keys().cloned().collect();
        
        return keys.join(", ");
    }
}

#[cfg(test)]
mod tests;
