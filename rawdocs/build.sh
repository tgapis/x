#!/usr/bin/env bash
# usage: rawdocs/build.sh OUT_DIR [SCHEMA.tl]
#
# Clones ferogram and ferogram-py from main, generates their raw code and docs.
# Without SCHEMA.tl each library uses the schema it ships with.
# VERIFY=1 also serializes every Python example and cargo-checks every Rust one.
# FEROGRAM_DIR, FEROGRAM_PY_DIR, TELETHON_DIR reuse existing checkouts.
set -euo pipefail

[ $# -ge 1 ] || { sed -n '2,7p' "$0"; exit 1; }
here=$(cd "$(dirname "$0")" && pwd)
mkdir -p "$1"
out=$(cd "$1" && pwd)
schema=${2:+$(realpath "$2")}
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT

checkout() { # dir-override url branch name
    local dir=$1
    if [ -z "$dir" ]; then
        dir=$work/$4
        git clone -q --depth=1 --branch "$3" "$2" "$dir"
    fi
    (cd "$dir" && pwd)
}

rs=$(checkout "${FEROGRAM_DIR:-}" https://github.com/ankit-chaubey/ferogram main ferogram)
py=$(checkout "${FEROGRAM_PY_DIR:-}" https://github.com/ankit-chaubey/ferogram-py main ferogram-py)
tt=$(checkout "${TELETHON_DIR:-}" https://github.com/LonamiWebs/Telethon v1 Telethon)
assets=$tt/telethon_generator/data/html

if [ -n "$schema" ]; then
    # work on copies so a local checkout is never modified
    cp -r "$rs" "$work/rs" && rs=$work/rs
    cp -r "$py" "$work/py" && py=$work/py
    cp "$schema" "$rs/ferogram-tl-types/tl/api.tl"
    cp "$schema" "$py/schema/api.tl"
fi

messages=$(cd "$rs" && cargo build -p ferogram-tl-types --message-format=json)
rs_rev=$(git -C "$rs" rev-parse HEAD 2>/dev/null || true)
rust_out=$(printf '%s\n' "$messages" | python3 -c '
import json, sys
for line in sys.stdin:
    m = json.loads(line)
    if m.get("reason") == "build-script-executed" and "ferogram-tl-types" in m["package_id"]:
        print(m["out_dir"])')
python3 "$py/tools/codegen.py" "$py/schema/api.tl" "$py/python/ferogram/raw/generated" >/dev/null

rs_schema=$rs/ferogram-tl-types/tl/api.tl
py_schema=$py/schema/api.tl

python3 "$here/generate.py" ferogram --schema "$rs_schema" --rust-out "$rust_out" --rev "$rs_rev" --assets "$assets" --out "$out/ferogram"
python3 "$here/generate.py" ferogram-py --schema "$py_schema" --repo "$py" --assets "$assets" --out "$out/ferogram-py"

if [ "${VERIFY:-0}" = 1 ]; then
    python3 "$here/verify.py" ferogram-py --schema "$py_schema" --repo "$py"
    python3 "$here/verify.py" ferogram --schema "$rs_schema" --repo "$rs" --rust-out "$rust_out" --crate "$work/check"
    CARGO_TARGET_DIR="$rs/target" cargo check --manifest-path "$work/check/Cargo.toml"
fi
