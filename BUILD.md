# Build

[README](README.md)

## Run

```
cargo run -p sss-fold
cargo run -p sss-fold -- <folder>
```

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

## Story map image

`docs/sss-fold.png` is made from `docs/storymap.md`. After you change the story map, make the image again. Run this command in the `tools` folder:

```
cargo run -p storymap-image
```

## CI

GitHub Actions runs the checks on every pull request and on every push to `main`. The workflow is `.github/workflows/ci.yml`. It runs on Windows.

It runs `cargo fmt --check`, Clippy, `cargo doc`, the tests, and `cargo cov`. It does not format the code. A file that is not formatted makes it fail.

A change to only the documents does not start the CI.
