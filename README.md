# sss-fold

[日本語](README.ja.md)

sss-fold is a simple tool that puts pages in order to make one booklet.

- You open a folder. Its image files and `.zine` files become pages.
- You drag the pages to put them in order.
- You can export the pages as one PDF file, or as numbered images.

An image file is a PNG, JPEG, BMP, GIF or WebP file.
A `.zine` file is a page made with [sss-zine](https://github.com/sosuisen/sss-zine).
sss-zine makes one page. sss-fold puts the pages together.

It saves the page order in `sss-fold.json` in the opened folder.

## What sss-fold does not do

- It does not make or edit pages. It does not draw on images or crop them.

## Platforms

- Windows

The app is built and tested only on Windows so far.

## Development

See [BUILD.md](BUILD.md) for how to build, test, and check the code.

## License

[MIT](LICENSE)
