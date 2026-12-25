use std::collections::{HashMap, HashSet};
use std::error::Error;
use std::fs;

fn main() -> Result<(), Box<dyn Error>>{
let path = "datasets/NBA-Data-2010-2024-main/play_off_totals_2010_2024.csv";
let contents = fs::read_to_string(path)?;

let lines: Vec<&str> = contents.lines().collect();
if lines.is_empty() {
println!("Dataset is empty.");
return Ok(());}

let header = lines[0];
let data_rows = &lines[1..];

println!("Header = {}", header);
println!("Total data rows = {}", data_rows.len());

let mut seen_rows: HashSet<&str> = HashSet::new();
let mut duplicate_count = 0;

let mut city_counts: HashMap<&str, usize> = HashMap::new();

for row in data_rows {
if !seen_rows.insert(row) {duplicate_count += 1;}

let fields: Vec<&str> = row.split(',').collect();
if let Some(city) = fields.get(3) {*city_counts.entry(city).or_insert(0) += 1;}}

println!("Unique rows = {}", seen_rows.len());
println!("Duplicate rows = {}", duplicate_count);
println!("City frequencies = {:?}", city_counts);
Ok(())
}