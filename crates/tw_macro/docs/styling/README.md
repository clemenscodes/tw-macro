# The styling

A program declares its bands once, at the root of its crate:

```rust
tw_macro::define_styling! { bands: [mobile, tablet, laptop, desktop] }
```

This defines two macros for that crate, bound to these bands.

## `classes!`

The module `style` of a component calls it with one entry for each key it needs. Every key is
optional, and the classes appear in the order of the entries.

```rust
use tw_macro::tw;

classes! {
    base: tw!["relative", "after:absolute"],
    laptop: tw!["laptop:grid"],
}
```

It defines `pub(super) const CLASS: ClassList`, whose first class is the identity of the component.
[The band](../band/README.md) states the rules of an entry.

## `states!`

A component with states calls it beneath `classes!`, in the same module. It defines
`pub(super) fn class(state) -> ClassList`, which adds the overlay of the state to `CLASS`:

```rust
states! {
    Tone,
    Idle => tw![],
    Active => tw!["ring-2"],
}
```

## How the macros are defined

`define_styling!` hands the names of the bands and a dollar sign to `define_band_styling!`. A macro
that defines a macro cannot write the dollar sign of an inner variable itself, so it receives one as
an argument, in `$dollar`.

`unwrap_constant!` takes the value out of a `Result` at compile time. An error stops the compilation
with its description. `define_band_styling!` and `unwrap_constant!` are public because the macros
expand in the crate of the program, and no program calls them itself.
