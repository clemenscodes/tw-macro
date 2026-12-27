#[macro_export]
macro_rules! unwrap_constant {
    ($result:expr) => {
        match $result {
            ::core::result::Result::Ok(constant) => constant,
            ::core::result::Result::Err(error) => ::core::panic!("{}", error.description()),
        }
    };
}

#[macro_export]
macro_rules! define_styling {
    (bands: [ $($band:ident),* $(,)? ]) => {
        $crate::define_band_styling! { [ $($band),* ] $ }
    };
}

#[macro_export]
macro_rules! define_band_styling {
    ([ $($band:ident),* ] $dollar:tt) => {
        #[macro_export]
        macro_rules! classes {
            ($dollar($dollar key:ident : $dollar tailwind_classes:expr),* $dollar(,)?) => {
                const _: () = {
                    const BAND_VOCABULARY: $crate::band::vocabulary::BandVocabulary =
                        $crate::band::vocabulary::BandVocabulary::new(&[
                            $($crate::band::Band::new(::core::stringify!($band))),*
                        ]);
                    $dollar({
                        const BAND: $crate::band::Band =
                            $crate::band::Band::new(::core::stringify!($dollar key));
                        const BAND_ENTRY: $crate::band::entry::BandEntry =
                            $crate::band::entry::BandEntry::new(BAND, $dollar tailwind_classes);
                        $crate::unwrap_constant!(BAND_ENTRY.try_validate(&BAND_VOCABULARY))
                    })*
                };

                pub(super) const CLASS: $crate::ClassList = {
                    const STYLE_MODULE_PATH: $crate::module_path::ModulePath =
                        $crate::module_path::ModulePath::new(::core::module_path!());
                    const COMPONENT_MODULE_PATH: $crate::module_path::ModulePath =
                        $crate::unwrap_constant!(STYLE_MODULE_PATH.try_parse_component());
                    const DIRECTORY: $crate::module_path::directory::Directory =
                        COMPONENT_MODULE_PATH.parse_directory();
                    const IDENTITY_LENGTH: usize = DIRECTORY.length();
                    const IDENTITY_TEXT: $crate::class_list::text::ClassText<IDENTITY_LENGTH> =
                        DIRECTORY.compute_identity();
                    const IDENTITY: $crate::ClassList =
                        $crate::unwrap_constant!(IDENTITY_TEXT.try_convert_class_list());
                    const CLASS_ASSEMBLY: $crate::class_list::assembly::ClassAssembly =
                        $crate::class_list::assembly::ClassAssembly::new(
                            IDENTITY,
                            &[$dollar($dollar tailwind_classes),*],
                        );
                    const LENGTH: usize = CLASS_ASSEMBLY.compute_length();
                    const CLASS_TEXT: $crate::class_list::text::ClassText<LENGTH> =
                        CLASS_ASSEMBLY.join_text();
                    $crate::unwrap_constant!(CLASS_TEXT.try_convert_class_list())
                };
            };
        }

        #[macro_export]
        macro_rules! states {
            (
                $dollar state:ty,
                $dollar($dollar variant:ident => $dollar tailwind_classes:expr),+ $dollar(,)?
            ) => {
                pub(super) fn class(state: $dollar state) -> $crate::ClassList {
                    const BAND_VOCABULARY: $crate::band::vocabulary::BandVocabulary =
                        $crate::band::vocabulary::BandVocabulary::new(&[
                            $($crate::band::Band::new(::core::stringify!($band))),*
                        ]);
                    match state {
                        $dollar(<$dollar state>::$dollar variant => {
                            const STATE_OVERLAY: $crate::state_overlay::StateOverlay =
                                $crate::state_overlay::StateOverlay::new($dollar tailwind_classes);
                            const _: () = $crate::unwrap_constant!(
                                STATE_OVERLAY.try_validate(&BAND_VOCABULARY)
                            );
                            const CLASS_ASSEMBLY: $crate::class_list::assembly::ClassAssembly =
                                $crate::class_list::assembly::ClassAssembly::new(
                                    CLASS,
                                    &[$dollar tailwind_classes],
                                );
                            const LENGTH: usize = CLASS_ASSEMBLY.compute_length();
                            const CLASS_TEXT: $crate::class_list::text::ClassText<LENGTH> =
                                CLASS_ASSEMBLY.join_text();
                            const CLASS_LIST: $crate::ClassList =
                                $crate::unwrap_constant!(CLASS_TEXT.try_convert_class_list());
                            CLASS_LIST
                        })+
                    }
                }
            };
        }
    };
}

#[cfg(test)]
mod tests {
    use crate::domain::class_list::ClassList;

    define_styling! { bands: [band, prefix] }

    #[derive(Clone, Copy)]
    enum State {
        Base,
        Variant,
    }

    mod module_path {
        use super::State;
        use crate::domain::class_list::ClassList;

        mod style {
            use super::State;
            use crate::tw;

            classes! {
                base: tw!["relative", "after:absolute"],
                prefix: tw!["prefix:grid"],
            }

            states! {
                State,
                Base => tw![],
                Variant => tw!["ring-2"],
            }
        }

        pub(super) fn class_list() -> ClassList {
            style::CLASS
        }

        pub(super) fn state_class_list(state: State) -> ClassList {
            style::class(state)
        }
    }

    #[test]
    fn the_classes_of_a_component_follow_its_identity() {
        let class_list = module_path::class_list();

        let text = class_list.text();
        assert_eq!(text, "module-path relative after:absolute prefix:grid");
    }

    #[test]
    fn the_overlay_of_a_state_follows_the_classes() {
        let states = [State::Base, State::Variant];

        let class_lists: [ClassList; 2] = states.map(module_path::state_class_list);

        let texts = class_lists.map(|class_list| class_list.text());
        let expectation = [
            "module-path relative after:absolute prefix:grid",
            "module-path relative after:absolute prefix:grid ring-2",
        ];
        assert_eq!(texts, expectation);
    }
}
