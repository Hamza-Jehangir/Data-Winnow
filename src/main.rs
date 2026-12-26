mod ingestion;

use std::error::Error;

fn main() -> Result<(), Box<dyn Error>> {
    let path = "datasets/NBA-Data-2010-2024-main/play_off_totals_2010_2024.csv";

    let dataset = ingestion::load_csv(path)?;

    println!("Loaded: {}", path);
    println!("Columns ({}): {:?}", dataset.headers.len(), dataset.headers);
    println!("Total rows: {}", dataset.rows.len());

    // Preview the first 3 rows
    println!("\nSample rows:");
    for row in dataset.rows.iter().take(3) {
        println!("  {:?}", row);
    }

    Ok(())
}