use std::io::Write;

use ultimate_tic_tac_toe::game::{Game, Player, WinState};
use ultimate_tic_tac_toe::strategies::Strategy;
use ultimate_tic_tac_toe::*;

fn main() {
    let games_to_play = 100;

    let mut x_wins = 0;
    let mut o_wins = 0;
    let mut ties = 0;

    println!("Playing {games_to_play} games of Ultimate Tic-Tac-Toe...");

    for _i in 0..games_to_play {
        let mut game = Game::new();

        let mut x_strategy = strategies::mcts::MctsStrategy::new(1);
        let mut o_strategy = strategies::mcts::MctsStrategy::new(30);

        while game.winner() == WinState::InProgress {
            let strategy: &mut dyn Strategy = match game.player_to_move {
                Player::X => &mut x_strategy,
                Player::O => &mut o_strategy,
            };
            let m = strategy.select_move(game);
            game = game.advance_state(m).unwrap();
        }

        print!("{}", game.winner());
        match game.winner() {
            WinState::X => x_wins += 1,
            WinState::O => o_wins += 1,
            WinState::Tie => ties += 1,
            _ => {}
        }
        std::io::stdout().lock().flush().unwrap();
    }

    println!("\nX wins: {x_wins}, O wins: {o_wins}, Ties: {ties}");
}
