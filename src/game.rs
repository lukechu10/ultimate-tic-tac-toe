//! Data structures for representing the state of the game.

use std::fmt::{self, Display, Formatter};
use std::ops::{BitAnd, BitOr};

/// Represents a player in the game: either X or O. Player X always starts first.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Player {
    X,
    O,
}

/// Whether a board has a winner, is tied, or is still in progress. Can be used for both sub-boards and the main board.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HasWinner {
    Yes,
    Tie,
    InProgress,
}

/// Whether a board/game has a winner, is tied, or is still in progress. Can be used for both sub-boards and the main board.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WinState {
    X,
    O,
    Tie,
    InProgress,
}

impl Display for WinState {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        match self {
            WinState::X => write!(f, "X"),
            WinState::O => write!(f, "O"),
            WinState::Tie => write!(f, "T"),
            WinState::InProgress => write!(f, "."),
        }
    }
}

/// The game state.
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Game {
    /// Boards won by X.
    pub x_wins: BitBoard,
    /// Boards won by O.
    pub o_wins: BitBoard,
    /// Boards that are still open (not won by either player or tied).
    pub open: BitBoard,
    /// The 9 sub-boards of the game. Each sub-board is represented by a `Local` struct which contains the state of the sub-board for both players.
    pub board: [Local; 9],
    /// The player who is to move next.
    pub player_to_move: Player,
    /// The index of the next sub-board. If next player can only move in a specific sub-board, the
    /// value will be in the range of `0..9`. If next player can move anywhere, the value will be
    /// `9`.
    pub next_board: u8,
}

impl Default for Game {
    fn default() -> Self {
        Self {
            x_wins: BitBoard::default(),
            o_wins: BitBoard::default(),
            open: BitBoard(0b111111111),
            board: [Local::default(); 9],
            // Player X always starts.
            player_to_move: Player::X,
            // Initially can move anywhere.
            next_board: 9,
        }
    }
}

impl Game {
    /// Create a new [`Board`].
    pub fn new() -> Self {
        Self::default()
    }

    /// Returns the [`Board`] with the applied [`Move`] onto it. This does not change the original
    /// [`Board`]. This method also doesn't check if the move is valid in the context of the game
    /// state.
    ///
    /// Switches the next player to move.
    ///
    /// # Safety
    ///
    /// - `m` must be a valid [`Move`], meaning that the `major` field and the `minor` field must be
    ///   between `0` and `8` inclusive. Any value outside this range will cause undefined behavior.
    #[must_use = "advanced_state_unsafe does not modify original Board"]
    pub unsafe fn advance_state_unsafe(mut self, m: Move) -> Self {
        // SAFETY: range is guaranteed to be valid by the caller. `board` is of length 9 and m.major
        // is in range 0..9.
        let local = unsafe { self.board.get_unchecked_mut(m.major as usize) };

        match self.player_to_move {
            Player::X => {
                local.x = local.x.advance_bitfield_state(m.minor);
                self.player_to_move = Player::O;

                // Update the win bitboards to keep state in sync.
                // Since we know the major position of the move, we only need to recompute the win
                // state for one of the sub-boards. We also know the player so we only need to
                // re-compute the bitfield of the player and for open positions.
                if local.x.has_winner() == HasWinner::Yes {
                    self.x_wins.0 |= 1 << m.major;
                    self.open.0 &= !(1 << m.major);
                } else if local.x.0 | local.o.0 == 0b111111111 {
                    self.open.0 &= !(1 << m.major);
                }

                // Update `next_board` for next turn.
                // The next sub-board index is the same as the minor index for this turn.
                if self.open.0 & 1 << m.minor == 0 {
                    // The next sub-board has already been won. Next player can move anywhere.
                    self.next_board = 9;
                } else {
                    // The next sub-board has not been won. Next player can only move in this
                    // sub-board.
                    self.next_board = m.minor;
                }
            }
            Player::O => {
                local.o = local.o.advance_bitfield_state(m.minor);
                self.player_to_move = Player::X;

                // Update the win bitboards to keep state in sync. See above for more details.
                if local.o.has_winner() == HasWinner::Yes {
                    self.o_wins.0 |= 1 << m.major;
                    self.open.0 &= !(1 << m.major);
                } else if local.x.0 | local.o.0 == 0b111111111 {
                    self.open.0 &= !(1 << m.major);
                }

                // Update `next_board` for next turn. See above for more details.
                if self.open.0 & 1 << m.minor == 0 {
                    self.next_board = 9;
                } else {
                    self.next_board = m.minor;
                }
            }
        };

        self
    }

    /// Returns the [`Game`] with the applied [`Move`] onto it or `None` if the move is invalid.
    /// This does not change the original [`Board`].
    ///
    /// Switches the next player to move.
    ///
    /// For performance critical code, prefer [`advance_state_unsafe`] instead.
    pub fn advance_state(self, m: Move) -> Option<Self> {
        // First, check that Move major and minor indexes are in range 0..9.
        if m.major > 8 || m.minor > 8 {
            return None;
        }
        // Check that cell is open.
        let local = self.board[m.major as usize];
        let mask = 1 << m.minor;
        if local.x.0 & mask != 0 || local.o.0 & mask != 0 {
            return None;
        }
        // Check that the sub-board is the one the player is supposed to move in.
        if self.next_board != 9 && self.next_board != m.major {
            return None;
        }
        // Check that the sub-board has not already been won.
        let mask = 1 << m.major;
        if self.open.0 & mask == 0 {
            return None;
        }
        // Move is valid, advance the state.
        Some(unsafe { self.advance_state_unsafe(m) })
    }

    pub fn generate_moves_in_place<'a>(&self, moves: &'a mut [Move; 81]) -> &'a [Move] {
        let mut moves_ptr = moves.as_mut_ptr();
        match self.next_board {
            0..=8 => {
                // Can only move in a specific sub-board.
                let local = self.board[self.next_board as usize];
                let or = local.x.0 | local.o.0;
                for i in 0..=8 {
                    if or & 1 << i == 0 {
                        // SAFETY:
                        // This code path will be executed at most 9 times which is below
                        // the buffer size of 81.
                        // Initially, moves_ptr is pointing to the first element of the buffer.
                        // Therefore the first iteration of the loop will write to the first element
                        // of the buffer. Subsequent iterations will write to the next element and
                        // so forth but will never exceed the length of 81.
                        unsafe {
                            *moves_ptr = Move {
                                major: self.next_board,
                                minor: i,
                            };
                            moves_ptr = moves_ptr.add(1);
                        }
                    }
                }
            }
            9 => {
                // Can move in any open spot that is not already won.
                for i in 0..=8 {
                    if self.open.0 & 1 << i != 0 {
                        let local = self.board[i];
                        let or = local.x.0 | local.o.0;
                        // Sub-board is available. Generate moves for sub-board.
                        for j in 0..=8 {
                            if or & 1 << j == 0 {
                                // SAFETY:
                                // This code path will be executed at most 81 times which is equal
                                // the buffer size of 81.
                                // Initially, moves_ptr is pointing to the first element of the
                                // buffer. Therefore the first
                                // iteration of the loop will write to the first element
                                // of the buffer. Subsequent iterations will write to the next
                                // element and so forth but will
                                // never exceed the length of 81.
                                unsafe {
                                    *moves_ptr = Move {
                                        major: i as u8,
                                        minor: j,
                                    };
                                    moves_ptr = moves_ptr.add(1);
                                }
                            }
                        }
                    }
                }
            }
            _ => unreachable!("invalid value for self.next_board"),
        }

        // SAFETY: moves_ptr is pointing to an element of buf or address after the last element.
        // It is derived from moves.as_ptr().
        let len = unsafe { moves_ptr.offset_from(moves.as_ptr()) } as usize;
        unsafe { std::slice::from_raw_parts(moves.as_ptr(), len) }
    }

    pub fn generate_moves(&self) -> Vec<Move> {
        let mut buf = [Move::new(0, 0); 81];
        self.generate_moves_in_place(&mut buf).to_vec()
    }

    pub fn winner(&self) -> WinState {
        if self.x_wins.has_winner() == HasWinner::Yes {
            WinState::X
        } else if self.o_wins.has_winner() == HasWinner::Yes {
            WinState::O
        } else if self.open.0 == 0 {
            WinState::Tie
        } else {
            WinState::InProgress
        }
    }
}

impl Display for Game {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        for major_row in 0..3 {
            for minor_row in 0..3 {
                for major_col in 0..3 {
                    for minor_col in 0..3 {
                        let major = major_row * 3 + major_col;
                        let minor = minor_row * 3 + minor_col;

                        let local = self.board[major];
                        let mask = 1 << minor;
                        if local.x.0 & mask != 0 {
                            write!(f, "X")?;
                        } else if local.o.0 & mask != 0 {
                            write!(f, "O")?;
                        } else {
                            write!(f, "_")?;
                        }

                        write!(f, " ")?;
                    }
                    write!(f, "  ")?;
                }
                writeln!(f)?;
            }
            writeln!(f)?;
        }

        Ok(())
    }
}

#[derive(Default, Clone, Copy, PartialEq, Eq)]
pub struct Local {
    pub x: BitBoard,
    pub o: BitBoard,
}

impl Local {
    pub fn winner(&self) -> WinState {
        if self.x.has_winner() == HasWinner::Yes {
            WinState::X
        } else if self.o.has_winner() == HasWinner::Yes {
            WinState::O
        } else if self.x.0 | self.o.0 == 0b111111111 {
            WinState::Tie
        } else {
            WinState::InProgress
        }
    }
}

/// A `u16` bit board.
///
/// Only the first 9 bits are used for representing the board state.
/// `0` represents an empty cell, `1` represents an X.
///
/// The remaining bits are unused and should always be `0`.
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct BitBoard(pub u16);

impl Default for BitBoard {
    /// Default for a `BitBoard` is `0` (all cells are empty).
    fn default() -> Self {
        Self(0)
    }
}

impl BitBoard {
    /// Check if the bit board has a winning configuration.
    /// This is done by checking if the bit board matches one of the winning patterns.
    pub fn has_winner(self) -> HasWinner {
        const WIN_CONFIGURATIONS: [u16; 8] = [
            0b111000000,
            0b000111000,
            0b000000111,
            0b100100100,
            0b010010010,
            0b001001001,
            0b100010001,
            0b001010100,
        ];

        // Check for win.
        for win_config in WIN_CONFIGURATIONS.into_iter() {
            if self.0 & win_config == win_config {
                return HasWinner::Yes;
            }
        }
        // Check for tie.
        if self.0 == 0b111111111 {
            return HasWinner::Tie;
        }
        HasWinner::InProgress
    }

    /// Returns the bit board with the position of the move applied onto it. Does not change the
    /// original bit board.
    ///
    /// Internally, this function sets the bit corresponding to the position which should be in the
    /// range from `0` to `8` inclusive.
    #[must_use = "advanced_state does not modify original BitBoard"]
    #[inline(always)]
    pub fn advance_bitfield_state(self, pos: u8) -> Self {
        let bit = 1 << pos;
        Self(self.0 | bit)
    }
}

impl BitAnd for BitBoard {
    type Output = Self;

    fn bitand(self, rhs: Self) -> Self::Output {
        Self(self.0 & rhs.0)
    }
}

impl BitOr for BitBoard {
    type Output = Self;

    fn bitor(self, rhs: Self) -> Self::Output {
        Self(self.0 | rhs.0)
    }
}

/// Represents a position on the board. Does not store the player who applies the move.
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Move {
    /// The major index (position of the sub-board) of the move.
    /// Range can be assumed to be between 0 and 8 inclusive.
    pub major: u8,
    /// The minor index (position of the cell within a sub-board) of the move.
    /// Range can be assumed to be between 0 and 8 inclusive.
    pub minor: u8,
}

impl Move {
    /// Create a new [`Move`].
    ///
    /// # Panics
    /// This method panics if the major index is greater than 8 or the minor index is greater than
    /// 8.
    pub fn new(major: u8, minor: u8) -> Self {
        assert!(major <= 8);
        assert!(minor <= 8);
        Self { major, minor }
    }
}
