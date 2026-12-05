use ultimate_tic_tac_toe::{
    game::{Game, Move, Player, WinState},
    strategies::{
        Strategy, mcts::MctsStrategy, minimax::MinimaxAlphaBetaStrategy, random::RandomStrategy,
    },
};

#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Controller(pub usize);

impl Controller {
    pub const HUMAN: Self = Self(0);
    pub const MCTS_100K: Self = Self(2);

    // The index is shared by the player selectors and the worker protocol.
    pub const OPTIONS: [(&'static str, Option<Bot>); 9] = [
        ("Human", None),
        ("MCTS · 10,000 moves", Some(Bot::Mcts(10_000))),
        ("MCTS · 100,000 moves", Some(Bot::Mcts(100_000))),
        ("MCTS · 1,000,000 moves", Some(Bot::Mcts(1_000_000))),
        ("MCTS · 10,000,000 moves", Some(Bot::Mcts(10_000_000))),
        ("Minimax · depth 6", Some(Bot::Minimax(6))),
        ("Minimax · depth 8", Some(Bot::Minimax(8))),
        ("Minimax · depth 10", Some(Bot::Minimax(10))),
        ("Random", Some(Bot::Random)),
    ];

    pub fn label(self) -> &'static str {
        Self::OPTIONS[self.0].0
    }

    pub fn bot(self) -> Option<Bot> {
        Self::OPTIONS[self.0].1
    }
}

#[derive(Clone, Copy)]
pub enum Bot {
    Mcts(u32),
    Minimax(u32),
    Random,
}

impl Bot {
    pub fn select_move(self, game: Game) -> Move {
        match self {
            Self::Mcts(moves) => {
                MctsStrategy::with_time_and_iter_budget(0, moves).select_move(game)
            }
            Self::Minimax(depth) => MinimaxAlphaBetaStrategy::with_depth(depth).select_move(game),
            Self::Random => RandomStrategy.select_move(game),
        }
    }
}

#[derive(Clone, Copy)]
pub struct Match {
    pub game: Game,
    pub players: [Controller; 2],
    pub last_move: Option<Move>,
    pub last_bot_time_ms: Option<f64>,
}

impl Match {
    pub fn new(players: [Controller; 2]) -> Self {
        Self {
            game: Game::new(),
            players,
            last_move: None,
            last_bot_time_ms: None,
        }
    }

    pub fn controller(self) -> Controller {
        self.players[usize::from(self.game.player_to_move == Player::O)]
    }

    pub fn board_is_open(self, major: u8) -> bool {
        self.game.winner() == WinState::InProgress
            && (self.game.next_board == 9 || self.game.next_board == major)
            && self.game.open.0 & (1 << major) != 0
    }

    pub fn can_click(self, m: Move) -> bool {
        self.controller() == Controller::HUMAN
            && self.board_is_open(m.major)
            && self.mark_at(m).is_none()
    }

    pub fn mark_at(self, m: Move) -> Option<Player> {
        let local = self.game.board[m.major as usize];
        let mask = 1 << m.minor;
        if local.x.0 & mask != 0 {
            Some(Player::X)
        } else if local.o.0 & mask != 0 {
            Some(Player::O)
        } else {
            None
        }
    }

    pub fn play(self, m: Move) -> Option<Self> {
        if self.game.winner() != WinState::InProgress {
            return None;
        }
        Some(Self {
            game: self.game.advance_state(m)?,
            last_move: Some(m),
            last_bot_time_ms: None,
            ..self
        })
    }

    pub fn play_bot(self, m: Move, elapsed_ms: f64) -> Option<Self> {
        let mut next = self.play(m)?;
        next.last_bot_time_ms = Some(elapsed_ms);
        Some(next)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ultimate_tic_tac_toe::game::BitBoard;

    #[test]
    fn human_move_sends_opponent_to_correct_board() {
        let opening = Match::new([Controller::HUMAN; 2]);
        let first = Move::new(0, 4);
        assert!(opening.can_click(first));
        let next = opening.play(first).unwrap();
        assert_eq!(next.game.player_to_move, Player::O);
        assert!(next.can_click(Move::new(4, 0)));
        assert!(next.play(Move::new(3, 0)).is_none());
    }

    #[test]
    fn random_bot_plays_a_legal_move() {
        let game = Game::new().advance_state(Move::new(4, 4)).unwrap();
        let chosen = Bot::Random.select_move(game);
        assert_eq!(chosen.major, 4);
        assert!(game.advance_state(chosen).is_some());
    }

    #[test]
    fn timing_applies_only_to_the_previous_move() {
        let opening = Match::new([Controller::MCTS_100K, Controller::HUMAN]);
        assert_eq!(opening.last_bot_time_ms, None);
        let after_bot = opening.play_bot(Move::new(0, 4), 123.0).unwrap();
        assert_eq!(after_bot.last_bot_time_ms, Some(123.0));
        let after_human = after_bot.play(Move::new(4, 0)).unwrap();
        assert_eq!(after_human.last_bot_time_ms, None);
    }

    #[test]
    fn bot_turns_and_finished_matches_lock_the_board() {
        let mut game = Match::new([Controller(1), Controller::HUMAN]);
        let first = Move::new(0, 4);
        assert!(!game.can_click(first));
        assert!(game.play(first).is_some());
        game.game.x_wins = BitBoard(0b111);
        assert!(!game.board_is_open(0));
        assert!(game.play(first).is_none());
    }
}
