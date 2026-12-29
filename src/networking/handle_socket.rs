use axum::{
    extract::{
        ws::{Message, WebSocket, WebSocketUpgrade},
        State,
    },
    response::*,
};
use tokio::{
    sync::{
        broadcast::{self, error::RecvError},
        mpsc,
    },
    task::JoinHandle,
};

use super::{
    game_handling::*,
    game_holder::GameHolder,
    game_packets::{ClientMsg, ServerMsg},
    move_handling::{do_move, fetch_moves},
};

pub async fn handler(ws: WebSocketUpgrade, State(state): State<GameHolder>) -> Response {
    return ws.on_upgrade(|socket| handle_socket(socket, state));
}

// Everything the server knows about one websocket connection.
pub(crate) struct Conn {
    // Who this connection is, set by CreateGame / JoinGame.
    pub me: Option<String>,
    // The game this connection is in.
    pub room: Option<String>,
    // Everything for this client goes through here: replies and broadcasts.
    out: mpsc::UnboundedSender<ServerMsg>,
    room_fwd: Option<JoinHandle<()>>,
    lobby_fwd: Option<JoinHandle<()>>,
}

impl Conn {
    pub fn new(out: mpsc::UnboundedSender<ServerMsg>) -> Conn {
        return Conn {
            me: None,
            room: None,
            out,
            room_fwd: None,
            lobby_fwd: None,
        };
    }

    // Reply to this client only.
    pub fn send(&self, msg: ServerMsg) {
        let _ = self.out.send(msg);
    }

    pub fn error(&self, reason: impl Into<String>) {
        self.send(ServerMsg::Error {
            reason: reason.into(),
        });
    }

    pub fn watch_room(&mut self, url: String, rx: broadcast::Receiver<ServerMsg>) {
        self.unwatch_room();
        self.room = Some(url);
        self.room_fwd = Some(forward(rx, self.out.clone()));
    }

    pub fn unwatch_room(&mut self) {
        if let Some(f) = self.room_fwd.take() {
            f.abort();
        }
        self.room = None;
    }

    pub fn watch_lobby(&mut self, rx: broadcast::Receiver<ServerMsg>) {
        self.unwatch_lobby();
        self.lobby_fwd = Some(forward(rx, self.out.clone()));
    }

    pub fn unwatch_lobby(&mut self) {
        if let Some(f) = self.lobby_fwd.take() {
            f.abort();
        }
    }
}

impl Drop for Conn {
    fn drop(&mut self) {
        self.unwatch_room();
        self.unwatch_lobby();
    }
}

// Copy broadcasts into one client's outbox until either side goes away.
fn forward(
    mut rx: broadcast::Receiver<ServerMsg>,
    out: mpsc::UnboundedSender<ServerMsg>,
) -> JoinHandle<()> {
    return tokio::spawn(async move {
        loop {
            match rx.recv().await {
                Ok(msg) => {
                    if out.send(msg).is_err() {
                        break;
                    }
                }
                // We fell behind and skipped some messages. The next State is a
                // full snapshot, so the client still ends up correct.
                Err(RecvError::Lagged(_)) => continue,
                Err(RecvError::Closed) => break,
            }
        }
    });
}

pub async fn handle_socket(mut socket: WebSocket, game_holder: GameHolder) {
    let (out_tx, mut out_rx) = mpsc::unbounded_channel::<ServerMsg>();
    let mut conn = Conn::new(out_tx);

    loop {
        tokio::select! {
            // Something from the client.
            incoming = socket.recv() => {
                let Some(Ok(msg)) = incoming else {
                    break; // closed or broken
                };
                match msg {
                    Message::Text(text) => handle_text(&text, &mut conn, &game_holder),
                    Message::Close(_) => break,
                    _ => {} // ping/pong is handled by axum, binary is ignored
                }
            }
            // Something for the client: a reply or a broadcast.
            Some(msg) = out_rx.recv() => {
                let text = serde_json::to_string(&msg).unwrap();
                if socket.send(Message::Text(text)).await.is_err() {
                    break;
                }
            }
        }
    }
    // Dropping `conn` stops its forwarders, so the room's receiver count drops.
}

pub(crate) fn handle_text(text: &str, conn: &mut Conn, game_holder: &GameHolder) {
    let msg = match serde_json::from_str::<ClientMsg>(text) {
        Ok(msg) => msg,
        Err(e) => {
            // One bad message should not end the connection.
            conn.error(format!("bad message: {e}"));
            return;
        }
    };

    match msg {
        ClientMsg::CreateGame {
            player_id,
            color,
            ai,
            ai_vs_ai,
            public,
        } => create_game(conn, game_holder, player_id, color, ai, ai_vs_ai, public),
        ClientMsg::JoinGame { url, player_id } => join_game(conn, game_holder, url, player_id),
        ClientMsg::LeaveGame => conn.unwatch_room(),
        ClientMsg::Action { move_p, move_a } => {
            let (Some(url), Some(me)) = (&conn.room, &conn.me) else {
                return conn.error("join a game first");
            };
            if let Err(reason) = do_move(game_holder, url, me, &move_p, &move_a) {
                conn.error(reason);
            }
        }
        ClientMsg::FetchMoves { h, c, x, y, aggr } => {
            let (Some(url), Some(me)) = (&conn.room, &conn.me) else {
                return conn.error("join a game first");
            };
            match fetch_moves(game_holder, url, me, h, c, x, y, aggr) {
                Ok(moves) => conn.send(ServerMsg::Moves { moves }),
                Err(reason) => conn.error(reason),
            }
        }
        ClientMsg::ListLobbies => list_lobbies(conn, game_holder),
        ClientMsg::UnwatchLobbies => conn.unwatch_lobby(),
        ClientMsg::SendChatMsg { text } => send_chat(conn, game_holder, text),
    }
}
