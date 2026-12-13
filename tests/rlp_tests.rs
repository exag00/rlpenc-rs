use rlpenc::{encode_hex, encode_line, parse_input, Item, ParseError};

#[test]
fn single_byte_below_threshold() {
    assert_eq!(encode_hex(&Item::Bytes(vec![0x7f])), "7f");
}

#[test]
fn single_byte_at_threshold() {
    assert_eq!(encode_hex(&Item::Bytes(vec![0x80])), "8180");
}

#[test]
fn empty_byte_string() {
    assert_eq!(encode_hex(&Item::Bytes(Vec::new())), "80");
}

#[test]
fn short_text_uses_string_prefix() {
    assert_eq!(encode_hex(&Item::Bytes(b"dog".to_vec())), "83646f67");
}

#[test]
fn list_of_three_bytes() {
    assert_eq!(encode_line("0x01,0x02,0x03").unwrap(), "c3010203");
}

#[test]
fn nested_list() {
    assert_eq!(
        encode_line("0x01,[0x02,0x03],0x04").unwrap(),
        "c501c2020304"
    );
}

#[test]
fn empty_expression_is_empty_list() {
    assert_eq!(encode_line("").unwrap(), "c0");
}

#[test]
fn long_payload_uses_length_prefix() {
    let data = vec![0xab; 56];
    let encoded = encode_hex(&Item::Bytes(data));
    assert_eq!(encoded, format!("b838{}", "ab".repeat(56)));
}

#[test]
fn empty_byte_inside_list() {
    assert_eq!(encode_line("0x").unwrap(), "c180");
}

#[test]
fn long_list_uses_length_prefix() {
    let items = vec![0x01; 56]
        .into_iter()
        .map(|byte| Item::Bytes(vec![byte]))
        .collect();
    let encoded = encode_hex(&Item::List(items));
    assert_eq!(encoded, format!("f838{}", "01".repeat(56)));
}

#[test]
fn parse_rejects_odd_hex() {
    assert_eq!(parse_input("0x1"), Err(ParseError::OddLength));
}

#[test]
fn parse_rejects_unclosed_list() {
    assert_eq!(parse_input("[0x01"), Err(ParseError::UnclosedList));
}

#[test]
fn parse_rejects_extra_close() {
    assert_eq!(parse_input("0x01]"), Err(ParseError::UnexpectedClose));
}

#[test]
fn parse_rejects_missing_prefix() {
    assert_eq!(parse_input("01"), Err(ParseError::InvalidPrefix));
}
