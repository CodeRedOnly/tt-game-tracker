use crate::player::Player;

pub struct GameRoom {
    game_code: String,
    players: Vec<Player>,
    current_player: Option<usize>
}

impl GameRoom {
    fn new (game_code: String) -> Self {
        Self { game_code, players: Vec::new(), current_player: None }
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
