# The Tailwind class

`TailwindClass` is one utility of Tailwind, such as `flex`. `tw!` wraps every literal it receives, so
a list of classes is a `&[TailwindClass]` and never a `&[&str]`, and an ordinary text never reaches
the styling:

```rust
const OVERLAY: &[TailwindClass] = tw!["opacity-40"];
```

`tw![` is also what the tools search for: the completion of an editor and `tw-lint` read the classes
between its brackets.
