<h1><img src="images/icon.png" alt="" width="48" height="48" align="absmiddle"> sss-fold</h1>

[English](README.md)

sss-foldは、ページを並べて1冊の本にまとめるための、シンプルなツールです。

- 画像や`.zine`ファイルの入ったフォルダーを開くと、1つのファイルが1ページとなります。
- ページをドラッグして、順序を決められます。
- ページを右クリックすると、ファイル名を変えられます。ダブルクリックすると、ファイルが開きます。
- ページは、1つのPDF、または連番の画像として書き出せます。
- PDFでは、`.zine`のページの文字は、画像にならず、文字のまま入ります。

`.zine`は、[sss-zine](https://github.com/sosuisen/sss-zine)で作ったページです。

ページの順序は、開いたフォルダーの中の`sss-fold.json`に自動保存されます。

## 実装済みの機能と開発予定

![sss-foldのストーリーマップ](docs/sss-fold.png)

チェックのついた機能は実装済みです。

## sss-foldがしないこと

- ページを作ったり、編集したりはしません。

## 動作環境

- Windows

今のところ、ビルドとテストはWindowsでだけ行っています。

## 開発

ビルド、テスト、コードの検査の方法は、[BUILD.md](BUILD.md)にあります（英語）。

## ライセンス

[MIT](LICENSE)
