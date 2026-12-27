# tw_macro

Lists of Tailwind classes for the components of dioxus, checked and joined at compile time. A program
declares its responsive bands once, each component writes its classes under the key of a band, and
`classes!` joins them into one constant `CLASS`. A band that does not exist, a class without the
prefix of its band, a component whose name differs from its directory and a class list inside a text
do not compile.

The crate has two layers as modules. `domain` contains the model and the macros and is pure: every
rule is a `const fn` that returns a typed error, and the macros turn that error into a compile error.
`infrastructure` converts a class list into an attribute of dioxus. The crate has the tags `tw_macro`
and `domain`, and declares no feature.

`cargo nextest run --profile debug --package tw_macro` runs its unit tests.

## The book

- [The styling](docs/styling/README.md)
- [The Tailwind class](docs/tailwind_class/README.md)
- [The band](docs/band/README.md)
- [The state overlay](docs/state_overlay/README.md)
- [The module path](docs/module_path/README.md)
- [The component name](docs/component_name/README.md)
- [The class list](docs/class_list/README.md)
- [The attribute](docs/attribute/README.md)
- [The ubiquitous language](docs/UBIQUITOUS_LANGUAGE.md)
