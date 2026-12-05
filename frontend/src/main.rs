mod bot_worker;
mod match_state;

use match_state::{Controller, Match};
use sycamore::prelude::*;
use ultimate_tic_tac_toe::game::{Move, Player, WinState};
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

    let boards = (0..9)
        .map(|major| local_board(position, major))
        .collect::<Vec<_>>();

    view! {
        main(class="min-h-screen bg-stone-50 px-4 py-8 font-sans text-slate-900 scheme-only-light sm:px-8 sm:py-12") {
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
                        div(class="grid aspect-square grid-cols-3 grid-rows-3 gap-1.5 sm:gap-2.5", role="group", aria-label="Ultimate Tic-Tac-Toe board") {
                            (boards)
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
    let outcome = create_memo(move || position.get().game.board[major as usize].winner());
    let directed = create_memo(move || {
        let snapshot = position.get();
        snapshot.game.next_board == major && snapshot.board_is_open(major)
    });
    let cells = (0..9)
        .map(|minor| cell(position, Move::new(major, minor)))
        .collect::<Vec<_>>();
    view! {
        div(role="group", aria-label=move || {
            match outcome.get() {
                WinState::X => format!("Board {}: X won", major + 1),
                WinState::O => format!("Board {}: O won", major + 1),
                WinState::Tie => format!("Board {}: draw", major + 1),
                WinState::InProgress => format!("Board {}", major + 1),
            }
        }, class=move || {
            let border = if directed.get() {
                "border-blue-600 bg-blue-200 ring-1 ring-blue-600"
            } else {
                "border-slate-300 bg-slate-200"
            };
            format!("relative grid grid-cols-3 grid-rows-3 gap-px overflow-hidden rounded-md border {border}")
        }) {
            (cells)
            (match outcome.get() {
                WinState::InProgress => View::default(),
                result => {
                    let (label, color) = match result {
                        WinState::X => ("X", "bg-blue-50/95 text-blue-700"),
                        WinState::O => ("O", "bg-slate-100/95 text-slate-900"),
                        _ => ("Draw", "bg-stone-100/95 text-slate-600"),
                    };
                    view! {
                        div(aria-hidden="true", class=format!("pointer-events-none absolute inset-0 grid place-items-center text-lg font-semibold sm:text-4xl {color}")) { (label) }
                    }
                }
            })
        }
    }
}

fn cell(position: Signal<Match>, m: Move) -> View {
    let value = create_memo(move || position.get().mark_at(m));
    let playable = create_memo(move || position.get().can_click(m));
    view! {
        button(r#type="button", aria-label=move || {
            let label = value.get().map_or("empty", mark);
            format!("Board {}, cell {}: {label}", m.major + 1, m.minor + 1)
        }, disabled=move || !playable.get(), class=move || {
            let snapshot = position.get();
            let color = match value.get() {
                Some(Player::X) => "bg-white text-blue-700",
                Some(Player::O) => "bg-white text-slate-900",
                None if playable.get() => "cursor-pointer bg-white hover:bg-blue-50 active:bg-blue-100",
                None => "bg-slate-50",
            };
            let recent = if snapshot.last_move == Some(m) { "ring-1 ring-inset ring-slate-500" } else { "" };
            format!("grid min-h-0 min-w-0 place-items-center text-lg leading-none font-semibold transition-colors focus-visible:z-10 focus-visible:outline-2 focus-visible:-outline-offset-2 focus-visible:outline-blue-600 sm:text-3xl {color} {recent}")
        }, on_click=move |_| {
            let current = position.get_untracked();
            if current.can_click(m) && let Some(next) = current.play(m) {
                position.set(next);
            }
        }) {
            (value.get().map_or("", mark))
        }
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
