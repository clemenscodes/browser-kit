# The focus

`FocusService` is made from a focus area. It dispatches a `FocusMovement`, which moves the focus through the
ring of a container, and a `FocusSelection`, which gives it to the first element a list of selectors
finds. A command that finds no element is an error.
