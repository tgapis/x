#!/usr/bin/env python3
"""Check that every generated example is real code.

ferogram-py: build each object with the generated classes and serialize it.
ferogram: write every example into a crate for `cargo check`.
"""

import argparse
import sys
from pathlib import Path

from libs import Builder, Python, Rust, parse_schema


def python(repo, schema):
    sys.path.insert(0, str(Path(repo) / "tests"))
    import support

    support.install()
    from ferogram import raw

    lib = Python(repo, schema)
    _, objs = parse_schema(schema)
    builder = Builder(objs, lib)
    failed = []
    usable = [o for o in objs if lib.has(o)]
    for obj in usable:
        try:
            eval(builder.construct(obj), {"raw": raw}).to_bytes()
        except Exception as e:
            failed.append(f"{obj.name}: {type(e).__name__}: {e}")
    print(f"ferogram-py: {len(usable) - len(failed)}/{len(usable)} examples serialize")
    if failed:
        raise SystemExit("\n".join(failed[:30]))


def rust(rust_out, schema, repo, crate):
    lib = Rust(rust_out)
    _, objs = parse_schema(schema)
    builder = Builder(objs, lib)
    parts = ["#![allow(unused, clippy::all)]"]
    for i, obj in enumerate(o for o in objs if lib.has(o)):
        if obj.is_method:
            code = lib.example(builder, obj)
        else:
            code = f"use ferogram::tl;\nfn run() {{ let value = {builder.construct(obj)}; }}"
        parts.append(f"mod e{i} {{\n{code}\n}}")
    crate = Path(crate)
    (crate / "src").mkdir(parents=True, exist_ok=True)
    (crate / "src/lib.rs").write_text("\n".join(parts))
    (crate / "Cargo.toml").write_text(
        '[package]\nname = "rawdocs-check"\nversion = "0.0.0"\nedition = "2024"\n\n'
        f'[dependencies]\nferogram = {{ path = "{Path(repo).resolve()}/ferogram" }}\n'
        'tokio = { version = "1", features = ["macros", "rt-multi-thread"] }\n\n[workspace]\n'
    )
    print(f"ferogram: wrote {len(parts) - 1} examples to {crate}")


if __name__ == "__main__":
    p = argparse.ArgumentParser()
    p.add_argument("lib", choices=["ferogram", "ferogram-py"])
    p.add_argument("--schema", required=True)
    p.add_argument("--repo", required=True)
    p.add_argument("--rust-out")
    p.add_argument("--crate")
    a = p.parse_args()
    if a.lib == "ferogram-py":
        python(a.repo, a.schema)
    else:
        rust(a.rust_out, a.schema, a.repo, a.crate)
