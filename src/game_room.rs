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

    fn add_player (&mut self, new_player: Player) {
        self.players.push(new_player);
        if self.current_player.is_none() {
            self.current_player = Some(0); // We have a player now, so they are the current
        }
    }

    fn player_count (&self) -> usize {
        self.players.len()
    }

    fn set_current_player (&mut self, new_current_player: usize) {
        if new_current_player < self.players.len() {
            self.current_player = Some(new_current_player);        
        }
    }

    fn get_current_player (&self) -> Option<&Player> {
        self.current_player.and_then(|i| self.players.get(i))
    }
}

#[cfg(test)]
mod tests;
