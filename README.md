# Dashed Mobile

The dashboard shows the local date and time. Browse the calendar offline with the month buttons. Start a focus session, pause it and resume it after reloading the page. Install stable Rust and run these commands from the project root.

```sh
rustup target add wasm32-unknown-unknown
cargo install trunk --locked
trunk serve
```

Open [localhost:1420](http://localhost:1420). To build the interface in `dist`, run `trunk build --release --locked`.

[Third-party notices](assets/third-party-notices.txt)
