use crate::{
    support::{assert_language, assert_position},
    xsd_oracle::Datatype,
};

#[test]
fn profiles_match_their_expressions() {
    for datatype in Datatype::ALL {
        assert_language(|text| datatype.accepts(text), &datatype.pattern(), &datatype.inputs());
    }
}

#[test]
fn positions_mark_the_longest_beginning() {
    for datatype in Datatype::ALL {
        for text in &datatype.inputs() {
            assert_position(text, |text| datatype.parse(text));
        }
    }
}
