use crate::{
    ai::chum_bucket::ChumBucket,
    networking::{
        game_holder::{ai_name, GameHolder},
        game_packets::{LastMove, RoomStatus},
    },
    rules::{game_board::Board, game_instance::Game, game_tile::Tile},
};
use serde::{Deserialize, Serialize};
use std::time::Duration;
const AI_THINK_TIME: Duration = Duration::from_millis(600);

#[derive(Debug, Clone, Deserialize, Serialize, PartialEq)]
pub struct MovementAction {
    board_colour: Tile,
    home_colour: Tile,
    x1: i8,
    y1: i8,
    x2: i8,
    y2: i8,
    aggr: bool,
    player: String,
}

impl MovementAction {
    pub fn new(
        b: Tile,
        h: Tile,
        x1: i8,
        y1: i8,
        x2: i8,
        y2: i8,
        a: bool,
        p: String,
    ) -> MovementAction {
        return MovementAction {
            board_colour: b,
            home_colour: h,
            x1: x1,
            y1: y1,
            x2: x2,
            y2: y2,
            aggr: a,
            player: p,
        };
    }
}

fn on_board(v: i8) -> bool {
    return (0..=3).contains(&v);
}

/// Play a full turn for the player `me` in game `url`, then tell everyone.
pub(crate) fn do_move(
    game_holder: &GameHolder,
    url: &str,
    me: &String,
    move_p: &MovementAction,
    move_a: &MovementAction,
) -> Result<(), String> {
    let mut rooms = game_holder.rooms.lock().unwrap();
    let room = rooms.get_mut(url).ok_or("that game no longer exists")?;

    match room.status() {
        RoomStatus::Waiting => return Err("waiting for an opponent".into()),
        RoomStatus::Finished => return Err("the game is over".into()),
        RoomStatus::InProgress => {}
    }

    let turn = room.game.get_turn();
    if room.game.is_player(me) != turn {
        return Err("it's not your turn".into());
    }

    apply_turn(&mut room.game, move_p, move_a, turn)?;
    room.last_move = Some(LastMove {
        move_p: move_p.clone(),
        move_a: move_a.clone(),
    });
    end_turn(&mut room.game, url);
    room.publish();
    drop(rooms);

    schedule_ai_if_its_turn(game_holder, url);
    return Ok(());
}

// Check and play both halves of a turn for `turn`'s side.
// On error the boards are left exactly as they were.
fn apply_turn(
    game: &mut Game,
    move_p: &MovementAction,
    move_a: &MovementAction,
    turn: Tile,
) -> Result<(), String> {
    for m in [move_p, move_a] {
        if ![m.x1, m.y1, m.x2, m.y2].into_iter().all(on_board) {
            return Err("move is off the board".into());
        }
    }

    //You may not move on a same coloured board.
    if move_p.board_colour == move_a.board_colour {
        return Err("the two moves must be on boards of different colours".into());
    }

    //In case the passive and aggressive move differ in size and direction.
    if move_p.x1 - move_p.x2 != move_a.x1 - move_a.x2
        || move_p.y1 - move_p.y2 != move_a.y1 - move_a.y2
    {
        return Err("both moves must have the same direction and length".into());
    }

    //In case the passive move is not made on your homeboard.
    if move_p.home_colour != turn {
        return Err("the passive move must be on one of your home boards".into());
    }

    let b4_p = *game
        .get_board(move_p.home_colour, move_p.board_colour)
        .ok_or("no such board")?;
    let b4_a = *game
        .get_board(move_a.home_colour, move_a.board_colour)
        .ok_or("no such board")?;

    //Both rocks must be yours. Checked before anything moves.
    if b4_p.get_state()[move_p.x1 as usize][move_p.y1 as usize] != turn
        || b4_a.get_state()[move_a.x1 as usize][move_a.y1 as usize] != turn
    {
        return Err("you can only move your own rocks".into());
    }

    let board_p = game
        .get_board(move_p.home_colour, move_p.board_colour)
        .unwrap();
    let moved_p = Tile::passive_move(board_p, (move_p.x1, move_p.y1), (move_p.x2, move_p.y2));

    let board_a = game
        .get_board(move_a.home_colour, move_a.board_colour)
        .unwrap();
    let moved_a = Tile::aggressive_move(board_a, (move_a.x1, move_a.y1), (move_a.x2, move_a.y2));

    //If either move fail we reset the board states.
    if !moved_p || !moved_a {
        game.get_board(move_p.home_colour, move_p.board_colour)
            .unwrap()
            .set_state(b4_p.get_state());
        game.get_board(move_a.home_colour, move_a.board_colour)
            .unwrap()
            .set_state(b4_a.get_state());
        return Err("illegal move".into());
    }
    return Ok(());
}

// Hand the turn over and check whether someone won.
fn end_turn(game: &mut Game, url: &str) {
    game.next_turn();
    println!(
        "Game {}, next: {:?}{}",
        url,
        game.get_turn(),
        game.display()
    );
    for board in game.get_boards() {
        let winner = Board::check_winner(&board);
        if winner != Tile::Empty {
            game.set_winner(&winner);
            println!("Winner for game {}: {:?}", url, winner);
            break;
        }
    }
}

// If it's ChumBucket's turn in `url`, let it move after a short pause.
pub(crate) fn schedule_ai_if_its_turn(game_holder: &GameHolder, url: &str) {
    let ai_color = {
        let rooms = game_holder.rooms.lock().unwrap();
        let Some(room) = rooms.get(url) else {
            return;
        };
        let turn = room.game.get_turn();
        if room.status() != RoomStatus::InProgress
            || room.game.is_player(&ai_name(turn).to_owned()) != turn
        {
            return;
        }
        turn
    };

    let game_holder = game_holder.clone();
    let url = url.to_owned();
    tokio::spawn(async move {
        tokio::time::sleep(AI_THINK_TIME).await;

        // Think on a copy, without holding the lock.
        let Some(mut game) = game_holder
            .rooms
            .lock()
            .unwrap()
            .get(&url)
            .map(|r| r.game.clone())
        else {
            return;
        };
        let (move_p, move_a) = ChumBucket::new().get_move(&mut game, ai_color);

        let mut rooms = game_holder.rooms.lock().unwrap();
        let Some(room) = rooms.get_mut(&url) else {
            return;
        };
        if room.status() != RoomStatus::InProgress || room.game.get_turn() != ai_color {
            return;
        }
        match apply_turn(&mut room.game, &move_p, &move_a, ai_color) {
            Ok(()) => {
                room.last_move = Some(LastMove { move_p, move_a });
                end_turn(&mut room.game, &url);
                room.publish();
                drop(rooms);
                schedule_ai_if_its_turn(&game_holder, &url);
            }
            Err(reason) => eprintln!("ChumBucket tried an illegal move in {}: {}", url, reason),
        }
    });
}

// Legal destinations for the rock at (x, y) on board (h, c).
// Empty when `me` may not move that rock right now.
pub(crate) fn fetch_moves(
    game_holder: &GameHolder,
    url: &str,
    me: &String,
    h: Tile,
    c: Tile,
    x: i8,
    y: i8,
    aggr: bool,
) -> Result<Vec<(i8, i8)>, String> {
    if !on_board(x) || !on_board(y) {
        return Err("position is off the board".into());
    }

    let mut rooms = game_holder.rooms.lock().unwrap();
    let room = rooms.get_mut(url).ok_or("that game no longer exists")?;

    let my_color = room.game.is_player(me);
    let allowed = room.status() == RoomStatus::InProgress //Started and not over.
        && my_color == room.game.get_turn() //Your turn.
        && (aggr || h == my_color); //Passive moves only on your home boards.

    let board = room.game.get_board(h, c).ok_or("no such board")?;

    //Must be your rock.
    if !allowed || board.get_state()[x as usize][y as usize] != my_color {
        return Ok(Vec::new());
    }
    return Ok(Tile::get_possible_moves(board, aggr, (x, y)));
}
