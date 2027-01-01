use crate::ingestion::{is_missing, InferredType, RawDataset};
use crate::profiling::DatasetProfile;
use std::collections::HashSet;

#[derive(Debug, Clone, PartialEq)]
pub enum Severity {
Info,
Warning,
Critical,}

#[derive(Debug, Clone)]
pub struct QualityFinding {
pub check: String,
pub column: Option<String>,
pub severity: Severity,
pub message: String,
pub affected_count: usize,}

#[derive(Debug)]
pub struct OutlierSummary {
pub column: String,
pub q1: f64,
pub q3: f64,
pub iqr: f64,
pub lower_fence: f64,
pub upper_fence: f64,
pub outlier_count: usize,}

#[derive(Debug)]
pub struct QualityReport {
pub duplicate_row_count: usize,
pub findings: Vec<QualityFinding>,
pub outliers: Vec<OutlierSummary>,}

pub fn assess_quality(dataset: &RawDataset, profile: &DatasetProfile) -> QualityReport {
let mut findings = Vec::new();
let mut outliers = Vec::new();

// 1. Exact duplicate rows
let duplicate_row_count = count_duplicate_rows(dataset);
if duplicate_row_count > 0 {
let severity = if duplicate_row_count as f64 / dataset.rows.len().max(1) as f64 > 0.05 {Severity::Critical} 
else {Severity::Warning};
findings.push(QualityFinding {
check: "Duplicate Records".to_string(),
column: None,
severity,
message: format!("Found {} completely duplicated row(s).", duplicate_row_count),
affected_count: duplicate_row_count,});}

// 2. Column-level checks
for (col_idx, col) in profile.columns.iter().enumerate() {
// Missing values
if col.missing_pct >= 30.0 {
findings.push(QualityFinding {
check: "High Missingness".to_string(),
column: Some(col.name.clone()),
severity: Severity::Critical,
message: format!("{:.1}% of values are missing.", col.missing_pct),
affected_count: col.missing_count,});} 
else if col.missing_pct >= 5.0 {
findings.push(QualityFinding {
check: "Moderate Missingness".to_string(),
column: Some(col.name.clone()),
severity: Severity::Warning,
message: format!("{:.1}% of values are missing.", col.missing_pct),
affected_count: col.missing_count,
});}

// Mixed data types
if col.inferred_type == InferredType::Mixed {
findings.push(QualityFinding {
check: "Mixed Data Types".to_string(),
column: Some(col.name.clone()),
severity: Severity::Warning,
message: "Column contains a mix of numeric and text values.".to_string(),
affected_count: col.total_count - col.missing_count,
});}

// Constant or empty columns
if col.inferred_type == InferredType::Empty {
findings.push(QualityFinding {
check: "Empty Column".to_string(),
column: Some(col.name.clone()),
severity: Severity::Critical,
message: "Column contains only missing values.".to_string(),
affected_count: col.missing_count,
});} 
else if col.unique_count == 1 {
findings.push(QualityFinding {
check: "Constant Column".to_string(),
column: Some(col.name.clone()),
severity: Severity::Info,
message: "Column has only 1 unique non-missing value.".to_string(),
affected_count: col.total_count - col.missing_count,});}

// 3. IQR outlier detection on numeric columns
if matches!(col.inferred_type, InferredType::Integer | InferredType::Float) {
let mut vals: Vec<f64> = dataset.rows.iter().filter_map(|row| {
let cell = row[col_idx].trim();
if is_missing(cell) {None} 
else {cell.parse::<f64>().ok()}}).collect();

if let Some(summary) = detect_iqr_outliers(&col.name, &mut vals) {
if summary.outlier_count > 0 {
findings.push(QualityFinding {
check: "Numerical Outlier (IQR)".to_string(),
column: Some(col.name.clone()),
severity: Severity::Info,
message: format!(
"{} value(s) fall outside [{:.2}, {:.2}] (Q1={:.2}, Q3={:.2}, IQR={:.2}). Anomaly only—verify before removing.",
summary.outlier_count,
summary.lower_fence,
summary.upper_fence,
summary.q1,
summary.q3,
summary.iqr),
affected_count: summary.outlier_count,});
outliers.push(summary);}}}}

QualityReport {duplicate_row_count,findings,outliers,}}

fn count_duplicate_rows(dataset: &RawDataset) -> usize {
let mut seen: HashSet<&[String]> = HashSet::new();
let mut duplicates = 0usize;

for row in &dataset.rows {
if !seen.insert(row.as_slice()) {duplicates += 1;}}

duplicates}

fn detect_iqr_outliers(column: &str, values: &mut [f64]) -> Option<OutlierSummary> {
if values.len() < 4 {return None;} // Too few points for meaningful quartiles


values.sort_by(|a, b| a.total_cmp(b));
let q1 = percentile(values, 25.0);
let q3 = percentile(values, 75.0);
let iqr = q3 - q1;
if iqr == 0.0 {return None;} // Constant / near-constant numeric distribution


let lower_fence = q1 - 1.5 * iqr;
let upper_fence = q3 + 1.5 * iqr;
let outlier_count = values.iter().filter(|&&v| v < lower_fence || v > upper_fence).count();

Some(OutlierSummary {column: column.to_string(), q1, q3, iqr, lower_fence, upper_fence, outlier_count,})}

/// Linear interpolation percentile on a pre-sorted slice.
fn percentile(sorted: &[f64], pct: f64) -> f64 {
let n = sorted.len();
let rank = (pct / 100.0) * (n - 1) as f64;
let lower = rank.floor() as usize;
let upper = rank.ceil() as usize;
let weight = rank - lower as f64;

sorted[lower] * (1.0 - weight) + sorted[upper] * weight}