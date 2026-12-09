use std::{
    collections::HashMap,
    sync::{Arc, Mutex},
};

use crate::api::move_handling::MovementAction;
use super::game_instance::Game;

#[derive(Debug, Clone)]
pub struct GameHolder {
    pub games: Arc<Mutex<HashMap<String, Game>>>,
    pub moves: Arc<Mutex<HashMap<String, (MovementAction, MovementAction)>>>,
}

impl GameHolder {
    pub fn new() -> GameHolder {
        return GameHolder {
            games: Arc::new(Mutex::new(HashMap::new())),
            moves: Arc::new(Mutex::new(HashMap::new())),
        };
    }
}
