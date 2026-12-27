# The exception

`Exception::from(&browser_value)` reads the text of any value that implements `Debug`. A `JsValue` prints the
name and the message of its error, such as `QuotaExceededError`, so an exception preserves both without
a library of the browser in the domain.
