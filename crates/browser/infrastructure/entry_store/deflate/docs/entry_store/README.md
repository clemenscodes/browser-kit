# The entry store

`EntryStore::from(inner_store)` compresses the text of an entry by deflate, encodes it in base64 and saves it
in the inner store. A read turns it back. An absent entry stays absent.
