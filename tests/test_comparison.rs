use data_winnow::comparison::compare_datasets;
use data_winnow::ingestion::{load_csv, InferredType};
use data_winnow::profiling::profile_dataset;
use std::fs;
use std::path::PathBuf;

fn write_temp_csv(filename: &str, content: &str) -> PathBuf {
let path = std::env::temp_dir().join(format!("data_winnow_cmp_{}", filename));
fs::write(&path, content).expect("failed to write temp csv");
path}

#[test]
fn detects_schema_drift_missingness_and_numeric_shifts() {
let v1 = "\
id,score,old_col,flag
1,10,a,1
2,20,b,2
";
let v2 = "\
id,score,new_col,flag
1,30,x,
2,40,y,N/A
3,50,z,text
";

let p1 = write_temp_csv("v1.csv", v1);
let p2 = write_temp_csv("v2.csv", v2);

let d1 = load_csv(p1.to_str().unwrap()).expect("load v1");
let d2 = load_csv(p2.to_str().unwrap()).expect("load v2");
let _ = fs::remove_file(&p1);
let _ = fs::remove_file(&p2);

let prof1 = profile_dataset(&d1);
let prof2 = profile_dataset(&d2);
let report = compare_datasets(&prof1, &prof2);

assert_eq!(report.row_delta, 1);
assert_eq!(report.column_delta, 0);
assert_eq!(report.added_columns, vec!["new_col"]);
assert_eq!(report.removed_columns, vec!["old_col"]);

// `flag` changed from Integer -> Text
assert_eq!(report.type_changes.len(), 1);
assert_eq!(report.type_changes[0].column, "flag");
assert_eq!(report.type_changes[0].old_type, InferredType::Integer);
assert_eq!(report.type_changes[0].new_type, InferredType::Text);

// `flag` missingness jumped from 0% -> 66.7%
assert_eq!(report.missingness_shifts.len(), 1);
assert_eq!(report.missingness_shifts[0].column, "flag");
assert!(report.missingness_shifts[0].delta_pct > 60.0);

// `score` mean shifted from 15.0 -> 40.0 (+25.0)
let score_shift = report.numeric_shifts.iter().find(|s| s.column == "score").expect("expected score numeric shift");
assert!((score_shift.mean_delta - 25.0).abs() < 1e-9);}