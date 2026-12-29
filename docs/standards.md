# How `tempora` follows its standards

This page shows what `tempora` does with unusual durations, and which part of a standard it follows there. It is for people who need the same result as another program, or who wonder why a text was refused. The [overview](../README.md#standards) lists the parts of each standard that `tempora` covers.

**Rules** · [ISO 8601](#iso-8601) · [XSD](#xsd) · [Order](#order-of-xsd-durations) · [Written text](#written-text) · [Limits](#limits)\
**Compare** · [Where other parsers differ](#where-other-parsers-differ)

## ISO 8601

`iso::Duration` follows [ISO 8601-1:2019](https://www.iso.org/standard/70907.html) with its [amendment of 2022](https://www.iso.org/standard/81801.html), which changes nothing for durations. The text of the standard isn't free, so the table names the clauses without links.

| Input | Result |
|---|---|
| `PT0,5S` | Accepted, because a comma and a full stop are both decimal signs (3.2.6) |
| `PT.5S`, `PT5.S` | Refused, because there has to be a digit on both sides (5.5.2.3&nbsp;b) |
| `P0.5Y`, `P1.5W` | Accepted, because the last number can have a fraction in every unit (5.5.2.3&nbsp;b) |
| `P1.5DT2H` | Refused, because the days aren't the last number (5.5.2.3&nbsp;b) |
| `P0D` | Accepted, because a zero can be left out but doesn't have to be (5.5.2.3&nbsp;a) |
| `P`, `PT` | Refused, because at least one number is needed (5.5.2.3&nbsp;a) |
| `P1DT` | Refused, because `T` starts the hours, minutes or seconds (3.2.5) and none follow |
| `P1W2D` | Refused, because weeks stand alone (5.5.2.2) |
| `-P1D` | Refused, because a duration can't be negative (3.1.1.8) |
| `p1d` | Refused, because the designators are capital letters (3.2.5) |
| `P14M`, `PT90M` | Accepted, because any positive integer is allowed (3.2.4) |

- The standard doesn't say outright that `P1DT` is wrong. `tempora` refuses it because clause 3.2.5 gives the `T` no other meaning in a duration, and because XSD refuses it too.
- The alternative format, as in `P0003-06-04T12:30:05`, needs an agreement between both sides (5.5.2.4). `tempora` refuses it.
- [Part 2 of ISO 8601](https://www.iso.org/standard/70908.html) adds a minus sign, weeks next to other units, and a fraction on every number (11.2 to 11.4). `tempora` has none of these extensions. For a minus sign, use the XSD types.
- `iso::Duration` compares each unit on its own. `P1D` and `PT24H` are different, because a day can be longer or shorter when the clocks change (3.1.2.11, note&nbsp;2). `P1Y` and `P12M` are different too, and so are `PT1H` and `PT60M`. To treat a year as 12 months or a week as 7 days, call `with_years_as_months` or `with_weeks_as_days` first.

## XSD

The three types in `xsd` follow [part 2 of XSD 1.1](https://www.w3.org/TR/xmlschema11-2/).

| Input | Result |
|---|---|
| `-P1D` | Accepted ([§&nbsp;3.3.6.2](https://www.w3.org/TR/xmlschema11-2/#duration-lexical-space)) |
| `P-1D`, `+P1D` | Refused, because the only sign is a minus in front of the `P` ([§&nbsp;3.3.6.2](https://www.w3.org/TR/xmlschema11-2/#duration-lexical-space)) |
| `P1W` | Refused, because XSD has no weeks ([§&nbsp;3.3.6.2](https://www.w3.org/TR/xmlschema11-2/#duration-lexical-space)) |
| `PT0,5S` | Refused, because the decimal sign is a full stop ([§&nbsp;3.3.6.2](https://www.w3.org/TR/xmlschema11-2/#duration-lexical-space)) |
| `P1.5D` | Refused, because only seconds can have a fraction ([§&nbsp;3.3.6.2](https://www.w3.org/TR/xmlschema11-2/#duration-lexical-space)) |
| `PT.5S`, `PT5.S` | Refused, see below |
| `P1DT` | Refused, because something has to follow the `T` ([§&nbsp;3.3.6.2](https://www.w3.org/TR/xmlschema11-2/#duration-lexical-space)) |
| `P1D` with a space before or after it | Refused, because white space has to be removed first ([§&nbsp;3.3.6.3](https://www.w3.org/TR/xmlschema11-2/#duration-facets)) |
| `P1M` | Refused as a `dayTimeDuration` ([§&nbsp;3.4.27.1](https://www.w3.org/TR/xmlschema11-2/#dayTimeDuration-lexical-mapping)) |
| `P1D` | Refused as a `yearMonthDuration` ([§&nbsp;3.4.26.1](https://www.w3.org/TR/xmlschema11-2/#yearMonthDuration-lexical-mapping)) |

- Section 3.3.6.2 contradicts itself on `PT.5S` and `PT5.S`. Its grammar allows both, and its regular expressions need a digit on each side of the full stop. `tempora` follows the regular expressions. So does the [test suite of the W3C](https://github.com/w3c/xsdtests/blob/master/saxonMeta/Simple.testSet), which says that the grammar is believed to be wrong. Version 0.1.0 of `tempora` followed the grammar.
- A schema processor removes white space before it reads the value. If you read the XML yourself, [this example](../examples/read_xml.rs) shows how to do it.
- A conversion from ISO 8601 needs whole months. `P0.5Y` becomes `P6M`, and `P0.5M` is an error.

## Order of XSD durations

A value has months and seconds ([§&nbsp;3.3.6.1](https://www.w3.org/TR/xmlschema11-2/#sec-vs-duration)). To compare two of them, the standard adds each to four dates between 1696 and 1903. If the results aren't in the same order for all four, the values can't be compared.

| Values | Result |
|---|---|
| `P1D`, `PT24H` | Equal |
| `P1Y`, `P12M` | Equal |
| `P1M`, `P27D` | `P1M` is longer |
| `P1M`, `P30D` | Can't be compared |
| `P1M`, `P31D` | Can't be compared, because `P1M` is equal from some of the dates and shorter from others |
| `P1Y`, `P365D` | Can't be compared |
| `P400Y`, `P146097D` | Can't be compared, see below |

- 400 years always have 146,097 days, so `P400Y` and `P146097D` give the same date from any start. The rule with the four dates would make them equal. The same section also says that two durations are equal only if they are identical, which means the same months and the same seconds. `tempora` follows that sentence, so `==` is false and `partial_cmp` returns `None`.
- `DayTimeDuration` and `YearMonthDuration` have only one of the two numbers, so two values of the same type can always be compared.

## Written text

XSD defines one canonical text for each value ([appendix&nbsp;E.2](https://www.w3.org/TR/xmlschema11-2/#f-durationCanMap)), and `tempora` writes it. ISO 8601 has no such rule. An `iso::Duration` keeps its units, and leaves out units that are zero. It also leaves out zeros at the start of a number and at the end of a fraction.

| Input | ISO 8601 and XSD |
|---|---|
| `PT36H` | `PT36H` and `P1DT12H` |
| `P1Y14M` | `P1Y14M` and `P2Y2M` |
| `PT01.50S` | `PT1.5S` in both |
| `P0Y1D` | `P1D` in both |
| `P0D` | `PT0S` in both |

- A `YearMonthDuration` of zero is written `P0M`. A note in [§&nbsp;3.4.26.1](https://www.w3.org/TR/xmlschema11-2/#yearMonthDuration-lexical-mapping) says that zero has no canonical text in this datatype, because `PT0S` isn't allowed there. The function for it in [appendix&nbsp;E.2](https://www.w3.org/TR/xmlschema11-2/#f-duYMCan) returns `P0M`.
- XSD has no negative zero, so `-P0D` is written `PT0S`.
- `iso::Duration` always writes a full stop, also when the text had a comma.

## Limits

Neither standard limits the size of a number. XSD only says what every program has to support ([§&nbsp;5.4](https://www.w3.org/TR/xmlschema11-2/#partial-implementation)). That is 9,999 years and 11 months, the seconds of a leap year, and three digits after the full stop. `tempora` can hold more.

| Value | Limit |
|---|---|
| A number in ISO 8601, and the seconds in XSD | 38 digits after the full stop. All the digits together, read as one whole number, can be at most 2<sup>128</sup>&nbsp;−&nbsp;1 |
| The months in XSD | 2<sup>64</sup>&nbsp;−&nbsp;1, or about 1.5 quintillion years |
| A `core::time::Duration` | 9 digits after the full stop, and 2<sup>64</sup>&nbsp;−&nbsp;1 whole seconds |

- A value over a limit is an error and never rounded. Zeros at the start, and at the end of a fraction, don't count.
- `parse_lexical` has no limit, because it doesn't calculate the numbers.

## Where other parsers differ

The first eight rows are about ISO 8601. Java has two classes for it, `java.time.Duration` and `java.time.Period`, and a third for XSD in `javax.xml.datatype`. Where a row says Java, both classes for ISO 8601 give that result. Where it names one of them, the other refuses the text.

| Input | Results |
|---|---|
| `P1DT` | `tempora`, [`jiff`](https://crates.io/crates/jiff) 1.1.1, Java 26 and Node.js 26.15.1 refuse it. [`iso8601-duration`](https://crates.io/crates/iso8601-duration) 0.2.0 and [`speedate`](https://crates.io/crates/speedate) 0.19.0 read one day |
| `PT5.S` | `tempora`, `jiff` and Node.js refuse it. `java.time.Duration`, `iso8601-duration` and `speedate` read five seconds |
| `PT0,5S` | `iso8601-duration` refuses it. `java.time.Duration` and the others read half a second |
| `P0.5Y` | `tempora` and `iso8601-duration` read half a year. `speedate` reads 182.5 days, and `jiff`, Java and Node.js refuse it |
| `P1W2D` | `tempora` and `iso8601-duration` refuse it. `jiff` and Node.js keep the week and the days. `java.time.Period` and `speedate` read nine days |
| `-P1D` | `jiff`, Java, Node.js and `speedate` read a negative day. `iso8601-duration` refuses it, and `tempora` reads it only as XSD |
| `p1d` | `jiff`, Java and Node.js read one day, and the others refuse it |
| Ten digits after the full stop | `tempora` keeps them. `jiff`, Java and Node.js refuse more than nine. `speedate` rounds to six, and `iso8601-duration` to what an `f32` holds |
| `PT.5S` as XSD | `tempora` refuses it. `javax.xml.datatype` and [`oxsdatatypes`](https://crates.io/crates/oxsdatatypes) 0.2.5 read half a second |
| `P400Y` and `P146097D` as XSD | They are equal in `javax.xml.datatype`, and different in `tempora` |
