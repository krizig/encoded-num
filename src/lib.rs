use bytes::Bytes;
use num_bigint::BigUint;
use rkyv_ext::WithBytes;
use thiserror::Error;

pub mod rkyv_ext;

#[derive(Error, Debug)]
pub enum EncodedNumError {
    #[error("No encoded number in buffer")]
    NoNumberExistsError,
}

const SPECIAL_BYTES: &[u8] = &[0xFF, 0xFE, 0xFD, 0xFC, 0xFB, 0xFA];

#[derive(Debug, PartialEq, Eq, Clone, rkyv::Archive, rkyv::Deserialize, rkyv::Serialize)]
pub struct EncodedBigUInt {
    #[rkyv(with = WithBytes)]
    bytes: Bytes,
}

impl num::One for EncodedBigUInt {
    fn one() -> Self {
        Self::from(1usize)
    }
}

impl std::ops::Mul<EncodedBigUInt> for EncodedBigUInt {
    type Output = EncodedBigUInt;

    fn mul(self, rhs: EncodedBigUInt) -> Self::Output {
        todo!()
    }
}

impl std::ops::AddAssign for EncodedBigUInt {
    fn add_assign(&mut self, rhs: Self) {
        todo!()
    }
}

impl EncodedBigUInt {
    pub fn zero() -> Self {
        Self::from(0usize)
    }

    fn last_number_byte_length<B: AsRef<[u8]>>(buf: B) -> Result<usize, EncodedNumError> {
        let buf = buf.as_ref();

        if buf.len() < 1 {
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
                        if significant_le_bytes_num(&num_bytes) != num_bytes_length {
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
        let num_len = Self::last_number_byte_length(&buf)?;
        let bytes = Bytes::from(buf.split_off(buf.len() - num_len));
        Ok(Self { bytes })
    }

    pub fn try_read_from_buf_end(buf: &Bytes) -> Result<(Self, usize), EncodedNumError> {
        let num_len = Self::last_number_byte_length(&buf)?;
        let bytes = buf.slice(buf.len() - num_len..buf.len());
        Ok((Self { bytes }, num_len))
    }

    /*
    let b = BytesMut::from(&buf[..]);
    let a = Self::foo(buf);

    if buf.len() < 1 {
        return Err(EncodedNumError::NoNumberExistsError);
    }

    let first_byte = buf[buf.len() - 1];

    match first_byte {
        0xFF => {
            // Two bytes long
            if buf.len() < 3 {
                Err(EncodedNumError::NoNumberExistsError)
            } else {
                let bytes = Bytes::from(buf.split_off(buf.len() - 3));
                let num_bytes = bytes.slice(0..bytes.len() - 1);
                let sig_num = significant_le_bytes_num(&num_bytes);
                if sig_num == 1 && !Self::is_special_byte(num_bytes[0]) {
                    buf.extend(bytes);
                    Err(EncodedNumError::NoNumberExistsError)
                } else {
                    Ok(Self(bytes))
                }
            }
        }
        0xFE => {
            // Three bytes long
            if buf.len() < 4 {
                Err(EncodedNumError::NoNumberExistsError)
            } else {
                let bytes = Bytes::from(buf.split_off(buf.len() - 4));
                let num_bytes = bytes.slice(0..bytes.len() - 1);
                if significant_le_bytes_num(&num_bytes) < 3 {
                    buf.extend(bytes);
                    Err(EncodedNumError::NoNumberExistsError)
                } else {
                    Ok(Self(bytes))
                }
            }
        }
        0xFD => {
            // Four bytes long
            if buf.len() < 5 {
                Err(EncodedNumError::NoNumberExistsError)
            } else {
                let bytes = Bytes::from(buf.split_off(buf.len() - 5));
                let num_bytes = bytes.slice(0..bytes.len() - 1);
                if significant_le_bytes_num(&num_bytes) < 4 {
                    buf.extend(bytes);
                    Err(EncodedNumError::NoNumberExistsError)
                } else {
                    Ok(Self(bytes))
                }
            }
        }
        0xFC => {
            // six bytes long
            if buf.len() < 7 {
                Err(EncodedNumError::NoNumberExistsError)
            } else {
                let bytes = Bytes::from(buf.split_off(buf.len() - 7));
                let num_bytes = bytes.slice(0..bytes.len() - 1);
                if significant_le_bytes_num(&num_bytes) < 5 {
                    buf.extend(bytes);
                    Err(EncodedNumError::NoNumberExistsError)
                } else {
                    Ok(Self(bytes))
                }
            }
        }
        0xFB => {
            // eight bytes long
            if buf.len() < 9 {
                Err(EncodedNumError::NoNumberExistsError)
            } else {
                let bytes = Bytes::from(buf.split_off(buf.len() - 9));
                let num_bytes = bytes.slice(0..bytes.len() - 1);
                if significant_le_bytes_num(&num_bytes) < 7 {
                    buf.extend(bytes);
                    Err(EncodedNumError::NoNumberExistsError)
                } else {
                    Ok(Self(bytes))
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
                    let bytes = Bytes::from(buf.split_off(buf.len() - num_bytes_length - 2));
                    //let bytes = buf.slice(buf.len() - num_bytes_length - 2..);
                    let num_bytes = bytes.slice(..bytes.len() - 2);
                    if significant_le_bytes_num(&num_bytes) != num_bytes_length {
                        buf.extend(bytes);
                        Err(EncodedNumError::NoNumberExistsError)
                    } else {
                        Ok(Self(bytes))
                    }
                }
            }
        }
        _ => Ok(Self(Bytes::from(buf.split_off(buf.len() - 1)))),
    }
    */

    /*
    pub fn try_read_from_buf_end(buf: &Bytes) -> Result<(Self, usize), EncodedNumError> {
        if buf.len() < 1 {
            return Err(EncodedNumError::NoNumberExistsError);
        }

        let a = Self::foo(buf);

        let a = buf.as_ref();

        let first_byte = buf[buf.len() - 1];

        match first_byte {
            0xFF => {
                // Two bytes long
                if buf.len() < 3 {
                    Err(EncodedNumError::NoNumberExistsError)
                } else {
                    let bytes = buf.slice(buf.len() - 3..buf.len());
                    let num_bytes = bytes.slice(0..bytes.len() - 1);
                    let sig_num = significant_le_bytes_num(&num_bytes);
                    if sig_num == 1 && !Self::is_special_byte(num_bytes[0]) {
                        Err(EncodedNumError::NoNumberExistsError)
                    } else {
                        Ok((Self(bytes), 3))
                    }
                }
            }
            0xFE => {
                // Three bytes long
                if buf.len() < 4 {
                    Err(EncodedNumError::NoNumberExistsError)
                } else {
                    let bytes = buf.slice(buf.len() - 4..buf.len());
                    let num_bytes = bytes.slice(0..bytes.len() - 1);
                    if significant_le_bytes_num(&num_bytes) < 3 {
                        Err(EncodedNumError::NoNumberExistsError)
                    } else {
                        Ok((Self(bytes), 4))
                    }
                }
            }
            0xFD => {
                // Four bytes long
                if buf.len() < 5 {
                    Err(EncodedNumError::NoNumberExistsError)
                } else {
                    let bytes = buf.slice(buf.len() - 5..buf.len());
                    let num_bytes = bytes.slice(0..bytes.len() - 1);
                    if significant_le_bytes_num(&num_bytes) < 4 {
                        Err(EncodedNumError::NoNumberExistsError)
                    } else {
                        Ok((Self(bytes), 5))
                    }
                }
            }
            0xFC => {
                // six bytes long
                if buf.len() < 7 {
                    Err(EncodedNumError::NoNumberExistsError)
                } else {
                    let bytes = buf.slice(buf.len() - 7..buf.len());
                    let num_bytes = bytes.slice(0..bytes.len() - 1);
                    if significant_le_bytes_num(&num_bytes) < 5 {
                        Err(EncodedNumError::NoNumberExistsError)
                    } else {
                        Ok((Self(bytes), 7))
                    }
                }
            }
            0xFB => {
                // eight bytes long
                if buf.len() < 9 {
                    Err(EncodedNumError::NoNumberExistsError)
                } else {
                    let bytes = buf.slice(buf.len() - 9..buf.len());
                    let num_bytes = bytes.slice(0..bytes.len() - 1);
                    if significant_le_bytes_num(&num_bytes) < 7 {
                        Err(EncodedNumError::NoNumberExistsError)
                    } else {
                        Ok((Self(bytes), 9))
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
                        let bytes = buf.slice(buf.len() - num_bytes_length - 2..);
                        let num_bytes = bytes.slice(..bytes.len() - 2);
                        if significant_le_bytes_num(&num_bytes) != num_bytes_length {
                            Err(EncodedNumError::NoNumberExistsError)
                        } else {
                            Ok((Self(bytes), num_bytes_length + 2))
                        }
                    }
                }
            }
            _ => Ok((Self(buf.slice(buf.len() - 1..buf.len())), 1)),
        }
    }
    */

    pub fn try_from_le_bytes<B: AsRef<[u8]>>(bytes: B) -> Result<Self, EncodedNumError> {
        let bytes = bytes.as_ref();
        let sig_len = significant_le_bytes_num(bytes);
        match sig_len {
            0 => Ok(Self { bytes: Bytes::from(vec![0x00]) }),
            1 => match bytes[0] {
                0xFF => Ok(Self { bytes: Bytes::from(vec![bytes[0], 0x00, 0xFF]) }),
                0xFE => Ok(Self { bytes: Bytes::from(vec![bytes[0], 0x00, 0xFF]) }),
                0xFD => Ok(Self { bytes: Bytes::from(vec![bytes[0], 0x00, 0xFF]) }),
                0xFC => Ok(Self { bytes: Bytes::from(vec![bytes[0], 0x00, 0xFF]) }),
                0xFB => Ok(Self { bytes: Bytes::from(vec![bytes[0], 0x00, 0xFF]) }),
                0xFA => Ok(Self { bytes: Bytes::from(vec![bytes[0], 0x00, 0xFF]) }),
                _ => Ok(Self { bytes: Bytes::from(vec![bytes[0]]) }),
            },
            2 => Ok(Self { bytes: Bytes::from(vec![bytes[0], bytes[1], 0xFF]) }),
            3 => Ok(Self {
                bytes: Bytes::from(vec![bytes[0], bytes[1], bytes[2], 0xFE]),
            }),
            4 => Ok(Self {
                bytes: Bytes::from(vec![bytes[0], bytes[1], bytes[2], bytes[3], 0xFD]),
            }),
            5 => Ok(Self {
                bytes: Bytes::from(vec![bytes[0], bytes[1], bytes[2], bytes[3], bytes[4], 0x00, 0xFC]),
            }),
            6 => Ok(Self {
                bytes: Bytes::from(vec![bytes[0], bytes[1], bytes[2], bytes[3], bytes[4], bytes[5], 0xFC]),
            }),
            7 => Ok(Self {
                bytes: Bytes::from(vec![bytes[0], bytes[1], bytes[2], bytes[3], bytes[4], bytes[5], bytes[6], 0x00, 0xFB]),
            }),
            8 => Ok(Self {
                bytes: Bytes::from(vec![bytes[0], bytes[1], bytes[2], bytes[3], bytes[4], bytes[5], bytes[6], bytes[7], 0xFB]),
            }),
            len => {
                let len: u8 = len.try_into().map_err(|err| EncodedNumError::NoNumberExistsError)?;
                let mut v = Vec::from(bytes);
                v.push(len.into());
                v.push(0xFA);
                Ok(Self { bytes: Bytes::from(v) })
            }
        }
    }

    pub fn bytes_ref(&self) -> &Bytes {
        &self.bytes
    }
    /*
    pub fn into_le_bytes(&self) -> &[u8] {
        &self.0[..self.0.len() - 1]
    }
    */
    fn is_special_byte(byte: u8) -> bool {
        SPECIAL_BYTES.contains(&byte)
    }
}

impl From<EncodedBigUInt> for BigUint {
    fn from(encoded: EncodedBigUInt) -> Self {
        let first_byte = encoded.bytes[encoded.bytes.len() - 1];

        match first_byte {
            0xFF => BigUint::from_bytes_le(&&encoded.bytes[&encoded.bytes.len() - 3..&encoded.bytes.len() - 1]),
            0xFE => BigUint::from_bytes_le(&encoded.bytes[encoded.bytes.len() - 4..encoded.bytes.len() - 1]),
            0xFD => BigUint::from_bytes_le(&encoded.bytes[encoded.bytes.len() - 5..encoded.bytes.len() - 1]),
            0xFC => BigUint::from_bytes_le(&encoded.bytes[encoded.bytes.len() - 7..encoded.bytes.len() - 1]),
            0xFB => BigUint::from_bytes_le(&encoded.bytes[encoded.bytes.len() - 9..encoded.bytes.len() - 1]),
            0xFA => {
                let num_bytes_length = encoded.bytes[encoded.bytes.len() - 2];
                let num_bytes_length = usize::from(num_bytes_length);
                BigUint::from_bytes_le(&encoded.bytes[encoded.bytes.len() - num_bytes_length - 2..encoded.bytes.len() - 2])
            }
            _ => BigUint::from_bytes_le(&encoded.bytes[encoded.bytes.len() - 1..encoded.bytes.len()]),
        }
    }
}

impl From<usize> for EncodedBigUInt {
    fn from(num: usize) -> Self {
        let b = num.to_le_bytes();
        let sig_bytes_num = significant_le_bytes_num(&b);

        match sig_bytes_num {
            0 => EncodedBigUInt { bytes: Bytes::from(vec![0]) },
            1 => {
                if SPECIAL_BYTES.contains(&b[0]) {
                    EncodedBigUInt { bytes: Bytes::from(vec![b[0], 0x00, 0xFF]) }
                } else {
                    EncodedBigUInt { bytes: Bytes::from(vec![b[0]]) }
                }
            }
            2 => EncodedBigUInt { bytes: Bytes::from(vec![b[0], b[1], 0xFF]) },
            3 => EncodedBigUInt { bytes: Bytes::from(vec![b[0], b[1], b[2], 0xFE]) },
            4 => EncodedBigUInt { bytes: Bytes::from(vec![b[0], b[1], b[2], b[3], 0xFD]) },
            5 | 6 => EncodedBigUInt {
                bytes: Bytes::from(vec![b[0], b[1], b[2], b[3], b[4], b[5], 0xFC]),
            },
            7 | 8 => EncodedBigUInt {
                bytes: Bytes::from(vec![b[0], b[1], b[2], b[3], b[4], b[5], b[6], b[7], 0xFB]),
            },
            _ => panic!("significant bytes can't be more than eight: is {} for {}", sig_bytes_num, num),
        }
    }
}

impl From<u64> for EncodedBigUInt {
    fn from(num: u64) -> Self {
        let b = num.to_le_bytes();
        let sig_bytes_num = significant_le_bytes_num(&b);

        match sig_bytes_num {
            0 => EncodedBigUInt { bytes: Bytes::from(vec![0]) },
            1 => {
                if SPECIAL_BYTES.contains(&b[0]) {
                    EncodedBigUInt { bytes: Bytes::from(vec![b[0], 0x00, 0xFF]) }
                } else {
                    EncodedBigUInt { bytes: Bytes::from(vec![b[0]]) }
                }
            }
            2 => EncodedBigUInt { bytes: Bytes::from(vec![b[0], b[1], 0xFF]) },
            3 => EncodedBigUInt { bytes: Bytes::from(vec![b[0], b[1], b[2], 0xFE]) },
            4 => EncodedBigUInt { bytes: Bytes::from(vec![b[0], b[1], b[2], b[3], 0xFD]) },
            5 | 6 => EncodedBigUInt {
                bytes: Bytes::from(vec![b[0], b[1], b[2], b[3], b[4], b[5], 0xFC]),
            },
            7 | 8 => EncodedBigUInt {
                bytes: Bytes::from(vec![b[0], b[1], b[2], b[3], b[4], b[5], b[6], b[7], 0xFB]),
            },
            _ => panic!("significant bytes can't be more than eight: is {} for {}", sig_bytes_num, num),
        }
    }
}

impl From<u128> for EncodedBigUInt {
    fn from(num: u128) -> Self {
        let b = num.to_le_bytes();
        let sig_bytes_num = significant_le_bytes_num(&b);

        match sig_bytes_num {
            0 => EncodedBigUInt { bytes: Bytes::from(vec![0]) },
            1 => {
                if SPECIAL_BYTES.contains(&b[0]) {
                    EncodedBigUInt { bytes: Bytes::from(vec![b[0], 0x00, 0xFF]) }
                } else {
                    EncodedBigUInt { bytes: Bytes::from(vec![b[0]]) }
                }
            }
            2 => EncodedBigUInt { bytes: Bytes::from(vec![b[0], b[1], 0xFF]) },
            3 => EncodedBigUInt { bytes: Bytes::from(vec![b[0], b[1], b[2], 0xFE]) },
            4 => EncodedBigUInt { bytes: Bytes::from(vec![b[0], b[1], b[2], b[3], 0xFD]) },
            5 | 6 => EncodedBigUInt {
                bytes: Bytes::from(vec![b[0], b[1], b[2], b[3], b[4], b[5], 0xFC]),
            },
            7 | 8 => EncodedBigUInt {
                bytes: Bytes::from(vec![b[0], b[1], b[2], b[3], b[4], b[5], b[6], b[7], 0xFB]),
            },
            _ => {
                let mut v = Vec::from(&b[0..sig_bytes_num]);
                v.push(sig_bytes_num.try_into().unwrap());
                v.push(0xFA);
                EncodedBigUInt { bytes: Bytes::from(v) }
            }
        }
    }
}

#[cfg(target_arch = "wasm32")]
impl TryFrom<EncodedBigUInt> for usize {
    type Error = EncodedNumError;

    fn try_from(num: EncodedBigUInt) -> Result<Self, Self::Error> {
        if num.bytes.len() == 1 {
            Ok(usize::from(num.bytes[0]))
        } else if num.bytes.len() >= 3 && num.bytes.len() <= 4 {
            let mut buf = [0u8; 4];

            for ix in 0..num.bytes.len() - 1 {
                buf[ix] = num.bytes[ix];
            }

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
        if num.bytes.len() == 1 {
            Ok(usize::from(num.bytes[0]))
        } else if num.bytes.len() >= 3 && num.bytes.len() <= 9 {
            let mut buf = [0u8; 8];

            for ix in 0..num.bytes.len() - 1 {
                buf[ix] = num.bytes[ix];
            }

            Ok(usize::from_le_bytes(buf))
        } else {
            Err(EncodedNumError::NoNumberExistsError)
        }
    }
}

impl TryFrom<EncodedBigUInt> for u64 {
    type Error = EncodedNumError;

    fn try_from(num: EncodedBigUInt) -> Result<Self, Self::Error> {
        if num.bytes.len() == 1 {
            Ok(u64::from(num.bytes[0]))
        } else if num.bytes.len() >= 3 && num.bytes.len() <= 9 {
            let mut buf = [0u8; 8];

            for ix in 0..num.bytes.len() - 1 {
                buf[ix] = num.bytes[ix];
            }

            Ok(u64::from_le_bytes(buf))
        } else {
            Err(EncodedNumError::NoNumberExistsError)
        }
    }
}

impl TryFrom<EncodedBigUInt> for u128 {
    type Error = EncodedNumError;

    fn try_from(num: EncodedBigUInt) -> Result<Self, Self::Error> {
        if num.bytes.len() == 1 {
            Ok(u128::from(num.bytes[0]))
        } else {
            match num.bytes[num.bytes.len() - 1] {
                0xFF | 0xFE | 0xFD | 0xFC | 0xFB => {
                    let mut buf = [0u8; 16];

                    for ix in 0..num.bytes.len() - 1 {
                        buf[ix] = num.bytes[ix];
                    }

                    Ok(u128::from_le_bytes(buf))
                }
                0xFA => {
                    if num.bytes.len() - 2 > 16 {
                        return Err(EncodedNumError::NoNumberExistsError);
                    }

                    let mut buf = [0u8; 16];

                    for ix in 0..num.bytes.len() - 2 {
                        buf[ix] = num.bytes[ix];
                    }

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
        match self.bytes.len().cmp(&other.bytes.len()) {
            std::cmp::Ordering::Less => Some(std::cmp::Ordering::Less),
            std::cmp::Ordering::Greater => Some(std::cmp::Ordering::Greater),
            std::cmp::Ordering::Equal => {
                if self.bytes.len() == 1 && self.bytes[0] < 0xFA && other.bytes[0] < 0xFA {
                    Some(self.bytes[0].cmp(&other.bytes[0]))
                } else if self.bytes.len() == 1 && (self.bytes[0] >= 0xFA || other.bytes[0] >= 0xFA) {
                    eprintln!("self.0 {:?} other.0 {:?}", self.bytes, other.bytes);
                    eprintln!("self.0.len() {:?} other.0.len() {:?}", self.bytes.len(), other.bytes.len());
                    panic!("what the fuck");
                } else if self.bytes[self.bytes.len() - 1] != other.bytes[other.bytes.len() - 1] {
                    panic!("what the fuck");
                } else {
                    let last_index = match self.bytes[self.bytes.len() - 1] == 0xFA {
                        true => self.bytes.len() - 2,
                        false => self.bytes.len() - 1,
                    };
                    for ix in (0..last_index).rev() {
                        match self.bytes[ix].cmp(&other.bytes[ix]) {
                            std::cmp::Ordering::Less => return Some(std::cmp::Ordering::Less),
                            std::cmp::Ordering::Greater => return Some(std::cmp::Ordering::Greater),
                            std::cmp::Ordering::Equal => {}
                        }
                    }
                    return Some(std::cmp::Ordering::Equal);
                }
            }
        }
    }
}

impl Ord for EncodedBigUInt {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        self.partial_cmp(&other).unwrap()
    }
}

fn significant_le_bytes_num(rep: &[u8]) -> usize {
    for n in (0..rep.len()).rev() {
        if !rep[n].eq(&0u8) {
            return n + 1;
        }
    }
    return 0;
}

#[cfg(test)]
mod tests {
    use super::*;
    use rand::prelude::*;

    // TODO: tests need to be made much better

    #[test]
    fn test_try_read_from_buf_end_empty_buf_read_returns_error() {
        let buf: Bytes = Bytes::from(vec![]);
        let result = EncodedBigUInt::try_read_from_buf_end(&buf);
        assert_eq!(result.is_ok(), false);
    }

    #[test]
    fn test_try_read_from_buf_end_single_byte_buf_read_works() {
        fn test_byte(num: u64) {
            let byte: u8 = num.try_into().unwrap();
            let buf: Bytes = Bytes::from(vec![byte]);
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
            let result = EncodedBigUInt::try_read_from_buf_end(&Bytes::from(vec![*special_byte]));
            assert_eq!(result.is_ok(), false);
        }
    }

    #[test]
    fn test_try_read_from_buf_end_works() {
        fn test_buf(buf: Bytes, should_read_bytes: usize, should_work: bool) {
            let result = EncodedBigUInt::try_read_from_buf_end(&buf);
            assert_eq!(result.is_ok(), should_work);
            if result.is_ok() {
                let (encoded, read_bytes_num) = result.unwrap();
                assert_eq!(read_bytes_num, should_read_bytes);
                assert_eq!(encoded.bytes_ref(), &buf[buf.len() - read_bytes_num..]);
            }
        }

        // Test reading two byte number (three byte encoding)
        test_buf(Bytes::from(vec![0x01, 0x01, 0xFF]), 3, true);
        test_buf(Bytes::from(vec![0xFA, 0x00, 0xFF]), 3, true);
        test_buf(Bytes::from(vec![0xFA, 0xFA, 0x00, 0xFF]), 3, true);
        test_buf(Bytes::from(vec![0xF9, 0x00, 0xFF]), 0, false);
        test_buf(Bytes::from(vec![0x01, 0x00, 0xFF]), 0, false);

        // Test reading three byte number (four byte encoding)
        test_buf(Bytes::from(vec![0x01, 0x01, 0x01, 0xFE]), 4, true);
        test_buf(Bytes::from(vec![0x01, 0x01, 0x00, 0xFE]), 0, false);
        test_buf(Bytes::from(vec![0xFF, 0xFF, 0xFF, 0xFE]), 4, true);
        test_buf(Bytes::from(vec![0xFF, 0xFF, 0xFF, 0xFF, 0xFE]), 4, true);

        // Test reading four byte number (five byte encoding)
        test_buf(Bytes::from(vec![0x01, 0x01, 0x01, 0x01, 0xFD]), 5, true);
        test_buf(Bytes::from(vec![0x01, 0x01, 0x01, 0x00, 0xFD]), 0, false);
        test_buf(Bytes::from(vec![0xFF, 0xFF, 0xFF, 0xFF, 0xFD]), 5, true);
        test_buf(Bytes::from(vec![0xFF, 0x32, 0xFF, 0xFF, 0xFF, 0xFD]), 5, true);

        // Test reading six byte number (seven byte encoding)
        test_buf(Bytes::from(vec![0x01, 0x01, 0x01, 0x01, 0x01, 0x01, 0xFC]), 7, true);
        test_buf(Bytes::from(vec![0x01, 0x01, 0x01, 0x01, 0x01, 0x00, 0xFC]), 7, true);
        test_buf(Bytes::from(vec![0xFF, 0x01, 0x01, 0x01, 0x01, 0x01, 0x00, 0xFC]), 7, true);
        test_buf(Bytes::from(vec![0x01, 0x01, 0x01, 0x00, 0xFC]), 0, false);
        test_buf(Bytes::from(vec![0xFF, 0xFF, 0x12, 0x33, 0xDE, 0xFF, 0xFF, 0x00, 0xFC]), 7, true);
        test_buf(Bytes::from(vec![0xFF, 0x34, 0x32, 0xFF, 0x12, 0xFF, 0xFF, 0xFC]), 7, true);
        test_buf(Bytes::from(vec![0xFF, 0x34, 0x32, 0xFF, 0x12, 0xFF, 0xFF, 0x00, 0x00, 0xFC]), 0, false);

        // Test reading eight byte number (nine byte encoding)
        test_buf(Bytes::from(vec![0x01, 0x01, 0x01, 0x01, 0x01, 0x01, 0x01, 0x01, 0xFB]), 9, true);
        test_buf(Bytes::from(vec![0x01, 0x01, 0x01, 0x01, 0x01, 0x01, 0x01, 0x00, 0xFB]), 9, true);
        test_buf(Bytes::from(vec![0xFF, 0x32, 0x55, 0x01, 0x01, 0x01, 0x01, 0x01, 0x00, 0xFB]), 9, true);
        test_buf(Bytes::from(vec![0x01, 0x01, 0x01, 0x00, 0xFB]), 0, false);
        test_buf(Bytes::from(vec![0xFF, 0xFF, 0x12, 0x33, 0xDE, 0xFF, 0xFF, 0x00, 0xFB]), 9, true);
        test_buf(Bytes::from(vec![0xFF, 0x34, 0x32, 0xFF, 0x12, 0xFF, 0xFF, 0x12, 0x33, 0x22, 0xFB]), 9, true);
        test_buf(Bytes::from(vec![0xFF, 0x12, 0x54, 0x34, 0x32, 0xFF, 0x12, 0xFF, 0xFF, 0x00, 0x00, 0xFB]), 0, false);

        // Test reading x byte number (x + 2 byte encoding, x must be > 8)
        test_buf(Bytes::from(vec![0x01, 0x01, 0x01, 0x01, 0x01, 0x01, 0x01, 0x01, 0x01, 0x09, 0xFA]), 11, true);
        test_buf(Bytes::from(vec![0x01, 0x01, 0x01, 0x01, 0x01, 0x01, 0x01, 0x00, 0x01, 0x01, 0x09, 0xFA]), 11, true);
        test_buf(Bytes::from(vec![0xFF, 0x32, 0x55, 0x01, 0x01, 0x01, 0x01, 0x00, 0x01, 0x12, 0x12, 0xFF, 0xFE, 0x0A, 0xFA]), 12, true);
        test_buf(Bytes::from(vec![0xFF, 0x32, 0x55, 0x01, 0x01, 0x01, 0x01, 0x01, 0x00, 0x12, 0x12, 0xFF, 0x00, 0x0A, 0xFA]), 0, false);
        test_buf(Bytes::from(vec![0x12, 0xFF, 0x0A, 0xFA]), 0, false);
        test_buf(Bytes::from(vec![0x12, 0xFF, 0xFF, 0x00, 0x01, 0x02, 0x03, 0x04, 0x08, 0xFA]), 0, false);
        test_buf(Bytes::from(vec![0x12, 0xFF, 0xFF, 0x00, 0x01, 0x02, 0x03, 0x00, 0x08, 0xFA]), 0, false);
    }

    #[test]
    fn test_u64_min_max_works() {
        let encoded_1 = EncodedBigUInt::from(u64::MAX);
        let (encoded_2, _) = EncodedBigUInt::try_read_from_buf_end(&Bytes::from(vec![0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFB])).unwrap();
        assert_eq!(encoded_1, encoded_2);

        let encoded_1 = EncodedBigUInt::from(u64::MIN);
        let (encoded_2, _) = EncodedBigUInt::try_read_from_buf_end(&Bytes::from(vec![0x00])).unwrap();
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
        let mut rng = rand::thread_rng();

        for _ in 0..10000000 {
            let random: u64 = rng.gen();
            let encoded = EncodedBigUInt::from(random);
            let decoded: Result<u64, _> = encoded.try_into();

            assert_eq!(decoded.is_ok(), true);
            assert_eq!(decoded.unwrap(), random);
        }
    }

    #[test]
    fn test_random_u128_works() {
        let mut rng = rand::thread_rng();

        for _ in 0..10000000 {
            let random: u128 = rng.gen();
            let encoded = EncodedBigUInt::from(random);
            let decoded: Result<u128, _> = encoded.try_into();

            assert_eq!(decoded.is_ok(), true);
            assert_eq!(decoded.unwrap(), random);
        }
    }

    #[test]
    fn test_faulty_buf_fails() {
        // single byte
        let faulty = Bytes::from(vec![0xFF]);
        let decoded = EncodedBigUInt::try_read_from_buf_end(&faulty);
        assert_eq!(decoded.is_ok(), false);

        // two byte exaple fail
        let faulty = Bytes::from(vec![0x00, 0xFF]);
        let decoded = EncodedBigUInt::try_read_from_buf_end(&faulty);
        assert_eq!(decoded.is_ok(), false);

        // longer example
        let faulty = Bytes::from(vec![0x00, 0x01, 0x02, 0xFB]);
        let decoded = EncodedBigUInt::try_read_from_buf_end(&faulty);
        assert_eq!(decoded.is_ok(), false);
    }

    #[test]
    fn test_from_le_bytes() {
        /*
        let bytes = &[0x04, 0x02];
        let result = EncodedBigUInt::try_from_le_bytes(bytes);
        assert_eq!(result.is_ok(), true);
        let result = result.unwrap();
        assert_eq!(result.0, Bytes::from(vec!(0x04, 0x02, 0xFF)));

        let result_bytes = result.into_le_bytes();
        assert_eq!(bytes, result_bytes);
        */
    }

    #[test]
    fn test_encode() {
        /*
        assert_eq!(encode_num(&vec!(0x00)).unwrap(), vec!(0x00));
        assert_eq!(encode_num(&vec!(0xF9)).unwrap(), vec!(0xF9));
        for special_byte in SPECIAL_BYTES {
            assert_eq!(encode_num(&vec!(*special_byte)).unwrap(), vec!(0x00, *special_byte, 0xFF));
        }
        assert_eq!(encode_num(&vec!(0x01, 0x02)).unwrap(), vec!(0x01, 0x02, 0xFF));
        assert_eq!(encode_num(&vec!(0x01, 0x02, 0x03)).unwrap(), vec!(0x01, 0x02, 0x03, 0xFE));
        assert_eq!(encode_num(&vec!(0x01, 0x02, 0x03, 0x04)).unwrap(), vec!(0x01, 0x02, 0x03, 0x04, 0xFD));
        assert_eq!(encode_num(&vec!(0x01, 0x02, 0x03, 0x04, 0x05)).unwrap(), vec!(0x00, 0x01, 0x02, 0x03, 0x04, 0x05, 0xFC));
        assert_eq!(encode_num(&vec!(0x01, 0x02, 0x03, 0x04, 0x05, 0x06)).unwrap(), vec!(0x01, 0x02, 0x03, 0x04, 0x05, 0x06, 0xFC));
        assert_eq!(encode_num(&vec!(0x01, 0x02, 0x03, 0x04, 0x05, 0x06, 0x07)).unwrap(), vec!(0x00, 0x01, 0x02, 0x03, 0x04, 0x05, 0x06, 0x07, 0xFB));
        assert_eq!(encode_num(&vec!(0x01, 0x02, 0x03, 0x04, 0x05, 0x06, 0x07, 0x08)).unwrap(), vec!(0x01, 0x02, 0x03, 0x04, 0x05, 0x06, 0x07, 0x08, 0xFB));
        assert_eq!(encode_num(&vec!(0x01, 0x02, 0x03, 0x04, 0x05, 0x06, 0x07, 0x08, 0x09)).unwrap(), vec!(0x01, 0x02, 0x03, 0x04, 0x05, 0x06, 0x07, 0x08, 0x09, 0x09, 0xFA));
        */
    }

    #[test]
    fn test_decode() {
        /*
        assert_eq!(decode_num(EncodedNum(&vec!(0x00))).unwrap(), &vec!(0x00));
        assert_eq!(decode_num(EncodedNum(&vec!(0xF9))).unwrap(), &vec!(0xF9));
        assert_eq!(decode_num(EncodedNum(&vec!(0xFA))).is_ok(), false);
        */
        //assert_eq!(decode_num(&vec!(0x00, 0xFF)).is_ok(), false);
        //assert_eq!(decode_num(&vec!(0x00, 0x00, 0x00, 0xFF)).is_ok(), false);
        //assert_eq!(decode_num(&vec!(0x00, 0x00, 0xFF)).unwrap(), &vec!(0x00));
    }

    #[test]
    fn test_last_encoded_num() {
        /*
        //
        // one byte encoded tests
        //
        let v: Vec<u8> = vec![0x00];
        assert_eq!(read_last_encoded_num(&v).unwrap().0, EncodedNum(&v));

        let v: Vec<u8> = vec![0xF9];
        assert_eq!(read_last_encoded_num(&v).unwrap().0, EncodedNum(&v));

        for special_byte in SPECIAL_BYTES {
            let v: Vec<u8> = vec![*special_byte];
            assert_eq!(read_last_encoded_num(&v).is_err(), true);
        }

        //
        // two byte (0xFF marker) encoded tests
        //
        let v: Vec<u8> = vec![0x20, 0xFF];
        assert_eq!(read_last_encoded_num(&v).is_err(), true);

        let v: Vec<u8> = vec![0x00, 0x00, 0xFF];
        assert_eq!(read_last_encoded_num(&v).unwrap().0, EncodedNum(&v));

        let v: Vec<u8> = vec![0xFF, 0xFF, 0xFF];
        assert_eq!(read_last_encoded_num(&v).unwrap().0, EncodedNum(&v));

        let v: Vec<u8> = vec![0x48, 0xE5, 0xFF];
        assert_eq!(read_last_encoded_num(&v).unwrap().0, EncodedNum(&v));

        let v_from: Vec<u8> = vec![0x00, 0x00, 0x00, 0xFF];
        let v_res: Vec<u8> = vec![0x00, 0x00, 0xFF];
        assert_eq!(read_last_encoded_num(&v_from).unwrap().0, EncodedNum(&v_res));

        //
        // TODO : complete tests
        //
        */
    }

    #[test]
    fn test_complex_random_multi() {
        /*
        let mut rng = rand::thread_rng();

        let total_num_count: usize = rng.gen_range(100..10000);

        let mut numbers: Vec<Vec<u8>> = Vec::new();
        let mut encoded_numbers: Vec<Vec<u8>> = Vec::new();
        let mut appended_encoded_numbers: Vec<u8> = Vec::new();

        // generate test data
        for _ in 0..total_num_count {
            let mum_byte_len: usize = rng.gen_range(1..256);
            let mut num: Vec<u8> = Vec::new();
            for _ in 0..mum_byte_len {
                num.push(rng.gen());
            }
            let encoded_number = EncodedBigUInt::try_from_le_bytes(&num).unwrap();
            numbers.push(num);
            encoded_numbers.push(encoded_number.clone());
            appended_encoded_numbers.extend(encoded_number);
        }

        // test

        let mut offset = 0;

        for ix in (0..total_num_count).rev() {
            let last_encoded = read_last_encoded_num(&appended_encoded_numbers[..appended_encoded_numbers.len() - offset]);

            assert_eq!(last_encoded.is_ok(), true);

            let last_encoded = last_encoded.unwrap();

            assert_eq!(last_encoded.0, EncodedNum(&encoded_numbers[ix]));
            assert_eq!(last_encoded.1, encoded_numbers[ix].len());

            offset = offset + last_encoded.0 .0.len();
        }

        assert_eq!(offset, appended_encoded_numbers.len());
        */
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

        let mut rng = rand::thread_rng();
        for _ in 0..1000000 {
            let n1: u128 = rng.gen();
            let n2: u128 = rng.gen();
            if n1 < n2 {
                compare(n1, n2);
            } else {
                compare(n2, n1)
            }
        }
    }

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

        let mut rng = rand::thread_rng();
        for _ in 0..1000000 {
            let n1: u64 = rng.gen();
            let n2: u64 = rng.gen();
            if n1 < n2 {
                compare(n1, n2);
            } else {
                compare(n2, n1)
            }
        }
    }
}

/*
#[derive(Debug, PartialEq, Eq)]
pub struct EncodedNum<'a>(&'a [u8]);

impl TryFrom<EncodedNum<'_>> for u64 {
    type Error = EncodedNumError;

    fn try_from(num: EncodedNum<'_>) -> Result<Self, Self::Error> {
        if num.0.len() == 0 {
            Err(EncodedNumError::NoNumberExistsError)
        } else if num.0.len() == 1 {
            Ok(u64::from(num.0[0]))
        } else if num.0.len() >= 2 && num.0.len() <= 8 {
            let mut buf = [0u8; 8];

            for ix in 0..num.0.len() {
                buf[ix] = num.0[ix];
            }

            Ok(u64::from_le_bytes(buf))
        } else {
            Err(EncodedNumError::NoNumberExistsError)
        }
    }
}

pub fn encode_u64(num: u64) -> Vec<u8> {
    let b = num.to_le_bytes();
    let sig_bytes_num = significant_bytes_num(&b);

    match sig_bytes_num {
        0 => vec![0],
        1 => {
            if SPECIAL_BYTES.contains(&b[0]) {
                vec![0x00, b[0], 0xFF]
            } else {
                vec![b[0]]
            }
        }
        2 => vec![b[1], b[0], 0xFF],
        3 => vec![b[2], b[1], b[0], 0xFE],
        4 => vec![b[3], b[2], b[1], b[0], 0xFD],
        5 | 6 => vec![b[5], b[4], b[3], b[2], b[1], b[0], 0xFC],
        7 | 8 => vec![b[7], b[6], b[5], b[4], b[3], b[2], b[1], b[0], 0xFB],
        _ => panic!("significant bytes can't be more than eight: is {} for {}", sig_bytes_num, num),
    }
}

pub fn push_encoded_num(num: u64, buf: &mut Vec<u8>) {
    buf.extend(encode_u64(num));
}

pub fn try_pop_coded_num(buf: &mut Vec<u8>) -> Result<u64, EncodedNumError> {
    let buf_len = buf.len();

    if buf_len < 1 {
        return Err(EncodedNumError::NoNumberExistsError);
    }

    let first_byte = buf[buf_len - 1];

    match first_byte {
        0xFF => {
            if buf_len < 3 {
                return Err(EncodedNumError::NoNumberExistsError);
            } else {
                buf.pop();
                Ok(pop_le_bytes_into_u64(buf, 2))
            }
        }
        0xFE => {
            if buf_len < 4 {
                return Err(EncodedNumError::NoNumberExistsError);
            } else {
                buf.pop();
                Ok(pop_le_bytes_into_u64(buf, 3))
            }
        }
        0xFD => {
            if buf_len < 5 {
                return Err(EncodedNumError::NoNumberExistsError);
            } else {
                buf.pop();
                Ok(pop_le_bytes_into_u64(buf, 4))
            }
        }
        0xFC => {
            if buf_len < 7 {
                return Err(EncodedNumError::NoNumberExistsError);
            } else {
                buf.pop();
                Ok(pop_le_bytes_into_u64(buf, 6))
            }
        }
        0xFB => {
            if buf_len < 9 {
                return Err(EncodedNumError::NoNumberExistsError);
            } else {
                buf.pop();
                Ok(pop_le_bytes_into_u64(buf, 8))
            }
        }
        0xFA => {
            // Fix this when we convert to different types
            return Err(EncodedNumError::NoNumberExistsError);
        }
        byte => Ok(byte.into()),
    }
}

fn pop_le_bytes_into_u64(source_buf: &mut Vec<u8>, bytes_num: usize) -> u64 {
    let mut buf = [0u8; 8];

    for ix in 0..bytes_num {
        buf[ix] = source_buf.pop().unwrap();
    }

    u64::from_le_bytes(buf)
}
*/

/*
pub fn encode_num(num: &[u8]) -> Result<Vec<u8>, EncodedNumError> {
    match num.len() {
        0 => Ok(Vec::new()),
        1 => match num[0] {
            0xFF => Ok(vec![0x00, num[0], 0xFF]),
            0xFE => Ok(vec![0x00, num[0], 0xFF]),
            0xFD => Ok(vec![0x00, num[0], 0xFF]),
            0xFC => Ok(vec![0x00, num[0], 0xFF]),
            0xFB => Ok(vec![0x00, num[0], 0xFF]),
            0xFA => Ok(vec![0x00, num[0], 0xFF]),
            _ => Ok(vec![num[0]]),
        },
        2 => Ok(vec![num[0], num[1], 0xFF]),
        3 => Ok(vec![num[0], num[1], num[2], 0xFE]),
        4 => Ok(vec![num[0], num[1], num[2], num[3], 0xFD]),
        5 => Ok(vec![0x00, num[0], num[1], num[2], num[3], num[4], 0xFC]),
        6 => Ok(vec![num[0], num[1], num[2], num[3], num[4], num[5], 0xFC]),
        7 => Ok(vec![0x00, num[0], num[1], num[2], num[3], num[4], num[5], num[6], 0xFB]),
        8 => Ok(vec![num[0], num[1], num[2], num[3], num[4], num[5], num[6], num[7], 0xFB]),
        len => {
            let len: u8 = len.try_into().map_err(|err| EncodedNumError::NoNumberExistsError)?;
            let mut v = Vec::from(num);
            v.push(len.into());
            v.push(0xFA);
            Ok(v)
        }
    }
}

pub fn decode_num(encoded: EncodedNum) -> Result<&[u8], EncodedNumError> {
    if encoded.0.len() < 1 {
        return Err(EncodedNumError::NoNumberExistsError);
    }

    let first_byte = encoded.0[encoded.0.len() - 1];

    match first_byte {
        0xFF => {
            if encoded.0.len() < 3 {
                return Err(EncodedNumError::NoNumberExistsError);
            } else {
                Ok(&encoded.0[encoded.0.len() - 3..encoded.0.len() - 1])
            }
        }
        0xFE => {
            if encoded.0.len() < 4 {
                return Err(EncodedNumError::NoNumberExistsError);
            } else {
                Ok(&encoded.0[encoded.0.len() - 4..encoded.0.len() - 1])
            }
        }
        0xFD => {
            if encoded.0.len() < 5 {
                return Err(EncodedNumError::NoNumberExistsError);
            } else {
                Ok(&encoded.0[encoded.0.len() - 5..encoded.0.len() - 1])
            }
        }
        0xFC => {
            if encoded.0.len() < 7 {
                return Err(EncodedNumError::NoNumberExistsError);
            } else {
                Ok(&encoded.0[encoded.0.len() - 7..encoded.0.len() - 1])
            }
        }
        0xFB => {
            if encoded.0.len() < 9 {
                return Err(EncodedNumError::NoNumberExistsError);
            } else {
                Ok(&encoded.0[encoded.0.len() - 9..encoded.0.len() - 1])
            }
        }
        0xFA => {
            if encoded.0.len() < 2 {
                return Err(EncodedNumError::NoNumberExistsError);
            } else {
                let num_bytes_length = encoded.0[encoded.0.len() - 2];
                let num_bytes_length = usize::from(num_bytes_length);
                if encoded.0.len() < num_bytes_length + 2 {
                    return Err(EncodedNumError::NoNumberExistsError);
                }
                Ok(&encoded.0[encoded.0.len() - num_bytes_length - 2..encoded.0.len() - 2])
            }
        }
        _ => Ok(&encoded.0[encoded.0.len() - 1..encoded.0.len()]),
    }
}

*/

/*

pub fn read_last_encoded_num(buf: &[u8]) -> Result<(EncodedNum, usize), EncodedNumError> {
    if buf.len() < 1 {
        return Err(EncodedNumError::NoNumberExistsError);
    }

    let first_byte = buf[buf.len() - 1];

    match first_byte {
        0xFF => {
            if buf.len() < 3 {
                return Err(EncodedNumError::NoNumberExistsError);
            } else {
                Ok((EncodedNum(&buf[buf.len() - 3..buf.len()]), 3))
            }
        }
        0xFE => {
            if buf.len() < 4 {
                return Err(EncodedNumError::NoNumberExistsError);
            } else {
                Ok((EncodedNum(&buf[buf.len() - 4..buf.len()]), 4))
            }
        }
        0xFD => {
            if buf.len() < 5 {
                return Err(EncodedNumError::NoNumberExistsError);
            } else {
                Ok((EncodedNum(&buf[buf.len() - 5..buf.len()]), 5))
            }
        }
        0xFC => {
            if buf.len() < 7 {
                return Err(EncodedNumError::NoNumberExistsError);
            } else {
                Ok((EncodedNum(&buf[buf.len() - 7..buf.len()]), 7))
            }
        }
        0xFB => {
            if buf.len() < 9 {
                return Err(EncodedNumError::NoNumberExistsError);
            } else {
                Ok((EncodedNum(&buf[buf.len() - 9..buf.len()]), 9))
            }
        }
        0xFA => {
            if buf.len() < 2 {
                return Err(EncodedNumError::NoNumberExistsError);
            } else {
                let num_bytes_length = buf[buf.len() - 2];
                let num_bytes_length = usize::from(num_bytes_length);
                if buf.len() < num_bytes_length + 2 {
                    return Err(EncodedNumError::NoNumberExistsError);
                }
                Ok((EncodedNum(&buf[buf.len() - num_bytes_length - 2..buf.len()]), num_bytes_length + 2))
            }
        }
        _ => Ok((EncodedNum(&buf[buf.len() - 1..buf.len()]), 1)),
    }
}
*/
