pub mod mcts;
pub mod minimax;
pub mod random;

use crate::game::{Game, Move};

pub trait Strategy {
    /// Find the best move for the current player in the given game state.
    ///
    /// The caller should ensure that the game is not in a terminal state before calling this function.
    fn select_move(&mut self, game: Game) -> Move;
}
