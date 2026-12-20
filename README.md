# sss-fold

An imposition app built with [Freya](https://freyaui.dev). It shows the PNG files of a folder as pages, lets you reorder them, and exports them to a PDF or to numbered image files.

## Run

```
cargo run -p sss-fold
cargo run -p sss-fold -- <folder>
```

The app does not rename the PNG files. It saves the page order in `sss-fold.json` in the opened folder.

## Checks

```
cargo fmt --check
cargo clippy --workspace --all-targets
cargo doc --no-deps --workspace
cargo test --workspace
```

Clippy checks the doc comments. A public function that returns `Result` must have an `# Errors` section. A public function that can panic must have a `# Panics` section. A missing section is an error.

## Coverage

Install the tool once.

```
rustup component add llvm-tools-preview
cargo install cargo-llvm-cov --locked
```

Measure the coverage.

```
cargo cov            # a table per file
cargo cov --html     # a line by line report in target/llvm-cov/html/index.html
```

`cargo cov` fails when the line coverage is below 90%.

`crates/app/src/main.rs` is left out of the measurement. It is the entry point that opens the window and the OS dialogs, and no ordinary test can run it.
