/// A bit string of arbitrary length.
///
/// Bits are packed most-significant-bit first into bytes. The length
/// participates in equality: the empty bit string is not equal to a bit string
/// of zero-valued bits.
#[derive(Clone, Default, PartialEq, Eq, Hash)]
pub struct Bit {
    bytes: Vec<u8>,
    len: usize,
}

impl Bit {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn from_bool(value: bool) -> Self {
        let mut bit = Self::with_len(1);
        if value {
            bit.set(0);
        }
        bit
    }

    pub fn from_binary(text: &str) -> Option<Self> {
        let len = text.chars().count();
        let mut bit = Self::with_len(len);
        for (index, c) in text.chars().enumerate() {
            match c {
                '0' => {},
                '1' => bit.set(index),
                _ => return None,
            }
        }
        Some(bit)
    }

    /// Parse a hexadecimal bit string. Every digit contributes four bits, so
    /// leading zeros are significant.
    pub fn from_hex(text: &str) -> Option<Self> {
        let digits = text.chars().count();
        let mut bit = Self::with_len(digits * 4);
        for (index, c) in text.chars().enumerate() {
            let value = match c {
                '0' ..= '9' => c as u8 - b'0',
                'a' ..= 'f' => c as u8 - b'a' + 10,
                _ => return None,
            };
            for shift in 0 .. 4 {
                if value & (1 << (3 - shift)) != 0 {
                    bit.set(index * 4 + shift);
                }
            }
        }
        Some(bit)
    }

    pub fn len(&self) -> usize {
        self.len
    }

    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    pub fn get(&self, index: usize) -> Option<bool> {
        if index >= self.len {
            return None;
        }
        let byte = self.bytes[index / 8];
        let mask = 0x80 >> (index % 8);
        Some(byte & mask != 0)
    }

    pub fn iter(&self) -> impl Iterator<Item = bool> + '_ {
        (0 .. self.len).map(|index| self.get(index).unwrap())
    }

    pub fn is_true(&self) -> bool {
        self.len == 1 && self.get(0) == Some(true)
    }

    pub fn is_false(&self) -> bool {
        self.len == 1 && self.get(0) == Some(false)
    }

    pub fn to_binary_string(&self) -> String {
        self.iter().map(|bit| if bit { '1' } else { '0' }).collect()
    }

    fn with_len(len: usize) -> Self {
        Self { bytes: vec![0; len.div_ceil(8)], len }
    }

    fn set(&mut self, index: usize) {
        let byte = &mut self.bytes[index / 8];
        *byte |= 0x80 >> (index % 8);
    }
}

impl From<bool> for Bit {
    fn from(value: bool) -> Self {
        Self::from_bool(value)
    }
}

impl From<&Bit> for Bit {
    fn from(value: &Bit) -> Self {
        value.clone()
    }
}

#[cfg(test)]
mod tests {
    use super::Bit;

    #[test]
    fn bits_are_packed() {
        assert_eq!(Bit::from_binary("").unwrap().bytes.len(), 0);
        assert_eq!(Bit::from_binary("1").unwrap().bytes.len(), 1);
        assert_eq!(Bit::from_binary("11111111").unwrap().bytes.len(), 1);
        assert_eq!(Bit::from_binary("111111111").unwrap().bytes.len(), 2);
        assert_eq!(Bit::from_hex("00").unwrap().bytes.len(), 1);
        assert_eq!(Bit::from_hex("000").unwrap().bytes.len(), 2);
    }

    #[test]
    fn bits_round_trip() {
        for text in ["", "0", "1", "01", "101", "00000000", "111111111", "101010101"] {
            let bit = Bit::from_binary(text).unwrap();
            assert_eq!(bit.to_binary_string(), text);
            assert_eq!(bit.len(), text.len());
            for (index, c) in text.chars().enumerate() {
                assert_eq!(bit.get(index), Some(c == '1'));
            }
            assert_eq!(bit.get(text.len()), None);
        }
        for text in ["", "0", "1", "01", "abcdef", "001122"] {
            let bit = Bit::from_hex(text).unwrap();
            assert_eq!(bit.len(), text.len() * 4);
        }
    }

    #[test]
    fn bit_equality_includes_length() {
        assert_ne!(Bit::from_binary("0").unwrap(), Bit::from_binary("00").unwrap());
        assert_eq!(Bit::from_hex("1").unwrap(), Bit::from_binary("0001").unwrap());
    }
}
