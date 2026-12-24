<h1 align="center">Threshold Justification Register</h1>

<p align="center">Founder: D. R. Dison (https://www.linkedin.com/in/d-r-dison)</p>

<p align="center">
  <img src="https://img.shields.io/badge/license-Apache--2.0-blue?style=for-the-badge" alt="license Apache-2.0">
  <img src="https://img.shields.io/badge/language-Rust-orange?style=for-the-badge" alt="language Rust">
  <img src="https://img.shields.io/badge/version-0.1.0-blue?style=for-the-badge" alt="version 0.1.0">
</p>

<p align="center"><strong>Keeps every important cut-off number with its reason, owner, evidence and review date, and fails a build when code and register disagree or a review is overdue.</strong></p>

---

## The problem

An accuracy gate is lowered from 0.90 to 0.85 to get a release out. Six months later nobody knows why or who agreed. This tool makes the build fail until the register says so.

## Build and use

```
cargo build --release
cargo test

cd conformance/inputs
B=../../target/release/threshold_justification_register
$B check --register register.yaml --configuration pipeline.yaml --today 2026-12-23
$B render --register register.yaml --metrics metrics.json
$B history --register register_changed.yaml --metric accuracy
```

| Command | What it does |
|---|---|
| `check` | Compares linked places in YAML or JSON files with the register, reports missing facts, overdue reviews and unregistered thresholds. `--register_only` skips the files. |
| `render` | Turns measured values into `healthy`, `watch`, `needs_attention`, `unknown` or `unregistered`. |
| `history` | Shows current and earlier values of one metric with their reasons and owners. |

All commands take `--register`, `--output_format text|json` and `--out`.

Exit codes: 0 success, 1 finding, 2 configuration or schema error, 3 unreadable input or location, 4 internal error.

## A register entry

```yaml
schema_version: "1"
entries:
  - threshold_name: accuracy_deployment_gate
    metric_name: accuracy
    comparison: below          # above, at_or_above, below, at_or_below
    level: needs_attention     # watch or needs_attention
    value: 0.90
    reason: Below this level the support team cannot absorb the errors.
    owner: product owner of the classifier
    evidence_reference: evaluation report named accuracy_study
    review_by: 2027-06-30
    bindings:
      - file_name: pipeline.yaml
        pointer: /gates/accuracy_threshold
```

The formats are published in [schemas](schemas).

## Limits worth knowing

- Unregistered thresholds are found only under keys containing a discovery word (default `threshold`, any letter case). A threshold under another key is missed unless you add a word to `discovery_key_patterns`, and a key such as `threshold_window_days` is a false alarm.
- Under such a key, plain words and texts without `<` or `>` (for example `90%`) are not treated as thresholds. A bound place is always reported.
- YAML merge keys (`<<`) are not applied, so a binding to a merged key reports `binding_missing`.
- A comparison in a file is the condition that raises the status. A pass condition written the other way round is reported as `comparison_mismatch`.
- A changed value with no history entry is not detected; review changes in version control.

## Cloud storage (optional, tested against local emulators only)

`cargo build --release --features cloud_storage` adds `s3://`, `gs://` and `abfss://` locations, using each platform's standard credential search. The default build contains no cloud code.

| Platform | Emulator | Read | Write |
|---|---|---|---|
| Amazon S3 | moto | passed | passed |
| Azure Blob Storage | Azurite (blob endpoint) | passed | passed |
| Google Cloud Storage | fake-gcs-server | passed | not tested |
| Google Cloud Storage | storage-testbench | not tested | bytes arrive, program exits 3 because the emulator sends no ETag header |

No real cloud was contacted, so no cloud is claimed as supported. `STORAGE_EMULATOR_HOST` is for local test emulators only: when set, the Google adapter sends no real credential and allows plain http.

To repeat: start the emulators on 127.0.0.1 (ports 5001, 4443, 10000, 9000), then `EMULATOR_TESTS=1 cargo test --all-features` (needs `python3`).

## Status

On one Linux machine: `cargo test` 33 passed, `cargo test --all-features` with emulators 38 passed, `cargo clippy --all-targets --all-features` zero warnings.

Not built: libraries for Python, Java, JavaScript or TypeScript, Go and C Sharp. Not tested: Windows, macOS, real clouds, continuous integration services.

## Documents

[Definition](docs/1_Definition_v1.txt), [Specification](docs/2_Specification_v2.txt), [Pseudocode](docs/3_Pseudocode_v2.txt), [Architecture](docs/4_Architecture_v2.txt), [Refinement](docs/5_Refinement_v2.txt), [Completion](docs/6_Completion_v3.txt), [Demonstration](docs/7_Demonstration_v2.txt), [Paper](paper/threshold_justification_register_paper_v1.txt), [Constitution](CONSTITUTION.md).

## License

Apache-2.0. See [LICENSE](LICENSE).

---

<p align="center">Part of the <strong>AIU</strong> (Artificial Intelligence University) family of open standards and tools.</p>
