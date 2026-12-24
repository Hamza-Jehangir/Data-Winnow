# Data-Winnow
## Project Specification & Development Roadmap

**Author:** Hamza Faheem Jehangir  
**Primary Language:** Rust  
**Domain:** Data Science, Data Engineering, Data Quality Assessment, Machine Learning Readiness

**Tagline:** Know what your data is up to.

---

# 1. Initial Concept

Data-Winnow is an intelligent dataset auditing and readiness engine built primarily with Rust.

Its purpose is to help users understand, evaluate, and improve the quality of their datasets before using them for data analysis, visualization, reporting, or machine learning.

Raw datasets frequently contain missing values, duplicate records, inconsistent data types, unusual distributions, outliers, and other quality issues that can negatively affect downstream analysis and machine learning models.

Data-Winnow aims to identify these problems, explain their potential implications, and provide actionable recommendations for improving dataset quality.

Rather than functioning as a simple CSV cleaner, Data-Winnow should evolve into a comprehensive dataset auditing and readiness assessment tool.

Its distinguishing feature will be **dataset version comparison**, allowing users to understand how datasets change over time and identify newly introduced data-quality problems.

The long-term objective is to create a lightweight, efficient, modular, and extensible data-quality assessment system implemented in Rust.

# 2. Core Objectives

The main objectives are:

- Develop a dataset auditing engine using Rust.
- Understand and implement data profiling techniques.
- Detect missing values, duplicates, outliers, and inconsistencies.
- Analyze statistical properties and distributions.
- Compare different versions of datasets.
- Identify changes in schemas and data distributions.
- Assess whether datasets are suitable for machine learning workflows.
- Generate explainable data-quality recommendations.
- Produce structured audit reports.
- Maintain an extensible architecture for future integrations.

# 3. Proposed Implementation

Data-Winnow should initially follow a modular data-processing pipeline.

## 3.1 Dataset Ingestion

Allow users to load datasets from local files.

Initial supported formats:

- CSV
- JSON (consider after CSV support is stable)

The ingestion module should:

- Read dataset files.
- Identify column names.
- Determine or infer data types.
- Handle malformed records.
- Detect empty files and invalid input.
- Preserve the original dataset.
- Provide useful error messages.

The initial implementation should prioritize CSV because it is a common format in data analysis and machine learning workflows.

## 3.2 Dataset Profiling

Analyze the overall structure and statistical properties of the dataset.

Potential profiling operations:

- Number of rows and columns.
- Column names.
- Inferred data types.
- Missing-value counts and percentages.
- Unique-value counts.
- Duplicate records.
- Minimum and maximum values.
- Mean, median and standard deviation for numerical columns.
- Frequency distributions for categorical columns.
- Cardinality analysis.

The profiling engine should provide both dataset-level and column-level statistics.

## 3.3 Data Quality Assessment

Identify potential quality problems.

Initial checks:

**Missing Values**
- Detect missing values.
- Calculate missing-value percentages.
- Identify columns with substantial missingness.
- Detect inconsistent representations of missing data where possible.

**Duplicate Records**
- Identify completely duplicated rows.
- Report duplicate counts and percentages.
- Consider duplicate detection based on selected columns in a later version.

**Outliers**
- Detect unusual numerical observations.
- Explore statistical approaches such as the Interquartile Range (IQR).
- Consider Z-score-based detection.
- Report affected columns and observations.
- Explain why observations were flagged.

**Data Type Inconsistencies**
- Identify columns containing unexpected values.
- Detect values that do not conform to inferred data types.
- Identify inconsistent date, numerical, or categorical representations.

**Distribution Analysis**
- Identify unusual numerical distributions.
- Detect highly imbalanced categorical distributions.
- Identify constant or near-constant columns.
- Detect unexpected changes in category frequencies.

The system should distinguish between a detected anomaly and a confirmed error. An unusual value is not necessarily incorrect.

## 3.4 Dataset Version Comparison

This should be one of Data-Winnow's signature capabilities.

Allow users to provide two versions of a dataset and examine the differences.

For example:

- `dataset_v1.csv`
- `dataset_v2.csv`

The comparison engine should investigate:

**Schema Changes**
- Added columns.
- Removed columns.
- Renamed columns where identifiable.
- Changed or inferred data types.

**Structural Changes**
- Changes in row and column counts.
- Changes in unique-value counts.
- Changes in missing-value counts.
- Changes in duplicate records.

**Distribution Changes**
- Changes in numerical statistics.
- Changes in categorical frequencies.
- Changes in missing-value percentages.
- Potential shifts in numerical distributions.

**Change Reporting**
- Summarize detected changes.
- Identify potentially problematic changes.
- Highlight improvements and deteriorations.
- Generate a structured comparison report.

Future experimentation may include statistical distribution-shift methods such as the Population Stability Index (PSI), Kolmogorov-Smirnov tests, or other suitable techniques.

Dataset comparison must account for differences in schemas and data types rather than assuming both versions are identical.

## 3.5 Machine Learning Readiness Assessment

Evaluate whether a dataset appears suitable for downstream machine learning workflows.

Potential checks:

- Missing-value proportions.
- Duplicate records.
- Class imbalance.
- High-cardinality categorical columns.
- Constant and near-constant features.
- Potential identifier columns.
- Potential target leakage indicators.
- Suspiciously duplicated records across train/test splits, when split information is available.
- Inconsistent feature types.
- Potentially unsuitable target distributions.

The system should explain why a particular condition might affect machine learning.

Important: These checks are diagnostic indicators, not proof that a dataset is or is not suitable for machine learning.

## 3.6 Explainable Recommendations

Provide actionable recommendations based on detected issues.

Examples:

- Consider imputing missing numerical values.
- Investigate duplicate records.
- Review extreme numerical observations.
- Consider encoding high-cardinality categorical features.
- Investigate class imbalance.
- Review potentially constant features.
- Examine possible target leakage.

Recommendations should include:

- The detected issue.
- The affected column or dataset component.
- Why it matters.
- A suggested corrective action.
- The potential implications of applying that action.

The original dataset must remain unchanged unless the user explicitly requests a transformation.

## 3.7 Audit Reporting

Generate readable and structured reports.

Potential output formats:

- JSON
- HTML
- Terminal summaries

Reports should contain:

- Dataset overview.
- Column-level statistics.
- Detected quality issues.
- Severity or priority indicators.
- Dataset comparison results.
- ML readiness findings.
- Suggested improvements.

The reporting system should be modular so additional output formats can be introduced later.

# 4. Core Features

## Initial MVP

The first usable version should focus on:

1. Load CSV datasets.
2. Identify rows, columns and column names.
3. Infer basic data types.
4. Calculate missing-value statistics.
5. Detect duplicate records.
6. Calculate numerical descriptive statistics.
7. Identify basic outliers using IQR.
8. Generate a readable terminal audit report.
9. Compare two dataset versions at a basic structural level.

The MVP should prioritize correctness, understandable output and reliable error handling.

## Future Features

Once the MVP is stable, consider:

- JSON dataset ingestion.
- Advanced statistical profiling.
- More sophisticated anomaly detection.
- Distribution-shift detection.
- Configurable data-quality rules.
- Machine learning readiness scoring.
- Explainable cleaning recommendations.
- HTML and JSON audit reports.
- Dataset lineage and audit history.
- Model-ready dataset transformations with user approval.
- Command-line configuration.
- HTTP API.
- PostgreSQL-backed audit history.
- Docker deployment.
- n8n integration.

These are proposed extensions, not mandatory requirements for the first release.

# 5. Testing and Evaluation

Testing should cover individual modules, integration workflows and data-quality detection.

## 5.1 Unit Tests

### Dataset Ingestion
- Load a valid CSV file.
- Handle an empty file.
- Handle missing headers.
- Handle malformed records.
- Handle inconsistent row lengths.
- Handle quoted values and embedded delimiters.
- Handle special characters and Unicode.
- Handle invalid file paths.
- Handle large files without unnecessary memory usage.

### Data Profiling
- Count rows and columns correctly.
- Identify column names.
- Infer numerical and categorical types.
- Calculate missing-value counts.
- Calculate missing-value percentages.
- Calculate unique-value counts.
- Calculate mean, median and standard deviation correctly.
- Handle columns containing only missing values.
- Handle constant columns.
- Handle empty datasets.

### Duplicate Detection
- Identify completely duplicated rows.
- Count duplicates accurately.
- Avoid incorrectly identifying unique rows as duplicates.
- Handle empty datasets.
- Handle datasets containing repeated values in individual columns but unique complete rows.

### Outlier Detection
- Verify IQR calculations.
- Identify known outliers in controlled datasets.
- Avoid flagging ordinary values unnecessarily.
- Handle constant numerical columns.
- Handle small datasets.
- Handle missing numerical values.
- Handle skewed distributions appropriately.

### Data Type Analysis
- Identify consistent numerical columns.
- Detect mixed-type columns.
- Handle date-like values.
- Identify unexpected categorical values.
- Handle empty and null-like values.

### Dataset Comparison
- Compare identical datasets.
- Detect added rows.
- Detect removed rows.
- Detect added columns.
- Detect removed columns.
- Detect type changes.
- Identify changes in missing-value percentages.
- Identify changes in numerical statistics.
- Identify changes in categorical distributions.
- Handle different column ordering.
- Handle incompatible schemas.

### ML Readiness
- Identify constant features.
- Identify high-cardinality categorical columns.
- Detect missing-value problems.
- Calculate class distributions when a target column is supplied.
- Identify potential class imbalance.
- Flag potential identifier columns.
- Flag possible leakage indicators with appropriate uncertainty.

### Recommendations
- Ensure recommendations correspond to detected issues.
- Verify that affected columns are correctly identified.
- Avoid suggesting unnecessary transformations.
- Ensure the original dataset remains unchanged.
- Handle datasets with multiple simultaneous issues.

## 5.2 Integration Tests

- Load a CSV and generate a complete audit report.
- Load a dataset containing missing values and verify detection.
- Load a dataset containing duplicates and verify detection.
- Load a dataset containing numerical outliers and verify detection.
- Compare two dataset versions and generate a comparison report.
- Run an ML readiness assessment on a sample dataset.
- Verify that multiple audit modules work together.
- Export reports in supported formats.
- Verify that invalid datasets produce meaningful errors.

## 5.3 Performance Tests

Measure:

- Dataset ingestion time.
- Profiling time.
- Duplicate detection time.
- Outlier detection time.
- Dataset comparison time.
- Memory consumption.
- Report generation time.

Use datasets of different sizes to identify performance bottlenecks.

Do not claim that Rust makes Data-Winnow faster than Python or Pandas without conducting reproducible benchmarks.

## 5.4 Evaluation Principles

Use controlled datasets with known quality problems to verify detection accuracy.

Include both clean and problematic datasets.

Evaluate:

- Correct detection.
- False-positive rates.
- False-negative rates.
- Processing time.
- Memory consumption.
- Reliability of reports.
- Accuracy of statistical calculations.

# 6. Proposed Technology Stack

| Component | Technology |
|---|---|
| Primary language | Rust |
| Build system | Cargo |
| CSV ingestion | csv |
| Serialization | Serde |
| CLI | Clap |
| Statistical calculations | Custom Rust implementation / statrs |
| Data structures | Vec, HashMap, HashSet |
| DataFrame operations | Polars (optional, later) |
| Testing | Rust built-in test framework |
| Version control | Git and GitHub |

Potential future technologies:

| Component | Technology |
|---|---|
| JSON handling | serde_json |
| HTTP API | Axum |
| Database | PostgreSQL |
| Database access | SQLx |
| Containerization | Docker |
| Workflow automation | n8n |
| Reporting | HTML and JSON |

## Technology Guidelines

- Begin with Rust's standard library and a small number of dependencies.
- Use the `csv` crate for initial CSV ingestion.
- Use Serde where structured serialization is required.
- Implement core profiling and statistical operations to understand their behavior.
- Consider Polars when more advanced or efficient DataFrame operations become necessary.
- Avoid introducing Axum, PostgreSQL or Docker before the core auditing engine is functional.
- Keep dependencies justified by actual requirements.

# 7. Development Roadmap

## Phase 1 — Rust Fundamentals

Learn the Rust concepts required for the project.

Topics:
- Cargo and project structure.
- Ownership and borrowing.
- References.
- Strings and vectors.
- HashMaps and HashSets.
- File handling.
- Error handling.
- Modules and code organization.

**Deliverable:** A Rust program capable of reading a CSV file and accessing its records.

## Phase 2 — Dataset Ingestion

Develop the initial ingestion module.

Tasks:
- Read CSV files.
- Extract headers.
- Access individual records.
- Handle missing and malformed values.
- Handle invalid files.
- Establish a consistent internal representation.

**Deliverable:** A reliable CSV ingestion pipeline.

## Phase 3 — Dataset Profiling

Implement the basic profiling engine.

Tasks:
- Calculate row and column counts.
- Identify column names.
- Infer basic data types.
- Calculate missing-value statistics.
- Calculate unique-value counts.
- Calculate descriptive numerical statistics.
- Analyze categorical distributions.

**Deliverable:** A functional dataset profiling engine.

## Phase 4 — Data Quality Detection

Implement the initial auditing capabilities.

Tasks:
- Detect duplicate records.
- Detect numerical outliers.
- Identify inconsistent data types.
- Identify constant columns.
- Generate data-quality findings.
- Develop basic severity indicators.

**Deliverable:** A working dataset auditing engine.

## Phase 5 — Dataset Version Comparison

Develop the signature feature.

Tasks:
- Accept two dataset versions.
- Compare schemas.
- Detect added and removed columns.
- Compare row counts.
- Compare missing-value statistics.
- Compare numerical distributions.
- Compare categorical frequencies.
- Generate comparison summaries.

**Deliverable:** A dataset version comparison engine.

## Phase 6 — ML Readiness Assessment

Develop machine learning-oriented checks.

Tasks:
- Identify high-cardinality categorical features.
- Assess class imbalance when a target is specified.
- Identify constant features.
- Flag potential identifiers.
- Investigate potential leakage indicators.
- Generate ML readiness findings.

**Deliverable:** A preliminary ML readiness assessment module.

## Phase 7 — Explainable Recommendations and Reporting

Develop the reporting and recommendation systems.

Tasks:
- Generate actionable recommendations.
- Associate findings with affected columns.
- Explain the implications of detected issues.
- Generate terminal summaries.
- Export structured JSON reports.
- Explore HTML reporting.

**Deliverable:** A complete dataset audit and recommendation workflow.

## Phase 8 — Optimization and Advanced Features

Improve the system's capabilities.

Tasks:
- Benchmark processing performance.
- Optimize memory usage.
- Investigate larger dataset handling.
- Explore Polars integration.
- Implement additional statistical checks.
- Investigate distribution-shift detection.
- Add JSON ingestion.
- Improve configurable auditing rules.

**Deliverable:** An optimized and extensible dataset auditing engine.

## Phase 9 — Integrations and Deployment

Introduce additional ways to use Data-Winnow.

Potential tasks:
- Develop an HTTP API using Axum.
- Add PostgreSQL-backed audit history.
- Containerize using Docker.
- Develop n8n workflows.
- Introduce dataset lineage.
- Improve CLI configuration and usability.

**Deliverable:** An integration-ready Data-Winnow application.

# 8. Suggested Project Structure

The following is a proposed architecture. It should evolve as implementation progresses.

```text
data-winnow/
│
├── Cargo.toml
├── Cargo.lock
├── README.md
│
├── datasets/
│   ├── sample.csv
│   └── sample_v2.csv
│
├── reports/
│
├── src/
│   ├── main.rs
│   ├── ingestion.rs
│   ├── profiling.rs
│   ├── data_quality.rs
│   ├── duplicate_detection.rs
│   ├── outlier_detection.rs
│   ├── comparison.rs
│   ├── ml_readiness.rs
│   ├── recommendations.rs
│   └── reporting.rs
│
└── tests/
    ├── ingestion_tests.rs
    ├── profiling_tests.rs
    ├── quality_tests.rs
    ├── comparison_tests.rs
    └── readiness_tests.rs
```

Do not create every module immediately. Begin with a small working implementation and split responsibilities as the project grows.

# 9. Development Principles

All AI agents assisting with Data-Winnow must follow these principles:

1. Rust must remain the primary implementation language.
2. Prioritize understanding Rust fundamentals and data-processing concepts.
3. Explain implementation decisions clearly.
4. Avoid unnecessary dependencies and premature abstractions.
5. Implement core functionality incrementally.
6. Preserve original datasets during auditing.
7. Distinguish detected anomalies from confirmed data errors.
8. Provide explainable findings rather than unexplained quality scores.
9. Write tests alongside implementation.
10. Use reproducible datasets for testing and benchmarking.
11. Avoid unsupported performance claims.
12. Keep the architecture modular and extensible.
13. Do not implement future-phase functionality prematurely.
14. Do not confuse Data-Winnow with Nostradatamus, which is a separate NLP next-word prediction project.

AI agents should respect the current development phase and explain the reasoning behind suggested changes before introducing significant architectural complexity.

# 10. Long-Term Vision

Data-Winnow aims to evolve into a comprehensive dataset auditing and readiness engine that helps users understand the condition of their data before relying on it.

Its long-term capabilities should extend beyond basic cleaning into statistical profiling, anomaly detection, dataset version comparison, machine learning readiness assessment, explainable recommendations, and audit history.

The project should demonstrate practical knowledge of Rust, data structures, statistical analysis, data engineering, data quality assessment, and machine learning preparation.

Its distinguishing capability will be the ability to compare dataset versions and explain how their quality and statistical characteristics have changed.