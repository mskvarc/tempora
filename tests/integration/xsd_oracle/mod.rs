mod differential;
mod draft_tsai;
mod language;
mod order;
mod round_trip;

use crate::support::{fragments, structured};
use tempora::{lexical::SyntaxError, xsd};

const SECOND: &str = r"([0-9]+(\.[0-9]*)?|\.[0-9]+)S";

fn time() -> String {
    format!("T([0-9]+H([0-9]+M)?({SECOND})?|[0-9]+M({SECOND})?|{SECOND})")
}

fn day_time() -> String {
    format!("([0-9]+D({time})?|{time})", time = time())
}

const YEAR_MONTH: &str = "([0-9]+Y([0-9]+M)?|[0-9]+M)";

const SIGNS: &[&str] = &["", "-", "+"];
const DESIGNATORS: &[&str] = &["P", "p", ""];
const YEARS: &[&str] = &["", "1Y", "12Y", "Y", "0Y", "1.5Y"];
const MONTHS: &[&str] = &["", "2M", "M"];
const WEEKS: &[&str] = &["", "1W"];
const DAYS: &[&str] = &["", "3D", "D", "3.5D", "3,5D"];
const TIMES: &[&str] = &[
    "", "T", "T1H", "T1H2M", "T1H2M3S", "T2M", "T3S", "T3.S", "T.5S", "T.S", "T3.25S", "TH", "T1H3S", "T1M1H", "T1.5H", "T2M.5S", "t1H", "T3,5S", "T1D",
];

#[derive(Clone, Copy, Debug)]
enum Datatype {
    Duration,
    DayTimeDuration,
    YearMonthDuration,
}

impl Datatype {
    const ALL: [Datatype; 3] = [Datatype::Duration, Datatype::DayTimeDuration, Datatype::YearMonthDuration];

    fn parse(self, text: &str) -> Result<(), SyntaxError> {
        match self {
            Datatype::Duration => xsd::Duration::parse_lexical(text).map(|_| ()),
            Datatype::DayTimeDuration => xsd::DayTimeDuration::parse_lexical(text).map(|_| ()),
            Datatype::YearMonthDuration => xsd::YearMonthDuration::parse_lexical(text).map(|_| ()),
        }
    }

    fn accepts(self, text: &str) -> bool {
        self.parse(text).is_ok()
    }

    fn pattern(self) -> String {
        match self {
            Datatype::Duration => format!("-?P({YEAR_MONTH}({day_time})?|{day_time})", day_time = day_time()),
            Datatype::DayTimeDuration => format!("-?P{}", day_time()),
            Datatype::YearMonthDuration => format!("-?P{YEAR_MONTH}"),
        }
    }

    fn inputs(self) -> Vec<String> {
        let slots: &[&[&str]] = match self {
            Datatype::Duration => &[SIGNS, DESIGNATORS, YEARS, MONTHS, WEEKS, DAYS, TIMES],
            Datatype::DayTimeDuration => &[SIGNS, DESIGNATORS, &["", "1Y"], &["", "2M"], DAYS, TIMES],
            Datatype::YearMonthDuration => &[SIGNS, DESIGNATORS, YEARS, MONTHS, &["", "3D"], &["", "T1H", "T"]],
        };
        let mut inputs = structured(slots, |text| self.accepts(text));
        inputs.extend(fragments());
        inputs
    }
}
