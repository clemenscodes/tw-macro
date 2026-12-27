# The component name

`assert_component!` in the `mod.rs` of a component compares the name of the component with its
directory, so the component, the directory and the identity class always agree:

```rust
tw_macro::assert_component!(HelpTopRow);
```

The name is the name of the directory in Pascal case. Any other is the error `DirectoryDifference`.
