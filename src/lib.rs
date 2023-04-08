use thiserror::Error;

#[derive(Error, Debug)]
pub enum PackedNumError {
    #[error("No packed number in buffer")]
    NoNumberExistsError,
}

const SPECIAL_BYTES: &[u8] = &[0xFF, 0xFE, 0xFD, 0xFC, 0xFB];

pub fn encode_num(num: u64) -> Vec<u8> {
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
        _ => panic!(
            "significant bytes can't be more than eight: is {} for {}",
            sig_bytes_num, num
        ),
    }
}

pub fn push_encoded_num(num: u64, buf: &mut Vec<u8>) {
    buf.extend(encode_num(num));
}

pub fn try_pop_coded_num(buf: &mut Vec<u8>) -> Result<u64, PackedNumError> {
    let buf_len = buf.len();

    if buf_len < 1 {
        return Err(PackedNumError::NoNumberExistsError);
    }

    let first_byte = buf[buf_len - 1];

    match first_byte {
        0xFF => {
            if buf_len < 3 {
                return Err(PackedNumError::NoNumberExistsError);
            } else {
                buf.pop();
                Ok(pop_le_bytes_into_u64(buf, 2))
            }
        }
        0xFE => {
            if buf_len < 4 {
                return Err(PackedNumError::NoNumberExistsError);
            } else {
                buf.pop();
                Ok(pop_le_bytes_into_u64(buf, 3))
            }
        }
        0xFD => {
            if buf_len < 5 {
                return Err(PackedNumError::NoNumberExistsError);
            } else {
                buf.pop();
                Ok(pop_le_bytes_into_u64(buf, 4))
            }
        }
        0xFC => {
            if buf_len < 7 {
                return Err(PackedNumError::NoNumberExistsError);
            } else {
                buf.pop();
                Ok(pop_le_bytes_into_u64(buf, 6))
            }
        }
        0xFB => {
            if buf_len < 9 {
                return Err(PackedNumError::NoNumberExistsError);
            } else {
                buf.pop();
                Ok(pop_le_bytes_into_u64(buf, 8))
            }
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

        let mut buf: Vec<u8> = vec![0xFA];
        let r = try_pop_coded_num(&mut buf);
        assert_eq!(r.is_ok(), true);
        assert_eq!(r.unwrap(), 0xFA);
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
        let encoded = encode_num(u64::MAX);
        assert_eq!(
            encoded,
            vec!(0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFB)
        );
        let encoded = encode_num(u64::MIN);
        assert_eq!(encoded, vec!(0x00));
    }

    #[test]
    fn test_random_works() {
        let mut rng = rand::thread_rng();

        for _ in 0..10000000 {
            let random: u64 = rng.gen();
            let mut encoded = encode_num(random);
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
}
