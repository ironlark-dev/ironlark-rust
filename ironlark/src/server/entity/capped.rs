//! A list with a maximum length that also counts the items after that length.

use crate::error::{Error, Result, code};

/// A list that keeps `CAP` items or less. It counts all items, thus the error gives the full length.
#[derive(Clone, Copy)]
pub(super) struct Capped<T: Copy, const CAP: usize> {
    held: [Option<T>; CAP],
    count: usize,
}

impl<T: Copy, const CAP: usize> Capped<T, CAP> {
    pub(super) fn new() -> Self {
        Self {
            held: [None; CAP],
            count: 0,
        }
    }

    pub(super) fn push(&mut self, item: T) {
        if let Some(slot) = self.held.get_mut(self.count) {
            *slot = Some(item);
        }
        self.count += 1;
    }

    pub(super) fn iter(&self) -> impl Iterator<Item = T> + '_ {
        self.held.iter().flatten().copied()
    }

    /// Gives `TooLarge` for a list of `what` that is longer than `CAP`, before the SDK finds a name of the list.
    pub(super) fn within_the_cap(&self, what: &str) -> Result<()> {
        if self.count > CAP {
            return Err(Error::new(
                code::TOO_LARGE,
                format!(
                    "a list of {} {what} exceeds the cap of {CAP} {what}",
                    self.count
                ),
                Vec::new(),
            ));
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ErrorKind;

    const CAP: usize = 8;

    fn list_of(count: usize) -> Capped<u32, CAP> {
        let mut listed = Capped::new();
        for item in 0..count {
            listed.push(item as u32);
        }
        listed
    }

    #[test]
    fn a_list_is_refused_only_past_the_cap_and_the_refusal_gives_its_full_length() {
        let held = list_of(CAP);
        assert_eq!(held.within_the_cap("animations"), Ok(()));
        assert_eq!(held.iter().count(), CAP);
        let Err(refusal) = list_of(CAP + 2).within_the_cap("animations") else {
            panic!("a list past the cap is refused");
        };
        assert_eq!(refusal.kind(), ErrorKind::TooLarge);
        assert_eq!(
            refusal.message(),
            "a list of 10 animations exceeds the cap of 8 animations"
        );
    }
}
