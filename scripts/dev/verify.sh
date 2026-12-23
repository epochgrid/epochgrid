#!/usr/bin/env bash
# Each phase has an independent deadline, heartbeat and descendant cleanup.
set -euo pipefail
cd "$(dirname "$0")/../.."
keyring() { ./scripts/dev/with-test-keyring.sh "$@"; }
require_one_test_result() {
  awk '/^test result: ok\. 1 passed;/ {count++} {print} END {exit count != 1}'
}
compatibility_checks() {
  python3 scripts/dev/run-bounded.py 10 python3 scripts/dev/check-compatibility.py
  python3 scripts/dev/run-bounded.py 10 python3 scripts/release/test-transition.py
  local case_name
  for case_name in compatibility::m36_registration \
      authorization::tests::m36_policy \
      authorization::delivery::m36_welcome \
      transparency::m36_transparency \
      revocation::m36_revocation \
      relationships::tests::m36_application_events \
      ephemeral::m36_ephemeral_receipts \
      validation::tests::m36_online_report \
      audit::tests::interrupted_migration_rolls_back_all_schema_changes \
      deployment::tests::historical_capacity_preserves_v1_files_and_matches_v2_resources \
      deployment::tests::engineering_2_public_deployment_documents \
      validation::tests::engineering_2_operator_handoff_reports \
      validation::tests::engineering_2_offline_reports; do
    python3 scripts/dev/run-bounded.py 600 cargo test --locked -p epochgrid-core --lib \
      "$case_name" -- --exact | require_one_test_result
  done
  python3 scripts/dev/run-bounded.py 600 cargo test --locked -p epochgrid-service --bin epochgrid-service \
    diagnostics::tests::status_v1_reference_views -- --exact | require_one_test_result
  python3 scripts/dev/run-bounded.py 90 scripts/dev/with-test-keyring.sh \
    python3 scripts/dev/check-compatibility.py --live
}
ordinary_delivery_checks() {
  # Keep this opt-in check separate from the complete qualification gate.
  export EPOCHGRID_PROFILE=development
  unset EPOCHGRID_IMAGE_BIN_DIR EPOCHGRID_RELEASE_BIN_DIR EPOCHGRID_NATS_URL EPOCHGRID_HOME
  export NATS_SERVER="$PWD/.dev/nats-image/nats-server"
  if [[ ! -x "$NATS_SERVER" ]]; then
    python3 scripts/dev/run-bounded.py 120 ./scripts/dev/download-nats.sh
  fi
  [[ "$("$NATS_SERVER" --version)" == 'nats-server: v2.14.5' ]] || {
    echo 'Expected NATS Server 2.14.5. Run scripts/dev/download-nats.sh.' >&2
    return 1
  }
  python3 scripts/dev/run-bounded.py 900 cargo build --locked --workspace --bins
  python3 scripts/dev/run-bounded.py 120 bash scripts/dev/rehearse-recovery.sh
  compatibility_checks
  local example=first_run_examples::first_run_examples_parse
  local package
  for package in epochgrid-client epochgrid-service; do
    python3 scripts/dev/run-bounded.py 600 cargo test --locked -p "$package" --bins       "$example" -- --exact | require_one_test_result
  done
  python3 scripts/dev/run-bounded.py 600 cargo test --locked -p epochgrid-core --lib     transport::consumer_retry_tests::staged_ack_completes_once_with_or_without_reconnect     -- --exact | require_one_test_result
  python3 scripts/dev/run-bounded.py 600 cargo test --locked -p epochgrid-service --test registration --no-run
  python3 scripts/dev/run-bounded.py 120 scripts/dev/with-test-keyring.sh     cargo test --locked -p epochgrid-service --test registration     ordinary_delivery_across_client_and_broker_restart -- --ignored --exact | require_one_test_result
}
phase() {
  export EPOCHGRID_CHECK_LABEL="$1"
  case "$1" in
    mls-profile)
      python3 scripts/ci/test-runtime.py
      for id in AQ-MLS-{01..10}; do
        case_name=$(jq -er --arg id "$id" '.[$id][1]' scripts/ci/adversarial-cases.json)
        python3 scripts/dev/run-bounded.py 600 scripts/dev/with-test-keyring.sh \
          cargo test --locked -p epochgrid-core --lib "$case_name" -- --exact | require_one_test_result
      done ;;
    compatibility)
      unset EPOCHGRID_IMAGE_BIN_DIR EPOCHGRID_RELEASE_BIN_DIR
      python3 scripts/dev/run-bounded.py 900 cargo build --locked -p epochgrid-service --bin epochgrid-service
      compatibility_checks ;;
    ordinary) ordinary_delivery_checks ;;
    fmt) python3 scripts/dev/run-bounded.py 60 cargo fmt --check ;;
    clippy) python3 scripts/dev/run-bounded.py 600 cargo clippy --locked --workspace --all-targets --all-features -- -D warnings ;;
    build|byo-build) python3 scripts/dev/run-bounded.py 900 python3 scripts/ci/runtime.py build ;;
    doctest) python3 scripts/dev/run-bounded.py 180 cargo test --locked --workspace --doc ;;
    unit|secrets|adversarial) python3 scripts/ci/runtime.py "$@" ;;
    nats|nats-dynamic|nats-security|byo-nats)
          python3 scripts/dev/run-bounded.py 120 ./scripts/dev/download-nats.sh
          python3 scripts/ci/runtime.py "$@" ;;
    compose) keyring python3 scripts/dev/run-bounded.py 180 ./scripts/dev/smoke.sh ;;
    tui) NATS_SERVER="$PWD/.dev/nats-image/nats-server" keyring python3 scripts/dev/run-bounded.py 180 python3 scripts/dev/tui-smoke.py ;;
    dynamic-tui) NATS_SERVER="$PWD/.dev/nats-image/nats-server" keyring python3 scripts/dev/run-bounded.py 180 python3 scripts/dev/dynamic-tui-smoke.py ;;
    dynamic-join) NATS_SERVER="$PWD/.dev/nats-image/nats-server" keyring python3 scripts/dev/run-bounded.py 180 python3 scripts/dev/dynamic-tui-smoke.py --disconnect-before-join ;;
    relations-tui) NATS_SERVER="$PWD/.dev/nats-image/nats-server" keyring python3 scripts/dev/run-bounded.py 90 python3 scripts/dev/tui-smoke.py --relationships-only ;;
    participants-tui) NATS_SERVER="$PWD/.dev/nats-image/nats-server" keyring python3 scripts/dev/run-bounded.py 120 python3 scripts/dev/tui-smoke.py --participants-only ;;
    harness) python3 scripts/dev/run-bounded.py 10 python3 scripts/operator/test-audit.py
             python3 scripts/dev/run-bounded.py 10 python3 scripts/dev/check-compatibility.py
             python3 scripts/dev/run-bounded.py 10 python3 scripts/release/test-transition.py
             python3 scripts/dev/run-bounded.py 30 python3 scripts/release/test-artifact.py
             python3 scripts/dev/run-bounded.py 10 python3 scripts/release/test-qualification.py
             python3 scripts/dev/run-bounded.py 10 python3 scripts/release/test-image.py
             python3 scripts/dev/run-bounded.py 10 python3 scripts/release/test-image-process.py
             python3 scripts/dev/run-bounded.py 10 python3 scripts/release/test-publication.py
             python3 scripts/dev/run-bounded.py 10 python3 scripts/release/test-release.py
             python3 scripts/dev/run-bounded.py 10 python3 scripts/release/test-release-pipeline.py
             python3 scripts/dev/run-bounded.py 10 python3 scripts/ci/test-runtime.py
             python3 scripts/dev/run-bounded.py 30 python3 scripts/dev/test-bounded.py
             python3 scripts/dev/run-bounded.py 10 python3 scripts/dev/test-tui-smoke.py
             python3 scripts/dev/run-bounded.py 10 python3 scripts/dev/test-wait-nats.py ;;
    *) echo "Unknown verification phase: $1" >&2; return 2 ;;
  esac
}
if [[ $# -gt 0 ]]; then
  phase "$@"
else
  for check in harness fmt clippy build doctest unit secrets nats compose tui dynamic-join dynamic-tui relations-tui participants-tui byo-nats; do phase "$check"; done
  printf 'EpochGrid MVP and identity alpha verification passed\n'
fi
