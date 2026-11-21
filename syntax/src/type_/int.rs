use num_bigint::BigInt;
use num_bigint::BigUint;
use num_bigint::Sign;
use num_traits::Num;
use num_traits::Signed;
use num_traits::Zero;

/// An arbitrary precision integer.
#[derive(Clone, Default, PartialEq, Eq, Hash)]
pub struct Int(BigInt);

impl Int {
    pub fn new(value: BigInt) -> Self {
        Self(value)
    }

    pub fn from_str_radix(text: &str, radix: u32) -> Option<Self> {
        BigInt::from_str_radix(text, radix).ok().map(Self)
    }

    pub fn as_bigint(&self) -> &BigInt {
        &self.0
    }

    pub fn into_bigint(self) -> BigInt {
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

    pub fn sign(&self) -> Sign {
        self.0.sign()
    }

    pub fn magnitude(&self) -> &BigUint {
        self.0.magnitude()
    }
}

impl From<BigInt> for Int {
    fn from(value: BigInt) -> Self {
        Self(value)
    }
}

impl From<Int> for BigInt {
    fn from(value: Int) -> Self {
        value.0
    }
}

impl From<i64> for Int {
    fn from(value: i64) -> Self {
        Self(BigInt::from(value))
    }
}
