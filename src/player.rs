use uuid::Uuid;

#[derive(Clone, Debug, PartialEq)]
pub struct Player {
    id: Uuid,
    pub name: String,
    color: String
}

impl Player {
    pub fn new (name: String, color: String) -> Self {
        let id = Uuid::new_v4();
        return Self {id, name, color}
    }

    pub fn get_id (&self) -> Uuid {
        self.id.clone()
    }
}
