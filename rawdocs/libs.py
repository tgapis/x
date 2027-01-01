"""Schema parsing and per-library naming.

Names are never guessed. Python names come from ferogram-py's own
tools/codegen.py, Rust names from the code ferogram-tl-gen actually emits.
"""

import importlib.util
import re
from pathlib import Path
from typing import NamedTuple

LINE = re.compile(r"^([\w.]+)#([0-9a-f]+)\s*(.*?)\s*=\s*([\w.<> !]+);$")
FLAG = re.compile(r"^(flags\d*)\.(\d+)\?(.+)$")


class Arg(NamedTuple):
    name: str
    type: str
    flag: str  # "" when required


class Obj(NamedTuple):
    name: str
    cid: int
    args: list
    result: str
    is_method: bool
    tl: str


def parse_schema(path):
    layer, is_method, objs = 0, False, []
    for line in Path(path).read_text(encoding="utf-8").splitlines():
        line = line.strip()
        if line.startswith("---"):
            is_method = "functions" in line
        elif line.startswith("// LAYER"):
            layer = int(line.split()[-1])
        elif m := LINE.match(line):
            name, cid, params, result = m.groups()
            args = []
            for token in params.split():
                if token.startswith("{") or ":" not in token:  # also skips `vector # [ t ]`
                    continue
                arg, kind = token.split(":", 1)
                if kind == "#":
                    continue
                f = FLAG.match(kind)
                args.append(Arg(arg, f.group(3), f"{f.group(1)}.{f.group(2)}") if f else Arg(arg, kind, ""))
            objs.append(Obj(name, int(cid, 16), args, result, is_method, line))
    return layer, objs


def vector_item(kind):
    m = re.match(r"^[Vv]ector<%?(.+)>$", kind)
    return m.group(1) if m else None


class Builder:
    """Picks the cheapest constructor for each abstract type and renders example values."""

    def __init__(self, objs, lib):
        self.lib = lib
        self.cons = [o for o in objs if not o.is_method and lib.has(o)]
        self.by_type = {}
        for o in self.cons:
            self.by_type.setdefault(o.result, []).append(o)
        self.best = {}
        preferred = ("inputPeerSelf", "inputUserSelf", "inputChannel")
        changed = True
        cost = {}
        while changed:
            changed = False
            for o in self.cons:
                total = 1
                for a in o.args:
                    if a.flag:
                        continue
                    kind = vector_item(a.type) or a.type
                    if kind in self.by_type:
                        if kind not in cost:
                            break
                        total += cost[kind]
                else:
                    rank = 0 if o.name in preferred else total + o.name.endswith("Empty")
                    if rank < cost.get(o.result, 10**9):
                        cost[o.result], self.best[o.result], changed = rank, o, True

    def value(self, kind, depth):
        if kind == "!X":  # wrapper methods take any other request
            return self.lib.query
        item = vector_item(kind)
        if item:
            return self.lib.vector(self.value(item, depth))
        if kind in self.lib.primitives:
            return self.lib.primitives[kind]
        target = self.best.get(kind)
        if target is None:  # bare constructor reference such as Vector<future_salt>
            target = next(o for o in self.cons if o.name == kind)
        return self.lib.wrap(target, self.construct(target, depth), kind)

    def construct(self, obj, depth=0):
        values = {a.name: self.value(a.type, depth + 1) for a in obj.args if not a.flag}
        return self.lib.literal(obj, values, depth)


class Python:
    key, title = "ferogram-py", "ferogram-py"
    query = "raw.functions.help.GetConfig()"
    language, invoke = "Python", "await app.invoke(request)"
    types_note = "Results are dicts, with the constructor name under the <code>_</code> key."
    core = {
        'int': 'a 32-bit <code>int</code>.',
        'long': 'a 64-bit <code>int</code>.',
        'int128': 'an <code>int</code> of up to 128 bits.',
        'int256': 'an <code>int</code> of up to 256 bits.',
        'double': 'a <code>float</code>.',
        'string': 'a <code>str</code>.',
        'bytes': "<code>bytes</code>, such as <code>b'data'</code>.",
        'Bool': '<code>True</code> or <code>False</code>.',
        'true': 'an optional switch. Pass <code>True</code> to set it, or leave it out.',
        'vector': 'a <code>list</code> of the inner type.',
    }
    omitted = "ferogram-py does not generate classes for these. vector maps to list."
    primitives = {
        "int": "42", "long": "12345678", "double": "0.0", "string": "'text'",
        "bytes": "b'data'", "Bool": "False", "true": "True", "int128": "0", "int256": "0",
    }

    def __init__(self, repo, schema):
        spec = importlib.util.spec_from_file_location("codegen", Path(repo) / "tools/codegen.py")
        self.cg = importlib.util.module_from_spec(spec)
        spec.loader.exec_module(self.cg)
        types, funcs = self.cg.parse_tl(Path(schema))
        self.known = {c.cid: c for c in types + funcs}

    def has(self, obj):
        c = self.known.get(obj.cid)
        if c is None:
            return False
        # codegen must keep every argument, otherwise the class cannot be used
        return {f.name for f in c.fields} == {a.name for a in obj.args}

    def name(self, obj):
        return self.cg.py_class(obj.name)

    def path(self, obj):
        root = "raw.functions" if obj.is_method else "raw.types"
        ns = obj.name.rpartition(".")[0]
        return ".".join(filter(None, [root, ns, self.name(obj)]))

    def arg(self, name):
        return self.cg._safe_param(name)

    def arg_type(self, obj, a):
        kind = self.cg.ftype_py(a.type)
        return f"{kind} | None" if a.flag else kind

    def vector(self, item):
        return f"[{item}]"

    def wrap(self, obj, literal, kind):
        return literal

    def literal(self, obj, values, depth):
        pad = "    " * (depth + 1)
        body = "".join(f"\n{pad}{self.arg(k)}={v}," for k, v in values.items())
        return f"{self.path(obj)}({body}{chr(10) + '    ' * depth if body else ''})"

    def import_line(self, obj):
        return "from ferogram import raw"

    def example(self, b, obj):
        body = b.construct(obj, 1)
        head = 'import asyncio\n\nfrom ferogram import Client, raw\n\napp = Client("my_session", api_id=12345, api_hash="your_api_hash")\n\n\nasync def main():\n    async with app:\n'
        call = f"        result = await app.invoke({body.replace(chr(10), chr(10) + '    ')})\n"
        return head + call + "        print(result)\n\n\nasyncio.run(main())"


class Rust:
    key, title = "ferogram", "ferogram"
    language, invoke = "Rust", "client.invoke(&amp;request).await"
    types_note = "Each type is an enum under <code>tl::enums</code>, so use <code>match</code> on results."
    core = {
        'int': '<code>i32</code>.',
        'long': '<code>i64</code>.',
        'int128': '<code>[u8; 16]</code>.',
        'int256': '<code>[u8; 32]</code>.',
        'double': '<code>f64</code>.',
        'string': '<code>String</code>.',
        'bytes': '<code>Vec&lt;u8&gt;</code>.',
        'Bool': '<code>bool</code>.',
        'true': 'a <code>bool</code>. Set it to <code>false</code> to leave it out.',
        'vector': '<code>Vec&lt;T&gt;</code> of the inner type.',
    }
    omitted = "vector is the list encoding itself and maps to Vec&lt;T&gt;."
    query = "tl::functions::help::GetConfig {}"
    primitives = {
        "int": "42", "long": "12345678", "double": "0.0", "string": '"text".to_string()',
        "bytes": 'b"data".to_vec()', "Bool": "false", "true": "true",
        "int128": "[0; 16]", "int256": "[0; 32]",
    }

    def __init__(self, out_dir, rev=""):
        self.rev = rev
        if rev:
            self.deps = self.deps.replace('ferogram" }', f'ferogram", rev = "{rev}" }}')
        out = Path(out_dir)
        self.structs, self.variants = {}, {}
        cid_of = {}
        for fname, root in (("generated_types.rs", "types"), ("generated_functions.rs", "functions")):
            cid_of.update(self._structs(out / fname, root))
        self._enums(out / "generated_enums.rs", cid_of)

    def _structs(self, file, root):
        ns, current, found, cids = "", None, {}, {}
        text = file.read_text()
        for line in text.splitlines():
            if m := re.match(r"    pub mod (\w+) \{", line):
                ns = m.group(1)
            elif line == "    }":
                ns = ""
            elif m := re.match(r"\s*pub struct (\w+)(?:<[^>]*>)?\s*(\{\}?|;)", line):
                path = "::".join(filter(None, ["tl", root, ns, m.group(1)]))
                found[path] = {"path": path, "fields": {}}
                current = None if m.group(2) in (";", "{}") else path
                last = path
            elif current and (m := re.match(r"\s*pub (r#)?(\w+): (.+),$", line)):
                found[current]["fields"][(m.group(1) or "") + m.group(2)] = m.group(3).replace("crate::", "tl::")
            elif current and line.strip() == "}":
                current = None
            elif m := re.search(r"const CONSTRUCTOR_ID: u32 = (0x[0-9a-f]+);", line):
                self.structs[int(m.group(1), 16)] = found[last]
                cids["::".join(last.split("::")[1:])] = int(m.group(1), 16)
        return cids

    def _enums(self, file, cid_of):
        ns, enum, declared, boxed = "", None, None, set()
        for line in file.read_text().splitlines():
            if m := re.match(r"    pub mod (\w+) \{", line):
                ns = m.group(1)
            elif line == "    }":
                ns = ""
            elif m := re.match(r"\s*pub enum (\w+)", line):
                declared = "::".join(filter(None, ["tl", "enums", ns, m.group(1)]))
            elif declared and (m := re.match(r"\s*(\w+)\(Box<", line)):
                boxed.add((declared, m.group(1)))
            elif m := re.match(r"\s*impl crate::Serializable for (\w+)", line):
                enum = "::".join(filter(None, ["tl", "enums", ns, m.group(1)]))
                variant = None
            elif enum:
                if m := re.search(r"\bSelf::(\w+)(\(x\))?\s*=>", line):
                    variant = (m.group(1), bool(m.group(2)))
                if variant and (m := re.search(r"crate::(types::[\w:]+)::CONSTRUCTOR_ID", line)):
                    self.variants[cid_of[m.group(1)]] = (enum, *variant)
                    variant = None
        self.boxed = boxed

    def has(self, obj):
        s = self.structs.get(obj.cid)
        return bool(s)

    def name(self, obj):
        return self.structs[obj.cid]["path"].split("::")[-1]

    def path(self, obj):
        return self.structs[obj.cid]["path"]

    def arg(self, name):
        table = {"final": "r#final", "loop": "r#loop", "ref": "r#ref", "self": "is_self", "static": "r#static", "type": "r#type"}
        return table.get(name, name.lower())

    def arg_type(self, obj, a):
        return self.structs[obj.cid]["fields"][self.arg(a.name)]

    def vector(self, item):
        return f"vec![{item}]"

    def wrap(self, obj, literal, kind):
        if kind == obj.name:  # bare reference, no enum around it
            return literal
        enum, variant, has_data = self.variants[obj.cid]
        if (enum, variant) in self.boxed:
            literal = f"Box::new({literal})"
        return f"{enum}::{variant}({literal})" if has_data else f"{enum}::{variant}"

    def literal(self, obj, values, depth):
        info = self.structs[obj.cid]
        if not info["fields"]:
            return info["path"] + " {}"
        given = {self.arg(k): v for k, v in values.items()}
        pad = "    " * (depth + 1)
        lines = []
        for field, kind in info["fields"].items():
            value = given.get(field)
            if value is None:
                value = "false" if kind == "bool" else "None"
            elif "Box<" in kind:
                value = f"Box::new({value})"
            if kind.startswith("Option<") and field in given:
                value = f"Some({value})"
            lines.append(f"\n{pad}{field}: {value},")
        return f"{info['path']} {{{''.join(lines)}\n{'    ' * depth}}}"

    def import_line(self, obj):
        return "use ferogram::tl;"

    deps = (
        '[dependencies]\n'
        'ferogram = { git = "https://github.com/ankit-chaubey/ferogram" }\n'
        'tokio = { version = "1", features = ["macros", "rt-multi-thread"] }'
    )

    def example(self, b, obj):
        body = b.construct(obj, 1)
        return (
            "use ferogram::{Client, tl};\n\n"
            "const API_ID: i32 = 12345; // from https://my.telegram.org\n"
            'const API_HASH: &str = "your_api_hash";\n\n'
            "#[tokio::main]\n"
            "async fn main() -> Result<(), Box<dyn std::error::Error>> {\n"
            "    // Asks for a phone number or bot token on the first run.\n"
            '    let (client, _shutdown) = Client::quick_connect("my.session", API_ID, API_HASH).await?;\n\n'
            f"    let request = {body};\n"
            "    let result = client.invoke(&request).await?;\n"
            '    println!("{result:#?}");\n'
            "    Ok(())\n}"
        )
