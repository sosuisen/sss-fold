# sss-fold

[日本語](README.ja.md)

sss-fold is a simple tool that puts pages in order to make one booklet.

- You open a folder. Its PNG files and `.zine` files become pages.
- You drag the pages to put them in order.
- You can export the pages as one PDF file, or as numbered PNG images.

A `.zine` file is a page made with [sss-zine](https://github.com/sosuisen/sss-zine).
sss-zine makes one page. sss-fold puts the pages together.

sss-fold does not rename your files.
It saves the page order in `sss-fold.json` in the opened folder.

## What sss-fold does not do

- It does not make or edit pages. It does not draw on images or crop them.
- It does not put two or more pages on one sheet. One page of the PDF is one image.
- It does not export `.zine` pages yet. The PNG export of sss-zine is not connected. Until then, an export of a folder with `.zine` pages shows an error.

## Platforms

- Windows

The app is built and tested only on Windows so far.

## Development

See [BUILD.md](BUILD.md) for how to build, test, and check the code.

## License

[MIT](LICENSE)
