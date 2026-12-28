# The exception

`Exception` is what the browser threw, as text. `Exception::from(&browser_value)` reads the text of any
value that implements `Debug`. A `JsValue` prints the name and the message of its error, such as
`QuotaExceededError`, so the application preserves both without a library of the browser. The adapters of
the browser wrap it in their errors.
