# The attribute

A class list implements `IntoAttributeValue` of dioxus, so an element takes it as its class:

```rust
rsx! { div { class: CLASS } }
```

The property `class` of a component of another library takes a `String`, and there is deliberately no
conversion into one. Wrap such a component in one of your own and give the classes to its element.

The crate depends on `dioxus-core` alone and pins its version exactly, so a program has to use the same
version of dioxus.
