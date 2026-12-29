//! How do I show someone what is wrong with the duration they typed?
//!
//! The error has the position of the first character that doesn't fit, and everything that could stand there. Often you
//! can also guess what was meant, because people forget the `T` or use small letters.
//!
//! Don't take a slice of one byte at that position. The character there can have more than one byte, and then the
//! program panics. The position can also be the end of the text.

use tempora::iso;

/// `text` as it may have been meant, if that is a duration.
fn suggestion(text: &str) -> Option<String> {
    let upper = text.trim().to_uppercase();
    let with_time = upper.replacen('P', "PT", 1);
    [upper, with_time].into_iter().find(|text| iso::Duration::parse_lexical(text).is_ok())
}

/// What is wrong with `text`, or `None` if it is a duration.
fn explain(text: &str) -> Option<String> {
    let error = iso::Duration::parse_lexical(text).err()?;
    let rest = text.get(error.position()..)?;
    let found = rest.chars().next().map_or("the end".to_owned(), |character| format!("`{character}`"));
    let message = format!("found {found} at position {}, expected {}", error.position(), error.expected());
    Some(match suggestion(text) {
        Some(meant) => format!("{message}. Did you mean `{meant}`?"),
        None => message,
    })
}

fn main() {
    assert_eq!(explain("PT30S"), None);
    assert_eq!(
        explain("P30S").as_deref(),
        Some("found `S` at position 3, expected a digit, a comma, a full stop or a designator (Y, M, W or D). Did you mean `PT30S`?")
    );
    assert_eq!(explain("P1DT").as_deref(), Some("found the end at position 4, expected a digit"));
    assert_eq!(
        explain("P1é").as_deref(),
        Some("found `é` at position 2, expected a digit, a comma, a full stop or a designator (Y, M, W or D)")
    );

    for text in ["P30S", "p2w", "P1DT", "P1é"] {
        println!("{text}: {}", explain(text).unwrap_or_default());
    }
}
