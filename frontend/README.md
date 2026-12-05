# Ultimate Tic-Tac-Toe web UI

From this directory, run `cargo sycamore serve`. The frontend uses Sycamore
`0.10.0-beta.1`; the Sycamore CLI builds the WebAssembly bundle and Tailwind CSS.
If needed, install the target with `rustup target add wasm32-unknown-unknown`.

By default, X is human and O uses MCTS with a 100,000-move budget. Pick a
controller for each player and click **Start new match** to apply changes.
Bot turns play automatically.
Starting a new match cancels any bot search in progress.

For the larger MCTS budgets or deeper Minimax searches, use an optimized build:

```sh
cargo sycamore build --release
```

Serve the generated `dist/public/` directory over HTTP. Bot searches run in a
module worker, which loads the same WebAssembly bundle as the page.
