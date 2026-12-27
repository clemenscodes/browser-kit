# Browser Kit

The platform of the browser for web applications in Rust, without a framework: the storage of texts, the
download of a file, the file picker, the movement of the focus, and the contract of a frame that a crate
of a framework builds its components on.

| Crate | What it is |
|---|---|
| `browser_application` | the use cases, their driven ports, and `frame::{Frame, Region}` |
| `browser_infrastructure_entry_store_local_storage` | the entry store over the local storage |
| `browser_infrastructure_entry_store_deflate` | the entry store that compresses in front of another store |
| `browser_infrastructure_downloader_blob` | the downloader over a blob |
| `browser_infrastructure_file_picker_input_element` | the file picker of an input element |
| `browser_infrastructure_focus_area_document` | the focus area over the document |

The crates under `crates/browser/core` are the domain, which the application and the adapters build on.

## Usage

```toml
[dependencies]
browser_application = { git = "https://github.com/clemenscodes/browser-kit", tag = "v0.4.0" }

[target.'cfg(target_arch = "wasm32")'.dependencies]
browser_infrastructure_entry_store_deflate = { git = "https://github.com/clemenscodes/browser-kit", tag = "v0.4.0" }
browser_infrastructure_entry_store_local_storage = { git = "https://github.com/clemenscodes/browser-kit", tag = "v0.4.0" }
```

A program composes a use case from its adapters:

```rust
let local_storage = local_storage::EntryStore::try_from(())?;
let entry_store = deflate::EntryStore::from(local_storage);
let storage = Storage::from(entry_store);
let entry_replacement = EntryReplacement::from((key, text));
storage.dispatch_command(entry_replacement)?;
```

An adapter that names the browser is empty in a native build. A native test of a consumer fills the port
itself, for the entry store with `storage::store::tests::fixture::EntryStore` of the feature `fixture`.

## Development

`nix develop` enters the dev shell, and `moon ci --downstream deep --include-relations` is the gate. The
binding documents are `CLAUDE.md` and the files directly in `docs`.
