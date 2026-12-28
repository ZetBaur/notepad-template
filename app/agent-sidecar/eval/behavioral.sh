#!/bin/sh
# Usage: [EVAL_CORE=1] ./behavioral.sh [profile] [repeats] — behavioral bank (question-bank/behavioral.json); EVAL_CORE=1 = only the core (core:true) questions.
# Dumps the app's real prompt + routing hints for these questions, runs them, results in out-behavioral/.
set -e
cd "$(dirname "$0")"
EVAL_DIR="$(pwd)"
PROFILE="${1:-ai-engineer}"
mkdir -p out-behavioral
export JH_QUESTIONS="$EVAL_DIR/../../../question-bank/behavioral.json"
( cd ../../src-tauri && \
  JH_COMPANY="${JH_COMPANY:-}" JH_PROFILE="$PROFILE" JH_DUMP="$EVAL_DIR/out-behavioral/system.txt" JH_HINTS="$EVAL_DIR/out-behavioral/hints.json" \
  cargo test --lib dump_ -- --ignored --test-threads=1 >/dev/null )
JH_PROFILE="$PROFILE" EVAL_OUT="$EVAL_DIR/out-behavioral" EVAL_REPEATS="${2:-3}" node run.mjs
