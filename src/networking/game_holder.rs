use std::{
    collections::HashMap,
    sync::{Arc, Mutex},
    time::{Duration, Instant},
};

use tokio::sync::broadcast;

use super::game_packets::{LastMove, LobbyInfo, RoomStatus, ServerMsg};
use crate::rules::{game_instance::Game, game_tile::Tile};

// Placeholder `Game` uses for an empty seat.
pub(crate) const NO_PLAYER: &str = "None";

pub(crate) const CHUM_B: &str = "ChumBucketB";
pub(crate) const CHUM_W: &str = "ChumBucketW";

pub(crate) fn ai_name(color: Tile) -> &'static str {
    match color {
        Tile::Black => CHUM_B,
        Tile::White => CHUM_W,
        Tile::Empty => unreachable!("the AI needs a colour"),
    }
}

// How many messages a slow client may fall behind before it skips some.
// Every `State` is a full snapshot, so skipping is harmless for game state.
const ROOM_CHANNEL_SIZE: usize = 32;
const LOBBY_CHANNEL_SIZE: usize = 64;

// Rooms nobody is watching are removed after this long without activity.
const IDLE_TIMEOUT: Duration = Duration::from_secs(30 * 60);
const CLEANUP_INTERVAL: Duration = Duration::from_secs(60);

// One game plus everyone watching it.
pub(crate) struct Room {
    pub game: Game,
    pub last_move: Option<LastMove>,
    pub public: bool,
    pub tx: broadcast::Sender<ServerMsg>,
    pub last_active: Instant,
}

impl Room {
    pub fn new(public: bool) -> Room {
        let (tx, _) = broadcast::channel(ROOM_CHANNEL_SIZE);
        return Room {
            game: Game::new_game(),
            last_move: None,
            public,
            tx,
            last_active: Instant::now(),
        };
    }

    // Derived from the game, so it can never disagree with it.
    pub fn status(&self) -> RoomStatus {
        let (b, w) = self.game.get_players();
        if self.game.has_winner() {
            RoomStatus::Finished
        } else if b == NO_PLAYER || w == NO_PLAYER {
            RoomStatus::Waiting
        } else {
            RoomStatus::InProgress
        }
    }

    pub fn snapshot(&self) -> ServerMsg {
        return ServerMsg::State {
            game: self.game.clone(),
            last_move: self.last_move.clone(),
            status: self.status(),
        };
    }

    // Send the current state to everyone in the room.
    pub fn publish(&mut self) {
        self.last_active = Instant::now();
        // Err only means nobody is subscribed right now.
        let _ = self.tx.send(self.snapshot());
    }

    // The lobby browser row for this room, if it should be listed.
    pub fn lobby_info(&self, url: &str) -> Option<LobbyInfo> {
        if !self.public || self.status() != RoomStatus::Waiting {
            return None;
        }
        let (b, w) = self.game.get_players();
        let (host, open_color) = if b == NO_PLAYER {
            (w, Tile::Black)
        } else {
            (b, Tile::White)
        };
        return Some(LobbyInfo {
            url: url.to_owned(),
            host,
            open_color,
        });
    }
}

#[derive(Clone)]
pub struct GameHolder {
    pub(crate) rooms: Arc<Mutex<HashMap<String, Room>>>,
    // Lobby browser updates: LobbyOpened / LobbyClosed.
    pub(crate) lobby_tx: broadcast::Sender<ServerMsg>,
}

impl GameHolder {
    pub fn new() -> GameHolder {
        let (lobby_tx, _) = broadcast::channel(LOBBY_CHANNEL_SIZE);
        return GameHolder {
            rooms: Arc::new(Mutex::new(HashMap::new())),
            lobby_tx,
        };
    }

    pub fn spawn_cleanup(&self) {
        let holder = self.clone();
        tokio::spawn(async move {
            let mut tick = tokio::time::interval(CLEANUP_INTERVAL);
            loop {
                tick.tick().await;
                holder.remove_idle_rooms(IDLE_TIMEOUT);
            }
        });
    }

    pub(crate) fn remove_idle_rooms(&self, idle: Duration) {
        let mut rooms = self.rooms.lock().unwrap();
        let lobby_tx = &self.lobby_tx;
        rooms.retain(|url, room| {
            let keep = room.tx.receiver_count() > 0 || room.last_active.elapsed() < idle;
            if !keep {
                if room.lobby_info(url).is_some() {
                    let _ = lobby_tx.send(ServerMsg::LobbyClosed { url: url.clone() });
                }
                println!("Removed idle game: {}", url);
            }
            keep
        });
    }
}
