# browser_infrastructure_focus_area_document

The focus area over the document of the page: it fills
`browser_application::focus::area::FocusArea`.

It belongs to the layer of the infrastructure and has the tags `browser` and `infrastructure`. The
crate builds for `wasm32-unknown-unknown` alone, so in a native build it is empty. Its tests are
end-to-end tests in headless Chromium, run by `moon run
browser_infrastructure_focus_area_document:cargo/crate`.

## The book

- [The focus area](docs/focus_area/README.md)
- [The error](docs/error/README.md)
- [The ubiquitous language](docs/UBIQUITOUS_LANGUAGE.md)
