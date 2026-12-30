#[derive(Clone, Debug, PartialEq)]
pub struct Player {
    id: u32,
    pub name: String,
    color: String
}

impl Player {
    pub fn new (id: u32, name: String, color: String) -> Self {
        Self {id, name, color}
    }
}
