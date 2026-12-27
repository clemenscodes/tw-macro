# The band

A `Band` is a responsive band, a range of widths that a prefix names. The `BandVocabulary` contains
every band a program declares.

A `BandEntry` is one key of `classes!` with its classes, and `try_validate` checks it against the
vocabulary:

| Key | Rule | Error |
|---|---|---|
| `base` | no class has the prefix of a band; a variant such as `hover:` is allowed | `BasePrefix` |
| a band | the vocabulary contains the band | `UnknownBand` |
| a band | every class has the prefix of the band | `PrefixAbsence` |

The prefix of a class is compared without regard to case, and the name of a key exactly.
