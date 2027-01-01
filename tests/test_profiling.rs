use data_winnow::ingestion::{load_csv, InferredType};
use data_winnow::profiling::profile_dataset;
use std::fs;
use std::path::PathBuf;

fn write_temp_csv(filename: &str, content: &str) -> PathBuf {
let path = std::env::temp_dir().join(format!("data_winnow_prof_{}", filename));
fs::write(&path, content).expect("failed to write temp csv");
path}

#[test]
fn profiles_numeric_and_categorical_columns() {
let csv = "\
score,team,all_missing
10,A,
20,B,N/A
30,A,null
40,A,-
";
let path = write_temp_csv("basic.csv", csv);
let dataset = load_csv(path.to_str().unwrap()).expect("should load csv");
let _ = fs::remove_file(&path);

let profile = profile_dataset(&dataset);
assert_eq!(profile.row_count, 4);
assert_eq!(profile.column_count, 3);

// Numeric column: [10, 20, 30, 40] -> mean=25, median=25, sample std=sqrt(500/3)
let score = &profile.columns[0];
assert_eq!(score.inferred_type, InferredType::Integer);
assert_eq!(score.missing_count, 0);
assert_eq!(score.unique_count, 4);
let stats = score.numeric_stats.as_ref().expect("expected numeric stats");
assert_eq!(stats.min, 10.0);
assert_eq!(stats.max, 40.0);
assert_eq!(stats.mean, 25.0);
assert_eq!(stats.median, 25.0);
assert!((stats.std_dev - (500.0_f64 / 3.0).sqrt()).abs() < 1e-9);

// Categorical column: A (3), B (1)
let team = &profile.columns[1];
assert_eq!(team.inferred_type, InferredType::Text);
assert_eq!(team.unique_count, 2);
assert!(team.numeric_stats.is_none());
assert_eq!(team.top_frequencies[0], ("A".to_string(), 3));
assert_eq!(team.top_frequencies[1], ("B".to_string(), 1));

// All-missing column
let empty = &profile.columns[2];
assert_eq!(empty.inferred_type, InferredType::Empty);
assert_eq!(empty.missing_count, 4);
assert_eq!(empty.missing_pct, 100.0);
assert_eq!(empty.unique_count, 0);
assert!(empty.numeric_stats.is_none());
}

#[test]
fn handles_single_value_and_constant_numeric_column() {
let csv = "val\n5\n5\n5\n";
let path = write_temp_csv("const.csv", csv);
let dataset = load_csv(path.to_str().unwrap()).expect("should load csv");
let _ = fs::remove_file(&path);

let profile = profile_dataset(&dataset);
let col = &profile.columns[0];
let stats = col.numeric_stats.as_ref().unwrap();
assert_eq!(col.unique_count, 1);
assert_eq!(stats.min, 5.0);
assert_eq!(stats.max, 5.0);
assert_eq!(stats.mean, 5.0);
assert_eq!(stats.median, 5.0);
assert_eq!(stats.std_dev, 0.0);}