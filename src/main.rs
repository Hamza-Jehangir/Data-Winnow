use data_winnow::comparison;
use data_winnow::data_quality;
use data_winnow::ingestion;
use data_winnow::profiling;
use std::error::Error;
use data_winnow::ml_readiness;

fn main() -> Result<(), Box<dyn Error>> {
let old_path = "datasets/NBA-Data-2010-2024-main/regular_season_totals_2010_2024.csv";
let new_path = "datasets/NBA-Data-2010-2024-main/play_off_totals_2010_2024.csv";

let old_dataset = ingestion::load_csv(old_path)?;
let new_dataset = ingestion::load_csv(new_path)?;

let old_profile = profiling::profile_dataset(&old_dataset);
let new_profile = profiling::profile_dataset(&new_dataset);

let new_quality = data_quality::assess_quality(&new_dataset, &new_profile);
let diff = comparison::compare_datasets(&old_profile, &new_profile);

println!("*~*~*~ Data-Winnow Version Comparison ~*~*~*");
println!("Baseline (v1): {}", diff.old_path);
println!("Updated  (v2): {}", diff.new_path);
println!("Row delta: {:+} | Column delta: {:+}",diff.row_delta, diff.column_delta);

println!("\nSchema Drift -->");
println!("  Added columns =   {:?}", diff.added_columns);
println!("  Removed columns = {:?}", diff.removed_columns);
if diff.type_changes.is_empty() {println!("  Type changes =    None");} 
else {for tc in &diff.type_changes {
println!("  Type change =     {} ({:?} -> {:?})",tc.column, tc.old_type, tc.new_type);}}

println!("\nMissingness Shifts (>= 0.5%):");
if diff.missingness_shifts.is_empty() {println!("  None");} 
else {
for ms in &diff.missingness_shifts {
println!("  {:20} | {:.1}% -> {:.1}% ({:+.1}%)", ms.column, ms.old_missing_pct, ms.new_missing_pct, ms.delta_pct);}
}

println!("\nTop Numeric Mean Shifts (by |delta|):");
let mut sorted_shifts = diff.numeric_shifts.clone();
sorted_shifts.sort_by(|a, b| b.mean_delta.abs().total_cmp(&a.mean_delta.abs()));
for ns in sorted_shifts.iter().take(10) {
println!("  {:20} | mean: {:>8.2} -> {:>8.2} ({:+7.2}) | std: {:>6.2} -> {:>6.2}",ns.column, ns.old_mean, ns.new_mean, ns.mean_delta, ns.old_std_dev, ns.new_std_dev);}

println!("\nQuality Report for v2: {} duplicate rows, {} findings",new_quality.duplicate_row_count,new_quality.findings.len());

let ml_report = ml_readiness::assess_ml_readiness(&new_profile, Some("WL"));

println!("\n*~*~*~ ML Readiness Report (Target: WL) ~*~*~*");
println!("Total ML findings: {}", ml_report.findings.len());
for finding in &ml_report.findings {println!("  [{:?}] {:24} | {:<18} | {}",finding.severity, finding.check, finding.column, finding.message);}
Ok(())}