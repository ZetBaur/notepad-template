#!/bin/sh
# Usage: ./scenario.sh [profile] [repeats]   — only scenario-based questions (question-bank/scenario.json).
# Dumps the app's real prompt + routing hints for these questions, runs them, results in out-scenario/.
set -e
cd "$(dirname "$0")"
EVAL_DIR="$(pwd)"
PROFILE="${1:-ai-engineer}"
mkdir -p out-scenario
export JH_QUESTIONS="$EVAL_DIR/../../../question-bank/scenario.json"
( cd ../../src-tauri && \
  JH_COMPANY="${JH_COMPANY:-}" JH_PROFILE="$PROFILE" JH_DUMP="$EVAL_DIR/out-scenario/system.txt" JH_HINTS="$EVAL_DIR/out-scenario/hints.json" \
  cargo test --lib dump_ -- --ignored --test-threads=1 >/dev/null )
JH_PROFILE="$PROFILE" EVAL_OUT="$EVAL_DIR/out-scenario" EVAL_REPEATS="${2:-3}" node run.mjs
