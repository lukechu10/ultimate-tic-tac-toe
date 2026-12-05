use js_sys::{Array, Float64Array, Uint16Array};
use sycamore::prelude::on_cleanup;
use ultimate_tic_tac_toe::game::{BitBoard, Game, Local, Move, Player, WinState};
use wasm_bindgen::{JsCast, prelude::*};
use web_sys::{Blob, BlobPropertyBag, MessageEvent, Url, Worker, WorkerOptions, WorkerType};

use crate::match_state::Controller;

// Load the same WASM in a dedicated context. main() only renders on the window.
const WORKER_SOURCE: &str = r#"
self.onmessage = async ({ data: [moduleUrl, strategy, position] }) => {
    try {
        const { default: init, bot_move } = await import(moduleUrl);
        await init();
        const start = performance.now();
        const cell = bot_move(strategy, position);
        const elapsedMs = performance.now() - start;
        self.postMessage(new Float64Array([cell, elapsedMs]));
    } catch (error) {
        console.error('Bot search failed:', error);
        self.postMessage(null);
    }
};
"#;

pub struct BotMove {
    pub position: Move,
    pub elapsed_ms: f64,
}

impl BotMove {
    fn from_message(value: JsValue) -> Option<Self> {
        let values = value.dyn_into::<Float64Array>().ok()?;
        if values.length() != 2 {
            return None;
        }
        let cell = values.get_index(0);
        let elapsed_ms = values.get_index(1);
        if !(0.0..81.0).contains(&cell)
            || cell.fract() != 0.0
            || !elapsed_ms.is_finite()
            || elapsed_ms < 0.0
        {
            return None;
        }
        let cell = cell as u8;
        Some(Self {
            position: Move::new(cell / 9, cell % 9),
            elapsed_ms,
        })
    }
}

pub fn request_move(
    controller: Controller,
    game: Game,
    done: impl Fn(Option<BotMove>) + Clone + 'static,
) -> Result<(), JsValue> {
    let document = web_sys::window().unwrap().document().unwrap();
    let base = document
        .base_uri()?
        .ok_or_else(|| JsValue::from_str("Missing base URL"))?;
    let module_url = Url::new_with_base("frontend.js", &base)?.href();
    let source = Array::of1(&JsValue::from_str(WORKER_SOURCE));
    let properties = BlobPropertyBag::new();
    properties.set_type("text/javascript");
    let blob = Blob::new_with_str_sequence_and_options(&source, &properties)?;
    let url = Url::create_object_url_with_blob(&blob)?;
    let options = WorkerOptions::new();
    options.set_type(WorkerType::Module);
    let worker = match Worker::new_with_options(&url, &options) {
        Ok(worker) => worker,
        Err(error) => {
            let _ = Url::revoke_object_url(&url);
            return Err(error);
        }
    };

    let on_message = Closure::<dyn Fn(MessageEvent)>::new({
        let done = done.clone();
        move |event: MessageEvent| done(BotMove::from_message(event.data()))
    });
    let on_error = Closure::<dyn Fn()>::new(move || done(None));
    worker.set_onmessage(Some(on_message.as_ref().unchecked_ref()));
    worker.set_onerror(Some(on_error.as_ref().unchecked_ref()));

    let message = Array::of3(
        &JsValue::from_str(&module_url),
        &JsValue::from(controller.0 as u32),
        &Uint16Array::from(encode(game).as_slice()),
    );
    let result = worker.post_message(&message);

    // End the worker when the turn changes, the match restarts or the app unmounts.
    on_cleanup(move || {
        worker.set_onmessage(None);
        worker.set_onerror(None);
        worker.terminate();
        let _ = Url::revoke_object_url(&url);
        drop((on_message, on_error));
    });
    result
}

fn encode(game: Game) -> [u16; 23] {
    let mut values = [0; 23];
    values[..5].copy_from_slice(&[
        game.x_wins.0,
        game.o_wins.0,
        game.open.0,
        u16::from(game.player_to_move == Player::O),
        game.next_board.into(),
    ]);
    for (pair, local) in values[5..].chunks_exact_mut(2).zip(game.board) {
        pair.copy_from_slice(&[local.x.0, local.o.0]);
    }
    values
}

#[wasm_bindgen]
pub fn bot_move(strategy: usize, position: &[u16]) -> Result<u8, JsValue> {
    if strategy >= Controller::OPTIONS.len() || position.len() != 23 || position[4] > 9 {
        return Err(JsValue::from_str("Invalid bot request"));
    }
    let mut game = Game {
        x_wins: BitBoard(position[0]),
        o_wins: BitBoard(position[1]),
        open: BitBoard(position[2]),
        player_to_move: if position[3] == 0 {
            Player::X
        } else {
            Player::O
        },
        next_board: position[4] as u8,
        ..Game::new()
    };
    for (pair, local) in position[5..].chunks_exact(2).zip(&mut game.board) {
        *local = Local {
            x: BitBoard(pair[0]),
            o: BitBoard(pair[1]),
        };
    }
    let bot = Controller(strategy)
        .bot()
        .ok_or_else(|| JsValue::from_str("Expected a bot"))?;
    if game.winner() != WinState::InProgress {
        return Err(JsValue::from_str("Match is over"));
    }
    let m = bot.select_move(game);
    Ok(m.major * 9 + m.minor)
}
