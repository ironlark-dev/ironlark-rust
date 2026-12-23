use crate::manifest::names::NAME_RULE;
use syn::{Ident, LitStr};

/// One declared name and the Rust item minted for it. The name is borrowed
/// from the manifest read, which outlives every use of it here.
pub(super) struct Minted<'a> {
    pub(super) item: Ident,
    pub(super) name: &'a str,
}

/// The items one kind's declared names reach, refusing a name no Rust name
/// reaches and two names reaching one.
pub(super) fn mint<'a>(
    manifest: &LitStr,
    kind: &str,
    names: &'a [String],
) -> syn::Result<Vec<Minted<'a>>> {
    let mut minted: Vec<Minted<'a>> = Vec::with_capacity(names.len());
    for name in names {
        let item = rust_name(name).ok_or_else(|| {
            syn::Error::new(
                manifest.span(),
                format!(
                    "no Rust name reaches the {kind} `{name}`; {NAME_RULE}, so rename it in {}",
                    manifest.value()
                ),
            )
        })?;
        if let Some(taken) = minted.iter().find(|taken| taken.item == item) {
            return Err(syn::Error::new(
                manifest.span(),
                format!(
                    "the {kind}s `{}` and `{name}` both reach the Rust name `{item}`; rename one \
                     of them in {}",
                    taken.name,
                    manifest.value()
                ),
            ));
        }
        minted.push(Minted { item, name });
    }
    Ok(minted)
}

/// A declared name as a Rust name: every dash-separated part capitalised, and
/// the leading underscore prost's own mapping gives a name opening with a
/// digit, so one rule covers a manifest name and a schema name alike.
fn rust_name(name: &str) -> Option<Ident> {
    let mut reached = String::with_capacity(name.len() + 1);
    for part in name.split('-') {
        let mut characters = part.chars();
        let first = characters.next()?;
        reached.extend(first.to_uppercase());
        reached.extend(characters);
    }
    if reached.starts_with(|c: char| c.is_ascii_digit()) {
        reached.insert(0, '_');
    }
    syn::parse_str::<Ident>(&reached).ok()
}

#[cfg(test)]
mod tests {
    use super::rust_name;

    #[test]
    fn a_declared_name_reaches_its_rust_name_and_a_name_with_an_empty_part_reaches_nothing() {
        for (declared, item) in [
            ("slam", Some("Slam")),
            ("use-door", Some("UseDoor")),
            ("hit1", Some("Hit1")),
            ("3-way", Some("_3Way")),
            ("slam-", None),
            ("-slam", None),
            ("use--door", None),
        ] {
            let reached = rust_name(declared).map(|reached| reached.to_string());
            assert_eq!(reached.as_deref(), item, "{declared}");
        }
    }
}
