# browser_infrastructure_entry_store_local_storage

The entry store over the local storage of the browser: it fills
`browser_application::storage::store::EntryStore`.

It belongs to the layer of the infrastructure and has the tags `browser` and `infrastructure`. The
crate builds for `wasm32-unknown-unknown` alone, so in a native build it is empty. Its tests are
end-to-end tests in headless Chromium, run by `moon run
browser_infrastructure_entry_store_local_storage:cargo/crate`.

## The book

- [The entry store](docs/entry_store/README.md)
- [The error](docs/error/README.md)
- [The ubiquitous language](docs/UBIQUITOUS_LANGUAGE.md)
