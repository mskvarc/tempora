use crate::{
    support::{assert_language, assert_position},
    xsd_oracle::Datatype,
};

#[test]
fn tmp_6_profiles_match_the_expressions_of_the_standard() {
    for datatype in Datatype::ALL {
        assert_language(|text| datatype.accepts(text), datatype.patterns(), &datatype.inputs());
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
