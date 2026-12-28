use std::time::Duration;

use serde_json::{json, Value};
use tokio::sync::mpsc::{self, UnboundedReceiver};

use super::{
    game_holder::GameHolder,
    game_packets::ServerMsg,
    handle_socket::{handle_text, Conn},
};

struct Client {
    conn: Conn,
    rx: UnboundedReceiver<ServerMsg>,
}

impl Client {
    fn new() -> Client {
        let (tx, rx) = mpsc::unbounded_channel();
        return Client {
            conn: Conn::new(tx),
            rx,
        };
    }

    fn send(&mut self, holder: &GameHolder, msg: Value) {
        handle_text(&msg.to_string(), &mut self.conn, holder);
    }

    async fn expect(&mut self, kind: &str) -> Value {
        let msg = tokio::time::timeout(Duration::from_secs(3), self.rx.recv())
            .await
            .expect("timed out waiting for a message")
            .expect("channel closed");
        let msg = serde_json::to_value(&msg).unwrap();
        assert_eq!(msg["type"], kind, "unexpected message: {msg}");
        return msg;
    }
}

#[tokio::test]
async fn join_is_broadcast_to_the_host() {
    let holder = GameHolder::new();
    let (mut a, mut b) = (Client::new(), Client::new());

    a.send(
        &holder,
        json!({"type": "CreateGame", "player_id": "alice", "color": "Black"}),
    );
    let url = a.expect("GameCreated").await["url"].clone();
    a.expect("Joined").await;
    assert_eq!(a.expect("State").await["status"], "Waiting");

    b.send(
        &holder,
        json!({"type": "JoinGame", "url": url, "player_id": "bob"}),
    );
    assert_eq!(b.expect("Joined").await["color"], "White");
    b.expect("State").await;

    // Alice never asked, but hears about it.
    assert_eq!(a.expect("State").await["status"], "InProgress");
}
