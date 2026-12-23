//! Money as whole millionths of a US dollar, so that adding many small
//! charges never loses any of them to rounding.

use rust_decimal::Decimal;
use rust_decimal::prelude::ToPrimitive;
use serde::{Deserialize, Serialize};

/// An amount of US dollars, in millionths. Never negative; sums stop at the
/// largest value instead of overflowing.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct MicroUsd(u64);

impl MicroUsd {
    pub const ZERO: Self = Self(0);

    pub const fn from_micros(micros: u64) -> Self {
        Self(micros)
    }

    pub const fn micros(self) -> u64 {
        self.0
    }

    /// The nearest amount to a dollar value from a setting or a stored
    /// record. Negative and invalid values are zero.
    pub fn from_usd(usd: f64) -> Self {
        Self((usd * 1_000_000.0).round() as u64)
    }

    /// A provider's charge, rounded up so that no charge becomes free.
    pub fn charge(usd: Decimal) -> Self {
        if usd <= Decimal::ZERO {
            return Self::ZERO;
        }
        Self(usd.checked_mul(Decimal::from(1_000_000)).and_then(|micros| micros.ceil().to_u64()).unwrap_or(u64::MAX))
    }

    /// In dollars, for display and stored records.
    pub fn usd(self) -> f64 {
        self.0 as f64 / 1_000_000.0
    }

    pub const fn is_zero(self) -> bool {
        self.0 == 0
    }

    pub fn checked_sub(self, other: Self) -> Option<Self> {
        self.0.checked_sub(other.0).map(Self)
    }
}

impl std::ops::Add for MicroUsd {
    type Output = Self;

    fn add(self, other: Self) -> Self {
        Self(self.0.saturating_add(other.0))
    }
}

impl std::ops::AddAssign for MicroUsd {
    fn add_assign(&mut self, other: Self) {
        *self = *self + other;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn charges_round_up_and_settings_to_the_nearest() {
        assert_eq!(MicroUsd::charge(Decimal::new(98, 7)), MicroUsd::from_micros(10));
        assert_eq!(MicroUsd::charge(Decimal::new(75, 2)), MicroUsd::from_micros(750_000));
        assert_eq!(MicroUsd::charge(Decimal::new(-1, 0)), MicroUsd::ZERO);
        assert_eq!(MicroUsd::charge(Decimal::MAX).micros(), u64::MAX);
        assert_eq!(MicroUsd::from_usd(0.1_f32.into()), MicroUsd::from_micros(100_000));
        for invalid in [f64::NAN, -1.0] {
            assert_eq!(MicroUsd::from_usd(invalid), MicroUsd::ZERO);
        }
        assert_eq!(MicroUsd::from_micros(1_500_000).usd(), 1.5);
    }

    #[test]
    fn small_charges_add_up() {
        let mut total = MicroUsd::from_usd(100.0);
        for _ in 0..1_000 {
            total += MicroUsd::from_micros(1);
        }
        assert_eq!(total.micros(), 100_001_000);
        assert_eq!((MicroUsd::from_micros(u64::MAX) + total).micros(), u64::MAX);
    }
}
