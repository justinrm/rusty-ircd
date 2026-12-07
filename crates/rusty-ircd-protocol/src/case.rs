//! ASCII casemapping.
//!
//! Comparison folds `A-Z` to `a-z` and leaves every other byte unchanged.
//! Historical RFC 1459 equivalence of `[]\~` and `{}|^` is not applied.
//! The original display string is never modified.

use std::borrow::Cow;

/// Casemapping argument for comparison. Nickname storage stays a display string.
///
/// `rfc1459` is not implemented. The argument exists so a later mode can be
/// added without a second nickname representation.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CaseMapping {
    /// Fold `A-Z` to `a-z` only.
    Ascii,
}

/// Report whether `left` and `right` are equal under `mapping`.
#[must_use]
pub fn equivalent(mapping: CaseMapping, left: &str, right: &str) -> bool {
    match mapping {
        CaseMapping::Ascii => ascii_equivalent(left, right),
    }
}

/// Comparison key for `value`. Does not modify `value`.
#[must_use]
pub fn canonical<'a>(mapping: CaseMapping, value: &'a str) -> Cow<'a, str> {
    match mapping {
        CaseMapping::Ascii => {
            if value.bytes().any(|byte| byte.is_ascii_uppercase()) {
                Cow::Owned(value.to_ascii_lowercase())
            } else {
                Cow::Borrowed(value)
            }
        }
    }
}

fn ascii_equivalent(left: &str, right: &str) -> bool {
    left.eq_ignore_ascii_case(right)
}
