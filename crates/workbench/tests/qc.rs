use genomeplus_workbench::qc::calculate;
use std::io::Cursor;

#[test]
fn matches_harness_golden_values() {
    let fixture =
        include_bytes!("../../../GenomePlus_Harness/GenomePlus_Harness/fixtures/demo.fastq");
    let expected: serde_json::Value = serde_json::from_str(include_str!(
        "../../../GenomePlus_Harness/GenomePlus_Harness/fixtures/expected_qc.json"
    ))
    .unwrap();
    let actual = serde_json::to_value(calculate(Cursor::new(fixture)).unwrap()).unwrap();
    for (name, value) in expected.as_object().unwrap() {
        if name != "synthetic" {
            if let Some(expected) = value.as_f64() {
                assert_eq!(actual[name].as_f64(), Some(expected), "{name}");
            } else if let Some(expected) = value.as_array() {
                let actual: Vec<_> = actual[name]
                    .as_array()
                    .unwrap()
                    .iter()
                    .map(|v| v.as_f64())
                    .collect();
                assert_eq!(
                    actual,
                    expected.iter().map(|v| v.as_f64()).collect::<Vec<_>>()
                );
            } else {
                assert_eq!(actual[name], *value, "{name}");
            }
        }
    }
}

#[test]
fn rejects_truncated_and_invalid_records() {
    for input in [
        "",
        "@r\nAC\n+\n",
        "@r\nAC\n+\n!",
        "@r\nAZ\n+\n!!",
        "@r\nAC\n+\n! ",
    ] {
        assert!(calculate(Cursor::new(input)).is_err(), "{input}");
    }
}

#[test]
fn gc_is_undefined_when_all_bases_are_ambiguous() {
    let actual =
        serde_json::to_value(calculate(Cursor::new("@r\r\nNN\r\n+\r\n!!\r\n")).unwrap()).unwrap();
    assert_eq!(actual["gc_fraction"], serde_json::Value::Null);
    assert_eq!(actual["n_bases"], 2);
}

#[test]
fn cancellation_stops_before_next_record() {
    use std::cell::Cell;
    let checks = Cell::new(0);
    let fixture =
        include_bytes!("../../../GenomePlus_Harness/GenomePlus_Harness/fixtures/demo.fastq");
    let result = genomeplus_workbench::qc::calculate_until(Cursor::new(fixture), || {
        checks.set(checks.get() + 1);
        checks.get() == 2
    });
    assert!(matches!(
        result,
        Err(genomeplus_workbench::Error::Cancelled)
    ));
}
