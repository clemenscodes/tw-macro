# The class list

A `ClassList` contains the classes of a component and is opaque. It implements neither `Display` nor
`Debug`, and no public function returns its text, so no component can add to the classes of another
one or write them into a text. It is no accident that `Debug` is missing where every other type
derives it.

Nothing creates a class list from a text either. A `ClassAssembly` takes a class list and additions
of Tailwind classes, computes the length of the result, and joins both into a `ClassText` of exactly
that length. The `ClassText` becomes a class list. The first class list of a component is its
identity, which comes from its directory.
