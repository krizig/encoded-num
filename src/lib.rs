use thiserror::Error;

#[derive(Error, Debug)]
pub enum EncodedNumError {
    #[error("No encoded number in buffer")]
    NoNumberExistsError,
}

const SPECIAL_BYTES: &[u8] = &[0xFF, 0xFE, 0xFD, 0xFC, 0xFB, 0xFA];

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

fn significant_bytes_num(rep: &[u8]) -> usize {
    for n in (0..rep.len()).rev() {
        if !rep[n].eq(&0u8) {
            return n + 1;
        }
    }
    return 0;
}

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

#[cfg(test)]
mod tests {
    use super::*;
    use rand::prelude::*;

    #[test]
    fn test_empty_buf_returns_error() {
        let mut buf: Vec<u8> = vec![];
        let r = try_pop_coded_num(&mut buf);
        assert_eq!(r.is_ok(), false);
    }

    #[test]
    fn test_pop_single_byte_works() {
        let mut buf: Vec<u8> = vec![0];
        let r = try_pop_coded_num(&mut buf);
        assert_eq!(r.is_ok(), true);
        assert_eq!(r.unwrap(), 0);

        let mut buf: Vec<u8> = vec![0xF9];
        let r = try_pop_coded_num(&mut buf);
        assert_eq!(r.is_ok(), true);
        assert_eq!(r.unwrap(), 0xF9);
    }

    #[test]
    fn test_single_special_byte_fails() {
        for special_byte in SPECIAL_BYTES {
            let mut buf: Vec<u8> = vec![*special_byte];
            let r = try_pop_coded_num(&mut buf);
            assert_eq!(r.is_ok(), false);
        }
    }

    #[test]
    fn test_u64_min_max_works() {
        let encoded = encode_u64(u64::MAX);
        assert_eq!(encoded, vec!(0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFB));
        let encoded = encode_u64(u64::MIN);
        assert_eq!(encoded, vec!(0x00));
    }

    #[test]
    fn test_random_works() {
        let mut rng = rand::thread_rng();

        for _ in 0..10000000 {
            let random: u64 = rng.gen();
            let mut encoded = encode_u64(random);
            let decoded = try_pop_coded_num(&mut encoded);

            assert_eq!(decoded.is_ok(), true);
            assert_eq!(decoded.unwrap(), random);
        }
    }

    #[test]
    fn test_faulty_buf_fails() {
        // single byte
        let mut faulty: Vec<u8> = vec![0xFF];
        let decoded = try_pop_coded_num(&mut faulty);
        assert_eq!(decoded.is_ok(), false);
        assert_eq!(faulty, vec!(0xFF));

        // two byte exaple fail
        let mut faulty: Vec<u8> = vec![0x00, 0xFF];
        let decoded = try_pop_coded_num(&mut faulty);
        assert_eq!(decoded.is_ok(), false);
        assert_eq!(faulty, vec!(0x00, 0xFF));

        // longer example
        let mut faulty: Vec<u8> = vec![0x00, 0x01, 0x02, 0xFB];
        let decoded = try_pop_coded_num(&mut faulty);
        assert_eq!(decoded.is_ok(), false);
        assert_eq!(faulty, vec![0x00, 0x01, 0x02, 0xFB]);
    }

    #[test]
    fn test_encode() {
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
    }

    #[test]
    fn test_decode() {
        assert_eq!(decode_num(EncodedNum(&vec!(0x00))).unwrap(), &vec!(0x00));
        assert_eq!(decode_num(EncodedNum(&vec!(0xF9))).unwrap(), &vec!(0xF9));
        assert_eq!(decode_num(EncodedNum(&vec!(0xFA))).is_ok(), false);
        //assert_eq!(decode_num(&vec!(0x00, 0xFF)).is_ok(), false);
        //assert_eq!(decode_num(&vec!(0x00, 0x00, 0x00, 0xFF)).is_ok(), false);
        //assert_eq!(decode_num(&vec!(0x00, 0x00, 0xFF)).unwrap(), &vec!(0x00));
    }

    #[test]
    fn test_last_encoded_num() {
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
    }

    #[test]
    fn test_complex_random_multi() {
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
            let encoded_number = encode_num(&num).unwrap();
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
    }
}
