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

## Mutation testing

Install the tool once.

```
cargo install cargo-mutants --locked
```

Run it before a pull request, on the code that the branch changes.

```
git diff main...HEAD > changes.diff
cargo mutants --in-place --in-diff changes.diff
```

Run all mutants in parts. One part has about 13 mutants. The parts are `0/8` to `7/8`.

```
cargo mutants --in-place --shard 0/8 --sharding round-robin
```

`cargo mutants --list` prints the mutants without running them.

A mutant that the tests do not catch is printed as `MISSED`. Then delete the code, or make a test stronger.

`--in-place` changes the source files and puts them back. If a run is stopped, a mutant can stay in a file. Find it with `grep -rn "changed by cargo-mutants" crates/`.

The settings are in `.cargo/mutants.toml`. `crates/app/src/main.rs` is left out, as in the coverage.

The CI does not run the mutation tests. They take a long time.

## Story map image

`docs/sss-fold.png` is made from `docs/storymap.md`. After you change the story map, make the image again. Run this command in the `tools` folder:

```
cargo run -p storymap-image
```

## sss-zine

sss-fold draws a `.zine` page with the `sss-zine-render` crate of [sss-zine](https://github.com/sosuisen/sss-zine). The crate is not on crates.io. `crates/app/Cargo.toml` names a commit of the GitHub repository with `rev`.

To use a newer sss-zine, change `rev` in both lines of `crates/app/Cargo.toml`: `sss-zine-render` and `sss-zine-document`. Then run the checks.

sss-fold must use the same Freya version as sss-zine. Then the app has only one Skia.

## CI

GitHub Actions runs the checks on every pull request and on every push to `main`. The workflow is `.github/workflows/ci.yml`. It runs on Windows.

It runs `cargo fmt --check`, Clippy, `cargo doc`, the tests, and `cargo cov`. It does not format the code. A file that is not formatted makes it fail.

A change to only the documents does not start the CI.
