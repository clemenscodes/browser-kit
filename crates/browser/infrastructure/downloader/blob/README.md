# browser_infrastructure_downloader_blob

The downloader over a blob: it fills `browser_application::download::downloader::Downloader`.

It belongs to the layer of the infrastructure and has the tags `browser` and `infrastructure`. The
crate builds for `wasm32-unknown-unknown` alone, so in a native build it is empty. Its tests are
end-to-end tests in headless Chromium, run by `moon run
browser_infrastructure_downloader_blob:cargo/crate`.

## The book

- [The downloader](docs/downloader/README.md)
- [The error](docs/error/README.md)
- [The ubiquitous language](docs/UBIQUITOUS_LANGUAGE.md)
