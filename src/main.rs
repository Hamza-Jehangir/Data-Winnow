use data_winnow::ingestion;
use std::error::Error;

fn main() -> Result<(), Box<dyn Error>> {
let path = "datasets/NBA-Data-2010-2024-main/play_off_totals_2010_2024.csv";
let dataset = ingestion::load_csv(path)?;

println!("Loaded = {}", path);
println!("Columns ({}) = {:?}", dataset.headers.len(), dataset.headers);
println!("Total rows = {}", dataset.rows.len());
println!("Loaded = {}", dataset.path);
println!("Columns = {}", dataset.headers.len());
println!("Valid rows = {}", dataset.rows.len());
println!("Malformed/skipped rows = {}", dataset.malformed_row_count);
println!("\nColumn Type Inference => \n");
for (i, header) in dataset.headers.iter().enumerate() {
let col_type = ingestion::infer_column_type(&dataset, i);
let missing_count = dataset.rows.iter().filter(|row| ingestion::is_missing(&row[i])).count();

println!("  {:20} | {:<8?}    | Missing: {}",header, col_type, missing_count);}
// Preview the first 3 rows
println!("\nSample rows = ");
for row in dataset.rows.iter().take(3) {println!("  {:?}", row);}

Ok(())}