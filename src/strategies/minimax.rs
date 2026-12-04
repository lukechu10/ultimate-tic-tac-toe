use crate::{
    game::{Game, Move, Player, WinState},
    strategies::Strategy,
};

pub struct MinimaxAlphaBetaStrategy {
    depth: u32,
}

impl MinimaxAlphaBetaStrategy {
    pub fn with_depth(depth: u32) -> Self {
        Self { depth }
    }
}

impl Strategy for MinimaxAlphaBetaStrategy {
    fn select_move(&mut self, game: Game) -> Move {
        let (best_move, _score) = minimax_alpha_beta(&game, self.depth, i32::MIN, i32::MAX);
        best_move.expect("There should be at least one valid move")
    }
}

fn minimax_alpha_beta(
    game: &Game,
    depth: u32,
    mut alpha: i32,
    mut beta: i32,
) -> (Option<Move>, i32) {
    if depth == 0 || game.winner() != WinState::InProgress {
        return (None, evaluate_game(game));
    }

    let mut best_move = None;

    match game.player_to_move {
        Player::X => {
            let mut max_eval = i32::MIN;
            for m in game.generate_moves() {
                let new_game = game.advance_state(m).unwrap();
                let (_move, eval) = minimax_alpha_beta(&new_game, depth - 1, alpha, beta);
                if eval > max_eval {
                    max_eval = eval;
                    best_move = Some(m);
                }
                alpha = alpha.max(eval);
                if beta <= alpha {
                    break; // Beta cut-off
                }
            }
            (best_move, max_eval)
        }
        Player::O => {
            let mut min_eval = i32::MAX;
            for m in game.generate_moves() {
                let new_game = game.advance_state(m).unwrap();
                let (_move, eval) = minimax_alpha_beta(&new_game, depth - 1, alpha, beta);
                if eval < min_eval {
                    min_eval = eval;
                    best_move = Some(m);
                }
                beta = beta.min(eval);
                if beta <= alpha {
                    break; // Alpha cut-off
                }
            }
            (best_move, min_eval)
        }
    }
}

fn evaluate_game(game: &Game) -> i32 {
    match game.winner() {
        WinState::X => 1000,
        WinState::O => -1000,
        WinState::Tie => 0,
        WinState::InProgress => {
            // Count number of local boards won. Apply weighting:
            // edge: x1, corner: x2, center: x4

            let mut score = 0;
            for (i, local_board) in game.board.iter().enumerate() {
                let multiplier = match i {
                    0 | 2 | 6 | 8 => 1, // corner
                    1 | 3 | 5 | 7 => 2, // edge
                    4 => 4,             // center
                    _ => 0,
                };
                let local_score = match local_board.winner() {
                    WinState::X => 1,
                    WinState::O => -1,
                    _ => 0,
                };
                score += local_score * multiplier;
            }

            score
        }
    }
}
