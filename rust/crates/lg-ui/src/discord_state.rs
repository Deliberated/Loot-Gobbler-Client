//! What the Discord posts and checks are doing (they run off the window's thread; the app writes here, the views read
//! it): each webhook's check, the test loot and the shared bag.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::Mutex;

/// A post under way or done: the bag it is for (its drop time; 0 the test loot), and when it ended.
#[derive(Debug, Clone, PartialEq, Default)]
pub enum Post {
    #[default]
    Idle,
    Sending(i64),
    Sent {
        bag: i64,
        at: i64,
    },
    Failed {
        bag: i64,
        at: i64,
        why: String,
    },
}

/// A webhook's check: under way, its name in Discord, or what is wrong.
#[derive(Debug, Clone, PartialEq)]
pub enum Check {
    Checking,
    Connected(String),
    Failed(String),
}

static SHARE: Mutex<Post> = Mutex::new(Post::Idle);
static TEST: Mutex<Post> = Mutex::new(Post::Idle);
static CHECKS: Mutex<BTreeMap<String, Check>> = Mutex::new(BTreeMap::new());
/// What was shared (a bag's drop time, a dungeon visit's start): not offered again.
static SENT: Mutex<BTreeSet<i64>> = Mutex::new(BTreeSet::new());

/// Whether this bag or dungeon (its key) was shared already.
pub fn sent(key: i64) -> bool {
    SENT.lock().is_ok_and(|s| s.contains(&key))
}

pub fn share() -> Post {
    SHARE.lock().map(|p| p.clone()).unwrap_or_default()
}

pub fn set_share(p: Post) {
    if let Post::Sent { bag, .. } = p
        && let Ok(mut s) = SENT.lock()
    {
        s.insert(bag);
    }
    if let Ok(mut s) = SHARE.lock() {
        *s = p;
    }
}

pub fn test() -> Post {
    TEST.lock().map(|p| p.clone()).unwrap_or_default()
}

pub fn set_test(p: Post) {
    if let Ok(mut s) = TEST.lock() {
        *s = p;
    }
}

/// A webhook's check (by its URL), if one was made.
pub fn check(url: &str) -> Option<Check> {
    CHECKS.lock().ok().and_then(|c| c.get(url.trim()).cloned())
}

pub fn set_check(url: &str, c: Check) {
    if let Ok(mut m) = CHECKS.lock() {
        m.insert(url.trim().to_string(), c);
    }
}
