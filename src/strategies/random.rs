use rand::seq::IndexedRandom;

use crate::{
    game::{Game, Move},
    strategies::Strategy,
};

pub struct RandomStrategy;

impl Strategy for RandomStrategy {
    fn select_move(&mut self, game: Game) -> Move {
        let moves = game.generate_moves();
        let mut rng = rand::rng();
        *moves.choose(&mut rng).expect("moves is not empty")
    }
}
