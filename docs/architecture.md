# アーキテクチャ

## 全体像

sss-foldは、面付けのデスクトップアプリである。1つのフォルダーを開き、その中の画像（PNG、JPEG、BMP、GIF、WebP）と`.zine`（sss-zineのファイル）を1枚1ページとして並べ替え、PDFや連番の画像へ書き出す。

画面は1つである。上から、メニューの行（ファイルメニュー）、ツールバー（フォルダーを開く、エクスポート、連番でエクスポート）、ステージ（ページの一覧）が並ぶ。

## クレート

| クレート | 役割 |
|---|---|
| `crates/core`（`sss-fold-core`） | ページの順序とその保存、取り込み、同期、PDFと連番の画像の書き出し。GUIに依存しない |
| `crates/app`（`sss-fold`） | Freyaの画面。ライブラリ（`lib.rs`）が画面を持ち、バイナリ（`main.rs`）はウィンドウとOSのダイアログを開くだけである |

依存の向きは、`app` → `core`の一方向である。

## 守る決まり

- ページの順序のために、元のファイル名を変えない。ページの順序の正本は、フォルダーの中の`sss-fold.json`である。ファイル名が変わるのは、利用者が「ファイル名を変更」で変えたときだけである（`Folder::rename_page`）。拡張子は変えない。
- 連番（`001-`から）を付けるのは、「連番でエクスポート」で別のフォルダーへ書き出すコピーだけである。
- ファイルの操作（コピー、順序の保存、書き出し）は、`core`にだけ書く。`app`は`Folder`のメソッドを呼ぶだけである。
- ページの位置は「隙間の番号」で渡す。隙間`n`は、`n`番目のページの手前である。ページの数と同じ値は末尾を表す。
- `core`は`.zine`を描かない。書き出しの関数は、`.zine`のパスからバイト列を作る関数（`ZineRenderer`）を引数で受け取る。PDFの書き出しには、1ページのPDFを返す関数を渡す。連番の書き出しには、PNGを返す関数を渡す。画面は`ZineDrawer`として受け取り、`main.rs`が`ZineDrawer::sss_zine()`を渡す。
- 書き出しは、1ページずつ進める（`PdfExport::add_page`、`export_numbered_page`）。画面は、1ページごとに進み具合を更新し、描画に戻る。
- アプリを終えるのは`AppExit`、URLを開くのは`Browser`、ページのファイルを既定のアプリで開くのは`FileOpener`である。`main.rs`がそれぞれの`platform()`を渡し、テストは呼ばれたことを記録するだけのものを渡す。
- 画面のテストは、`freya-testing`でウィンドウなしに回す。結果は、フォルダーの中のファイル名で確かめる。

## 処理の流れ（ページの並べ替え）

1. `PageCell`の`DragZone`が、ページの`PageId`を持ってドラッグを始める。
2. 各ページの左半分と右半分に`GapZone`（`DropZone`）がある。カーソルが入ると、その隙間の印が出る。
3. ドロップすると、`Session::apply`が`Folder::move_page`を呼ぶ。
4. `Folder`がページを移し、順序を`sss-fold.json`に保存する。
5. `Session`が`pages`の状態を更新し、ステージが描き直される。

## 外部とのやり取り

- ファイルシステム: 開いたフォルダーには、取り込んだファイルのコピーと、順序のファイル`sss-fold.json`（`{"pages": [ファイル名, ...]}`）を書く。既存のファイルの中身は書き換えない。名前は、利用者が変えたときだけ変える。
- フォルダーの監視: 1秒ごとに`Folder::sync`でフォルダーを読み直す。OSの通知は使っていない。
- OSのダイアログ: 開くフォルダー、PDFの保存先、連番の画像の書き出し先の選択に、`rfd`を使う。`rfd`を呼ぶのは`main.rs`だけである。画面は`Dialogs`を受け取り、テストは答えを返すだけの`Dialogs`を渡す。
- アプリのアイコン: Windowsでは、`images/icon.ico`を、ビルドのときにexeファイルに埋め込む（`crates/app/build.rs`）。ウィンドウとタスクバーは、exeファイルからアイコンを読む。インストーラーも同じファイルを使う。
- PDF: 1ページずつのPDFを作り、`lopdf`で1つのPDFにまとめる（`PdfExport`）。画像のページは、`printpdf`で作る。1ページは1画像で、大きさは画像の300dpiでの寸法である。`.zine`のページは、`ZineRenderer`が返したPDFのページを、そのまま入れる。そのPDFは、ちょうど1ページでなければならない。読めない、ページが1つでない、ページがディクショナリーでないときは、`ExportError::Zine`になる。
- PDFのまとめ方: ページを足すたびに、そのPDFのオブジェクトの番号を、今までの番号の続きに振り直して取り込む。振り直す前に、行き先のない参照をnullに置き換える。`lopdf`は、行き先のない参照の番号を振り直さないので、そのままでは、前のページのオブジェクトを指すことがある。親のページツリーから受け継ぐ値（`Resources`、`MediaBox`、`CropBox`、`Rotate`）は、ページ自身に写す。保存のときに、ページツリーとカタログを1つずつ作り、そこから届かないオブジェクト（元のカタログ、ページツリー、文書の情報）を消す。そのため、元のPDFのタイトルや日付は、書き出したPDFに入らない。

- sss-zine: `.zine`はzipである。サムネイルは、zipの中の`thumbnail.jpg`を`core`が直接読む。形式の正本は、sss-zineの`docs/zine-format.md`である。
- sss-zineの描画: `ZineDrawer`は、PNGを作る関数とPDFを作る関数を持つ。どちらの関数も、バイト列と、機械になかったフォントの名前を返す（`Drawn`）。`ZineDrawer::sss_zine()`は、連番の書き出しでは`sss-zine-render`の`render_png`を倍率1で呼び、PDFの書き出しでは`render_pdf`を呼ぶ。`render_pdf`のPDFは1ページで、大きさは、台紙のピクセルを台紙のdpi（`SheetSize::dpi()`）でポイントにした値である。dpiは、規定値のA4と同じ大きさの台紙が144、はがきと同じ大きさの台紙が288、ほかが144である。文字は、フォントを埋め込んだ文字のまま、描画オブジェクトは、ベクターのまま入る。画像のオブジェクトと、文字の影のぼかしは、画像で入る。
- `sss-zine-render`はcrates.ioにないので、`app`の`Cargo.toml`がGitHubのコミット（`rev`）で指す。Skiaを1つにするため、Freyaの版はsss-zineと同じにする。
- Skia: `sss-zine-render`がSkiaの`pdf`の機能を使う。Freyaが配るビルド済みのSkiaには`pdf`がないので、`.cargo/config.toml`の`SKIA_BINARIES_URL`で、`sosuisen/skia-binaries`のReleaseから取る。

## Freyaの性質

- `on_secondary_down`は、`on_pointer_down`として登録される。同じ要素に両方を書くと、後に書いたほうだけが残る。ページのセルは、1つの`on_pointer_down`の中で、右ボタンとダブルクリックを見分けている。
- `Popup`は、閉じたあとも、背景が消えるまでの約150msの間、後ろへのクリックを通さない。
- `Input`は、最初のカーソルを先頭に置く。外から、カーソルを動かすことも、全体を選ぶこともできない。
- 外部からファイルをドラッグしている間、Freya 0.5.4（winit 0.30）はカーソルの位置を届けない。届くのは、ウィンドウに入ったことと、ドロップしたあとの位置だけである。このため、外部からのドラッグでは、ページ間の印を出せない。ステージ全体の枠で、ドロップできることを示している。

## どこから読むか

| 知りたいこと | 読むもの |
|---|---|
| 順序の保存、取り込み、同期 | `crates/core/tests/it/folder.rs` |
| PDFの書き出し | `crates/core/tests/it/pdf.rs` |
| 連番の画像の書き出し | `crates/core/tests/it/numbered.rs` |
| `.zine`のページ | `crates/core/tests/it/zine.rs` |
| 画面の操作 | `crates/app/tests/it/main.rs` |
| 画面の部品 | `crates/app/src/lib.rs` |
| 書き出しの進み具合のダイアログ | `crates/app/src/export.rs` |
| ファイルメニューと「このアプリについて」 | `crates/app/src/menu.rs` |
| ファイル名を変えるダイアログ | `crates/app/src/rename.rs` |
| 画面の色（暗いテーマ） | `crates/app/src/theme.rs` |
