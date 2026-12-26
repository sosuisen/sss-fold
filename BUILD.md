# Build

[README](README.md)

## Run

```
cargo run -p sss-fold
cargo run -p sss-fold -- <folder>
```

On Windows, the build needs the Windows SDK. It uses the resource compiler `rc.exe` to put the icon into the exe file.

## App icon

`images/icon.ico` is the icon of the app on Windows.
The build script `crates/app/build.rs` puts it into the exe file.
The window and the taskbar read their icons from the exe file.
The installer uses the same file for the Start menu shortcut and for the list of installed apps.
To change the icon, replace `images/icon.ico` and build again.

`images/icon.png` is the picture that the icon was made from. The README files show it.
`images/icon.clip` is the source file of the picture.
`images/icon.icns` is the icon for macOS. Nothing uses it yet.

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

### Prebuilt Skia

`sss-zine-render` makes PDF files with the `pdf` feature of Skia. The prebuilt Skia files of Freya do not have this feature. Without another address, the build would compile Skia from source. That takes a long time and needs more tools.

`.cargo/config.toml` sets `SKIA_BINARIES_URL`. The build downloads Skia with `pdf` from a Release of [sosuisen/skia-binaries](https://github.com/sosuisen/skia-binaries). You do not need to do anything.

The Release has the files for these targets: x64 Windows, ARM64 Windows, ARM64 macOS and x64 Linux. For the two Windows targets it also has the files for `+crt-static`. The release workflow uses the one for x64 Windows.

When a new sss-zine uses a new Freya, the Skia version changes too. Then follow these steps:

1. Build the files of the new version in `sosuisen/skia-binaries`. Its README says how, under "How to build a new version". The tag of the Release is the version of `freya-skia-safe`.
2. Change the version in `SKIA_BINARIES_URL`. It appears once, in the path of the address.
3. Build, and look for `DOWNLOAD AND INSTALL SUCCEEDED` in `target/debug/build/freya-skia-bindings/*/run/stdout`.

## CI

GitHub Actions runs the checks on every pull request and on every push to `main`. The workflow is `.github/workflows/ci.yml`. It runs on Windows.

It runs `cargo fmt --check`, Clippy, `cargo doc`, the tests, and `cargo cov`. It does not format the code. A file that is not formatted makes it fail.

A change to only the documents does not start the CI.

## Release

A Git tag makes a release. The version of the app comes only from the tag. Do not change `version` in `Cargo.toml`. It stays `0.0.0` for local builds.

```
git switch main
git pull
git tag v1.2.3
git push origin v1.2.3
```

The workflow `.github/workflows/release.yml` then does these steps on Windows.

1. It reads the version from the tag.
2. It writes the version into the root `Cargo.toml`. The app shows it in the about dialog. This change is not committed.
3. It runs the tests again on the tagged commit.
4. It builds the app in release mode, with the C runtime inside the exe file. So the app starts on a PC that has no Visual C++ Redistributable.
5. It builds the installer `sss-fold-1.2.3-x64.msi`.
6. It creates a GitHub Release for the tag and adds the installer to it.

The tag must be `v<major>.<minor>.<patch>`, such as `v1.2.3`. Major and minor are at most 255. Patch is at most 65535. Windows Installer sets these limits. Any other tag makes the workflow fail.

The installer puts the app in `Program Files\sss-fold` and adds a Start menu shortcut. It asks for administrator rights. A newer version replaces the older one.

The installer is not signed. Windows may show a warning when you open it.

### Build the installer on your PC

Install [WiX Toolset v3](https://github.com/wixtoolset/wix3/releases) once. Then run these commands.

```
cargo build --release -p sss-fold --config "target.x86_64-pc-windows-msvc.rustflags=['-C','target-feature=+crt-static']"
pwsh scripts/msi.ps1 -Version 0.0.1
```

The installer is written to `target\wix`. The source of the installer is `wix/main.wxs`.

A pull request that changes the workflow, `wix/`, `scripts/msi.ps1`, the icon, or the build script also builds the installer. It keeps the installer as an artifact of the run and makes no release.
