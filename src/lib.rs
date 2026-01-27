use std::ops::{Add, Sub};

use num::Zero;
use num_bigint::BigUint;
use std::hash::Hash;
use thiserror::Error;

#[derive(Error, Debug)]
pub enum EncodedNumError {
    #[error("No encoded number in buffer")]
    NoNumberExistsError,
}

const SPECIAL_BYTES: &[u8] = &[0xFF, 0xFE, 0xFD, 0xFC, 0xFB, 0xFA];

#[derive(Debug, PartialEq, Eq, Clone)]
#[cfg_attr(feature = "rkyv", derive(rkyv::Archive, rkyv::Deserialize, rkyv::Serialize))]
#[cfg_attr(feature = "rkyv", rkyv(compare(PartialEq)))]
#[cfg_attr(feature = "bitcode", derive(bitcode::Encode, bitcode::Decode))]
pub struct EncodedBigUInt(Vec<u8>);

impl Hash for EncodedBigUInt {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        self.0.hash(state);
    }
}

impl num::One for EncodedBigUInt {
    fn one() -> Self {
        Self::from(1usize)
    }
}

impl AsRef<[u8]> for EncodedBigUInt {
    fn as_ref(&self) -> &[u8] {
        &self.0
    }
}

impl std::ops::Mul<EncodedBigUInt> for EncodedBigUInt {
    type Output = EncodedBigUInt;

    fn mul(self, rhs: EncodedBigUInt) -> Self::Output {
        let lhs = BigUint::from(self);
        let rhs = BigUint::from(rhs);
        let result = lhs * rhs;
        result.try_into().unwrap()
    }
}

impl std::ops::AddAssign for EncodedBigUInt {
    fn add_assign(&mut self, rhs: Self) {
        let lhs = BigUint::from(self.clone());
        let rhs = BigUint::from(rhs);
        let sum = lhs + rhs;
        *self = sum.try_into().unwrap()
    }
}

impl std::ops::SubAssign for EncodedBigUInt {
    fn sub_assign(&mut self, rhs: Self) {
        let lhs = BigUint::from(self.clone());
        let rhs = BigUint::from(rhs);
        let diff = lhs - rhs;
        *self = diff.try_into().unwrap()
    }
}

impl Zero for EncodedBigUInt {
    fn zero() -> Self {
        Self::from(0usize)
    }

    fn is_zero(&self) -> bool {
        self.0.len() == 1 && self.0[0] == 0
    }

    fn set_zero(&mut self) {
        *self = Self::zero();
    }
}

impl Add for EncodedBigUInt {
    type Output = EncodedBigUInt;

    fn add(self, rhs: Self) -> Self::Output {
        let lhs = BigUint::from(self);
        let rhs = BigUint::from(rhs);
        let sum = lhs + rhs;
        sum.try_into().unwrap()
    }
}

impl Sub for EncodedBigUInt {
    type Output = EncodedBigUInt;

    fn sub(self, rhs: Self) -> Self::Output {
        let lhs = BigUint::from(self);
        let rhs = BigUint::from(rhs);
        let diff = lhs - rhs;
        diff.try_into().unwrap()
    }
}

impl EncodedBigUInt {
    pub fn zero() -> Self {
        Self::from(0usize)
    }

    fn last_number_byte_length<B: AsRef<[u8]>>(buf: B) -> Result<usize, EncodedNumError> {
        let buf = buf.as_ref();

        if buf.is_empty() {
            return Err(EncodedNumError::NoNumberExistsError);
        }

        let first_byte = buf[buf.len() - 1];

        match first_byte {
            0xFF => {
                // Two bytes long
                if buf.len() < 3 {
                    Err(EncodedNumError::NoNumberExistsError)
                } else {
                    let num_bytes = &buf[buf.len() - 3..buf.len() - 1];
                    let sig_num = significant_le_bytes_num(num_bytes);
                    if sig_num == 1 && !Self::is_special_byte(num_bytes[0]) {
                        Err(EncodedNumError::NoNumberExistsError)
                    } else {
                        Ok(3)
                    }
                }
            }
            0xFE => {
                // Three bytes long
                if buf.len() < 4 {
                    Err(EncodedNumError::NoNumberExistsError)
                } else {
                    let num_bytes = &buf[buf.len() - 4..buf.len() - 1];
                    let sig_num = significant_le_bytes_num(num_bytes);
                    if sig_num != 3 {
                        Err(EncodedNumError::NoNumberExistsError)
                    } else {
                        Ok(4)
                    }
                }
            }
            0xFD => {
                // Four bytes long
                if buf.len() < 5 {
                    Err(EncodedNumError::NoNumberExistsError)
                } else {
                    let num_bytes = &buf[buf.len() - 5..buf.len() - 1];
                    let sig_num = significant_le_bytes_num(num_bytes);
                    if sig_num != 4 {
                        Err(EncodedNumError::NoNumberExistsError)
                    } else {
                        Ok(5)
                    }
                }
            }
            0xFC => {
                // six bytes long
                if buf.len() < 7 {
                    Err(EncodedNumError::NoNumberExistsError)
                } else {
                    let num_bytes = &buf[buf.len() - 7..buf.len() - 1];
                    let sig_num = significant_le_bytes_num(num_bytes);
                    if sig_num < 5 {
                        Err(EncodedNumError::NoNumberExistsError)
                    } else {
                        Ok(7)
                    }
                }
            }
            0xFB => {
                // eight bytes long
                if buf.len() < 9 {
                    Err(EncodedNumError::NoNumberExistsError)
                } else {
                    let num_bytes = &buf[buf.len() - 9..buf.len() - 1];
                    let sig_num = significant_le_bytes_num(num_bytes);
                    if sig_num < 7 {
                        Err(EncodedNumError::NoNumberExistsError)
                    } else {
                        Ok(9)
                    }
                }
            }
            0xFA => {
                // x bytes long
                if buf.len() < 2 {
                    Err(EncodedNumError::NoNumberExistsError)
                } else {
                    let num_bytes_length = buf[buf.len() - 2];
                    let num_bytes_length = usize::from(num_bytes_length);
                    if buf.len() < num_bytes_length + 2 || num_bytes_length < 9 {
                        Err(EncodedNumError::NoNumberExistsError)
                    } else {
                        let num_bytes = &buf[buf.len() - num_bytes_length - 2..buf.len() - 2];
                        if significant_le_bytes_num(num_bytes) != num_bytes_length {
                            Err(EncodedNumError::NoNumberExistsError)
                        } else {
                            Ok(num_bytes_length + 2)
                        }
                    }
                }
            }
            _ => Ok(1),
        }
    }

    pub fn try_pop_from_buf_end(buf: &mut Vec<u8>) -> Result<Self, EncodedNumError> {
        let num_len = Self::last_number_byte_length(&*buf)?;
        let bytes = buf.split_off(buf.len() - num_len);
        Ok(Self(bytes))
    }

    pub fn try_read_from_buf_end(buf: &[u8]) -> Result<(Self, usize), EncodedNumError> {
        let num_len = Self::last_number_byte_length(buf)?;
        let bytes: Vec<u8> = Vec::from(&buf[(buf.len() - num_len)..]);
        Ok((Self(bytes), num_len))
    }

    pub fn try_from_le_bytes<B: AsRef<[u8]>>(bytes: B) -> Result<Self, EncodedNumError> {
        let bytes = bytes.as_ref();
        let sig_len = significant_le_bytes_num(bytes);
        match sig_len {
            0 => Ok(Self(vec![0x00])),
            1 => match bytes[0] {
                0xFF => Ok(Self(vec![bytes[0], 0x00, 0xFF])),
                0xFE => Ok(Self(vec![bytes[0], 0x00, 0xFF])),
                0xFD => Ok(Self(vec![bytes[0], 0x00, 0xFF])),
                0xFC => Ok(Self(vec![bytes[0], 0x00, 0xFF])),
                0xFB => Ok(Self(vec![bytes[0], 0x00, 0xFF])),
                0xFA => Ok(Self(vec![bytes[0], 0x00, 0xFF])),
                _ => Ok(Self(vec![bytes[0]])),
            },
            2 => Ok(Self(vec![bytes[0], bytes[1], 0xFF])),
            3 => Ok(Self(vec![bytes[0], bytes[1], bytes[2], 0xFE])),
            4 => Ok(Self(vec![bytes[0], bytes[1], bytes[2], bytes[3], 0xFD])),
            5 => Ok(Self(vec![bytes[0], bytes[1], bytes[2], bytes[3], bytes[4], 0x00, 0xFC])),
            6 => Ok(Self(vec![bytes[0], bytes[1], bytes[2], bytes[3], bytes[4], bytes[5], 0xFC])),
            7 => Ok(Self(vec![bytes[0], bytes[1], bytes[2], bytes[3], bytes[4], bytes[5], bytes[6], 0x00, 0xFB])),
            8 => Ok(Self(vec![bytes[0], bytes[1], bytes[2], bytes[3], bytes[4], bytes[5], bytes[6], bytes[7], 0xFB])),
            len => {
                let len: u8 = len.try_into().map_err(|_| EncodedNumError::NoNumberExistsError)?;
                let mut v = Vec::from(bytes);
                v.push(len);
                v.push(0xFA);
                Ok(Self(v))
            }
        }
    }

    pub fn bytes_ref(&self) -> &[u8] {
        &self.0
    }

    fn is_special_byte(byte: u8) -> bool {
        SPECIAL_BYTES.contains(&byte)
    }

    /// Internal helper to encode from little-endian bytes (up to 8 bytes)
    fn from_le_bytes_small(b: &[u8]) -> Self {
        let sig_bytes_num = significant_le_bytes_num(b);

        match sig_bytes_num {
            0 => EncodedBigUInt(vec![0]),
            1 => {
                if SPECIAL_BYTES.contains(&b[0]) {
                    EncodedBigUInt(vec![b[0], 0x00, 0xFF])
                } else {
                    EncodedBigUInt(vec![b[0]])
                }
            }
            2 => EncodedBigUInt(vec![b[0], b[1], 0xFF]),
            3 => EncodedBigUInt(vec![b[0], b[1], b[2], 0xFE]),
            4 => EncodedBigUInt(vec![b[0], b[1], b[2], b[3], 0xFD]),
            5 | 6 => EncodedBigUInt(vec![b[0], b[1], b[2], b[3], b[4], b[5], 0xFC]),
            7 | 8 => EncodedBigUInt(vec![b[0], b[1], b[2], b[3], b[4], b[5], b[6], b[7], 0xFB]),
            _ => unreachable!("significant bytes for 8-byte input cannot exceed 8"),
        }
    }
}

impl From<EncodedBigUInt> for BigUint {
    fn from(encoded: EncodedBigUInt) -> Self {
        let first_byte = encoded.0[encoded.0.len() - 1];

        match first_byte {
            0xFF => BigUint::from_bytes_le(&encoded.0[encoded.0.len() - 3..encoded.0.len() - 1]),
            0xFE => BigUint::from_bytes_le(&encoded.0[encoded.0.len() - 4..encoded.0.len() - 1]),
            0xFD => BigUint::from_bytes_le(&encoded.0[encoded.0.len() - 5..encoded.0.len() - 1]),
            0xFC => BigUint::from_bytes_le(&encoded.0[encoded.0.len() - 7..encoded.0.len() - 1]),
            0xFB => BigUint::from_bytes_le(&encoded.0[encoded.0.len() - 9..encoded.0.len() - 1]),
            0xFA => {
                let num_bytes_length = encoded.0[encoded.0.len() - 2];
                let num_bytes_length = usize::from(num_bytes_length);
                BigUint::from_bytes_le(&encoded.0[encoded.0.len() - num_bytes_length - 2..encoded.0.len() - 2])
            }
            _ => BigUint::from_bytes_le(&encoded.0[encoded.0.len() - 1..encoded.0.len()]),
        }
    }
}

impl From<usize> for EncodedBigUInt {
    fn from(num: usize) -> Self {
        Self::from_le_bytes_small(&num.to_le_bytes())
    }
}

impl From<u64> for EncodedBigUInt {
    fn from(num: u64) -> Self {
        Self::from_le_bytes_small(&num.to_le_bytes())
    }
}

impl From<u128> for EncodedBigUInt {
    fn from(num: u128) -> Self {
        let b = num.to_le_bytes();
        let sig_bytes_num = significant_le_bytes_num(&b);

        if sig_bytes_num <= 8 {
            Self::from_le_bytes_small(&b)
        } else {
            // Use 0xFA encoding for >8 significant bytes
            let mut v = Vec::from(&b[0..sig_bytes_num]);
            v.push(sig_bytes_num as u8);
            v.push(0xFA);
            EncodedBigUInt(v)
        }
    }
}

#[cfg(target_arch = "wasm32")]
impl TryFrom<EncodedBigUInt> for usize {
    type Error = EncodedNumError;

    fn try_from(num: EncodedBigUInt) -> Result<Self, Self::Error> {
        if num.0.len() == 1 {
            Ok(usize::from(num.0[0]))
        } else if num.0.len() >= 3 && num.0.len() <= 4 {
            let mut buf = [0u8; 4];
            let data_len = num.0.len() - 1;
            buf[..data_len].copy_from_slice(&num.0[..data_len]);
            Ok(usize::from_le_bytes(buf))
        } else {
            Err(EncodedNumError::NoNumberExistsError)
        }
    }
}

#[cfg(target_arch = "x86_64")]
impl TryFrom<EncodedBigUInt> for usize {
    type Error = EncodedNumError;

    fn try_from(num: EncodedBigUInt) -> Result<Self, Self::Error> {
        if num.0.len() == 1 {
            Ok(usize::from(num.0[0]))
        } else if num.0.len() >= 3 && num.0.len() <= 9 {
            let mut buf = [0u8; 8];
            let data_len = num.0.len() - 1;
            buf[..data_len].copy_from_slice(&num.0[..data_len]);
            Ok(usize::from_le_bytes(buf))
        } else {
            Err(EncodedNumError::NoNumberExistsError)
        }
    }
}

impl TryFrom<EncodedBigUInt> for u64 {
    type Error = EncodedNumError;

    fn try_from(num: EncodedBigUInt) -> Result<Self, Self::Error> {
        if num.0.len() == 1 {
            Ok(u64::from(num.0[0]))
        } else if num.0.len() >= 3 && num.0.len() <= 9 {
            let mut buf = [0u8; 8];
            let data_len = num.0.len() - 1;
            buf[..data_len].copy_from_slice(&num.0[..data_len]);
            Ok(u64::from_le_bytes(buf))
        } else {
            Err(EncodedNumError::NoNumberExistsError)
        }
    }
}

impl TryFrom<EncodedBigUInt> for u128 {
    type Error = EncodedNumError;

    fn try_from(num: EncodedBigUInt) -> Result<Self, Self::Error> {
        if num.0.len() == 1 {
            Ok(u128::from(num.0[0]))
        } else {
            match num.0[num.0.len() - 1] {
                0xFB..=0xFF => {
                    let mut buf = [0u8; 16];
                    let data_len = num.0.len() - 1;
                    buf[..data_len].copy_from_slice(&num.0[..data_len]);
                    Ok(u128::from_le_bytes(buf))
                }
                0xFA => {
                    let data_len = num.0.len() - 2;
                    if data_len > 16 {
                        return Err(EncodedNumError::NoNumberExistsError);
                    }
                    let mut buf = [0u8; 16];
                    buf[..data_len].copy_from_slice(&num.0[..data_len]);
                    Ok(u128::from_le_bytes(buf))
                }
                _ => Err(EncodedNumError::NoNumberExistsError),
            }
        }
    }
}

impl TryFrom<BigUint> for EncodedBigUInt {
    type Error = EncodedNumError;

    fn try_from(value: BigUint) -> Result<Self, Self::Error> {
        let le_bytes = value.to_bytes_le();
        Self::try_from_le_bytes(&le_bytes)
    }
}

impl PartialOrd for EncodedBigUInt {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for EncodedBigUInt {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        use std::cmp::Ordering;

        // Compare by encoded length first (longer = larger number)
        match self.0.len().cmp(&other.0.len()) {
            Ordering::Less => Ordering::Less,
            Ordering::Greater => Ordering::Greater,
            Ordering::Equal => {
                // Single-byte values: direct comparison
                if self.0.len() == 1 {
                    return self.0[0].cmp(&other.0[0]);
                }

                // Multi-byte values: compare data bytes from most significant to least significant
                let last_index = if self.0[self.0.len() - 1] == 0xFA {
                    self.0.len() - 2 // Skip length byte and marker
                } else {
                    self.0.len() - 1 // Skip marker only
                };

                for ix in (0..last_index).rev() {
                    match self.0[ix].cmp(&other.0[ix]) {
                        Ordering::Equal => {}
                        other_ordering => return other_ordering,
                    }
                }
                Ordering::Equal
            }
        }
    }
}

fn significant_le_bytes_num(rep: &[u8]) -> usize {
    for n in (0..rep.len()).rev() {
        if rep[n] != 0 {
            return n + 1;
        }
    }
    0
}

#[cfg(test)]
mod tests {
    use super::*;
    use rand::prelude::*;

    // TODO: tests need to be made much better

    #[test]
    fn test_try_read_from_buf_end_empty_buf_read_returns_error() {
        let buf: Vec<u8> = vec![];
        let result = EncodedBigUInt::try_read_from_buf_end(&buf);
        assert_eq!(result.is_ok(), false);
    }

    #[test]
    fn test_try_read_from_buf_end_single_byte_buf_read_works() {
        fn test_byte(num: u64) {
            let byte: u8 = num.try_into().unwrap();
            let buf: Vec<u8> = vec![byte];
            let result = EncodedBigUInt::try_read_from_buf_end(&buf);
            assert_eq!(result.is_ok(), true);
            let (encoded, read_bytes_num) = result.unwrap();
            assert_eq!(read_bytes_num, 1);
            assert_eq!(encoded, EncodedBigUInt::from(num));
        }

        test_byte(0);
        test_byte(50);
        test_byte(0xF9);
    }

    #[test]
    fn test_try_read_from_buf_end_single_special_byte_fails() {
        for special_byte in SPECIAL_BYTES {
            let result = EncodedBigUInt::try_read_from_buf_end(&vec![*special_byte]);
            assert_eq!(result.is_ok(), false);
        }
    }

    #[test]
    fn test_try_read_from_buf_end_works() {
        fn test_buf(buf: &[u8], should_read_bytes: usize, should_work: bool) {
            let result = EncodedBigUInt::try_read_from_buf_end(&buf);
            assert_eq!(result.is_ok(), should_work);
            if result.is_ok() {
                let (encoded, read_bytes_num) = result.unwrap();
                assert_eq!(read_bytes_num, should_read_bytes);
                assert_eq!(encoded.bytes_ref(), &buf[buf.len() - read_bytes_num..]);
            }
        }

        // Test reading two byte number (three byte encoding)
        test_buf(&vec![0x01, 0x01, 0xFF], 3, true);
        test_buf(&vec![0xFA, 0x00, 0xFF], 3, true);
        test_buf(&vec![0xFA, 0xFA, 0x00, 0xFF], 3, true);
        test_buf(&vec![0xF9, 0x00, 0xFF], 0, false);
        test_buf(&vec![0x01, 0x00, 0xFF], 0, false);

        // Test reading three byte number (four byte encoding)
        test_buf(&vec![0x01, 0x01, 0x01, 0xFE], 4, true);
        test_buf(&vec![0x01, 0x01, 0x00, 0xFE], 0, false);
        test_buf(&vec![0xFF, 0xFF, 0xFF, 0xFE], 4, true);
        test_buf(&vec![0xFF, 0xFF, 0xFF, 0xFF, 0xFE], 4, true);

        // Test reading four byte number (five byte encoding)
        test_buf(&vec![0x01, 0x01, 0x01, 0x01, 0xFD], 5, true);
        test_buf(&vec![0x01, 0x01, 0x01, 0x00, 0xFD], 0, false);
        test_buf(&vec![0xFF, 0xFF, 0xFF, 0xFF, 0xFD], 5, true);
        test_buf(&vec![0xFF, 0x32, 0xFF, 0xFF, 0xFF, 0xFD], 5, true);

        // Test reading six byte number (seven byte encoding)
        test_buf(&vec![0x01, 0x01, 0x01, 0x01, 0x01, 0x01, 0xFC], 7, true);
        test_buf(&vec![0x01, 0x01, 0x01, 0x01, 0x01, 0x00, 0xFC], 7, true);
        test_buf(&vec![0xFF, 0x01, 0x01, 0x01, 0x01, 0x01, 0x00, 0xFC], 7, true);
        test_buf(&vec![0x01, 0x01, 0x01, 0x00, 0xFC], 0, false);
        test_buf(&vec![0xFF, 0xFF, 0x12, 0x33, 0xDE, 0xFF, 0xFF, 0x00, 0xFC], 7, true);
        test_buf(&vec![0xFF, 0x34, 0x32, 0xFF, 0x12, 0xFF, 0xFF, 0xFC], 7, true);
        test_buf(&vec![0xFF, 0x34, 0x32, 0xFF, 0x12, 0xFF, 0xFF, 0x00, 0x00, 0xFC], 0, false);

        // Test reading eight byte number (nine byte encoding)
        test_buf(&vec![0x01, 0x01, 0x01, 0x01, 0x01, 0x01, 0x01, 0x01, 0xFB], 9, true);
        test_buf(&vec![0x01, 0x01, 0x01, 0x01, 0x01, 0x01, 0x01, 0x00, 0xFB], 9, true);
        test_buf(&vec![0xFF, 0x32, 0x55, 0x01, 0x01, 0x01, 0x01, 0x01, 0x00, 0xFB], 9, true);
        test_buf(&vec![0x01, 0x01, 0x01, 0x00, 0xFB], 0, false);
        test_buf(&vec![0xFF, 0xFF, 0x12, 0x33, 0xDE, 0xFF, 0xFF, 0x00, 0xFB], 9, true);
        test_buf(&vec![0xFF, 0x34, 0x32, 0xFF, 0x12, 0xFF, 0xFF, 0x12, 0x33, 0x22, 0xFB], 9, true);
        test_buf(&vec![0xFF, 0x12, 0x54, 0x34, 0x32, 0xFF, 0x12, 0xFF, 0xFF, 0x00, 0x00, 0xFB], 0, false);

        // Test reading x byte number (x + 2 byte encoding, x must be > 8)
        test_buf(&vec![0x01, 0x01, 0x01, 0x01, 0x01, 0x01, 0x01, 0x01, 0x01, 0x09, 0xFA], 11, true);
        test_buf(&vec![0x01, 0x01, 0x01, 0x01, 0x01, 0x01, 0x01, 0x00, 0x01, 0x01, 0x09, 0xFA], 11, true);
        test_buf(&vec![0xFF, 0x32, 0x55, 0x01, 0x01, 0x01, 0x01, 0x00, 0x01, 0x12, 0x12, 0xFF, 0xFE, 0x0A, 0xFA], 12, true);
        test_buf(&vec![0xFF, 0x32, 0x55, 0x01, 0x01, 0x01, 0x01, 0x01, 0x00, 0x12, 0x12, 0xFF, 0x00, 0x0A, 0xFA], 0, false);
        test_buf(&vec![0x12, 0xFF, 0x0A, 0xFA], 0, false);
        test_buf(&vec![0x12, 0xFF, 0xFF, 0x00, 0x01, 0x02, 0x03, 0x04, 0x08, 0xFA], 0, false);
        test_buf(&vec![0x12, 0xFF, 0xFF, 0x00, 0x01, 0x02, 0x03, 0x00, 0x08, 0xFA], 0, false);
    }

    #[test]
    fn test_u64_min_max_works() {
        let encoded_1 = EncodedBigUInt::from(u64::MAX);
        let (encoded_2, _) = EncodedBigUInt::try_read_from_buf_end(&vec![0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFB]).unwrap();
        assert_eq!(encoded_1, encoded_2);

        let encoded_1 = EncodedBigUInt::from(u64::MIN);
        let (encoded_2, _) = EncodedBigUInt::try_read_from_buf_end(&vec![0x00]).unwrap();
        assert_eq!(encoded_1, encoded_2);
    }

    #[test]
    fn test_u64_works() {
        fn test_u64(num: u64) {
            let encoded_1 = EncodedBigUInt::from(num);
            let encoded_2 = EncodedBigUInt::try_from_le_bytes(&num.to_le_bytes()).unwrap();

            assert_eq!(encoded_1, encoded_2);

            let decoded_1: u64 = encoded_1.try_into().unwrap();
            assert_eq!(decoded_1, num);

            let decoded_2: u64 = encoded_2.try_into().unwrap();
            assert_eq!(decoded_2, num);
        }

        test_u64(100);
        test_u64(255);
        test_u64(1024);
        test_u64(34277);
        test_u64(65536);
        test_u64(65536 * 256);
        test_u64(65536 * 256 * 256);
        test_u64(34932849984);
        test_u64(6663191710521555724);
        test_u64(u64::MAX);
        test_u64(u64::MIN);
    }

    #[test]
    fn test_u128_works() {
        fn test_u128(num: u128) {
            let encoded_1 = EncodedBigUInt::from(num);
            let encoded_2 = EncodedBigUInt::try_from_le_bytes(&num.to_le_bytes()).unwrap();

            assert_eq!(encoded_1, encoded_2);

            let decoded_1: u128 = encoded_1.try_into().unwrap();
            assert_eq!(decoded_1, num);

            let decoded_2: u128 = encoded_2.try_into().unwrap();
            assert_eq!(decoded_2, num);
        }

        test_u128(100);
        test_u128(255);
        test_u128(1024);
        test_u128(34277);
        test_u128(65536);
        test_u128(65536 * 256);
        test_u128(65536 * 256 * 256);
        test_u128(34932849984);
        test_u128(6663191710521555724);
        test_u128(70207295845981010419332358172334998884);
        test_u128(21954040150084042754407221464189321227);
        test_u128(u128::MAX);
        test_u128(u128::MIN);
    }

    #[test]
    fn test_random_u64_works() {
        let mut rng = rand::rng();

        for _ in 0..10000000 {
            let random: u64 = rng.random();
            let encoded = EncodedBigUInt::from(random);
            let decoded: Result<u64, _> = encoded.try_into();

            assert_eq!(decoded.is_ok(), true);
            assert_eq!(decoded.unwrap(), random);
        }
    }

    #[test]
    fn test_random_u128_works() {
        let mut rng = rand::rng();

        for _ in 0..10000000 {
            let random: u128 = rng.random();
            let encoded = EncodedBigUInt::from(random);
            let decoded: Result<u128, _> = encoded.try_into();

            assert_eq!(decoded.is_ok(), true);
            assert_eq!(decoded.unwrap(), random);
        }
    }

    #[test]
    fn test_faulty_buf_fails() {
        // single byte
        let faulty = vec![0xFF];
        let decoded = EncodedBigUInt::try_read_from_buf_end(&faulty);
        assert_eq!(decoded.is_ok(), false);

        // two byte exaple fail
        let faulty = &vec![0x00, 0xFF];
        let decoded = EncodedBigUInt::try_read_from_buf_end(&faulty);
        assert_eq!(decoded.is_ok(), false);

        // longer example
        let faulty = &vec![0x00, 0x01, 0x02, 0xFB];
        let decoded = EncodedBigUInt::try_read_from_buf_end(&faulty);
        assert_eq!(decoded.is_ok(), false);
    }

    #[test]
    fn test_compare_u128() {
        fn compare(left: u128, right: u128) {
            let n1 = EncodedBigUInt::from(left);
            let n2 = EncodedBigUInt::from(right);
            if n1 > n2 {
                eprintln!("n1: {:?} n2: {:?}", n1.bytes_ref().to_vec(), n2.bytes_ref().to_vec());
                panic!("");
            }
        }

        compare(10, 11);
        compare(0xF8, 0xF9);
        compare(0xF9, 0xFA);
        compare(0xFA, 0xFB);
        compare(0xF9, 0xFF);
        compare(0xF9, 0x100);
        compare(758438593457389458437597935, 758438593457389458437597936);
        compare(0, 758438593457389458437597936);
        compare(u128::MIN, u128::MAX);

        let mut rng = rand::rng();
        for _ in 0..1000000 {
            let n1: u128 = rng.random();
            let n2: u128 = rng.random();
            if n1 < n2 {
                compare(n1, n2);
            } else {
                compare(n2, n1)
            }
        }
    }

    #[test]
    fn test_compare_u64() {
        fn compare(left: u64, right: u64) {
            let n1 = EncodedBigUInt::from(left);
            let n2 = EncodedBigUInt::from(right);
            if n1 > n2 {
                eprintln!("n1: {:?} n2: {:?}", n1.bytes_ref().to_vec(), n2.bytes_ref().to_vec());
                panic!("");
            }
        }

        compare(10, 11);
        compare(0xF8, 0xF9);
        compare(0xF9, 0xFA);
        compare(0xFA, 0xFB);
        compare(0xF9, 0xFF);
        compare(0xF9, 0x100);
        compare(7584385934537597935, 7584385934537597937);
        compare(0, 7584385934537597937);
        compare(u64::MIN, u64::MAX);

        let mut rng = rand::rng();
        for _ in 0..1000000 {
            let n1: u64 = rng.random();
            let n2: u64 = rng.random();
            if n1 < n2 {
                compare(n1, n2);
            } else {
                compare(n2, n1)
            }
        }
    }

    // ============ Additional comprehensive tests ============

    #[test]
    fn test_zero_trait() {
        use num::Zero;

        let zero = EncodedBigUInt::zero();
        assert!(zero.is_zero());
        assert_eq!(zero.bytes_ref(), &[0x00]);

        let non_zero = EncodedBigUInt::from(1u64);
        assert!(!non_zero.is_zero());

        let mut val = EncodedBigUInt::from(42u64);
        assert!(!val.is_zero());
        val.set_zero();
        assert!(val.is_zero());
    }

    #[test]
    fn test_one_trait() {
        use num::One;

        let one = EncodedBigUInt::one();
        assert_eq!(one.bytes_ref(), &[0x01]);

        let decoded: u64 = one.try_into().unwrap();
        assert_eq!(decoded, 1);
    }

    #[test]
    fn test_arithmetic_add() {
        let a = EncodedBigUInt::from(100u64);
        let b = EncodedBigUInt::from(50u64);
        let sum = a + b;
        let result: u64 = sum.try_into().unwrap();
        assert_eq!(result, 150);

        // Test addition across encoding boundaries
        let a = EncodedBigUInt::from(200u64);
        let b = EncodedBigUInt::from(100u64);
        let sum = a + b;
        let result: u64 = sum.try_into().unwrap();
        assert_eq!(result, 300); // Crosses into 2-byte encoding

        // Large number addition
        let a = EncodedBigUInt::from(u64::MAX - 1);
        let b = EncodedBigUInt::from(1u64);
        let sum = a + b;
        let result: u64 = sum.try_into().unwrap();
        assert_eq!(result, u64::MAX);
    }

    #[test]
    fn test_arithmetic_sub() {
        let a = EncodedBigUInt::from(100u64);
        let b = EncodedBigUInt::from(50u64);
        let diff = a - b;
        let result: u64 = diff.try_into().unwrap();
        assert_eq!(result, 50);

        // Subtraction crossing encoding boundaries
        let a = EncodedBigUInt::from(300u64);
        let b = EncodedBigUInt::from(200u64);
        let diff = a - b;
        let result: u64 = diff.try_into().unwrap();
        assert_eq!(result, 100);
    }

    #[test]
    fn test_arithmetic_mul() {
        let a = EncodedBigUInt::from(10u64);
        let b = EncodedBigUInt::from(20u64);
        let product = a * b;
        let result: u64 = product.try_into().unwrap();
        assert_eq!(result, 200);

        // Multiplication crossing encoding boundaries
        let a = EncodedBigUInt::from(1000u64);
        let b = EncodedBigUInt::from(1000u64);
        let product = a * b;
        let result: u64 = product.try_into().unwrap();
        assert_eq!(result, 1_000_000);
    }

    #[test]
    fn test_arithmetic_add_assign() {
        let mut a = EncodedBigUInt::from(100u64);
        let b = EncodedBigUInt::from(50u64);
        a += b;
        let result: u64 = a.try_into().unwrap();
        assert_eq!(result, 150);
    }

    #[test]
    fn test_arithmetic_sub_assign() {
        let mut a = EncodedBigUInt::from(100u64);
        let b = EncodedBigUInt::from(50u64);
        a -= b;
        let result: u64 = a.try_into().unwrap();
        assert_eq!(result, 50);
    }

    #[test]
    fn test_special_byte_encoding() {
        // Values 0xFA-0xFF require special encoding (3 bytes instead of 1)
        for special in [0xFA_u64, 0xFB, 0xFC, 0xFD, 0xFE, 0xFF] {
            let encoded = EncodedBigUInt::from(special);
            // Should be encoded as 3 bytes: [value, 0x00, 0xFF]
            assert_eq!(encoded.bytes_ref().len(), 3, "Special byte {} should be 3 bytes", special);
            assert_eq!(encoded.bytes_ref()[0], special as u8);
            assert_eq!(encoded.bytes_ref()[1], 0x00);
            assert_eq!(encoded.bytes_ref()[2], 0xFF);

            // Roundtrip should work
            let decoded: u64 = encoded.try_into().unwrap();
            assert_eq!(decoded, special);
        }

        // Value 0xF9 should be single byte (not special)
        let encoded = EncodedBigUInt::from(0xF9_u64);
        assert_eq!(encoded.bytes_ref().len(), 1);
        assert_eq!(encoded.bytes_ref()[0], 0xF9);
    }

    #[test]
    fn test_encoding_boundary_values() {
        // Test values at encoding size boundaries
        let boundaries: Vec<(u64, usize)> = vec![
            (0, 1),                  // Zero: 1 byte
            (1, 1),                  // Min non-zero: 1 byte
            (0xF9, 1),               // Max single-byte normal: 1 byte
            (0xFA, 3),               // First special byte: 3 bytes
            (0xFF, 3),               // Last special byte: 3 bytes
            (0x100, 3),              // First 2-byte value: 3 bytes (2 data + marker)
            (0xFFFF, 3),             // Max 2-byte value: 3 bytes
            (0x10000, 4),            // First 3-byte value: 4 bytes
            (0xFFFFFF, 4),           // Max 3-byte value: 4 bytes
            (0x1000000, 5),          // First 4-byte value: 5 bytes
            (0xFFFFFFFF, 5),         // Max 4-byte value: 5 bytes
            (0x100000000, 7),        // First 5-byte value: 7 bytes (6 data + marker)
            (0xFFFFFFFFFFFF, 7),     // Max 6-byte value: 7 bytes
            (0x1000000000000, 9),    // First 7-byte value: 9 bytes
            (0xFFFFFFFFFFFFFFFF, 9), // Max 8-byte value (u64::MAX): 9 bytes
        ];

        for (value, expected_len) in boundaries {
            let encoded = EncodedBigUInt::from(value);
            assert_eq!(encoded.bytes_ref().len(), expected_len, "Value {} should encode to {} bytes, got {}", value, expected_len, encoded.bytes_ref().len());

            // Roundtrip check
            let decoded: u64 = encoded.try_into().unwrap();
            assert_eq!(decoded, value, "Roundtrip failed for {}", value);
        }
    }

    #[test]
    fn test_try_pop_from_buf_end() {
        // Test popping from buffer
        let mut buf = vec![0x01, 0x02, 0x03, 0x42]; // [garbage, garbage, garbage, value=0x42]
        let popped = EncodedBigUInt::try_pop_from_buf_end(&mut buf).unwrap();
        assert_eq!(buf, vec![0x01, 0x02, 0x03]); // Buffer should have value removed
        let value: u64 = popped.try_into().unwrap();
        assert_eq!(value, 0x42);

        // Test popping multi-byte encoded value
        let mut buf = vec![0x99, 0x01, 0x02, 0xFF]; // [garbage, 0x0201, marker]
        let popped = EncodedBigUInt::try_pop_from_buf_end(&mut buf).unwrap();
        assert_eq!(buf, vec![0x99]); // Only garbage remains
        let value: u64 = popped.try_into().unwrap();
        assert_eq!(value, 0x0201);

        // Test empty buffer fails
        let mut empty: Vec<u8> = vec![];
        assert!(EncodedBigUInt::try_pop_from_buf_end(&mut empty).is_err());
    }

    #[test]
    fn test_usize_conversion() {
        let values: Vec<usize> = vec![0, 1, 100, 255, 256, 65535, 65536, 1_000_000];

        for val in values {
            let encoded = EncodedBigUInt::from(val);
            let decoded: usize = encoded.try_into().unwrap();
            assert_eq!(decoded, val, "usize roundtrip failed for {}", val);
        }
    }

    #[test]
    fn test_biguint_conversion() {
        use num_bigint::BigUint;

        // Test small value
        let original = BigUint::from(12345u64);
        let encoded = EncodedBigUInt::try_from(original.clone()).unwrap();
        let decoded = BigUint::from(encoded);
        assert_eq!(decoded, original);

        // Test large value (> u64)
        let original = BigUint::from(u128::MAX);
        let encoded = EncodedBigUInt::try_from(original.clone()).unwrap();
        let decoded = BigUint::from(encoded);
        assert_eq!(decoded, original);

        // Test very large value
        let original = BigUint::parse_bytes(b"123456789012345678901234567890123456789012345678901234567890", 10).unwrap();
        let encoded = EncodedBigUInt::try_from(original.clone()).unwrap();
        let decoded = BigUint::from(encoded);
        assert_eq!(decoded, original);
    }

    #[test]
    fn test_clone_and_eq() {
        let original = EncodedBigUInt::from(12345u64);
        let cloned = original.clone();
        assert_eq!(original, cloned);
        assert_eq!(original.bytes_ref(), cloned.bytes_ref());
    }

    #[test]
    fn test_hash_consistency() {
        use std::collections::HashMap;

        let mut map: HashMap<EncodedBigUInt, &str> = HashMap::new();

        let key1 = EncodedBigUInt::from(100u64);
        map.insert(key1.clone(), "hundred");

        // Same value should retrieve the same entry
        let key2 = EncodedBigUInt::from(100u64);
        assert_eq!(map.get(&key2), Some(&"hundred"));

        // Different value should not be found
        let key3 = EncodedBigUInt::from(101u64);
        assert_eq!(map.get(&key3), None);
    }

    #[test]
    fn test_as_ref() {
        let encoded = EncodedBigUInt::from(0x1234u64);
        let bytes: &[u8] = encoded.as_ref();
        assert_eq!(bytes, encoded.bytes_ref());
    }

    #[test]
    fn test_ordering_equality() {
        let a = EncodedBigUInt::from(100u64);
        let b = EncodedBigUInt::from(100u64);
        let c = EncodedBigUInt::from(101u64);

        assert!(a == b);
        assert!(a <= b);
        assert!(a >= b);
        assert!(a < c);
        assert!(c > a);
        assert!(a != c);
    }

    #[test]
    fn test_try_from_le_bytes_edge_cases() {
        // Empty bytes should give zero
        let encoded = EncodedBigUInt::try_from_le_bytes(&[]).unwrap();
        assert!(num::Zero::is_zero(&encoded));

        // All zeros should give zero
        let encoded = EncodedBigUInt::try_from_le_bytes(&[0, 0, 0, 0]).unwrap();
        assert!(num::Zero::is_zero(&encoded));

        // Leading zeros should be trimmed
        let encoded = EncodedBigUInt::try_from_le_bytes(&[0x42, 0x00, 0x00]).unwrap();
        let decoded: u64 = encoded.try_into().unwrap();
        assert_eq!(decoded, 0x42);
    }

    #[test]
    fn test_debug_format() {
        let encoded = EncodedBigUInt::from(42u64);
        let debug_str = format!("{:?}", encoded);
        assert!(debug_str.contains("EncodedBigUInt"));
    }
}
