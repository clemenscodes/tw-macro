# Roadmap

This document states the finished product and nothing else: no history, no progress and no dates.

## Goal

Tailwind Macro gives the programs of dioxus lists of Tailwind classes that are correct when they
compile. A component has its classes in its own module, and no other component can read or change
them.

## Requirements

- A program declares its responsive bands once, and every class with the prefix of a band belongs to
  the entry of that band.
- The name of a component, its directory and its first class always agree.
- A class list is opaque: only an attribute of an element reads it.
- Every check runs at compile time and costs a program nothing at run time.
- The crate compiles for every target dioxus compiles for, the browser included.

## Approach

One crate, `crates/tw_macro`, with the modules `domain` for the model and the macros, and
`infrastructure` for the conversion into an attribute of dioxus.
