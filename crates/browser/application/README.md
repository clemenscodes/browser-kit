# browser_application

The use cases of a page in the browser: the storage of texts, the download of a file, the file
picker and the movement of the focus. It also declares the contract of a frame. It declares the
driven ports `storage::store::EntryStore`, `download::downloader::Downloader`,
`file_picker::FilePicker` and `focus::area::FocusArea`, which the adapters under
`crates/browser/infrastructure` fill.

It belongs to the layer of the application and has the tags `browser` and `application`. Its tests
are pure unit tests, run by `cargo nextest run --profile debug -p browser_application`.

## The book

- [The storage](docs/storage/README.md)
- [The entry](docs/storage/entry/README.md)
- [The key](docs/storage/entry/key/README.md)
- [The text](docs/storage/entry/text/README.md)
- [The entry store](docs/storage/store/README.md)
- [The query](docs/storage/query/README.md)
- [The replacement](docs/storage/replacement/README.md)
- [The deletion](docs/storage/deletion/README.md)
- [The error of the storage](docs/storage/error/README.md)
- [The download](docs/download/README.md)
- [The downloader](docs/download/downloader/README.md)
- [The file](docs/download/file/README.md)
- [The name](docs/download/file/name/README.md)
- [The media type](docs/download/file/media_type/README.md)
- [The text](docs/download/file/text/README.md)
- [The request](docs/download/request/README.md)
- [The file picker](docs/file_picker/README.md)
- [The element identifier](docs/file_picker/element_identifier/README.md)
- [The request](docs/file_picker/request/README.md)
- [The service](docs/file_picker/service/README.md)
- [The focus](docs/focus/README.md)
- [The focus area](docs/focus/area/README.md)
- [The elements of the area](docs/focus/area/element/README.md)
- [The focus of an element](docs/focus/area/element/focus/README.md)
- [The presence of the element](docs/focus/area/element/presence/README.md)
- [The scope](docs/focus/scope/README.md)
- [The selector](docs/focus/selector/README.md)
- [The movement](docs/focus/movement/README.md)
- [The direction of the movement](docs/focus/movement/direction/README.md)
- [The selection](docs/focus/selection/README.md)
- [The error of the focus](docs/focus/error/README.md)
- [The frame](docs/frame/README.md)
- [The region](docs/frame/region/README.md)
- [The exception](docs/exception/README.md)
- [The ubiquitous language](docs/UBIQUITOUS_LANGUAGE.md)
