use crate::support::{
    assert_fixed_point,
    assert_language,
    assert_position,
    assert_rebuilt,
    fragments,
    random::{Rng, random_text},
    structured,
};
use pretty_assertions::assert_eq;
use tempora::{
    iso::{Duration, ParseError},
    lexical::SyntaxError,
};

fn accepts(text: &str) -> bool {
    Duration::parse_lexical(text).is_ok()
}

fn parse(text: &str) -> Result<(), SyntaxError> {
    Duration::parse_lexical(text).map(|_| ())
}

fn iso_inputs() -> Vec<String> {
    structured(
        &[
            &["", "-"],
            &["P", "p", ""],
            &["", "1Y", "12Y", "Y", "0Y", "1.5Y", "0,5Y", ".5Y"],
            &["", "2M", "M", "2.5M"],
            &["", "1W", "1.5W"],
            &["", "3D", "D", "3,5D"],
            &[
                "", "T", "T1H", "T1H2M", "T1H2M3S", "T2M", "T3S", "T3.S", "T.5S", "T3.25S", "T3,25S", "TH", "T1H3S", "T1M1H", "T1.5H", "T1.5H2M", "t1H", "T1D",
            ],
        ],
        accepts,
    )
}

fn iso_pattern() -> String {
    const UNITS: [(char, bool); 6] = [('Y', false), ('M', false), ('D', false), ('H', true), ('M', true), ('S', true)];
    const LAST: &str = "[0-9]+([.,][0-9]+)?";
    let mut alternatives = vec![format!("{LAST}W")];
    for subset in 1..(1_u32 << UNITS.len()) {
        let chosen: Vec<(char, bool)> = UNITS
            .iter()
            .enumerate()
            .filter(|(index, _)| subset & (1 << index) != 0)
            .map(|(_, unit)| *unit)
            .collect();
        let mut alternative = String::new();
        let mut time = false;
        for (index, (designator, clock)) in chosen.iter().enumerate() {
            if *clock && !time {
                alternative.push('T');
                time = true;
            }
            alternative.push_str(if index + 1 == chosen.len() { LAST } else { "[0-9]+" });
            alternative.push(*designator);
        }
        alternatives.push(alternative);
    }
    format!("P({})", alternatives.join("|"))
}

#[test]
fn profile_matches_its_expression() {
    let inputs: Vec<String> = iso_inputs().into_iter().chain(fragments()).collect();
    assert_language(accepts, &[&iso_pattern()], &inputs);
}

#[test]
fn positions_mark_the_longest_beginning() {
    for text in iso_inputs().iter().chain(&fragments()) {
        assert_position(text, parse);
    }
}

fn assert_round_trip(text: &str) {
    assert_eq!(
        text.parse::<Duration>(),
        Duration::parse_lexical(text).map_err(ParseError::from).and_then(Duration::try_from),
        "{text:?}"
    );
    let Ok(lexical) = Duration::parse_lexical(text) else { return };
    assert_rebuilt(text, &lexical);
    match Duration::try_from(lexical) {
        Ok(value) => assert_fixed_point(text, &value),
        Err(ParseError::OutOfRange { .. }) => {}
        Err(error @ ParseError::Syntax(_)) => panic!("{text} reads lexically but not as a value: {error}"),
    }
}

#[test]
fn accepted_inputs_round_trip() {
    let inputs = iso_inputs();
    assert!(inputs.iter().any(|text| accepts(text)));
    for text in inputs.iter().chain(&fragments()) {
        assert_round_trip(text);
    }
}

#[test]
fn values_round_trip_across_the_range() {
    let texts = [
        format!("P{}Y", u128::MAX),
        format!("PT0.{}1S", "0".repeat(37)),
        format!("P{}.{}5D", "9".repeat(20), "0".repeat(17)),
        "P1.5W".to_owned(),
        "P0Y0M0DT0H0M0.000S".to_owned(),
    ];
    for text in &texts {
        assert!(text.parse::<Duration>().is_ok(), "{text}");
        assert_round_trip(text);
    }
}

#[test]
fn random_text_never_panics() {
    let mut rng = Rng(0xd1b5_4a32_d192_ed03);
    let mut accepted = 0;
    for _ in 0..100_000 {
        let text = random_text(&mut rng);
        if let Ok(value) = text.parse::<Duration>() {
            accepted += 1;
            assert_eq!(value.to_string().parse::<Duration>().ok(), Some(value), "{text:?}");
        }
        assert_position(&text, parse);
    }
    assert!(accepted > 0);
}
