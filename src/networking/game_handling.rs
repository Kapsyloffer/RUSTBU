use super::{
    game_holder::{GameHolder, Room, CHUM_B, CHUM_W, NO_PLAYER},
    game_packets::{LobbyInfo, ServerMsg},
    handle_socket::Conn,
    move_handling::schedule_ai_if_its_turn,
};
use crate::{
    networking::game_holder::ai_name,
    rules::{game_instance::Game, game_tile::Tile},
};

const MAX_NAME_LEN: usize = 32;
const MAX_CHAT_LEN: usize = 500;

// Names the server uses internally can't be taken by players.
fn check_player_id(player_id: &str) -> Result<(), String> {
    if player_id.trim().is_empty() {
        return Err("player_id is empty".into());
    }
    if player_id.chars().count() > MAX_NAME_LEN {
        return Err(format!(
            "player_id is longer than {MAX_NAME_LEN} characters"
        ));
    }
    if [NO_PLAYER, CHUM_W, CHUM_B].contains(&player_id) {
        return Err(format!("player_id '{player_id}' is reserved"));
    }
    return Ok(());
}

pub(crate) fn create_game(
    conn: &mut Conn,
    game_holder: &GameHolder,
    player_id: String,
    color: Tile,
    ai: bool,
    ai_vs_ai: bool,
    public: bool,
) {
    if let Err(reason) = check_player_id(&player_id) {
        return conn.error(reason);
    }
    if color == Tile::Empty {
        return conn.error("color must be Black or White");
    }

    let mut rooms = game_holder.rooms.lock().unwrap();

    // Random urls basically never collide, but check anyway.
    let url = loop {
        let url = Game::generate_url();
        if !rooms.contains_key(&url) {
            break url;
        }
    };

    let mut room = Room::new(public);
    if !ai_vs_ai {
        room.game.add_player(player_id.clone(), Some(color));
    }
    for seat in [Tile::Black, Tile::White] {
        if ai_vs_ai || (ai && seat != color) {
            room.game.add_player(ai_name(seat).to_owned(), Some(seat));
        }
    }
    // No seat = Spectate
    let color = room.game.is_player(&player_id);

    // Subscribe before anything is published, so nothing is missed.
    let rx = room.tx.subscribe();
    conn.send(ServerMsg::GameCreated { url: url.clone() });
    conn.send(ServerMsg::Joined {
        url: url.clone(),
        color,
    });
    conn.send(room.snapshot());

    if let Some(lobby) = room.lobby_info(&url) {
        let _ = game_holder.lobby_tx.send(ServerMsg::LobbyOpened { lobby });
    }

    rooms.insert(url.clone(), room);
    drop(rooms);

    println!("{} created game: {}", player_id, url);
    conn.me = Some(player_id);
    conn.watch_room(url.clone(), rx);

    // If the player picked White, the AI is Black and moves first.
    schedule_ai_if_its_turn(game_holder, &url);
}

pub(crate) fn join_game(conn: &mut Conn, game_holder: &GameHolder, url: String, player_id: String) {
    if let Err(reason) = check_player_id(&player_id) {
        return conn.error(reason);
    }

    let mut rooms = game_holder.rooms.lock().unwrap();
    let Some(room) = rooms.get_mut(&url) else {
        return conn.error(format!("no game '{url}'"));
    };

    let was_listed = room.lobby_info(&url).is_some();

    // Already seated (e.g. after a refresh): just reconnect to the seat.
    // Otherwise take a free seat, or watch as a spectator.
    let mut color = room.game.is_player(&player_id);
    let took_seat = color == Tile::Empty && room.game.add_player(player_id.clone(), None);
    if took_seat {
        color = room.game.is_player(&player_id);

        // Tell the people already in the room that someone sat down.
        room.publish();
        if was_listed && room.lobby_info(&url).is_none() {
            let _ = game_holder
                .lobby_tx
                .send(ServerMsg::LobbyClosed { url: url.clone() });
        }
        println!("{} joined {} as {:?}", player_id, url, color);
    }

    // Subscribe after that broadcast (so we don't get it twice) but before the
    // lock is released (so we can't miss the next one).
    let rx = room.tx.subscribe();
    conn.send(ServerMsg::Joined {
        url: url.clone(),
        color,
    });
    conn.send(room.snapshot());
    drop(rooms);

    conn.me = Some(player_id);
    conn.watch_room(url, rx);
}

pub(crate) fn list_lobbies(conn: &mut Conn, game_holder: &GameHolder) {
    let rooms = game_holder.rooms.lock().unwrap();
    let lobbies: Vec<LobbyInfo> = rooms
        .iter()
        .filter_map(|(url, room)| room.lobby_info(url))
        .collect();

    // Lobby events are only sent while the rooms lock is held, so subscribing
    // here means no update falls between the list and the subscription.
    let rx = game_holder.lobby_tx.subscribe();
    drop(rooms);

    conn.send(ServerMsg::Lobbies { lobbies });
    conn.watch_lobby(rx);
}

pub(crate) fn send_chat(conn: &mut Conn, game_holder: &GameHolder, text: String) {
    let (Some(url), Some(me)) = (&conn.room, &conn.me) else {
        return conn.error("join a game first");
    };
    let text = text.trim();
    if text.is_empty() {
        return;
    }
    if text.chars().count() > MAX_CHAT_LEN {
        return conn.error(format!(
            "chat messages are limited to {MAX_CHAT_LEN} characters"
        ));
    }

    let rooms = game_holder.rooms.lock().unwrap();
    let Some(room) = rooms.get(url) else {
        return conn.error("that game no longer exists");
    };
    let _ = room.tx.send(ServerMsg::Chat {
        from: me.clone(),
        text: text.to_owned(),
    });
}
