use csv::ReaderBuilder;
use std::error::Error;
use std::fs::File;

pub struct RawDataset {
pub headers: Vec<String>,
pub rows: Vec<Vec<String>>,}

pub fn load_csv(path: &str) -> Result<RawDataset, Box<dyn Error>> {
let file = File::open(path)?;
let mut reader = ReaderBuilder::new().has_headers(true).from_reader(file);

let headers: Vec<String> = reader.headers()?.iter().map(|h| h.to_string()).collect();

let mut rows: Vec<Vec<String>> = Vec::new();
for result in reader.records(){
let record = result?;
let row: Vec<String> = record.iter().map(|cell| cell.to_string()).collect();
rows.push(row);}

Ok(RawDataset {headers, rows})}