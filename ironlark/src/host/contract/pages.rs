/// One page of a list that the host gives in parts.
pub(super) struct Page<I, R> {
    pub(super) items: I,
    /// Where the next page starts, or none after the last page.
    pub(super) resume: Option<R>,
}

/// Each page of the host, from the first to the last, in one list.
pub(super) fn all_pages<T, I, R, E>(
    mut page: impl FnMut(&Option<R>) -> Result<Page<I, R>, E>,
) -> Result<Vec<T>, E>
where
    I: IntoIterator<Item = T>,
{
    let mut all = Vec::new();
    let mut resume = None;
    loop {
        let next = page(&resume)?;
        all.extend(next.items);
        match next.resume {
            Some(next) => resume = Some(next),
            None => return Ok(all),
        }
    }
}
