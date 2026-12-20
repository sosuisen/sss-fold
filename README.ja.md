# sss-fold

[English](README.md) | 日本語

[Freya](https://freyaui.dev)で作った面付けアプリです。フォルダーの中のPNGと`.zine`をページとして並べ、順序を入れ替えて、PDFや連番の画像に書き出します。

## 実行

```
cargo run -p sss-fold
cargo run -p sss-fold -- <フォルダー>
```

アプリは、ページのファイル名を変えません。ページの順序は、開いたフォルダーの中の`sss-fold.json`に保存します。

## 検査

```
cargo fmt --check
cargo clippy --workspace --all-targets
cargo doc --no-deps --workspace
cargo test --workspace
```

Clippyは、docコメントも検査します。`Result`を返す公開の関数には、`# Errors`の節が要ります。panicしうる公開の関数には、`# Panics`の節が要ります。節がないと、エラーになります。

## カバレッジ

道具を一度だけ入れます。

```
rustup component add llvm-tools-preview
cargo install cargo-llvm-cov --locked
```

カバレッジを測ります。

```
cargo cov            # ファイルごとの表
cargo cov --html     # target/llvm-cov/html/index.html に行ごとの報告
```

行カバレッジが90%未満のとき、`cargo cov`は失敗します。

`crates/app/src/main.rs`は、測定から除いています。ウィンドウとOSのダイアログを開く入口で、通常のテストでは実行できないためです。

## zineのファイル

`.zine`は、[sss-zine](https://github.com/sosuisen/sss-zine)のファイルです。アプリは、その中の`thumbnail.jpg`を表示します。

書き出しでは、まだ`.zine`のページを描けません。sss-zineのPNGエクスポートが必要ですが、まだつながっていません。それまでは、`.zine`のページがあるフォルダーを書き出すと、エラーが表示されます。

## ストーリーマップの画像

`docs/sss-fold.png`は、`docs/storymap.md`から作ります。ストーリーマップを変えたら、画像を作り直します。`tools`フォルダーで次のコマンドを実行します。

```
cargo run -p storymap-image
```
