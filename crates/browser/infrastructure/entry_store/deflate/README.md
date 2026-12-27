# browser_infrastructure_entry_store_deflate

The entry store that compresses: it fills `browser_application::storage::store::EntryStore` in front
of another store, for texts that repeat themselves and would otherwise exhaust the quota of the
browser.

It belongs to the layer of the infrastructure and has the tags `browser` and `infrastructure`. Its
tests are pure unit tests, run by `cargo nextest run --profile debug -p
browser_infrastructure_entry_store_deflate`.

## The book

- [The entry store](docs/entry_store/README.md)
- [The error](docs/error/README.md)
- [The ubiquitous language](docs/UBIQUITOUS_LANGUAGE.md)
