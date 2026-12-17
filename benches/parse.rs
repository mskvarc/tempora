//! Benchmarks against xsd-rs and jiff.

use criterion::{Criterion, criterion_group, criterion_main};
use jiff::fmt::temporal::SpanParser;
use std::{
    fmt::{Display, Write},
    hint::black_box,
};
use tempora::{
    iso,
    xsd::{self, DayTimeDuration},
};
use xsd_rs::lexical as xsd_rs_lexical;

const SHORT: &[&str] = &["P1Y", "PT1H", "P1Y2M3DT4H5M6S", "-P10D", "PT0.5S"];

const LEXICAL_LONG: &[&str] = &[
    "-P12345678901234567890Y12345678901234567890M12345678901234567890DT12345678901234567890H12345678901234567890M12345678901234567890.12345678901234567890S",
    "P12345678901234567890Y",
    "PT12345678901234567890.12345678901234567890S",
];

const VALUE_LONG: &[&str] = &[
    "-P357913941Y3M49710DT6H28M15.999999999S",
    "-P00000000000357913941Y00000000000000000003M00000000000000049710DT00000000000000000006H00000000000000000028M00000000000000000015.99999999999999999999S",
    "PT00000000004294967295.99999999999999999999S",
];

const ISO: &[&str] = &["PT1H", "P1Y2M10DT2H30M", "PT0.5S", "P2W", "P7304484D"];

const DURATION_PAIRS: &[(&str, &str)] = &[
    ("P1M", "P30D"),
    ("P1Y", "P364D"),
    ("PT1H", "PT30M"),
    ("P1Y2M", "P1Y3M"),
    ("-P1D", "-PT1S"),
    ("PT0.5S", "PT0.25S"),
    ("P1MT0.5S", "P1MT0.25S"),
    ("P1M1D", "P1M"),
];

const DAY_TIME_PAIRS: &[(&str, &str)] = &[("PT0.5S", "PT0.25S"), ("P1D", "PT23H"), ("-PT1.5S", "-PT1.25S"), ("PT1S", "PT1.5S")];

fn pass<'a, T>(corpus: &[&'a str], call: impl Fn(&'a str) -> T) {
    for &text in corpus {
        black_box(call(black_box(text)));
    }
}

fn assert_accepted(corpus: &[&str], accepts: impl Fn(&str) -> bool) {
    for text in corpus {
        assert!(accepts(text), "{text} is refused");
    }
}

fn write_pass<T: Display>(values: &[T], buffer: &mut String) {
    for value in values {
        buffer.clear();
        assert!(write!(buffer, "{}", black_box(value)).is_ok());
        black_box(buffer.len());
    }
}

fn xsd_lexical(c: &mut Criterion) {
    let mut group = c.benchmark_group("xsd-lexical");
    for (name, corpus) in [("short", SHORT), ("long", LEXICAL_LONG)] {
        assert_accepted(corpus, |text| {
            xsd::Duration::parse_lexical(text).is_ok() && xsd_rs_lexical::Duration::new(text).is_ok()
        });
        group.bench_function(format!("tempora/{name}"), |b| b.iter(|| pass(corpus, xsd::Duration::parse_lexical)));
        group.bench_function(format!("xsd-rs-0.11.0/{name}"), |b| {
            b.iter(|| pass(corpus, |text| xsd_rs_lexical::Duration::new(text).map(xsd_rs_lexical::Duration::parts)));
        });
    }
    group.finish();
}

fn xsd_value(c: &mut Criterion) {
    let mut group = c.benchmark_group("xsd-value");
    for (name, corpus) in [("short", SHORT), ("long", VALUE_LONG)] {
        assert_accepted(corpus, |text| text.parse::<xsd::Duration>().is_ok() && text.parse::<xsd_rs::Duration>().is_ok());
        group.bench_function(format!("tempora/{name}"), |b| b.iter(|| pass(corpus, str::parse::<xsd::Duration>)));
        group.bench_function(format!("xsd-rs-0.11.0/{name}"), |b| b.iter(|| pass(corpus, str::parse::<xsd_rs::Duration>)));
    }
    group.finish();
}

fn iso_value(c: &mut Criterion) {
    let parser = SpanParser::new();
    assert_accepted(ISO, |text| text.parse::<iso::Duration>().is_ok() && parser.parse_span(text).is_ok());
    let mut group = c.benchmark_group("iso-value");
    group.bench_function("tempora", |b| b.iter(|| pass(ISO, str::parse::<iso::Duration>)));
    group.bench_function("jiff-1.1.1", |b| b.iter(|| pass(ISO, |text| parser.parse_span(text))));
    group.finish();
}

fn order(c: &mut Criterion) {
    let durations: Vec<(xsd::Duration, xsd::Duration)> = DURATION_PAIRS
        .iter()
        .filter_map(|(left, right)| Some((left.parse().ok()?, right.parse().ok()?)))
        .collect();
    let day_times: Vec<(DayTimeDuration, DayTimeDuration)> = DAY_TIME_PAIRS
        .iter()
        .filter_map(|(left, right)| Some((left.parse().ok()?, right.parse().ok()?)))
        .collect();
    assert_eq!((durations.len(), day_times.len()), (DURATION_PAIRS.len(), DAY_TIME_PAIRS.len()));
    let mut group = c.benchmark_group("order");
    group.bench_function("tempora/duration", |b| {
        b.iter(|| {
            for (left, right) in &durations {
                black_box(black_box(left).partial_cmp(right));
            }
        });
    });
    group.bench_function("tempora/day-time", |b| {
        b.iter(|| {
            for (left, right) in &day_times {
                black_box(black_box(left).cmp(right));
            }
        });
    });
    group.finish();
}

fn text(c: &mut Criterion) {
    let ours: Vec<xsd::Duration> = SHORT.iter().filter_map(|text| text.parse().ok()).collect();
    let theirs: Vec<xsd_rs::Duration> = SHORT.iter().filter_map(|text| text.parse().ok()).collect();
    let iso: Vec<iso::Duration> = ISO.iter().filter_map(|text| text.parse().ok()).collect();
    assert_eq!((ours.len(), theirs.len(), iso.len()), (SHORT.len(), SHORT.len(), ISO.len()));
    let mut buffer = String::with_capacity(64);
    let mut group = c.benchmark_group("text");
    group.bench_function("tempora/xsd", |b| b.iter(|| write_pass(&ours, &mut buffer)));
    group.bench_function("xsd-rs-0.11.0/xsd", |b| b.iter(|| write_pass(&theirs, &mut buffer)));
    group.bench_function("tempora/iso", |b| b.iter(|| write_pass(&iso, &mut buffer)));
    group.finish();
}

criterion_group!(benches, xsd_lexical, xsd_value, iso_value, order, text);
criterion_main!(benches);
