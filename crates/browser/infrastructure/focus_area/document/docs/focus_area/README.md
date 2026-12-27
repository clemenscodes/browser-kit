# The focus area

`FocusArea::try_from(())` takes the document of the window. It reads the elements of a scope from the first
container the selector matches, and an absent container has none. Only an element of HTML can receive the
focus here, so every other node is left out.
