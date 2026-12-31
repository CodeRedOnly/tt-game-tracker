use crate::player::Player;
use std::collections::HashMap;
use uuid::Uuid;

#[derive(Clone, Debug, PartialEq)]
pub struct GameRoom {
    players: HashMap<Uuid, Player>,
    current_player: Option<Uuid>
}

impl GameRoom {
    pub fn new () -> Self {
        Self {players: HashMap::new(), current_player: None }
    }

    pub fn add_player (&mut self, new_player: Player) {
        let players_id = new_player.get_id();
        self.players.insert(players_id, new_player);
        if self.current_player.is_none() {
            self.current_player = Some(players_id); // We have a player now, so they are the current
        }
    }

    pub fn player_count (&self) -> usize {
        self.players.len()
    }

    pub fn set_current_player (&mut self, new_current_player: Uuid) {
        if self.players.contains_key(&new_current_player) {
            self.current_player = Some(new_current_player);        
        }
    }

    pub fn get_current_player (&self) -> Option<&Player> {
        self.current_player.and_then(|i| self.players.get(&i))
    }

    pub fn get_players (&self) -> &HashMap<Uuid, Player> {
        &self.players
    }

    pub fn remove_player (&mut self, player_id: &Uuid) {
        self.players.remove(player_id);
    }
}

#[cfg(test)]
mod tests;
