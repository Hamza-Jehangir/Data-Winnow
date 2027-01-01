use data_winnow::data_quality;
use data_winnow::ingestion;
use data_winnow::profiling;
use std::error::Error;

fn main() -> Result<(), Box<dyn Error>> {
let path = "datasets/NBA-Data-2010-2024-main/play_off_totals_2010_2024.csv";

let dataset = ingestion::load_csv(path)?;
let profile = profiling::profile_dataset(&dataset);
let quality = data_quality::assess_quality(&dataset, &profile);

println!("*~*~*~ Data-Winnow Dataset Profile ~*~*~*");
println!("File = {}", profile.path);
println!("Rows = {} | Columns = {} | Malformed/Skipped = {}", profile.row_count, profile.column_count, profile.malformed_row_count);

println!("\n*~*~*~ Data Quality Report ~*~*~*");
println!("Duplicate rows: {}", quality.duplicate_row_count);
println!("Total findings: {}", quality.findings.len());

for finding in &quality.findings {
let target = finding.column.as_deref().unwrap_or("DATASET");
println!("  [{:?}] {:24} | {:<18} | {}", finding.severity, finding.check, target, finding.message);}

Ok(())}