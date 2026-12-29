//! How do I read an `xs:duration` from an XML document?
//!
//! XSD ignores white space around an `xs:duration`, so `<timeout> PT5M </timeout>` is valid. A schema processor removes
//! it before it reads the value. `tempora` doesn't, so do that first if you read the XML yourself.
//!
//! Don't use `str::trim` for it. That also removes characters such as the no-break space, which isn't white space in
//! XML, and then you accept a document that other programs refuse.

use tempora::xsd::{Duration, ParseError};

/// The value of an element or attribute with the type `xs:duration`.
fn value(text: &str) -> Result<Duration, ParseError> {
    text.trim_matches([' ', '\t', '\n', '\r']).parse()
}

fn main() -> Result<(), ParseError> {
    let timeout = value("\n    PT300S\n  ")?;
    assert_eq!(timeout, "PT5M".parse()?);
    assert!("\n    PT300S\n  ".parse::<Duration>().is_err());

    // The canonical text is the same for equal values, so you can compare or sign it.
    assert_eq!(timeout.to_string(), "PT5M");
    assert_eq!(value("P0Y")?.to_string(), value("-PT0.0S")?.to_string());

    // White space inside the value is an error, and so is a no-break space around it.
    assert!(value("P1D T1H").is_err());
    let with_no_break_space = "\u{a0}PT5M";
    assert!(value(with_no_break_space).is_err());
    assert!(with_no_break_space.trim().parse::<Duration>().is_ok());

    println!("{timeout}");
    Ok(())
}
