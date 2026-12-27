# The entry store

`EntryStore` is the driven port that reads, saves and deletes an entry by its key. The deletion of an
absent entry is no error. The feature `fixture` publishes `tests::fixture::EntryStore`, a store in memory
for the tests of a consumer.
