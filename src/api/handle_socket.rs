use crate::{
    api::{
        game_handling::{create_game, fetch_game},
        move_handling::*,
    },
    rules::game_holder::GameHolder,
};
use axum::{
    extract::{
        ws::{Message, WebSocket, WebSocketUpgrade},
        State,
    },
    response::*,
};

use super::{
    game_handling::{fetch_previous_moves, join_game},
    game_packets::GamePacket,
};

pub async fn handler(ws: WebSocketUpgrade, State(state): State<GameHolder>) -> Response {
    return ws.on_upgrade(|socket| handle_socket(socket, state));
}

pub async fn handle_socket(mut socket: WebSocket, game_holder: GameHolder) {
    while let Some(m_res) = socket.recv().await {
        let msg = if let Ok(m_res) = m_res {
            m_res
        } else {
            println!("Socket ded");
            return;
        };

        if let Message::Text(text) = msg {
            //println!("{}", text);
            let packet = match serde_json::from_str::<GamePacket>(&text) {
                Ok(packet) => packet,
                Err(e) => {
                    eprintln!("{e}");
                    return;
                }
            };

            match packet {
                //recieve and process movement action.
                GamePacket::Action {
                    url,
                    move_p,
                    move_a,
                } => {
                    do_move(&game_holder, &url, &move_p, &move_a).await;
                }
                //Create a new game.
                GamePacket::CreateGame { player_id, color } => {
                    create_game(&mut socket, player_id, &color, false, &game_holder).await;
                }
                GamePacket::CreateGameWithAI { player_id, color } => {
                    create_game(&mut socket, player_id, &color, true, &game_holder).await;
                }
                //Response on create a new game.
                GamePacket::GameCreated { url } => {
                    if socket.send(Message::Text(url)).await.is_err() {
                        return;
                    }
                }
                //Send current gamestate.
                GamePacket::FetchGame { url } => {
                    fetch_game(&mut socket, &url, &game_holder).await;
                }
                //Request to join a game.
                GamePacket::JoinGame { url, player_id } => {
                    join_game(&mut socket, &url, &player_id, &game_holder).await;
                }
                //Get possible moves.
                GamePacket::FetchMoves {
                    url,
                    h,
                    c,
                    x,
                    y,
                    aggr,
                    player,
                } => {
                    fetch_moves(
                        &mut socket,
                        &game_holder,
                        &url,
                        &h,
                        &c,
                        &x,
                        &y,
                        &aggr,
                        &player,
                    )
                    .await;
                }
                //Previously made moves.
                GamePacket::FetchPreviousMoves { url } => {
                    fetch_previous_moves(&mut socket, &game_holder, &url).await;
                }
                _ => unimplemented!(),
            }
        }
    }
}
