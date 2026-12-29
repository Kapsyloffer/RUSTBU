use super::move_handling::MovementAction;
use crate::rules::game_instance::Game;
use crate::rules::game_tile::Tile;
use serde::{Deserialize, Serialize};

// The last full turn, used for UI highlighting.
#[derive(Debug, Clone, Serialize)]
pub struct LastMove {
    pub move_p: MovementAction,
    pub move_a: MovementAction,
}

// One row in the lobby browser.
#[derive(Debug, Clone, Serialize)]
pub(crate) struct LobbyInfo {
    pub url: String,
    pub host: String,
    pub open_color: Tile, // the seat a joiner would get
}

// Where a room is in its lifecycle.
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub(crate) enum RoomStatus {
    Waiting,    // one seat open
    InProgress, // both seats taken, no winner yet
    Finished,   // game.winner is set
}

#[derive(Debug, Deserialize)]
#[serde(tag = "type")]
pub(crate) enum ClientMsg {
    //CreateGame, JoinGame, Action, Fetchmoves, Listlobbies, Chat
    //Call to create new game.
    CreateGame {
        player_id: String,
        color: Tile,
        #[serde(default)]
        ai: bool, // Play with Chumbucket?
        #[serde(default)]
        ai_vs_ai: bool, // Two Chumbuckets, used for TUI debugging
        #[serde(default)]
        public: bool, // List in the lobby browser?
    },

    //Request to join a game
    JoinGame {
        url: String,
        player_id: String,
    },
    LeaveGame,
    //Call to make a move.
    Action {
        move_p: MovementAction,
        move_a: MovementAction,
    },

    //Call to fetch moves from a rock on a given board
    FetchMoves {
        h: Tile,
        c: Tile,
        x: i8,
        y: i8,
        aggr: bool,
    },
    ListLobbies,
    UnwatchLobbies,
    SendChatMsg {
        text: String,
    },
}

#[derive(Debug, Serialize, Clone)]
#[serde(tag = "type")]
pub(crate) enum ServerMsg {
    //GameCreated(url), State(game, last_move, status), Moves, Chat, Error{reason]}
    //Response containing game url
    GameCreated {
        url: String,
    },
    //Empty = Spectator
    Joined {
        url: String,
        color: Tile,
    },
    //Send state on join and on every broadcast after change.
    State {
        game: Game,
        last_move: Option<LastMove>,
        status: RoomStatus,
    },
    //Reply to FetchMoves.
    Moves {
        moves: Vec<(i8, i8)>,
    },
    //Reply to ListLobbies.
    Lobbies {
        lobbies: Vec<LobbyInfo>,
    },
    //Broadcast new lobby to Lobby Watchers.
    LobbyOpened {
        lobby: LobbyInfo,
    },
    //Broadcast remove/finished game to lobbywatchers.
    LobbyClosed {
        url: String,
    },
    //Broadcast chat in game room.
    Chat {
        from: String,
        text: String,
    },

    // Error message, e.g. illegal move. Straight to jail.
    Error {
        reason: String,
    },
}
