use crate::ingestion::InferredType;
use crate::profiling::{ColumnProfile, DatasetProfile};
use std::collections::{HashMap, HashSet};

#[derive(Debug, Clone)]
pub struct TypeChange {
pub column: String,
pub old_type: InferredType,
pub new_type: InferredType,}

#[derive(Debug, Clone)]
pub struct MissingnessShift {
pub column: String,
pub old_missing_pct: f64,
pub new_missing_pct: f64,
pub delta_pct: f64,}

#[derive(Debug, Clone)]
pub struct NumericShift {
pub column: String,
pub old_mean: f64,
pub new_mean: f64,
pub mean_delta: f64,
pub old_median: f64,
pub new_median: f64,
pub median_delta: f64,
pub old_std_dev: f64,
pub new_std_dev: f64,
pub std_delta: f64,}

#[derive(Debug)]
pub struct ComparisonReport {
pub old_path: String,
pub new_path: String,
pub row_delta: isize,
pub column_delta: isize,
pub added_columns: Vec<String>,
pub removed_columns: Vec<String>,
pub type_changes: Vec<TypeChange>,
pub missingness_shifts: Vec<MissingnessShift>,
pub numeric_shifts: Vec<NumericShift>,}

/// Compares two DatasetProfiles (v1 baseline vs v2 updated).
pub fn compare_datasets(old_profile: &DatasetProfile, new_profile: &DatasetProfile) -> ComparisonReport {
let old_map: HashMap<&str, &ColumnProfile> = old_profile.columns.iter().map(|c| (c.name.as_str(), c)).collect();
let new_map: HashMap<&str, &ColumnProfile> = new_profile.columns.iter().map(|c| (c.name.as_str(), c)).collect();

let old_keys: HashSet<&str> = old_map.keys().copied().collect();
let new_keys: HashSet<&str> = new_map.keys().copied().collect();

let mut added_columns: Vec<String> = new_keys.difference(&old_keys).map(|s| (*s).to_string()).collect();
added_columns.sort();

let mut removed_columns: Vec<String> = old_keys.difference(&new_keys).map(|s| (*s).to_string()).collect();
removed_columns.sort();

let mut type_changes = Vec::new();
let mut missingness_shifts = Vec::new();
let mut numeric_shifts = Vec::new();

// Shared columns in sorted order for deterministic output
let mut shared_columns: Vec<&str> = old_keys.intersection(&new_keys).copied().collect();
shared_columns.sort();

for col_name in shared_columns {
let old_col = old_map[col_name];
let new_col = new_map[col_name];

// 1. Schema type change
if old_col.inferred_type != new_col.inferred_type {
type_changes.push(TypeChange {
column: col_name.to_string(),
old_type: old_col.inferred_type.clone(),
new_type: new_col.inferred_type.clone(),
});}

// 2. Missingness shift (flag changes >= 0.5 percentage points)
let delta_pct = new_col.missing_pct - old_col.missing_pct;
if delta_pct.abs() >= 0.5 {
missingness_shifts.push(MissingnessShift {
column: col_name.to_string(),
old_missing_pct: old_col.missing_pct,
new_missing_pct: new_col.missing_pct,
delta_pct,
});}

// 3. Numeric distribution shift
if let (Some(old_stats), Some(new_stats)) = (&old_col.numeric_stats, &new_col.numeric_stats) {
numeric_shifts.push(NumericShift {
column: col_name.to_string(),
old_mean: old_stats.mean,
new_mean: new_stats.mean,
mean_delta: new_stats.mean - old_stats.mean,
old_median: old_stats.median,
new_median: new_stats.median,
median_delta: new_stats.median - old_stats.median,
old_std_dev: old_stats.std_dev,
new_std_dev: new_stats.std_dev,
std_delta: new_stats.std_dev - old_stats.std_dev,
});}
}

ComparisonReport {
old_path: old_profile.path.clone(),
new_path: new_profile.path.clone(),
row_delta: new_profile.row_count as isize - old_profile.row_count as isize,
column_delta: new_profile.column_count as isize - old_profile.column_count as isize,
added_columns,
removed_columns,
type_changes,
missingness_shifts,
numeric_shifts,}
}