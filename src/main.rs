use data_winnow::ingestion;
use data_winnow::profiling;
use std::error::Error;

fn main() -> Result<(), Box<dyn Error>> {
let path = "datasets/NBA-Data-2010-2024-main/play_off_totals_2010_2024.csv";
let dataset = ingestion::load_csv(path)?;
let profile = profiling::profile_dataset(&dataset);

println!("*~*~*~ Data-Winnow Dataset Profile ~*~*~*");
println!("File = {}", profile.path);
println!("Rows = {} | Columns = {} | Malformed/Skipped = {}",
profile.row_count, profile.column_count, profile.malformed_row_count);

println!("\nColumn Profiles:");
for col in &profile.columns {
print!("  {:20} | {:<7?} | Missing: {:>4} ({:>5.1}%) | Unique: {:>4}", col.name, col.inferred_type, col.missing_count, col.missing_pct, col.unique_count);

if let Some(stats) = &col.numeric_stats {
println!(" | min={:.2}, max={:.2}, mean={:.2}, med={:.2}, std={:.2}", stats.min, stats.max, stats.mean, stats.median, stats.std_dev);} 
else {
let top: Vec<String> = col.top_frequencies.iter().take(3).map(|(val, cnt)| format!("{} ({})", val, cnt)).collect();
println!(" | top: {}", top.join(", "));}}

Ok(())}