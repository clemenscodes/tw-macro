# The module path

A `ModulePath` is what `module_path!` yields. `classes!` reads the component out of it, so a
component never writes its own identity: `website::help_top_row::style` belongs to the component
`website::help_top_row`. A path that does not end in `style` is the error `StyleAbsence`.

The `Directory` is the last segment of a path. Its identity is its name with a hyphen for every
underscore, `help-top-row`, and is the first class of the component.
