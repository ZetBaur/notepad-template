#!/bin/sh
# Usage: ./long.sh [profile] [repeats]   — long and messy questions (headless: full text; pauses are tested only with the app) (questions-long.json).
# Dumps the app's real prompt + routing hints for these questions, runs them, results in out-long/.
set -e
cd "$(dirname "$0")"
EVAL_DIR="$(pwd)"
PROFILE="${1:-ai-engineer}"
mkdir -p out-long
export JH_QUESTIONS="$EVAL_DIR/questions-long.json"
( cd ../../src-tauri && \
  JH_COMPANY="${JH_COMPANY:-}" JH_PROFILE="$PROFILE" JH_DUMP="$EVAL_DIR/out-long/system.txt" JH_HINTS="$EVAL_DIR/out-long/hints.json" \
  cargo test --lib dump_ -- --ignored --test-threads=1 >/dev/null )
JH_PROFILE="$PROFILE" EVAL_OUT="$EVAL_DIR/out-long" EVAL_REPEATS="${2:-3}" node run.mjs
