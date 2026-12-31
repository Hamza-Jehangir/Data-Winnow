use csv::ReaderBuilder;
use std::error::Error;
use std::fmt;
use std::fs::File;

#[derive(Debug)]
pub enum IngestionError {
EmptyFile(String),
MissingHeaders(String),}

impl fmt::Display for IngestionError {
fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
match self {
IngestionError::EmptyFile(path) => write!(f, "Dataset file is empty: {}", path),
IngestionError::MissingHeaders(path) => {
write!(f, "Dataset file is missing header row: {}", path)}}}}

impl Error for IngestionError {}

#[derive(Debug, Clone, PartialEq)]
pub enum InferredType {Integer,Float,Text,Empty,Mixed,}

/// Checks common missing-value tokens (case-insensitive).
pub fn is_missing(value: &str) -> bool {
let trimmed = value.trim().to_lowercase();
matches!(trimmed.as_str(), "" | "na" | "n/a" | "null" | "none" | "nan" | "-")}

/// Infers a basic type for a single column by inspecting non-missing cells.
pub fn infer_column_type(dataset: &RawDataset, col_idx: usize) -> InferredType {
let mut has_int = false;
let mut has_float = false;
let mut has_text = false;

for row in &dataset.rows {
let cell = row[col_idx].trim();
if is_missing(cell) {continue;}

if cell.parse::<i64>().is_ok() {has_int = true;} 
else if cell.parse::<f64>().is_ok() {has_float = true;} 
else {has_text = true;}}

match (has_int, has_float, has_text) {
(false, false, false) => InferredType::Empty,
(true, false, false) => InferredType::Integer,
(false, true, false) | (true, true, false) => InferredType::Float, // ints widen cleanly to float
(false, false, true) => InferredType::Text,_ => InferredType::Mixed,}}

pub struct RawDataset {
pub path: String,
pub headers: Vec<String>,
pub rows: Vec<Vec<String>>,
pub malformed_row_count: usize,}

pub fn load_csv(path: &str) -> Result<RawDataset, Box<dyn Error>> {
let file = File::open(path)?;
let mut reader = ReaderBuilder::new().has_headers(true).flexible(true) // Don't crash immediately on ragged/inconsistent rows
.from_reader(file);

let header_record = reader.headers()?;
if header_record.is_empty() {return Err(Box::new(IngestionError::EmptyFile(path.to_string())));}

let headers: Vec<String> = header_record.iter().map(|h| h.trim().to_string()).collect();

// Check if all header names are blank (e.g., a row of just commas)
if headers.iter().all(|h| h.is_empty()) {return Err(Box::new(IngestionError::MissingHeaders(path.to_string())));}

let expected_cols = headers.len();
let mut rows: Vec<Vec<String>> = Vec::new();
let mut malformed_row_count = 0;

for result in reader.records() {
match result {
Ok(record) => {
if record.len() != expected_cols {
malformed_row_count += 1;
continue;} // Skip ragged row for now while recording the issue

let row: Vec<String> = record.iter().map(|cell| cell.to_string()).collect();
rows.push(row);}
Err(_) => {malformed_row_count += 1;}}}

Ok(RawDataset {path: path.to_string(), headers, rows, malformed_row_count,})}