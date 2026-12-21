# sss-fold

[English](README.md)

sss-foldは、ページを並べて1冊にまとめるための、シンプルなツールです。

- フォルダーを開くと、中の画像と`.zine`がページになります。
- ページをドラッグして、順序を決められます。
- ページは、1つのPDF、または連番の画像として書き出せます。

画像は、PNG、JPEG、BMP、GIF、WebPです。
`.zine`は、[sss-zine](https://github.com/sosuisen/sss-zine)で作ったページです。
sss-zineが1ページを作り、sss-foldがページをまとめます。

ページの順序は、開いたフォルダーの中の`sss-fold.json`に保存します。

## 実装済みの機能と開発予定

![sss-foldのストーリーマップ](docs/sss-fold.png)

チェックのついた機能は実装済みです。

## sss-foldがしないこと

- ページを作ったり、編集したりはしません。画像に描いたり、切り抜いたりはできません。

## 動作環境

- Windows

今のところ、ビルドとテストはWindowsでだけ行っています。

## 開発

ビルド、テスト、コードの検査の方法は、[BUILD.md](BUILD.md)にあります（英語）。

## ライセンス

[MIT](LICENSE)
