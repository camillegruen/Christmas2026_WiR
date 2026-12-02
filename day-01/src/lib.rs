//! Day 1: Dear Santa
//!
//! The letters are a mess. Help Pip tidy them up!
//!
//! Each function below has a `todo!()` in it. That's a placeholder that
//! compiles fine but panics ("not yet implemented") when it runs. Replace
//! each `todo!()` with your own code, then run:
//!
//! ```text
//! cargo test -p day-01
//! ```

/// Write a tidy record for the new system: `"name: {name}, town: {town}"`.
pub fn make_record(name: &str, town: &str) -> String {
    format!("name: {}, town: {}", name, town)
}

/// Find the town in a sign-off like `"Love, Ada from Tromsø"`.
///
/// - The town is whatever comes after the *last* `" from "`, with spaces trimmed.
/// - If there's no `" from "` at all, return `"Unknown"`.
pub fn extract_town(sign_off: &str) -> String {
    match sign_off.rsplit_once(" from ") {
        Some((_, town)) => town.trim().to_string(),
        None => "Unknown".to_string(),
    }
}

/// Capitalise one word: first letter uppercase, the rest lowercase.
///
/// `"zOË"` becomes `"Zoë"`. An empty word stays empty.
pub fn capitalise(word: &str) -> String {
    let mut chars = word.chars();
    match chars.next() {
        None => String::new(),
        Some(first) => first
            .to_uppercase()
            .chain(chars.as_str().to_lowercase().chars())
            .collect(),
    }
}

/// Tidy up a child's name.
///
/// - Remove spaces from the start and end.
/// - Squash runs of spaces between words down to one space.
/// - Use `capitalise` on each word.
///
/// `"  zOË   mAY "` becomes `"Zoë May"`.
///
/// Notice the types: we *borrow* the messy text (`&str`) and hand back a
/// brand new, *owned* `String` that we built ourselves.
pub fn clean_name(raw: &str) -> String {
    let names: Vec<String> = raw.split_whitespace().map(capitalise).collect();
    names.join(" ")
}

/// Find the child's name in a sign-off like `"Love, zoë may from Tromsø"`.
///
/// - Ignore spaces at the start and end of the sign-off.
/// - If it starts with `"Love,"`, skip that part.
/// - The name is everything before the *last* `" from "`, or all of it if
///   there's no `" from "`.
/// - Tidy the name with `clean_name`.
/// - If there's no name left, return `"Unknown"`.
///
/// `"Love, zoë may from Tromsø"` gives `"Zoë May"`.
pub fn extract_name(sign_off: &str) -> String {
    let text = sign_off.trim();

    let text = match text.strip_prefix("Love,") {
        Some(rest) => rest,
        None => text,
    };

    let input_name = match text.rsplit_once(" from ") {
        Some((before, _)) => before,
        None => text,
    };

    let name = clean_name(input_name);

    if name.is_empty() {
        return "Unknown".to_string();
    }
    name
}

/// Read a whole letter and pull out who it's from.
///
/// The sign-off is the last line of the letter that isn't blank.
/// Use `extract_name` and `extract_town` on it, then `make_record`.
///
/// A letter ending `"Love, zoë may from Tromsø"` gives
/// `"name: Zoë May, town: Tromsø"`.
pub fn read_letter(letter: &str) -> String {
    let mut sign_off = "";
    for line in letter.lines() {
        if !line.trim().is_empty() {
            sign_off = line;
        }
    }

    let name = extract_name(sign_off);
    let town = extract_town(sign_off);
    make_record(&name, &town)
}
