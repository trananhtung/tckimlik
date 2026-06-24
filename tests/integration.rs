//! Integration tests exercising the public API of `tckimlik`.

use tckimlik::{calc_check_digits, compact, is_valid, validate, Error};

#[test]
fn accepts_valid_ids() {
    for id in ["17291716060", "10000000146", "12345678950", "19191919190"] {
        assert!(is_valid(id), "{id} should be valid");
    }
}

#[test]
fn rejects_invalid_ids() {
    assert_eq!(validate("17291716061"), Err(Error::InvalidChecksum));
    assert_eq!(validate("123"), Err(Error::InvalidLength));
    assert_eq!(validate("00000000000"), Err(Error::InvalidFormat));
    assert_eq!(validate("1234567890X"), Err(Error::InvalidFormat));
}

#[test]
fn compact_and_validate_whitespace() {
    assert_eq!(compact("\t10000000146\n"), "10000000146");
    assert!(is_valid("  10000000146  "));
}

#[test]
fn check_digits_round_trip() {
    for base in ["100000001", "999999999", "246813579"] {
        let check = calc_check_digits(base).unwrap();
        assert!(is_valid(&format!("{base}{check}")));
    }
}
