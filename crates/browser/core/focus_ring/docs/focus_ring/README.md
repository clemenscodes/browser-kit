# The focus ring

A `FocusRing` is collected from ring elements and leaves out every element whose tab index is negative.
`try_resolve_next_element` decides which element receives the focus. After the last element comes the
first, and before the first the last. Where no element of the ring has the focus, the first receives it,
whatever the direction.
