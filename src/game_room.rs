use crate::player::Player;
use std::collections::HashMap;
use uuid::Uuid;
use std::time::{SystemTime, UNIX_EPOCH};

#[derive(Clone, Debug, PartialEq)]
pub struct GameRoom {
    players: HashMap<Uuid, Player>,
    order: Vec<Uuid>,
    current_player: Option<usize>,
    past_turns: Vec<GameTurn>,
    current_turn: Option<GameTurn>,
    running: bool
}

impl GameRoom {
    pub fn new () -> Self {
        Self {
            players: HashMap::new(), 
            order: Vec::new(), 
            current_player: None, 
            past_turns: Vec::new(), 
            current_turn: None,
            running: false 
        }
    }

    /// Adds a new player to the room
    /// 
    /// Players can only be added while the game is not running.
    /// If the game is running, this does nothing.
    /// If the player's id already is in the room, this does nothing.
    /// 
    /// # Arguments
    /// 
    /// * `new_player` - The player to add.  
    ///
    pub fn add_player (&mut self, new_player: Player) {
        let players_id = new_player.get_id();

        if self.running || self.players.contains_key(&players_id) { return }

        self.players.insert(players_id, new_player);
        self.order.push(players_id);

        if self.current_player.is_none() {
            self.current_player = Some(0); // We have a player now, so they are the current
        }
    }

    pub fn player_count (&self) -> usize {
        self.players.len()
    }

    /// Sets the current player.
    /// 
    /// If the passed value of new_current_player is out of bounds, this method does nothing.
    /// 
    /// # Arguments
    /// 
    /// * `new_current_player` - The index of the new current player in `order`.
    /// 
    pub fn set_current_player (&mut self, new_current_player: usize) {
        if self.order.len() > new_current_player {
            self.current_player = Some(new_current_player);       
        }
    }

    pub fn get_current_player (&self) -> Option<&Player> {
        self.current_player
            .and_then(|i| self.order.get(i))
            .and_then(|i| self.players.get(i))
    }

    pub fn is_current_player (&self, check_id: &Uuid) -> bool {
        let Some(current) = self.current_player else { return false; };
        return self.order[current] == *check_id;
    }

    pub fn get_players (&self) -> &HashMap<Uuid, Player> {
        &self.players
    }

    pub fn remove_player (&mut self, player_id: &Uuid) {
        self.players.remove(player_id);

        if let Some(remove_index) = self.order.iter().position(|id| id == player_id) {
            let current_uuid = self.order[self.current_player.unwrap()];

            self.order.remove(remove_index);

            if self.order.is_empty() {
                self.current_player = None;
                if self.running {
                    self.end_current_turn();
                    self.running = false;
                }
            } else if let Some(curr) = self.current_player {
                if remove_index == curr {
                    let next_player = curr % self.order.len();
                    self.current_player = Some(next_player);
                    if self.running {
                        self.end_current_turn();
                        self.current_turn = Some(GameTurn::new(self.order[next_player]));
                    }
                } else {
                    self.current_player = self.order.iter().position(|id| *id == current_uuid);
                }
            }
        }
    }

    /// Advances to the next player in turn order
    /// 
    /// If the game is not running, or current_player is not set, this does nothing.
    pub fn advance_player (&mut self) {
        if self.running && let Some(current_player) = self.current_player {
            self.end_current_turn();
            let next_player = (current_player + 1) % self.order.len();
            self.current_player = Some(next_player);
            self.current_turn = Some(GameTurn::new(self.order[next_player]));
        }
    }

    fn end_current_turn (&mut self) {
        if let Some(mut turn) = self.current_turn.take() {
            turn.end();
            self.past_turns.push(turn);
        }
    }

    /// Sets the game as active, initalizing the first turn.
    /// 
    /// If the game is already running, this method does nothing.
    /// 
    /// # Panics
    /// 
    /// If there are no players in the room, this panics.
    pub fn start_game (&mut self) {
        if self.running { return }

        let Some(player_index) = self.current_player else {
            panic!("Current player is not set, for some reason");
        };

        self.running = true;

        self.current_turn = Some(GameTurn::new(self.order[player_index]));
    }

    pub fn is_running(&self) -> bool {
        self.running
    }

    pub fn get_order(&self) -> &Vec<Uuid> {
        &self.order
    }

    pub fn get_current_uuid(&self) -> Option<usize> {
        self.current_player
    }

    pub fn get_state_json(&self) -> Result<String, String> {
        if let Some(turn) = &self.current_turn {
            return Ok(serde_json::to_string(&turn).unwrap());
        } else {
            return Err("Something went wrong".into());
        }
    }
}

#[derive(Copy, Clone, Debug, PartialEq, serde::Serialize)]
struct GameTurn {
    player_id: Uuid,
    start: u64,
    end: Option<u64>
}

impl GameTurn {
    pub fn new(player_id: Uuid) -> GameTurn {
        GameTurn {player_id, start: GameTurn::get_current_timestamp(), end: None }
    }

    pub fn end(&mut self) {
        self.end = Some(GameTurn::get_current_timestamp());
    }

    fn get_current_timestamp () -> u64 {
        SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .expect("System clock is before UNIX_EPOCH")
                .as_millis() as u64
    }
}

#[cfg(test)]
mod tests;
