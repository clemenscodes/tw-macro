# tw_macro

Lists of Tailwind classes for the components of dioxus, checked and joined at compile time. A program
declares its responsive bands once with `define_styling!`, each component writes its classes under
the key of a band, and `classes!` joins them into one constant. What the crate does and why is in
[`crates/tw_macro`](crates/tw_macro/README.md) and its book.

## Usage

Link it from git, pinned to a tag:

```toml
[dependencies]
tw_macro = { git = "https://github.com/clemenscodes/tw-macro", tag = "v0.5.1" }
```

The program has to use the version of dioxus that `Cargo.toml` of this repository pins.

```rust
tw_macro::define_styling! { bands: [mobile, tablet, laptop, desktop] }
```

A component is a directory with a module `style`:

```rust
use tw_macro::tw;

classes! {
    base: tw!["relative", "after:absolute"],
    laptop: tw!["laptop:grid"],
}
```

Its `mod.rs` takes the constant as the class of its element:

```rust
mod style;

use dioxus::prelude::*;
use style::CLASS;

tw_macro::assert_component!(HelpTopRow);

#[component]
pub fn HelpTopRow() -> Element {
    rsx! { div { class: CLASS } }
}
```

## Working

Everything runs in the dev shell, and one command is the gate:

```
nix develop --command moon ci --downstream deep --include-relations
```

`CLAUDE.md` and the files directly in `docs` bind everyone who changes the repository.
