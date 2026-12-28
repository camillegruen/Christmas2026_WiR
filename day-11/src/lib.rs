//! Day 11: All Elves on Deck
//!
//! Part 1 is threads: lots of elves working at once, sharing one tally with
//! `Arc` and `Mutex`. Part 2 is a little async, with tokio.
//!
//! Before you start, add tokio (see the Day 11 README):
//!
//! ```text
//! cargo add -p day-11 tokio --features full,test-util
//! ```
//!
//! Then replace each `todo!()` with your own code, and run:
//!
//! ```text
//! cargo test -p day-11
//! ```

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};
use std::thread;

const CHALK: &str = "an elf dropped the chalk";
const TALLY: &str = "the tally panic";
const THREAD_PANIC: &str = "thread panic";

// --- Part 1: threads, Arc and Mutex -----------------------------------------

/// Some elves each wrap some presents, all at the same time, and add one to
/// the shared count for every present they wrap. Each elf gets their own
/// thread. Once they've all finished, give back how many got wrapped.
pub fn wrap_count(elves: usize, presents_each: u32) -> u32 {
    let count = Arc::new(Mutex::new(0));
    let mut threads = Vec::new();

    for _ in 0..elves {
        let count = Arc::clone(&count);

        threads.push(thread::spawn(move || {
            for _ in 0..presents_each {
                let mut wrapped = count.lock().expect(CHALK);
                *wrapped += 1;
            }
        }));
    }

    for thread in threads {
        thread.join().expect(THREAD_PANIC);
    }

    *count.lock().expect(CHALK)
}

/// The town from a letter's sign-off, like Day 10's `town_or`, but as a
/// `String`, so it can be sent from one thread to another.
/// (Already written for you.)
pub fn town_from_letter(letter: &str) -> String {
    letter
        .lines()
        .rev()
        .find(|line| !line.trim().is_empty())
        .and_then(|line| line.rsplit_once(" from "))
        .map(|(_, town)| town.trim().to_string())
        .filter(|town| !town.is_empty())
        .unwrap_or_else(|| "Unknown".to_string())
}

/// Share the letters out between some elves, and have them all count how
/// many letters came from each town, on the same tally. Each elf gets their
/// own pile and their own thread. Once they've all finished, give back the
/// tally.
pub fn count_towns(letters: &[String], elves: usize) -> BTreeMap<String, usize> {
    let tally = Arc::new(Mutex::new(BTreeMap::new()));
    let pile_size = letters.len().div_ceil(elves).max(1);
    let mut threads = Vec::new();

    for pile in letters.chunks(pile_size) {
        let tally = Arc::clone(&tally);
        let pile = pile.to_vec();

        threads.push(thread::spawn(move || {
            let mut pile_tally = BTreeMap::new();
            for letter in pile {
                let town = town_from_letter(&letter);
                *pile_tally.entry(town).or_insert(0) += 1;
            }

            let mut tally = tally.lock().expect(TALLY);
            for (town, count) in pile_tally {
                *tally.entry(town).or_insert(0) += count;
            }
        }));
    }

    for thread in threads {
        thread.join().expect(THREAD_PANIC);
    }

    tally.lock().expect(TALLY).clone()
}

// --- Part 2: a little async -------------------------------------------------

/// Wrap a gift. The glue takes `seconds` to dry, so wait that long with
/// tokio's clock, then give back `<gift>, wrapped`.
pub async fn wrap(gift: &str, seconds: u64) -> String {
    tokio::time::sleep(tokio::time::Duration::from_secs(seconds)).await;
    format!("{}, wrapped", gift)
}

/// Wrap two gifts at the same time.
pub async fn wrap_two(first: &str, second: &str, seconds: u64) -> (String, String) {
    let first_future = wrap(first, seconds);
    let second_future = wrap(second, seconds);
    tokio::join!(first_future, second_future)
}

/// Wrap every gift at the same time. Give them back in the same order they
/// came in.
pub async fn wrap_all(gifts: Vec<String>, seconds: u64) -> Vec<String> {
    let mut handles = Vec::new();
    for gift in gifts {
        handles.push(tokio::spawn(async move { wrap(&gift, seconds).await }));
    }

    let mut results = Vec::new();
    for handle in handles {
        results.push(handle.await.expect(THREAD_PANIC));
    }
    results
}
