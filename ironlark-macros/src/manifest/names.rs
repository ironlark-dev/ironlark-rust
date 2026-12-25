//! The name rule for each declared `id`.

/// The rule as a refusal states it.
pub(crate) const NAME_RULE: &str = "a declared id is lowercase letters and digits in words joined \
                                    by single '-', starting with a letter: 'm4-carbine'";

/// Whether `name` keeps [`NAME_RULE`].
pub(crate) fn is_declared_name(name: &str) -> bool {
    name.starts_with(|first: char| first.is_ascii_lowercase())
        && name.split('-').all(|word| {
            !word.is_empty()
                && word
                    .bytes()
                    .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit())
        })
}

#[cfg(test)]
mod tests {
    use super::is_declared_name;

    #[test]
    fn a_declared_name_is_words_of_letters_and_digits_starting_with_a_letter() {
        for kept in ["walking", "m4-carbine", "helmet-gear-2", "a1"] {
            assert!(is_declared_name(kept), "{kept}");
        }
        for broken in [
            "",
            "4-way",
            "-walk",
            "walk-",
            "use--door",
            "Walk",
            "raise_shield",
            "dé",
        ] {
            assert!(!is_declared_name(broken), "{broken}");
        }
    }
}
