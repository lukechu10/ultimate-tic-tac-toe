mod bot_worker;
mod match_state;

use match_state::{Controller, Match};
use sycamore::prelude::*;
use ultimate_tic_tac_toe::game::{BitBoard, Move, Player, WinState};
use wasm_bindgen::JsCast;

fn mark(player: Player) -> &'static str {
    match player {
        Player::X => "X",
        Player::O => "O",
    }
}

fn turn_message(position: Match) -> String {
    let player = mark(position.game.player_to_move);
    match position.game.winner() {
        WinState::X => "X wins the match".into(),
        WinState::O => "O wins the match".into(),
        WinState::Tie => "The match is a draw".into(),
        WinState::InProgress if position.controller().bot().is_some() => {
            format!("{player} is thinking…")
        }
        WinState::InProgress => format!("{player} to move"),
    }
}

fn board_message(position: Match) -> String {
    if position.game.winner() != WinState::InProgress {
        "Start a new match to play again.".into()
    } else if position.game.next_board == 9 {
        "Play in any open board.".into()
    } else {
        format!(
            "Play in the highlighted board ({}).",
            position.game.next_board + 1
        )
    }
}

fn previous_move_message(position: Match) -> Option<String> {
    let elapsed_ms = position.last_bot_time_ms?;
    let player = position.mark_at(position.last_move?)?;
    let duration = if elapsed_ms < 1.0 {
        "less than 1 ms".into()
    } else if elapsed_ms < 1000.0 {
        format!("{elapsed_ms:.0} ms")
    } else {
        format!("{:.2} s", elapsed_ms / 1000.0)
    };
    Some(format!(
        "Last move: {} thought for {duration}",
        mark(player)
    ))
}

#[component]
fn App() -> View {
    let selected = create_signal([Controller::HUMAN, Controller::MCTS_100K]);
    let position = create_signal(Match::new(selected.get_untracked()));
    let bot_failed = create_signal(false);

    create_effect(move || {
        let snapshot = position.get();
        if snapshot.game.winner() != WinState::InProgress || snapshot.controller().bot().is_none() {
            return;
        }
        let done = move |m: Option<bot_worker::BotMove>| {
            if let Some(next) = m.and_then(|m| snapshot.play_bot(m.position, m.elapsed_ms)) {
                position.set(next);
            } else {
                bot_failed.set(true);
            }
        };
        if bot_worker::request_move(snapshot.controller(), snapshot.game, done).is_err() {
            bot_failed.set(true);
        }
    });

    let match_line = create_selector(move || {
        let game = position.get().game;
        winning_line(game.winner(), game.x_wins, game.o_wins)
    });
    let boards = (0..9)
        .map(|major| local_board(position, major))
        .collect::<Vec<_>>();

    view! {
        main(class="min-h-screen bg-stone-50 px-4 py-8 font-sans text-slate-900 scheme-only-light sm:px-8 sm:py-12") {
            style { (include_str!("board.css")) }
            div(class="mx-auto max-w-5xl") {
                header(class="mb-6 border-b border-slate-200 pb-5 sm:mb-8") {
                    h1(class="text-3xl font-semibold tracking-tight sm:text-5xl") { "Ultimate Tic-Tac-Toe" }
                    p(class="mt-2 text-sm text-slate-600") { "Win three small boards in a row." }
                }
                div(class="grid gap-8 lg:grid-cols-[minmax(0,1fr)_18rem] lg:items-start lg:gap-12") {
                    section(aria-label="Match", class="min-w-0") {
                        div(role="status", class="mb-4 min-h-11") {
                            div(class="flex flex-wrap items-baseline gap-x-3") {
                                p(class="text-base font-semibold", data-testid="turn-status") {
                                    (if bot_failed.get() { "Bot search failed".into() } else { turn_message(position.get()) })
                                }
                                (if let Some(message) = previous_move_message(position.get()) {
                                    view! { p(class="text-xs text-slate-600 tabular-nums") { (message) } }
                                } else {
                                    View::default()
                                })
                            }
                            p(class="mt-0.5 text-sm text-slate-600") {
                                (if bot_failed.get() { "Start a new match to retry or change strategies.".into() } else { board_message(position.get()) })
                            }
                        }
                        div(class="relative isolate grid aspect-square grid-cols-3 grid-rows-3 gap-2 sm:gap-3", role="group", aria-label="Ultimate Tic-Tac-Toe board") {
                            (boards)
                            (grid_lines(true))
                            (winning_strike(match_line.get(), true))
                        }
                    }
                    aside(class="grid gap-6 border-t border-slate-200 pt-6 lg:border-t-0 lg:border-l lg:pt-0 lg:pl-6") {
                        section(aria-label="Match setup") {
                            h2(class="text-base font-semibold") { "Match setup" }
                            p(class="mt-1 mb-5 text-sm text-slate-600") { "X always goes first." }
                            div(class="grid gap-4 sm:grid-cols-2 lg:grid-cols-1") {
                                (player_control(selected, position, Player::X))
                                (player_control(selected, position, Player::O))
                            }
                            button(r#type="button", class="mt-5 w-full cursor-pointer rounded-md bg-slate-900 px-4 py-2.5 text-sm font-medium text-white transition-colors hover:bg-slate-700 focus-visible:outline-2 focus-visible:outline-offset-3 focus-visible:outline-blue-600", on_click=move |_| {
                                bot_failed.set(false);
                                position.set(Match::new(selected.get_untracked()));
                            }) { "Start new match" }
                            p(class="mt-2 min-h-5 text-xs text-slate-600") {
                                (if selected.get() != position.get().players { "Changes apply when you start a new match." } else { "" })
                            }
                        }
                        section(class="border-t border-slate-200 pt-4") {
                            h2(class="text-sm font-semibold") { "How to play" }
                            p(class="mt-2 text-sm leading-relaxed text-slate-600") {
                                "Your cell sends your opponent to the matching small board. If it’s won or drawn, they can play in any open board. Win three small boards in a row to win the game."
                            }
                        }
                    }
                }
                footer(class="mt-8 flex flex-wrap items-center gap-x-3 gap-y-2 border-t border-slate-200 pt-4 text-sm text-slate-600") {
                    a(href="https://github.com/lukechu10/ultimate-tic-tac-toe", target="_blank", rel="noopener noreferrer", class="underline underline-offset-4 hover:text-slate-900 focus-visible:outline-2 focus-visible:outline-offset-4 focus-visible:outline-blue-600") {
                        "Source on GitHub"
                    }
                    span(aria-hidden="true") { "·" }
                    a(href="https://sycamore.dev", target="_blank", rel="noopener noreferrer", class="underline underline-offset-4 hover:text-slate-900 focus-visible:outline-2 focus-visible:outline-offset-4 focus-visible:outline-blue-600") {
                        "Built with Sycamore"
                    }
                }
            }
        }
    }
}

fn player_control(
    selected: Signal<[Controller; 2]>,
    position: Signal<Match>,
    player: Player,
) -> View {
    let index = usize::from(player == Player::O);
    let name = mark(player);
    let id = format!("player-{name}");
    let initial = selected.get_untracked()[index];
    let options = Controller::OPTIONS
        .iter()
        .enumerate()
        .map(|(index, (label, _))| {
            view! { option(value=index.to_string(), selected=initial == Controller(index)) { (*label) } }
        })
        .collect::<Vec<_>>();
    view! {
        div {
            label(r#for=id.clone(), class="mb-1.5 block text-sm font-medium") { (format!("Player {name}")) }
            select(id=id, class="w-full cursor-pointer rounded-md border border-slate-300 bg-white px-2.5 py-2 text-sm focus-visible:outline-2 focus-visible:outline-blue-600", on_change=move |event: web_sys::Event| {
                let select = event.target().unwrap().unchecked_into::<web_sys::HtmlSelectElement>();
                let choice = select.selected_index();
                if (0..Controller::OPTIONS.len() as i32).contains(&choice) {
                    selected.update(|players| players[index] = Controller(choice as usize));
                }
            }) { (options) }
            p(class="mt-1.5 text-xs text-slate-600") { (format!("Current: {}", position.get().players[index].label())) }
        }
    }
}

fn local_board(position: Signal<Match>, major: u8) -> View {
    let result = create_selector(move || {
        let local = position.get().game.board[major as usize];
        let outcome = local.winner();
        (outcome, winning_line(outcome, local.x, local.o))
    });
    let available = create_selector(move || position.get().board_is_open(major));
    let cells = (0..9)
        .map(|minor| cell(position, Move::new(major, minor)))
        .collect::<Vec<_>>();
    view! {
        div(role="group", aria-label=move || {
            match result.get().0 {
                WinState::X => format!("Board {}: X won", major + 1),
                WinState::O => format!("Board {}: O won", major + 1),
                WinState::Tie => format!("Board {}: draw", major + 1),
                WinState::InProgress => format!("Board {}", major + 1),
            }
        }, class=move || {
            let wash = match result.get().0 {
                WinState::X => "bg-blue-50",
                WinState::O => "bg-slate-200/55",
                _ if available.get() => "bg-amber-100/80",
                _ => "bg-transparent",
            };
            format!("relative isolate grid min-h-0 min-w-0 grid-cols-3 grid-rows-3 rounded-[18%_14%_16%_12%] motion-safe:transition-colors motion-safe:duration-200 {wash}")
        }) {
            (cells)
            (grid_lines(false))
            (match result.get().0 {
                WinState::X | WinState::O => {
                    let (player, wash) = if result.get().0 == WinState::X {
                        (Player::X, "bg-blue-50/80")
                    } else {
                        (Player::O, "bg-stone-100/80")
                    };
                    view! {
                        div(aria-hidden="true", class=format!("board-result pointer-events-none absolute inset-0 z-[15] grid place-items-center rounded-[18%_14%_16%_12%] {wash}")) {
                            (ink_mark(player, true))
                        }
                    }
                }
                _ => View::default(),
            })
            (winning_strike(result.get().1, false))
            (if result.get().0 == WinState::Tie {
                view! {
                    div(aria-hidden="true", class="board-result pointer-events-none absolute inset-0 z-20 grid place-items-center rounded-[18%_14%_16%_12%] bg-stone-100/95 text-sm font-medium text-slate-600 sm:text-lg") { "Draw" }
                }
            } else {
                View::default()
            })
        }
    }
}

fn cell(position: Signal<Match>, m: Move) -> View {
    let value = create_selector(move || position.get().mark_at(m));
    let playable = create_selector(move || position.get().can_click(m));
    let recent = create_selector(move || position.get().last_move == Some(m));
    view! {
        button(r#type="button", aria-label=move || {
            let label = value.get().map_or("empty", mark);
            format!("Board {}, cell {}: {label}", m.major + 1, m.minor + 1)
        }, disabled=move || !playable.get(), class=move || {
            let tint = if playable.get() {
                "cursor-pointer hover:bg-amber-200/55 motion-safe:active:scale-95"
            } else if recent.get() {
                "bg-slate-200 ring-1 ring-inset ring-slate-500"
            } else {
                "bg-transparent"
            };
            format!("relative z-1 m-0.5 grid min-h-0 min-w-0 place-items-center rounded-[26%] motion-safe:transition motion-safe:duration-150 focus-visible:outline-2 focus-visible:-outline-offset-2 focus-visible:outline-blue-600 {tint}")
        }, on_click=move |_| {
            let current = position.get_untracked();
            if current.can_click(m) && let Some(next) = current.play(m) {
                position.set(next);
            }
        }) {
            (value.get().map_or_else(View::default, |player| ink_mark(player, false)))
        }
    }
}

fn grid_lines(major: bool) -> View {
    let (lines, width, color) = if major {
        (
            "M 100 3 V 297 M 200 3 V 297 M 3 100 H 297 M 3 200 H 297",
            "2.4",
            "text-slate-500/85",
        )
    } else {
        (
            "M 100 18 V 282 M 200 18 V 282 M 18 100 H 282 M 18 200 H 282",
            "1.2",
            "text-slate-400/75",
        )
    };
    view! {
        svg(aria-hidden="true", class=format!("pointer-events-none absolute inset-0 z-10 size-full {color}"), viewBox="0 0 300 300", fill="none") {
            path(d=lines, stroke="currentColor", strokeWidth=width, strokeLinecap="round", vectorEffect="non-scaling-stroke")
        }
    }
}

fn winning_line(outcome: WinState, x: BitBoard, o: BitBoard) -> Option<(Player, u8, u8)> {
    let (player, marks) = match outcome {
        WinState::X => (Player::X, x.0),
        WinState::O => (Player::O, o.0),
        _ => return None,
    };
    const LINES: [[u8; 3]; 8] = [
        [0, 1, 2],
        [3, 4, 5],
        [6, 7, 8],
        [0, 3, 6],
        [1, 4, 7],
        [2, 5, 8],
        [0, 4, 8],
        [2, 4, 6],
    ];
    LINES.into_iter().find_map(|[start, middle, end]| {
        let mask = (1 << start) | (1 << middle) | (1 << end);
        (marks & mask == mask).then_some((player, start, end))
    })
}

fn winning_strike(line: Option<(Player, u8, u8)>, major: bool) -> View {
    let Some((player, start, end)) = line else {
        return View::default();
    };
    let center = |index: u8| (f32::from(index % 3) + 0.5, f32::from(index / 3) + 0.5);
    let (x1, y1) = center(start);
    let (x2, y2) = center(end);
    let dx = (x2 - x1) * 0.13;
    let dy = (y2 - y1) * 0.13;
    let path_data = format!(
        "M {:.2} {:.2} L {:.2} {:.2}",
        x1 - dx,
        y1 - dy,
        x2 + dx,
        y2 + dy
    );
    let (layer, halo, width, level) = if major {
        ("z-30", "9", "5", "match")
    } else {
        ("z-20 opacity-50", "5", "2.5", "local")
    };
    let color = if player == Player::X {
        "text-blue-700"
    } else {
        "text-slate-800"
    };
    view! {
        svg(aria-hidden="true", data-winning-line=level, class=format!("winning-strike pointer-events-none absolute inset-0 size-full {layer} {color}"), viewBox="0 0 3 3", fill="none") {
            path(d=path_data.clone(), pathLength="1", stroke="white", strokeWidth=halo, strokeLinecap="round", vectorEffect="non-scaling-stroke")
            path(d=path_data, pathLength="1", stroke="currentColor", strokeWidth=width, strokeLinecap="round", vectorEffect="non-scaling-stroke")
        }
    }
}

fn ink_mark(player: Player, large: bool) -> View {
    let size = if large {
        "size-2/5"
    } else {
        "size-3/5"
    };
    let color = if player == Player::X {
        "text-blue-700"
    } else {
        "text-slate-800"
    };
    let strokes = match player {
        Player::X => view! {
            path(d="M 13 12 Q 24 25 37 38", pathLength="1")
            path(d="M 37 13 Q 24 25 12 37", pathLength="1")
        },
        Player::O => view! {
            path(d="M 27 9 C 13 7 8 17 9 28 C 10 39 21 43 31 39 C 40 35 43 24 38 15 C 35 11 30 9 27 9", pathLength="1")
        },
    };
    view! {
        svg(aria-hidden="true", class=format!("ink-mark pointer-events-none {size} {color}"), viewBox="0 0 50 50", fill="none", stroke="currentColor", strokeWidth="4.2", strokeLinecap="round", strokeLinejoin="round") {
            (strokes)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn winning_line_uses_the_winners_marks_for_rows_columns_and_diagonals() {
        assert_eq!(
            winning_line(WinState::X, BitBoard(0b000111000), BitBoard(0)),
            Some((Player::X, 3, 5))
        );
        assert_eq!(
            winning_line(WinState::O, BitBoard(0), BitBoard(0b100100100)),
            Some((Player::O, 2, 8))
        );
        assert_eq!(
            winning_line(WinState::O, BitBoard(0), BitBoard(0b001010100)),
            Some((Player::O, 2, 6))
        );
        assert_eq!(winning_line(WinState::Tie, BitBoard(0), BitBoard(0)), None);
    }
}

fn main() {
    console_error_panic_hook::set_once();
    if let Some(window) = web_sys::window() {
        if let Some(document) = window.document() {
            document.set_title("Ultimate Tic-Tac-Toe");
        }
        sycamore::render(App);
    }
}
