use caffeine_heart_rate_pd_model::data::Dataset;
use caffeine_heart_rate_pd_model::{loess, metrics};

const EXPECTED: &str = include_str!("../validation/expected.csv");

struct Expected {
    tmax: f64,
    emax: f64,
    auc: f64,
    loess: Vec<f64>,
}

fn load_expected() -> Expected {
    let n = Dataset::demo().time.len();
    let mut expected = Expected {
        tmax: f64::NAN,
        emax: f64::NAN,
        auc: f64::NAN,
        loess: vec![f64::NAN; n],
    };

    for line in EXPECTED.lines().skip(1) {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        let parts: Vec<&str> = line.split(',').collect();
        assert_eq!(parts.len(), 3, "malformed expected row: {line}");
        let value: f64 = parts[2].parse().expect("expected value is not a number");

        match parts[0] {
            "metric" => match parts[1] {
                "tmax" => expected.tmax = value,
                "emax" => expected.emax = value,
                "auc" => expected.auc = value,
                other => panic!("unknown metric in expected.csv: {other}"),
            },
            "loess" => {
                let index: usize = parts[1].parse().expect("bad loess index");
                expected.loess[index] = value;
            }
            other => panic!("unknown row kind in expected.csv: {other}"),
        }
    }

    expected
}

fn close(actual: f64, expected: f64, tolerance: f64) -> bool {
    (actual - expected).abs() <= tolerance * (1.0 + expected.abs())
}

#[test]
fn metrics_match_r_reference() {
    let dataset = Dataset::demo();
    let delta = dataset.delta();
    let actual = metrics::compute(&dataset.time, &delta);
    let expected = load_expected();

    assert!(
        close(actual.tmax, expected.tmax, 1e-12),
        "Tmax mismatch: Rust {} vs R {}",
        actual.tmax,
        expected.tmax
    );
    assert!(
        close(actual.emax, expected.emax, 1e-12),
        "Emax mismatch: Rust {} vs R {}",
        actual.emax,
        expected.emax
    );
    assert!(
        close(actual.auc, expected.auc, 1e-12),
        "AUC mismatch: Rust {} vs R {}",
        actual.auc,
        expected.auc
    );
}

#[test]
fn loess_matches_r_reference() {
    let dataset = Dataset::demo();
    let delta = dataset.delta();
    let actual = loess::Loess::default().smooth(&dataset.time, &delta);
    let expected = load_expected();

    let mut max_diff = 0.0_f64;
    let mut worst = 0;
    for (i, (&a, &e)) in actual.iter().zip(expected.loess.iter()).enumerate() {
        let diff = (a - e).abs();
        if diff > max_diff {
            max_diff = diff;
            worst = i;
        }
    }

    assert!(
        max_diff <= 1e-9,
        "LOESS mismatch: max |Rust - R| = {max_diff:.3e} bpm at index {worst}"
    );
}
