use crate::data_quality::Severity;
use crate::ingestion::InferredType;
use crate::profiling::DatasetProfile;

#[derive(Debug, Clone)]
pub struct MlFinding {
pub check: String,
pub column: String,
pub severity: Severity,
pub message: String,}

#[derive(Debug)]
pub struct MlReadinessReport {
pub target_column: Option<String>,
pub findings: Vec<MlFinding>,}

/// Evaluates whether a profiled dataset is ready for ML modeling.
pub fn assess_ml_readiness(profile: &DatasetProfile, target_column: Option<&str>,) -> MlReadinessReport {
let mut findings = Vec::new();
let row_count = profile.row_count.max(1) as f64;

for col in &profile.columns {
let lower_name = col.name.to_lowercase();
let is_target = target_column.map(|t| t == col.name).unwrap_or(false);
let non_missing = col.total_count.saturating_sub(col.missing_count);
let unique_ratio = if non_missing > 0 {col.unique_count as f64 / non_missing as f64} 
else {0.0};

// 1. Constant / near-constant feature
if col.unique_count <= 1 && col.inferred_type != InferredType::Empty {
findings.push(MlFinding {
check: "Constant Feature".to_string(),
column: col.name.clone(),
severity: Severity::Warning,
message: "Feature has <= 1 unique value; adds no predictive signal.".to_string(),});
continue;}

// 2. Potential ID column (skip if explicitly chosen as target)
if !is_target {let looks_like_id_name = lower_name == "id" || lower_name.ends_with("_id") || lower_name.ends_with("id") && col.inferred_type == InferredType::Integer;

if looks_like_id_name || (unique_ratio >= 0.95 && non_missing >= 20) {
findings.push(MlFinding {
check: "Potential ID Column".to_string(),
column: col.name.clone(),
severity: Severity::Warning,
message: format!("Unique ratio is {:.1}% (name: '{}'). Avoid using identifiers as raw ML features.", unique_ratio * 100.0, col.name),});}
}

// 3. High-cardinality categorical feature
if col.inferred_type == InferredType::Text && !is_target {
if col.unique_count >= 50 || (unique_ratio >= 0.5 && col.unique_count >= 15) {
findings.push(MlFinding {
check: "High Cardinality".to_string(),
column: col.name.clone(),
severity: Severity::Info,
message: format!("Text column has {} unique values ({:.1}% of non-missing). Consider grouping, hashing, or dropping before one-hot encoding.", col.unique_count, unique_ratio * 100.0),});
}}

// 4. Soft target-leakage / post-outcome naming hint
if !is_target {let leakage_hint = lower_name.contains("rank")|| lower_name.contains("plus_minus") || lower_name.contains("target") || lower_name.contains("label");
if leakage_hint {
findings.push(MlFinding {
check: "Leakage / Derived Hint".to_string(),
column: col.name.clone(),
severity: Severity::Info,
message: "Column name suggests a derived, post-game, or rank feature. Verify availability at prediction time.".to_string(),});
}}

// 5. Target class imbalance check (based on top_frequencies)
if is_target {
if let Some((top_val, top_count)) = col.top_frequencies.first() {
let share = *top_count as f64 / row_count;
if share >= 0.90 {
findings.push(MlFinding {
check: "Class Imbalance".to_string(),
column: col.name.clone(),
severity: Severity::Critical,
message: format!(
"Majority class '{}' represents {:.1}% of rows. Consider resampling or class weights.",
top_val,
share * 100.0),});
} 
else if share >= 0.75 {
findings.push(MlFinding {
check: "Class Imbalance".to_string(),
column: col.name.clone(),
severity: Severity::Warning,
message: format!(
"Majority class '{}' represents {:.1}% of rows.",
top_val,
share * 100.0),});
} 
else {
findings.push(MlFinding {
check: "Target Balance OK".to_string(),
column: col.name.clone(),
severity: Severity::Info,
message: format!(
"Top class '{}' represents {:.1}% of rows (reasonably balanced).",
top_val,
share * 100.0),});
}}}}

MlReadinessReport {target_column: target_column.map(|s| s.to_string()), findings,}}