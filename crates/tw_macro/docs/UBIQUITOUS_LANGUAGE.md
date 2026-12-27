# The ubiquitous language

| Word | What it means |
|---|---|
| Addition | The Tailwind classes an assembly joins to a class list, one slice for every key. |
| Assembly | The module of the class assembly. |
| Assert Component | The macro that compares the name of a component with its directory at compile time. |
| Attribute | The attribute of an element of dioxus that a class list becomes the value of. |
| Band | A responsive band, the range of widths a prefix such as `mobile` names. |
| Band Entry | The Tailwind classes a component writes under one key of `classes!`, together with the band of the key. |
| Band Prefix | The name of a band and a colon in front of a utility, and the error of an overlay that has one. |
| Band Vocabulary | Every band a program declares, once, at the root of its crate. |
| Base | The key of the classes that apply at every width. |
| Base Prefix | The error of a base entry that has the prefix of a band. |
| Byte | One byte of a text. |
| Class | One class of a class list. |
| Class Assembly | A class list and the additions to join to it. |
| Class List | The classes of a component as one opaque value, which only an attribute reads. |
| Class Text | The bytes of a class list, of a length known at compile time. |
| Compare Directory | To compare the name of a component with the name of its directory. |
| Compare Name | To compare the names of two bands exactly. |
| Compare Prefix | To compare the text in front of the colon of a utility with the name of a band. |
| Component | The function that renders an element, in a directory of the same name. |
| Component Name | The name of a component as its function writes it, in Pascal case. |
| Compute Identity | To compute the identity class of a component from its directory. |
| Compute Length | To compute the length of the class text an assembly joins. |
| Constant | A value computed at compile time. |
| Contains Band | Whether a vocabulary contains a band. |
| Contains Prefix | Whether a class has the prefix of any band of a vocabulary. |
| Convert Class List | To turn the bytes of a class text into a class list. |
| Define Band Styling | The macro that defines the band styling out of the names of the bands and a dollar sign. |
| Define Styling | The macro through which a program declares its bands and receives the band styling. |
| Description | The text of an error that a compile error shows. |
| Directory | The last segment of a module path, which is the directory of the module. |
| Directory Difference | The error of a component whose name differs from the name of its directory. |
| Dollar | The dollar sign a macro receives so that the macros it defines can have variables of their own. |
| Domain | The module of the model, its rules and its macros. |
| Encoding | The error of a class text that is not encoded in UTF-8. |
| Entry | The module of the band entry. |
| Expectation | The byte the name of a component has for a byte of its directory. |
| Identity | The first class of every component, the name of its directory with a hyphen for every underscore. |
| Index | The position of an element in a slice. |
| Infrastructure | The module of what reaches dioxus. |
| Join Text | To write a class list and every addition into one class text, separated by spaces. |
| Key | The name in front of the classes in `classes!`, `base` or a band. |
| Length | The count of bytes of a text. |
| Letter | One byte of the name of a component. |
| Module Path | The path of a module as `module_path!` yields it. |
| Name | The text that names a band or a directory. |
| Offset | The count of bytes in front of a text. |
| Parse Component | To parse the module path of a component out of the module path of its style. |
| Parse Directory | To parse the directory of a module out of its path. |
| Prefix | The text in front of a utility. |
| Prefix Absence | The error of a band entry with a class that does not have the prefix of its band. |
| Remainder | What is left of a text behind a part of it. |
| Replace Bytes | To compute the class text with the bytes of a text at an offset. |
| State | The type whose variants `states!` maps to overlays. |
| State Overlay | The Tailwind classes a component adds in one of its states. |
| Style | The module of a component that calls `classes!`. |
| Style Absence | The error of a module path that does not end in the module `style`. |
| Styling | The module of the macros that define `classes!` and `states!`. |
| Suffix | The bytes at the end of a module path. |
| Tailwind Class | One utility of Tailwind as a type of its own, which `tw!` creates. |
| Text | A sequence of characters, and the module of the class text. |
| Tw | The macro that wraps utilities of Tailwind, under the name the tools of Tailwind search for. |
| Tw Macro | The crate tw_macro, lists of Tailwind classes checked at compile time. |
| Unknown Band | The error of a key that is no band of the vocabulary. |
| Unwrap Constant | To take the value out of a result at compile time, where an error stops the compilation. |
| Utility | The text of one Tailwind class. |
| Validate | To check an entry or an overlay against a vocabulary. |
| Variant | One variant of the type of the states. |
| Vocabulary | The module of the band vocabulary. |
| Word Start | The first letter of a word in the name of a directory. |
