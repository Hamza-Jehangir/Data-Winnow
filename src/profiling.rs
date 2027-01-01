use crate::ingestion::{infer_column_type, is_missing, InferredType, RawDataset};
use std::collections::{HashMap, HashSet};

#[derive(Debug)]
pub struct NumericStats {
pub min: f64,
pub max: f64,
pub mean: f64,
pub median: f64,
pub std_dev: f64,}

#[derive(Debug)]
pub struct ColumnProfile {
pub name: String,
pub inferred_type: InferredType,
pub total_count: usize,
pub missing_count: usize,
pub missing_pct: f64,
pub unique_count: usize,
pub numeric_stats: Option<NumericStats>,
pub top_frequencies: Vec<(String, usize)>,}

#[derive(Debug)]
pub struct DatasetProfile {
pub path: String,
pub row_count: usize,
pub column_count: usize,
pub malformed_row_count: usize,
pub columns: Vec<ColumnProfile>,}

pub fn profile_dataset(dataset: &RawDataset) -> DatasetProfile {
let row_count = dataset.rows.len();
let mut columns = Vec::with_capacity(dataset.headers.len());

for (col_idx, name) in dataset.headers.iter().enumerate() {
let inferred_type = infer_column_type(dataset, col_idx);
let mut missing_count = 0usize;
let mut unique_values: HashSet<String> = HashSet::new();
let mut numeric_values: Vec<f64> = Vec::new();
let mut frequencies: HashMap<String, usize> = HashMap::new();

for row in &dataset.rows {
let cell = row[col_idx].trim();
if is_missing(cell) {
missing_count += 1;
continue;}

unique_values.insert(cell.to_string());
*frequencies.entry(cell.to_string()).or_insert(0) += 1;

if matches!(inferred_type, InferredType::Integer | InferredType::Float) {
if let Ok(val) = cell.parse::<f64>() {numeric_values.push(val);}}}

let missing_pct = if row_count > 0 {(missing_count as f64 / row_count as f64) * 100.0}
else {0.0};

let numeric_stats = if !numeric_values.is_empty() {Some(compute_numeric_stats(&mut numeric_values))} 
else {None};

// Keep top 5 most frequent values for readable output
let mut top_frequencies: Vec<(String, usize)> = frequencies.into_iter().collect();
top_frequencies.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
top_frequencies.truncate(5);

columns.push(ColumnProfile {
name: name.clone(),
inferred_type,
total_count: row_count,
missing_count,
missing_pct,
unique_count: unique_values.len(),
numeric_stats,
top_frequencies,});}

DatasetProfile {path: dataset.path.clone(), row_count, column_count: dataset.headers.len(), malformed_row_count: dataset.malformed_row_count, columns,}}

fn compute_numeric_stats(values: &mut [f64]) -> NumericStats {
values.sort_by(|a, b| a.total_cmp(b));
let n = values.len();
let min = values[0];
let max = values[n - 1];

let sum: f64 = values.iter().sum();
let mean = sum / n as f64;

let median = if n % 2 == 1 {values[n / 2]} 
else {(values[n / 2 - 1] + values[n / 2]) / 2.0};

// Sample variance (n - 1) when n > 1, otherwise 0.0
let std_dev = if n > 1 {
let variance = values.iter().map(|v| (v - mean).powi(2)).sum::<f64>() / (n - 1) as f64;
variance.sqrt()} 
else {0.0};

NumericStats {min, max, mean, median, std_dev,}}