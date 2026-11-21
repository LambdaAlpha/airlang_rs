use bigdecimal::BigDecimal;
use num_bigint::BigInt;
use num_traits::Signed;
use num_traits::Zero;

/// An arbitrary precision decimal.
#[derive(Clone, Default, PartialEq, Eq, Hash)]
pub struct Decimal(BigDecimal);

impl Decimal {
    pub fn new(value: BigDecimal) -> Self {
        Self(value)
    }

    pub fn from_bigint_scale(value: BigInt, scale: i64) -> Self {
        Self(BigDecimal::from_bigint(value, scale))
    }

    pub fn as_bigdecimal(&self) -> &BigDecimal {
        &self.0
    }

    pub fn into_bigdecimal(self) -> BigDecimal {
        self.0
    }

    pub fn is_zero(&self) -> bool {
        self.0.is_zero()
    }

    pub fn is_positive(&self) -> bool {
        self.0.is_positive()
    }

    pub fn is_negative(&self) -> bool {
        self.0.is_negative()
    }

    pub fn order_of_magnitude(&self) -> i64 {
        self.0.order_of_magnitude()
    }

    pub fn digits(&self) -> u64 {
        self.0.digits()
    }

    pub fn fractional_digit_count(&self) -> i64 {
        self.0.fractional_digit_count()
    }

    pub fn into_bigint_and_scale(self) -> (BigInt, i64) {
        self.0.into_bigint_and_scale()
    }

    pub fn abs(&self) -> Self {
        Self(self.0.abs())
    }

    pub fn to_plain_string(&self) -> String {
        self.0.to_plain_string()
    }
}

impl From<BigDecimal> for Decimal {
    fn from(value: BigDecimal) -> Self {
        Self(value)
    }
}

impl From<Decimal> for BigDecimal {
    fn from(value: Decimal) -> Self {
        value.0
    }
}
