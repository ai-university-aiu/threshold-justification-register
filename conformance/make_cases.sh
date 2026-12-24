#!/bin/bash
# Records the conformance cases from the release binary.
# Review every expected output by eye before committing it, because a recorded output is only as right as the program that made it.
set -e
cd "$(dirname "$0")/inputs"
BIN=../../target/release/threshold_justification_register
rm -rf ../cases
make_case() {
  name="$1"; shift
  mkdir -p "../cases/$name"
  printf '%s\n' "$@" > "../cases/$name/arguments.txt"
  set +e
  "$BIN" "$@" > "../cases/$name/expected_output.txt" 2>/dev/null
  echo $? > "../cases/$name/expected_exit_code.txt"
  set -e
}
T=2026-12-23
J="--output_format json"
make_case check_clean check --register register.yaml --configuration pipeline.yaml --today $T
make_case check_clean_json check --register register.yaml --configuration pipeline.yaml --today $T $J
make_case check_value_mismatch check --register register.yaml --configuration lowered/pipeline.yaml --today $T
make_case check_honest_change check --register register_changed.yaml --configuration lowered/pipeline.yaml --today $T
make_case check_expired check --register register.yaml --configuration pipeline.yaml --today 2027-07-01
make_case check_due_today check --register register.yaml --configuration pipeline.yaml --today 2027-03-31
make_case check_every_fault check --register faults/register_faults.yaml --configuration faults/pipeline.yaml --today $T
make_case check_every_fault_json check --register faults/register_faults.yaml --configuration faults/pipeline.yaml --today $T $J
make_case check_unsupported_files check --register register.yaml --configuration several.yaml settings.toml --today $T
make_case check_register_only check --register register.yaml --register_only --today $T $J
make_case check_repeated_key check --register repeated_key.yaml --today $T
make_case check_unknown_field check --register unknown_field.yaml --today $T
make_case check_missing_file check --register no_such_register.yaml --today $T
make_case check_broken_configuration check --register register.yaml --configuration broken.yaml --today $T
make_case check_bad_date check --register register.yaml --today 2027-02-30
make_case render_attention render --register register.yaml --metrics metrics.json
make_case render_attention_json render --register register.yaml --metrics metrics.json $J
make_case render_watch render --register register.yaml --metrics metrics_watch.json
make_case render_healthy_after_change render --register register_changed.yaml --metrics metrics.json
make_case render_unknown_and_unregistered render --register register.yaml --metrics metrics_unknown.json $J
make_case history_text history --register register_changed.yaml --metric accuracy
make_case history_json history --register register_changed.yaml --metric accuracy $J
make_case history_unregistered history --register register.yaml --metric nothing
