//! Day 6: The Manifest
//!
//! Every child gets a delivery plan, even the ones missing from the
//! reference book. For them, Pip goes back to their letter.
//!
//! Before you start, add the regex crate (see the Day 6 README):
//!
//! ```text
//! cargo add -p day-06 regex
//! ```
//!
//! Then replace each `todo!()` with your own code, and run:
//!
//! ```text
//! cargo test -p day-06
//! ```

use regex::Regex;
use serde::Serialize;

/// The kinds of gift the Workshop makes. The same as Day 4.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub enum GiftKind {
    Teddy,
    Socks,
    Book,
}

/// One gift: what kind it is, how heavy it is, and how wide it is. The
/// same as Day 5.
#[derive(Debug, Clone, PartialEq)]
pub struct Gift {
    pub kind: GiftKind,
    pub weight_kg: u32,
    pub width_cm: u32,
}

impl Gift {
    /// Make a gift. (Already written for you.)
    pub fn new(kind: GiftKind, weight_kg: u32, width_cm: u32) -> Gift {
        Gift {
            kind,
            weight_kg,
            width_cm,
        }
    }
}

/// How a child has behaved this year. The same as Day 2.
#[derive(Debug, Clone, PartialEq)]
pub enum Behaviour {
    Nice,
    Naughty,
    Complicated { reason: String },
}

/// One child on the list.
///
/// New today: every child keeps the letter they wrote, back on Day 1.
#[derive(Debug, Clone, PartialEq)]
pub struct Child {
    pub name: String,
    pub town: String,
    pub behaviour: Behaviour,
    pub letter: String,
}

/// One wrapped present, and the child it's for. The same as Day 5.
#[derive(Debug, Clone, PartialEq)]
pub struct Present {
    pub child: Child,
    pub gift: Gift,
}

impl Present {
    /// Wrap a gift for a child. (Already written for you.)
    pub fn new(child: Child, gift: Gift) -> Present {
        Present { child, gift }
    }

    /// How heavy this present is, in kilograms. (Already written for you:
    /// it's the one you wrote on Day 4.)
    pub fn weight(&self) -> u32 {
        self.gift.weight_kg
    }

    /// How wide this present is, in centimetres. (Already written for you:
    /// it's the one you wrote on Day 5.)
    pub fn width(&self) -> u32 {
        self.gift.width_cm
    }
}

/// One row of Santa's Reference Book of Addresses. The same as Day 5.
#[derive(Debug, Clone, PartialEq)]
pub struct AddressEntry {
    pub name: String,
    pub town: String,
    pub address: String,
}

/// One planned delivery: which gift goes to which child, at which address.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Delivery {
    pub child: String,
    pub gift: GiftKind,
    pub address: String,
}

/// A child we couldn't plan a delivery for, and why. Bramble will look
/// into these by hand.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct NeedsChecking {
    pub child: String,
    pub reason: String,
}

/// The whole plan: every child is in one list or the other.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Plan {
    pub deliveries: Vec<Delivery>,
    pub needs_checking: Vec<NeedsChecking>,
}

/// The pattern for an address in a letter: a number, a space, a word
/// starting with a capital letter, a space, and then one of `Road`,
/// `Street`, `Avenue` or `Lane`. For example, `12 Elm Road`.
pub const ADDRESS_PATTERN: &str = r"\b\d+ [A-Z][a-z]* (?:Road|Street|Avenue|Lane)\b";

/// Turn a pattern into a `Regex`.
///
/// `Regex::new` gives back a `Result`, because the pattern might be broken.
/// Our functions use `String` errors, so the error needs to become a `String`.
pub fn compile_pattern(pattern: &str) -> Result<Regex, String> {
    Regex::new(pattern).map_err(|error| error.to_string())
}

/// Find an address in the text of a letter, using `ADDRESS_PATTERN`.
///
/// - If the pattern won't compile, return that error.
/// - If there's no address in the letter, return
///   `Err("no address found in the letter")`.
/// - Otherwise, return `Ok` with the address, like `"12 Elm Road"`.
pub fn address_from_letter(letter: &str) -> Result<String, String> {
    let regex = compile_pattern(ADDRESS_PATTERN)?;
    regex
        .find(letter)
        .map(|found| found.as_str().to_string())
        .ok_or_else(|| "no address found in the letter".to_string())
}

/// Find a child's address.
///
/// - First, look in the reference book. The name **and** town must match.
/// - If they're not in the book, look in their letter instead.
pub fn find_any_address(book: &[AddressEntry], child: &Child) -> Result<String, String> {
    for entry in book {
        if entry.name == child.name && entry.town == child.town {
            return Ok(entry.address.clone());
        }
    }
    address_from_letter(&child.letter)
}

/// Plan the delivery of one present. If there's no address anywhere,
/// return the error from `find_any_address`.
pub fn plan_delivery(present: &Present, book: &[AddressEntry]) -> Result<Delivery, String> {
    let address = find_any_address(book, &present.child)?;
    Ok(Delivery {
        child: present.child.name.clone(),
        gift: present.gift.kind.clone(),
        address,
    })
}

/// Plan every present. Every child ends up in exactly one list:
///
/// - `deliveries`, if `plan_delivery` worked, or
/// - `needs_checking`, with the child's name and the error as the reason.
///
/// Keep both lists in the same order as the presents.
pub fn plan_everyone(presents: &[Present], book: &[AddressEntry]) -> Plan {
    let mut deliveries = Vec::new();
    let mut needs_checking = Vec::new();

    for present in presents {
        match plan_delivery(present, book) {
            Ok(delivery) => deliveries.push(delivery),
            Err(reason) => needs_checking.push(NeedsChecking {
                child: present.child.name.clone(),
                reason,
            }),
        }
    }

    Plan {
        deliveries,
        needs_checking,
    }
}

/// Save the plan as JSON, for the manifest.
pub fn plan_json(plan: &Plan) -> String {
    serde_json::to_string(plan).expect("failed to serialize plan to JSON")
}
