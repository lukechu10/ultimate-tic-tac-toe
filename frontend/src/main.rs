use sycamore::prelude::*;

#[component]
fn App() -> View {
    view! {
        div(class="app") {
            h1 { "Ultimate Tic-Tac-Toe" }
        }
    }
}

fn main() {
    console_error_panic_hook::set_once();
    sycamore::render(App);
}
