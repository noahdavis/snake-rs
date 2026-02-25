use std::{collections::VecDeque, time::Duration};

use rand::{RngExt, rngs::ThreadRng};
use raylib::prelude::*;

#[derive(Copy, Clone, PartialEq)]
enum BoardCell {
    Empty,
    Food,
    Player,
}

enum Direction {
    North,
    South,
    East,
    West,
}

#[derive(PartialEq, Debug)]
struct Location {
    x: usize,
    y: usize,
}

static WINDOW_WIDTH: i32 = 480;
static WINDOW_HEIGHT: i32 = 480;
static BOARD_WIDTH: usize = 20;
static BOARD_HEIGHT: usize = 20;
static BOARD_CELL_DIM: i32 = 20;
static BOARD_ORIGIN_X: i32 = (WINDOW_WIDTH - (BOARD_WIDTH as i32 * BOARD_CELL_DIM)) / 2;
static BOARD_ORIGIN_Y: i32 = BOARD_ORIGIN_X;
static MOVE_SPEED: Duration = Duration::from_millis(150);

struct GameState {
    board: Board,
    player_direction: Direction,
    next_move: f64,
    rng: ThreadRng,
    player_body: VecDeque<Location>,
}

impl GameState {
    fn player_head(&self) -> &Location {
        self.player_body.front().unwrap()
    }

    fn player_tail(&self) -> &Location {
        self.player_body.back().unwrap()
    }

    fn get_score(&self) -> u32 {
        self.player_body.len() as u32 - 1
    }

    fn init() -> Self {
        let mut game_state = GameState {
            board: [[BoardCell::Empty; BOARD_WIDTH]; BOARD_HEIGHT],
            player_direction: Direction::North,
            next_move: 0.0,
            rng: rand::rng(),
            player_body: VecDeque::<Location>::with_capacity(400),
        };

        game_state.player_body.push_back(Location { x: 10, y: 10 });

        game_state.board[game_state.player_head().x][game_state.player_head().y] =
            BoardCell::Player;

        let initial_food_location = get_valid_food_location(&game_state.board, &mut game_state.rng);

        game_state.board[initial_food_location.x][initial_food_location.y] = BoardCell::Food;

        game_state
    }
}

fn handle_input(game_state: &mut GameState, rl: &mut RaylibHandle) {
    if rl.is_key_down(KeyboardKey::KEY_UP) {
        game_state.player_direction = Direction::North;
    } else if rl.is_key_down(KeyboardKey::KEY_DOWN) {
        game_state.player_direction = Direction::South;
    } else if rl.is_key_down(KeyboardKey::KEY_LEFT) {
        game_state.player_direction = Direction::West;
    } else if rl.is_key_down(KeyboardKey::KEY_RIGHT) {
        game_state.player_direction = Direction::East;
    }
}

fn update_board(game_state: &mut GameState, new_x: usize, new_y: usize, should_grow: bool) {
    game_state.board[game_state.player_tail().x][game_state.player_tail().y] = BoardCell::Empty;
    game_state.board[new_x][new_y] = BoardCell::Player;
    game_state
        .player_body
        .push_front(Location { x: new_x, y: new_y });

    if !should_grow {
        game_state.player_body.pop_back();
    }
}

fn is_valid_food_location(location: &Location, board: &Board) -> bool {
    if board[location.x][location.y] != BoardCell::Empty {
        return false;
    }
    let directions = [
        (-1, -1),
        (-1, 0),
        (-1, 1),
        (0, -1),
        (0, 0),
        (0, 1),
        (1, -1),
        (1, 0),
        (1, 1),
    ];

    for (d_row, d_col) in directions {
        let new_row = location.x as isize + d_row;
        let new_col = location.y as isize + d_col;

        if new_row >= 0 && new_col >= 0 {
            if let Some(cell) = board
                .get(new_row as usize)
                .and_then(|r| r.get(new_col as usize))
            {
                if *cell != BoardCell::Empty {
                    return false;
                }
            }
        }
    }

    true
}

fn get_valid_food_location(board: &Board, rng: &mut ThreadRng) -> Location {
    loop {
        let new_food_location = Location {
            x: rng.random_range(0..BOARD_WIDTH),
            y: rng.random_range(0..BOARD_HEIGHT),
        };

        if is_valid_food_location(&new_food_location, board) {
            break new_food_location;
        }
    }
}

fn update_food(game_state: &mut GameState, new_x: usize, new_y: usize) -> bool {
    if game_state.board[new_x][new_y] == BoardCell::Food {
        let new_food_location = get_valid_food_location(&game_state.board, &mut game_state.rng);

        game_state.board[new_food_location.x][new_food_location.y] = BoardCell::Food;

        true
    } else {
        false
    }
}

fn is_next_move_valid(game_state: &GameState) -> bool {
    let (d_x, d_y) = match game_state.player_direction {
        Direction::North => (0, -1),
        Direction::South => (0, 1),
        Direction::East => (1, 0),
        Direction::West => (-1, 0),
    };

    let player_head = game_state.player_head();

    let new_x = player_head.x as i32 + d_x;
    if new_x < 0 || new_x >= BOARD_WIDTH as i32 {
        return false;
    }

    let new_y = player_head.y as i32 + d_y;
    if new_y < 0 || new_y >= BOARD_HEIGHT as i32 {
        return false;
    }

    if game_state.board[new_x as usize][new_y as usize] == BoardCell::Player {
        return false;
    }

    true
}

// Return true if next frame would result in a losing state
fn update_game_state(game_state: &mut GameState, rl: &mut RaylibHandle) -> bool {
    let time = rl.get_time();

    if game_state.next_move < time {
        if !is_next_move_valid(game_state) {
            return true;
        }

        let (new_x, new_y) = match game_state.player_direction {
            Direction::North => (game_state.player_head().x, game_state.player_head().y - 1),
            Direction::South => (game_state.player_head().x, game_state.player_head().y + 1),
            Direction::East => (game_state.player_head().x + 1, game_state.player_head().y),
            Direction::West => (game_state.player_head().x - 1, game_state.player_head().y),
        };

        let should_grow = update_food(game_state, new_x, new_y);

        update_board(game_state, new_x, new_y, should_grow);

        game_state.next_move = time + MOVE_SPEED.as_secs_f64();
    }

    false
}

fn draw_game(game_state: &GameState, rl: &mut RaylibHandle, thread: &RaylibThread) {
    let current_fps = rl.get_fps();

    let mut d = rl.begin_drawing(thread);

    d.clear_background(Color::WHITE);

    d.draw_text(&format!("FPS: {current_fps}"), 12, 12, 10, Color::BLACK);
    d.draw_text(
        &format!("SCORE: {}", game_state.get_score()),
        300,
        12,
        20,
        Color::BLACK,
    );

    draw_board(&game_state.board, &mut d);
}

fn draw_board(board: &Board, d: &mut RaylibDrawHandle) {
    for x in 0..BOARD_WIDTH {
        for y in 0..BOARD_HEIGHT {
            match board[x][y] {
                BoardCell::Empty => {
                    d.draw_rectangle_lines(
                        BOARD_ORIGIN_X + (x as i32 * BOARD_CELL_DIM) as i32,
                        BOARD_ORIGIN_Y + (y as i32 * BOARD_CELL_DIM) as i32,
                        BOARD_CELL_DIM,
                        BOARD_CELL_DIM,
                        Color::BLACK,
                    );
                }
                BoardCell::Food => {
                    d.draw_rectangle(
                        BOARD_ORIGIN_X + (x as i32 * BOARD_CELL_DIM) as i32,
                        BOARD_ORIGIN_Y + (y as i32 * BOARD_CELL_DIM) as i32,
                        BOARD_CELL_DIM,
                        BOARD_CELL_DIM,
                        Color::RED,
                    );
                }
                BoardCell::Player => {
                    d.draw_rectangle(
                        BOARD_ORIGIN_X + (x as i32 * BOARD_CELL_DIM) as i32,
                        BOARD_ORIGIN_Y + (y as i32 * BOARD_CELL_DIM) as i32,
                        BOARD_CELL_DIM,
                        BOARD_CELL_DIM,
                        Color::BLACK,
                    );
                }
            }
        }
    }
}

type Board = [[BoardCell; BOARD_WIDTH]; BOARD_HEIGHT];

fn play_game(mut game_state: GameState, rl: &mut RaylibHandle, thread: &RaylibThread) {
    while !rl.window_should_close() {
        handle_input(&mut game_state, rl);
        let game_over = update_game_state(&mut game_state, rl);

        if game_over {
            return;
        }

        draw_game(&game_state, rl, &thread);
    }
}

fn draw_game_over(text: &str, rl: &mut RaylibHandle, thread: &RaylibThread) {
    let current_fps = rl.get_fps();

    let mut d = rl.begin_drawing(thread);

    d.clear_background(Color::WHITE);

    d.draw_text(&format!("FPS: {current_fps}"), 12, 12, 10, Color::BLACK);
    d.draw_text(text, 120, 200, 40, Color::BLACK);
    d.draw_text("Press 'C' to start a new game", 120, 240, 20, Color::BLACK);
}

fn draw_menu(text: &str, rl: &mut RaylibHandle, thread: &RaylibThread) {
    while !rl.window_should_close() {
        if rl.is_key_down(KeyboardKey::KEY_C) {
            return;
        }

        draw_game_over(text, rl, thread);
    }
}

fn main() {
    let (mut rl, thread) = raylib::init()
        .size(WINDOW_WIDTH, WINDOW_HEIGHT)
        .title("Snake")
        .build();

    rl.set_target_fps(60);

    draw_menu("SNAKE", &mut rl, &thread);

    while !rl.window_should_close() {
        let game_state = GameState::init();
        play_game(game_state, &mut rl, &thread);

        draw_menu("GAME OVER", &mut rl, &thread);
    }
}
