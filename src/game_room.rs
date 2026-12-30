use crate::player::Player;

#[derive(Clone, Debug, PartialEq)]
pub struct GameRoom {
    players: Vec<Player>,
    current_player: Option<usize>
}

impl GameRoom {
    pub fn new () -> Self {
        Self {players: Vec::new(), current_player: None }
    }

    pub fn add_player (&mut self, new_player: Player) {
        self.players.push(new_player);
        if self.current_player.is_none() {
            self.current_player = Some(0); // We have a player now, so they are the current
        }
    }

    pub fn player_count (&self) -> usize {
        self.players.len()
    }

    pub fn set_current_player (&mut self, new_current_player: usize) {
        if new_current_player < self.players.len() {
            self.current_player = Some(new_current_player);        
        }
    }

    pub fn get_current_player (&self) -> Option<&Player> {
        self.current_player.and_then(|i| self.players.get(i))
    }

    pub fn get_players (&self) -> &Vec<Player> {
        &self.players
    }
}

#[cfg(test)]
mod tests;
