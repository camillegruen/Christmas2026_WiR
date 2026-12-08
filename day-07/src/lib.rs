//! Day 7: Bramble Wants a Proper Complaint
//!
//! Day 6's errors were `String`s. Today they become a proper error
//! type, so the Workshop knows what went wrong *and* what to do about it.
//!
//! Before you start, add the thiserror crate (see the Day 7 README):
//!
//! ```text
//! cargo add -p day-07 thiserror
//! ```
//!
//! Then replace each `todo!()` with your own code, and run:
//!
//! ```text
//! cargo test -p day-07
//! ```

use regex::Regex;
use serde::Serialize;
use thiserror::Error;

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

/// One child on the list, with the letter they wrote. The same as Day 6.
#[derive(Debug, Clone, PartialEq)]
pub struct Child {
    pub name: String,
    pub town: String,
    pub behaviour: Behaviour,
    pub letter: String,
}

/// One wrapped present, and the child it's for. The same as Day 6.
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

/// One planned delivery. The same as Day 6.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Delivery {
    pub child: String,
    pub gift: GiftKind,
    pub address: String,
}

/// What someone at the Workshop needs to do about an error.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub enum Action {
    /// It's a bug in our code. Pip needs to fix it.
    FixThePattern,
    /// Bramble reads the letter by hand.
    CheckByHand,
    /// Write to the child to ask which address is right.
    AskWhichAddress,
}

/// Everything that can go wrong when finding an address.
#[derive(Debug, Clone, PartialEq, Error)]
pub enum DeliveryError {
    #[error("the address pattern is broken: {0}")]
    BadPattern(#[from] regex::Error),

    #[error("no address for {child} in the book or their letter")]
    NoAddress { child: String },

    #[error("{child}'s letter has more than one address: {found:?}")]
    TwoAddresses { child: String, found: Vec<String> },
}

impl DeliveryError {
    /// What should someone do about this error?
    ///
    /// - `BadPattern` is a bug: `Action::FixThePattern`
    /// - `NoAddress`: `Action::CheckByHand`
    /// - `TwoAddresses`: `Action::AskWhichAddress`
    pub fn action(&self) -> Action {
        match self {
            DeliveryError::BadPattern(_) => Action::FixThePattern,
            DeliveryError::NoAddress { .. } => Action::CheckByHand,
            DeliveryError::TwoAddresses { .. } => Action::AskWhichAddress,
        }
    }
}

/// A child we couldn't plan a delivery for: why, and what to do about it.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct NeedsChecking {
    pub child: String,
    pub reason: String,
    pub action: Action,
}

/// The whole plan: every child is in one list or the other.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Plan {
    pub deliveries: Vec<Delivery>,
    pub needs_checking: Vec<NeedsChecking>,
}

/// The pattern for an address in a letter, like `12 Elm Road`.
pub const ADDRESS_PATTERN: &str = r"\b\d+ [A-Z][a-z]* (?:Road|Street|Avenue|Lane)\b";

/// Turn a pattern into a `Regex`. A broken pattern is a
/// `DeliveryError::BadPattern`.
pub fn compile_pattern(pattern: &str) -> Result<Regex, DeliveryError> {
    Regex::new(pattern).map_err(DeliveryError::BadPattern)
}

/// Find the address in a child's letter. Look for **every** address, not
/// only the first:
///
/// - No addresses: `DeliveryError::NoAddress`.
/// - Exactly one: that's the address.
/// - More than one: `DeliveryError::TwoAddresses`, with all of them, in
///   the order they appear in the letter.
pub fn address_from_letter(child: &Child) -> Result<String, DeliveryError> {
    let regex = compile_pattern(ADDRESS_PATTERN)?;
    let found: Vec<String> = regex
        .find_iter(&child.letter)
        .map(|address| address.as_str().to_string())
        .collect();

    match found.as_slice() {
        [] => Err(DeliveryError::NoAddress {
            child: child.name.clone(),
        }),
        [address] => Ok(address.clone()),
        _ => Err(DeliveryError::TwoAddresses {
            child: child.name.clone(),
            found: found.clone(),
        }),
    }
}

/// Find a child's address: the reference book first, then their letter.
/// The same as Day 6, with the new error type.
pub fn find_any_address(book: &[AddressEntry], child: &Child) -> Result<String, DeliveryError> {
    match book
        .iter()
        .find(|entry| entry.name == child.name && entry.town == child.town)
    {
        Some(entry) => Ok(entry.address.clone()),
        None => address_from_letter(child),
    }
}

/// Plan the delivery of one present. The same as Day 6, with the new
/// error type.
pub fn plan_delivery(present: &Present, book: &[AddressEntry]) -> Result<Delivery, DeliveryError> {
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
/// - `needs_checking`, with the child's name, the error's message as the
///   `reason`, and the error's `action`.
pub fn plan_everyone(presents: &[Present], book: &[AddressEntry]) -> Plan {
    let mut deliveries = Vec::new();
    let mut needs_checking = Vec::new();

    for present in presents {
        match plan_delivery(present, book) {
            Ok(delivery) => deliveries.push(delivery),
            Err(error) => needs_checking.push(NeedsChecking {
                child: present.child.name.clone(),
                reason: error.to_string(),
                action: error.action(),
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
