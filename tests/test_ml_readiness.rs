use data_winnow::data_quality::Severity;
use data_winnow::ingestion::load_csv;
use data_winnow::ml_readiness::assess_ml_readiness;
use data_winnow::profiling::profile_dataset;
use std::fs;
use std::path::PathBuf;

fn write_temp_csv(filename: &str, content: &str) -> PathBuf {
let path = std::env::temp_dir().join(format!("data_winnow_ml_{}", filename));
fs::write(&path, content).expect("failed to write temp csv");
path}

#[test]
fn flags_id_constant_leakage_and_imbalanced_target() {
let csv = "\
user_id,const_feat,score_rank,target
1,X,1,no
2,X,2,no
3,X,3,no
4,X,4,no
5,X,5,no
6,X,6,no
7,X,7,no
8,X,8,no
9,X,9,no
10,X,10,yes
";
let path = write_temp_csv("ml.csv", csv);
let dataset = load_csv(path.to_str().unwrap()).expect("should load csv");
let _ = fs::remove_file(&path);

let profile = profile_dataset(&dataset);
let report = assess_ml_readiness(&profile, Some("target"));

assert!(report.findings.iter().any(|f| f.check == "Potential ID Column" && f.column == "user_id"));
assert!(report.findings.iter().any(|f| f.check == "Constant Feature" && f.column == "const_feat"));
assert!(report.findings.iter().any(|f| f.check == "Leakage / Derived Hint" && f.column == "score_rank"));
assert!(report.findings.iter().any(|f| {f.check == "Class Imbalance" && f.column == "target" && f.severity == Severity::Critical
}));
}