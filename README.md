# sss-fold

An imposition app built with [Freya](https://freyaui.dev). It shows the PNG files of a folder as pages, lets you reorder them, and exports them to a PDF.

## Run

```
cargo run -p sss-fold
cargo run -p sss-fold -- <folder>
```

The app renames the PNG files in the opened folder. Each file name gets a number prefix such as `000-`.

## Checks

```
cargo fmt --check
cargo clippy --workspace --all-targets
cargo doc --no-deps --workspace
cargo test --workspace
```

Clippy checks the doc comments. A public function that returns `Result` must have an `# Errors` section. A public function that can panic must have a `# Panics` section. A missing section is an error.
