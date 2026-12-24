fn main() {
let file_path = String::from("datasets/sample.csv");
let dataset_name: &str = "sample_dataset";

inspect_header(&file_path, dataset_name);
println!("Still own file path: {}", file_path);

let mut column_name = String::from("  User_ID  ");
clean_column_name(&mut column_name);
println!("Cleaned column name: '{}'", column_name);

let raw_label = String::from("income");
let moved_label = raw_label;
println!("Moved label: {}", moved_label);
}

fn inspect_header(file_path: &str, dataset_name: &str) {println!("Inspecting '{}' at path '{}'", dataset_name, file_path);}

fn clean_column_name(column_name: &mut String) {
let trimmed = column_name.trim().to_lowercase();
column_name.clear();
column_name.push_str(&trimmed);
}