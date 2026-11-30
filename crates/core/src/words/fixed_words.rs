//! How a word list is kept in step with its enum: the list is read from the arms of the enum's
//! own `name`, so there is no second place to forget. A list written beside the `match` (or read
//! from it by place) can miss a variant or hold a word twice, and only a test would say so.

/// Gives the `impl` back as it is written and adds `WORDS`, the word of each arm in order.
///
/// - A new variant stops the build until `name` has an arm for it (the `match` has no `_` arm,
///   and must never get one), and that arm's word is in `WORDS` without another edit.
/// - An arm must be `<pattern> => "<word>",`: a word that is computed, or picked by an inner
///   `match`, has no place in a list, so the macro refuses it.
///
/// The receiver is written at the call (`self` for a `Copy` enum, `&self` otherwise) because
/// callers pass `name` as a function and its type must not change.
macro_rules! fixed_words {
    (
        impl $kind:ident {
            $(#[$about:meta])*
            pub fn name($($receiver:tt)+) -> &'static str {
                match $named:ident {
                    $($variant:pat => $word:literal,)+
                }
            }
        }
    ) => {
        impl $kind {
            /// Every word `name` gives, in the order of its arms: the list a test compares with
            /// the API contract's enum and the web types.
            pub const WORDS: &'static [&'static str] = &[$($word),+];

            $(#[$about])*
            pub fn name($($receiver)+) -> &'static str {
                match $named {
                    $($variant => $word,)+
                }
            }
        }
    };
}

pub(super) use fixed_words;
