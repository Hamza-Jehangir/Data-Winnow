use data_winnow::ingestion::{infer_column_type, is_missing, load_csv, InferredType};
use std::fs;
use std::path::PathBuf;

// Helper to write a temporary CSV file for each test
fn write_temp_csv(filename: &str, content: &str) -> PathBuf {
let path = std::env::temp_dir().join(format!("data_winnow_{}", filename));
fs::write(&path, content).expect("failed to write temp csv");
path}

#[test]
fn loads_valid_csv_with_quoted_commas() {
let path = write_temp_csv("valid.csv","id,name,score\n1,\"Smith, John\",95.5\n2,\"Doe, Jane\",88\n",);
let dataset = load_csv(path.to_str().unwrap()).expect("should load valid csv");
let _ = fs::remove_file(&path);

assert_eq!(dataset.headers, vec!["id", "name", "score"]);
assert_eq!(dataset.rows.len(), 2);
assert_eq!(dataset.rows[0][1], "Smith, John");
assert_eq!(dataset.malformed_row_count, 0);}

#[test]
fn rejects_empty_file() {
let path = write_temp_csv("empty.csv", "");
let result = load_csv(path.to_str().unwrap());
let _ = fs::remove_file(&path);
assert!(result.is_err());}

#[test]
fn rejects_blank_headers() {
let path = write_temp_csv("blank_headers.csv", ",,\n1,2,3\n");
let result = load_csv(path.to_str().unwrap());
let _ = fs::remove_file(&path);
assert!(result.is_err());}

#[test]
fn counts_and_skips_malformed_ragged_rows() {
let path = write_temp_csv("ragged.csv","id,name,age\n1,Ali,22\n2,Broken\n3,Sara,25,Extra\n4,Zara,21\n",);
let dataset = load_csv(path.to_str().unwrap()).expect("should skip ragged rows without crashing");
let _ = fs::remove_file(&path);
assert_eq!(dataset.rows.len(), 2);
assert_eq!(dataset.malformed_row_count, 2);}

#[test]
fn detects_missing_value_tokens() {
assert!(is_missing(""));
assert!(is_missing("  "));
assert!(is_missing("N/A"));
assert!(is_missing("na"));
assert!(is_missing("NULL"));
assert!(is_missing("NaN"));
assert!(is_missing("-"));
assert!(!is_missing("0"));
assert!(!is_missing("Islamabad"));}

#[test]
fn infers_column_types_accurately() {
let path = write_temp_csv("types.csv", "id,metric,label,empty,mixed\n1,10,win,,42\n2,12.5,loss,N/A,oops\n3,8,win,null,7\n",);
let dataset = load_csv(path.to_str().unwrap()).expect("should load types csv");
let _ = fs::remove_file(&path);

assert_eq!(infer_column_type(&dataset, 0), InferredType::Integer);
assert_eq!(infer_column_type(&dataset, 1), InferredType::Float);
assert_eq!(infer_column_type(&dataset, 2), InferredType::Text);
assert_eq!(infer_column_type(&dataset, 3), InferredType::Empty);
assert_eq!(infer_column_type(&dataset, 4), InferredType::Mixed);}