use data_winnow::data_quality::{assess_quality, Severity};
use data_winnow::ingestion::load_csv;
use data_winnow::profiling::profile_dataset;
use std::fs;
use std::path::PathBuf;

fn write_temp_csv(filename: &str, content: &str) -> PathBuf {
let path = std::env::temp_dir().join(format!("data_winnow_qual_{}", filename));
fs::write(&path, content).expect("failed to write temp csv");
path}

#[test]
fn detects_duplicates_constant_empty_and_mixed_columns() {
let csv = "\
id,const_col,empty_col,mixed_col
1,same,,10
1,same,,10
2,same,N/A,oops
3,same,null,20
4,same,-,30
";
let path = write_temp_csv("issues.csv", csv);
let dataset = load_csv(path.to_str().unwrap()).expect("should load csv");
let _ = fs::remove_file(&path);

let profile = profile_dataset(&dataset);
let report = assess_quality(&dataset, &profile);

assert_eq!(report.duplicate_row_count, 1);

let has_dup = report.findings.iter().any(|f| f.check == "Duplicate Records" && f.affected_count == 1);
let has_const = report.findings.iter().any(|f| f.check == "Constant Column" && f.column.as_deref() == Some("const_col"));
let has_empty = report.findings.iter().any(|f| {f.check == "Empty Column" && f.column.as_deref() == Some("empty_col") && f.severity == Severity::Critical});
let has_mixed = report.findings.iter().any(|f| f.check == "Mixed Data Types" && f.column.as_deref() == Some("mixed_col"));

assert!(has_dup);
assert!(has_const);
assert!(has_empty);
assert!(has_mixed);}

#[test]
fn detects_known_iqr_outlier() {
let csv = "\
val
10
11
12
13
14
15
16
100
";
let path = write_temp_csv("outliers.csv", csv);
let dataset = load_csv(path.to_str().unwrap()).expect("should load csv");
let _ = fs::remove_file(&path);
let profile = profile_dataset(&dataset);
let report = assess_quality(&dataset, &profile);
assert_eq!(report.outliers.len(), 1);
assert_eq!(report.outliers[0].column, "val");
assert_eq!(report.outliers[0].outlier_count, 1);}