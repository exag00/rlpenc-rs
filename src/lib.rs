use std::error::Error;
use std::fmt;
use std::fmt::Write as _;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Item {
    Bytes(Vec<u8>),
    List(Vec<Item>),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ParseError {
    UnexpectedClose,
    UnclosedList,
    InvalidPrefix,
    InvalidHex(char),
    OddLength,
}

impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ParseError::UnexpectedClose => write!(f, "unexpected closing bracket"),
            ParseError::UnclosedList => write!(f, "unclosed list bracket"),
            ParseError::InvalidPrefix => write!(f, "hex byte must start with 0x"),
            ParseError::InvalidHex(c) => write!(f, "invalid hex digit: {c}"),
            ParseError::OddLength => write!(f, "hex byte string has an odd number of digits"),
        }
    }
}

impl Error for ParseError {}

pub fn parse_input(input: &str) -> Result<Item, ParseError> {
    let bytes = input.as_bytes();
    let mut pos = 0;
    let items = parse_sequence(bytes, &mut pos, false)?;
    if pos < bytes.len() {
        return Err(ParseError::UnexpectedClose);
    }
    Ok(Item::List(items))
}

fn parse_sequence(bytes: &[u8], pos: &mut usize, in_list: bool) -> Result<Vec<Item>, ParseError> {
    let mut items = Vec::new();
    loop {
        skip_separators(bytes, pos);
        if *pos >= bytes.len() {
            if in_list {
                return Err(ParseError::UnclosedList);
            }
            return Ok(items);
        }
        match bytes[*pos] {
            b']' => {
                if !in_list {
                    return Err(ParseError::UnexpectedClose);
                }
                *pos += 1;
                return Ok(items);
            }
            b'[' => {
                *pos += 1;
                let inner = parse_sequence(bytes, pos, true)?;
                items.push(Item::List(inner));
            }
            _ => {
                let start = *pos;
                while *pos < bytes.len() {
                    let b = bytes[*pos];
                    if matches!(b, b',' | b'[' | b']' | b' ' | b'\t' | b'\n' | b'\r') {
                        break;
                    }
                    *pos += 1;
                }
                let token = std::str::from_utf8(&bytes[start..*pos])
                    .map_err(|_| ParseError::InvalidPrefix)?;
                if token.is_empty() {
                    return Err(ParseError::InvalidPrefix);
                }
                items.push(Item::Bytes(parse_hex(token)?));
            }
        }
    }
}

fn skip_separators(bytes: &[u8], pos: &mut usize) {
    while *pos < bytes.len() {
        match bytes[*pos] {
            b',' | b' ' | b'\t' | b'\n' | b'\r' => *pos += 1,
            _ => break,
        }
    }
}

fn parse_hex(token: &str) -> Result<Vec<u8>, ParseError> {
    let digits = token
        .strip_prefix("0x")
        .or_else(|| token.strip_prefix("0X"))
        .ok_or(ParseError::InvalidPrefix)?;
    if digits.len() % 2 != 0 {
        return Err(ParseError::OddLength);
    }
    let mut out = Vec::with_capacity(digits.len() / 2);
    let raw = digits.as_bytes();
    let mut i = 0;
    while i < raw.len() {
        let hi = hex_value(raw[i]).ok_or_else(|| ParseError::InvalidHex(raw[i] as char))?;
        let lo = hex_value(raw[i + 1]).ok_or_else(|| ParseError::InvalidHex(raw[i + 1] as char))?;
        out.push((hi << 4) | lo);
        i += 2;
    }
    Ok(out)
}

fn hex_value(byte: u8) -> Option<u8> {
    match byte {
        b'0'..=b'9' => Some(byte - b'0'),
        b'a'..=b'f' => Some(byte - b'a' + 10),
        b'A'..=b'F' => Some(byte - b'A' + 10),
        _ => None,
    }
}

pub fn encode(item: &Item) -> Vec<u8> {
    match item {
        Item::Bytes(data) => encode_bytes(data),
        Item::List(items) => encode_list(items),
    }
}

fn encode_bytes(data: &[u8]) -> Vec<u8> {
    if data.len() == 1 && data[0] < 0x80 {
        return data.to_vec();
    }
    with_length_prefix(0x80, data)
}

fn encode_list(items: &[Item]) -> Vec<u8> {
    let mut payload = Vec::new();
    for item in items {
        payload.extend_from_slice(&encode(item));
    }
    with_length_prefix(0xc0, &payload)
}

fn with_length_prefix(offset: u8, payload: &[u8]) -> Vec<u8> {
    let len = payload.len();
    if len <= 55 {
        let mut out = Vec::with_capacity(1 + len);
        out.push(offset + len as u8);
        out.extend_from_slice(payload);
        return out;
    }
    let len_bytes = minimal_be(len);
    let mut out = Vec::with_capacity(1 + len_bytes.len() + len);
    out.push(offset + 55 + len_bytes.len() as u8);
    out.extend_from_slice(&len_bytes);
    out.extend_from_slice(payload);
    out
}

fn minimal_be(value: usize) -> Vec<u8> {
    let bytes = value.to_be_bytes();
    let start = bytes.iter().position(|b| *b != 0).unwrap_or(bytes.len() - 1);
    bytes[start..].to_vec()
}

pub fn encode_hex(item: &Item) -> String {
    let bytes = encode(item);
    let mut out = String::with_capacity(bytes.len() * 2);
    for byte in bytes {
        let _ = write!(&mut out, "{byte:02x}");
    }
    out
}

pub fn encode_line(input: &str) -> Result<String, ParseError> {
    Ok(encode_hex(&parse_input(input)?))
}
