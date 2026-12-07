//! Token counts of the calls the gateway serves.

use std::fmt;

use serde::{Deserialize, Serialize};
use thiserror::Error;

/// One counter of a [`Usage`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum UsageField {
    /// Prompt tokens the vendor counted, cache tokens aside.
    Input,
    /// Tokens the model produced.
    Output,
    /// Prompt tokens read from the vendor's cache.
    CacheRead,
    /// Prompt tokens written to the vendor's cache.
    CacheWrite,
    /// How many of [`UsageField::CacheWrite`] were written to be kept for
    /// an hour. The rest were written for five minutes.
    CacheWrite1h,
    /// Reasoning tokens the vendor counted in the reply.
    Reasoning,
}

impl UsageField {
    /// Every counter.
    pub const ALL: [UsageField; 6] = [
        UsageField::Input,
        UsageField::Output,
        UsageField::CacheRead,
        UsageField::CacheWrite,
        UsageField::CacheWrite1h,
        UsageField::Reasoning,
    ];

    /// The field's name, as it is written in JSON.
    pub fn as_str(self) -> &'static str {
        match self {
            UsageField::Input => "input",
            UsageField::Output => "output",
            UsageField::CacheRead => "cache_read",
            UsageField::CacheWrite => "cache_write",
            UsageField::CacheWrite1h => "cache_write_1h",
            UsageField::Reasoning => "reasoning",
        }
    }
}

impl fmt::Display for UsageField {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// An addition of token counts that does not fit in 64 bits.
///
/// The counts are left as they were: nothing is wrapped and nothing is
/// partly applied.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Error)]
#[error("adding {right} to {field} ({left}) overflows a 64-bit token count")]
pub struct UsageOverflow {
    /// The counter that did not fit.
    pub field: UsageField,
    /// What the counter held.
    pub left: u64,
    /// What was added to it.
    pub right: u64,
}

/// The token counts of one call, or the sum of several.
///
/// The counters are separate on purpose: the vendor's cache tokens are not
/// part of `input`, and `cache_write_1h` is the hour-long share of
/// `cache_write`, not tokens of its own.
///
/// The JSON keys are the baseline's: `input`, `output`, `cache_read`,
/// `cache_write`, `cache_write_1h` and `reasoning`. `cache_write_1h` is
/// left out when it is zero, as the baseline leaves it out; a record
/// without a key reads that counter as zero.
///
/// ```
/// use rp_storage::Usage;
///
/// let mut sum = Usage::ZERO;
/// sum.accumulate(&Usage { input: 10, output: 5, ..Usage::ZERO }).unwrap();
/// sum.accumulate(&Usage { input: 2, cache_read: 7, ..Usage::ZERO }).unwrap();
/// assert_eq!(sum, Usage { input: 12, output: 5, cache_read: 7, ..Usage::ZERO });
///
/// // an addition that does not fit is refused and changes nothing
/// let mut full = Usage { input: u64::MAX, ..Usage::ZERO };
/// assert!(full.accumulate(&Usage { input: 1, output: 9, ..Usage::ZERO }).is_err());
/// assert_eq!(full, Usage { input: u64::MAX, ..Usage::ZERO });
/// ```
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Usage {
    /// Prompt tokens the vendor counted, cache tokens aside.
    #[serde(default)]
    pub input: u64,
    /// Tokens the model produced.
    #[serde(default)]
    pub output: u64,
    /// Prompt tokens read from the vendor's cache.
    #[serde(default)]
    pub cache_read: u64,
    /// Prompt tokens written to the vendor's cache.
    #[serde(default)]
    pub cache_write: u64,
    /// How many of `cache_write` were written to be kept for an hour.
    #[serde(default, skip_serializing_if = "is_zero")]
    pub cache_write_1h: u64,
    /// Reasoning tokens the vendor counted in the reply.
    #[serde(default)]
    pub reasoning: u64,
}

fn is_zero(value: &u64) -> bool {
    *value == 0
}

fn add(field: UsageField, left: u64, right: u64) -> Result<u64, UsageOverflow> {
    left.checked_add(right)
        .ok_or(UsageOverflow { field, left, right })
}

impl Usage {
    /// No tokens at all.
    pub const ZERO: Usage = Usage {
        input: 0,
        output: 0,
        cache_read: 0,
        cache_write: 0,
        cache_write_1h: 0,
        reasoning: 0,
    };

    /// The value of one counter.
    pub fn field(&self, field: UsageField) -> u64 {
        match field {
            UsageField::Input => self.input,
            UsageField::Output => self.output,
            UsageField::CacheRead => self.cache_read,
            UsageField::CacheWrite => self.cache_write,
            UsageField::CacheWrite1h => self.cache_write_1h,
            UsageField::Reasoning => self.reasoning,
        }
    }

    /// Sets one counter.
    pub fn set_field(&mut self, field: UsageField, value: u64) {
        match field {
            UsageField::Input => self.input = value,
            UsageField::Output => self.output = value,
            UsageField::CacheRead => self.cache_read = value,
            UsageField::CacheWrite => self.cache_write = value,
            UsageField::CacheWrite1h => self.cache_write_1h = value,
            UsageField::Reasoning => self.reasoning = value,
        }
    }

    /// Whether every counter is zero.
    pub fn is_zero(&self) -> bool {
        self == &Usage::ZERO
    }

    /// The sum of these counts and `other`, counter by counter.
    ///
    /// Returns the counter that does not fit when one of them overflows;
    /// the first such counter is the one named, in the order of
    /// [`UsageField::ALL`].
    pub fn checked_add(&self, other: &Usage) -> Result<Usage, UsageOverflow> {
        Ok(Usage {
            input: add(UsageField::Input, self.input, other.input)?,
            output: add(UsageField::Output, self.output, other.output)?,
            cache_read: add(UsageField::CacheRead, self.cache_read, other.cache_read)?,
            cache_write: add(UsageField::CacheWrite, self.cache_write, other.cache_write)?,
            cache_write_1h: add(
                UsageField::CacheWrite1h,
                self.cache_write_1h,
                other.cache_write_1h,
            )?,
            reasoning: add(UsageField::Reasoning, self.reasoning, other.reasoning)?,
        })
    }

    /// Adds `other` to these counts.
    ///
    /// On overflow these counts are left exactly as they were: no counter
    /// is changed, not even one that would have fitted.
    pub fn accumulate(&mut self, other: &Usage) -> Result<(), UsageOverflow> {
        let sum = self.checked_add(other)?;
        *self = sum;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> Usage {
        Usage {
            input: 1_000,
            output: 250,
            cache_read: 4_000,
            cache_write: 300,
            cache_write_1h: 100,
            reasoning: 50,
        }
    }

    #[test]
    fn zero_is_the_default_and_adds_nothing() {
        assert_eq!(Usage::default(), Usage::ZERO);
        assert!(Usage::ZERO.is_zero());
        assert!(!sample().is_zero());
        let mut total = sample();
        total.accumulate(&Usage::ZERO).unwrap();
        assert_eq!(total, sample());
    }

    #[test]
    fn counts_add_counter_by_counter() {
        let mut total = Usage {
            input: 10,
            output: 5,
            ..Usage::ZERO
        };
        total
            .accumulate(&Usage {
                input: 2,
                output: 1,
                cache_read: 7,
                cache_write: 3,
                cache_write_1h: 1,
                reasoning: 4,
            })
            .unwrap();
        assert_eq!(
            total,
            Usage {
                input: 12,
                output: 6,
                cache_read: 7,
                cache_write: 3,
                cache_write_1h: 1,
                reasoning: 4,
            }
        );
    }

    #[test]
    fn every_counter_has_its_own_overflow_path() {
        for field in UsageField::ALL {
            let mut total = Usage::ZERO;
            total.set_field(field, u64::MAX);
            let one = {
                let mut one = Usage::ZERO;
                one.set_field(field, 1);
                one
            };
            let err = total.accumulate(&one).unwrap_err();
            assert_eq!(
                err,
                UsageOverflow {
                    field,
                    left: u64::MAX,
                    right: 1
                },
                "{field} overflowed as another field"
            );
            assert_eq!(total.field(field), u64::MAX, "{field} was changed");
        }
    }

    #[test]
    fn an_overflow_leaves_every_counter_as_it_was() {
        // input and output would fit; reasoning does not, and nothing of
        // the addition is applied
        let before = Usage {
            input: 10,
            output: 20,
            cache_read: 30,
            cache_write: 40,
            cache_write_1h: 5,
            reasoning: u64::MAX,
        };
        let mut total = before;
        let err = total
            .accumulate(&Usage {
                input: 1,
                output: 2,
                cache_read: 3,
                cache_write: 4,
                cache_write_1h: 1,
                reasoning: 1,
            })
            .unwrap_err();
        assert_eq!(err.field, UsageField::Reasoning);
        assert_eq!(total, before);
    }

    #[test]
    fn the_first_counter_that_does_not_fit_is_the_one_named() {
        let total = Usage {
            input: u64::MAX,
            output: u64::MAX,
            ..Usage::ZERO
        };
        let err = total.checked_add(&Usage {
            input: 1,
            output: 1,
            ..Usage::ZERO
        });
        assert_eq!(
            err,
            Err(UsageOverflow {
                field: UsageField::Input,
                left: u64::MAX,
                right: 1
            })
        );
        // checked_add leaves both sides alone
        assert_eq!(total.input, u64::MAX);
    }

    #[test]
    fn json_uses_the_baseline_keys() {
        let json = serde_json::to_string(&sample()).unwrap();
        assert_eq!(
            json,
            r#"{"input":1000,"output":250,"cache_read":4000,"cache_write":300,"cache_write_1h":100,"reasoning":50}"#
        );
        assert_eq!(serde_json::from_str::<Usage>(&json).unwrap(), sample());
    }

    #[test]
    fn a_zero_hour_long_cache_write_is_left_out_and_reads_back_as_zero() {
        let usage = Usage {
            input: 3,
            cache_write: 2,
            ..Usage::ZERO
        };
        let json = serde_json::to_string(&usage).unwrap();
        assert_eq!(
            json,
            r#"{"input":3,"output":0,"cache_read":0,"cache_write":2,"reasoning":0}"#
        );
        assert_eq!(serde_json::from_str::<Usage>(&json).unwrap(), usage);
    }

    #[test]
    fn a_record_without_keys_reads_as_zero_and_a_bad_one_is_refused() {
        assert_eq!(serde_json::from_str::<Usage>("{}").unwrap(), Usage::ZERO);
        assert_eq!(
            serde_json::from_str::<Usage>(r#"{"input":7}"#).unwrap(),
            Usage {
                input: 7,
                ..Usage::ZERO
            }
        );
        assert!(serde_json::from_str::<Usage>(r#"{"input":-1}"#).is_err());
        assert!(serde_json::from_str::<Usage>(r#"{"input":1.5}"#).is_err());
        // a key of another record's shape is ignored, as the baseline's
        // reader ignores it
        assert_eq!(
            serde_json::from_str::<Usage>(r#"{"in":7,"input":8}"#).unwrap(),
            Usage {
                input: 8,
                ..Usage::ZERO
            }
        );
    }

    #[test]
    fn a_field_reads_and_writes_the_counter_it_names() {
        let mut usage = Usage::ZERO;
        for (field, value) in [
            (UsageField::Input, 1),
            (UsageField::Output, 2),
            (UsageField::CacheRead, 3),
            (UsageField::CacheWrite, 4),
            (UsageField::CacheWrite1h, 5),
            (UsageField::Reasoning, 6),
        ] {
            usage.set_field(field, value);
            assert_eq!(usage.field(field), value);
        }
        assert_eq!(
            usage,
            Usage {
                input: 1,
                output: 2,
                cache_read: 3,
                cache_write: 4,
                cache_write_1h: 5,
                reasoning: 6,
            }
        );
        let names: Vec<&str> = UsageField::ALL.iter().map(|f| f.as_str()).collect();
        assert_eq!(
            names,
            [
                "input",
                "output",
                "cache_read",
                "cache_write",
                "cache_write_1h",
                "reasoning"
            ]
        );
    }

    #[test]
    fn the_overflow_error_says_what_did_not_fit() {
        assert_eq!(
            UsageOverflow {
                field: UsageField::CacheRead,
                left: u64::MAX,
                right: 12
            }
            .to_string(),
            format!(
                "adding 12 to cache_read ({}) overflows a 64-bit token count",
                u64::MAX
            )
        );
    }
}
