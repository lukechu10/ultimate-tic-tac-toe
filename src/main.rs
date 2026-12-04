use rand::rng;
use rand::seq::IndexedRandom;
use ultimate_tic_tac_toe::*;

fn main() {
    let mut total_move_counts = Vec::new();
    for _i in 0..100 {
        let mut board = Game::new();
        let mut moves = board.generate_moves();
        let mut winner = WinState::InProgress;

        let mut move_counts = Vec::new();

        let mut rng = rng();

        while !moves.is_empty() && winner == WinState::InProgress {
            let m = match board.player_to_move {
                Player::X => {
                    let mcts = MctsEngine::new();
                    mcts.initialize(board);
                    let (_iters, move_count) = mcts.run_search(1);
                    move_counts.push(move_count);
                    mcts.best_move()
                }
                Player::O => *moves.choose(&mut rng).expect("moves is not empty"),
            };
            board = board.advance_state(m).unwrap();
            moves = board.generate_moves();
            winner = board.winner();
        }
        let avg_move_count = move_counts.iter().sum::<u32>() / move_counts.len() as u32;
        println!(
            "Winner: {:?}\tAvg. move count: {}",
            board.winner(),
            avg_move_count
        );
        total_move_counts.push(avg_move_count);
    }
    let total_avg_move_count =
        total_move_counts.iter().sum::<u32>() / total_move_counts.len() as u32;
    println!("Total avg. move count: {}", total_avg_move_count);
}
