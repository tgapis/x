#!/usr/bin/env python3
"""Raw API reference in the Telethon docs layout, for ferogram and ferogram-py."""

import argparse
import html
import json
import re
import shutil
from pathlib import Path

from libs import Builder, Python, Rust, parse_schema, vector_item

SECTION = {"methods": "Methods", "types": "Types", "constructors": "Constructors"}


def snake(name):
    s = re.sub(r"(.)([A-Z][a-z]+)", r"\1_\2", name)
    return re.sub(r"([a-z0-9])([A-Z])", r"\1_\2", s).lower()


def url(section, name):
    ns, _, base = name.rpartition(".")
    return "/".join(filter(None, [section, ns, snake(base) + ".html"]))


def title(name):
    base = name.rpartition(".")[2]
    return base[0].upper() + base[1:]


def example_path(name):
    return url("examples", name).removesuffix(".html") + ".rs"


def page_url(name):
    return "https://tgapis.github.io/x/ferogram/" + url("methods", name)


def manual_setup(name, rev=""):
    project = snake(name.rpartition(".")[2])
    pin = f" --rev {rev}" if rev else ""
    commands = (f"cargo new {project} && cd {project}\n"
                f"cargo add ferogram --git https://github.com/ankit-chaubey/ferogram{pin}\n"
                "cargo add tokio -F macros,rt-multi-thread\n"
                f"curl -fsSL https://tgapis.github.io/x/ferogram/{example_path(name)} -o src/main.rs")
    return (f"<h3>Set up manually</h3><pre>{commands}</pre>"
            "<p>The last line downloads the code above. Set your API ID, API hash and values in <code>src/main.rs</code>, then <code>cargo run</code>.</p>")


class Site:
    def __init__(self, lib, layer, objs, assets, out):
        self.lib, self.layer, self.out = lib, layer, Path(out)
        self.assets = Path(assets)
        self.objs = [o for o in objs if lib.has(o)]
        self.skipped = [o for o in objs if not lib.has(o)]
        self.builder = Builder(objs, lib)
        self.methods = [o for o in self.objs if o.is_method]
        self.cons = [o for o in self.objs if not o.is_method]
        self.types = self.builder.by_type
        self.con_names = {o.name: o for o in self.cons}
        self.search = {s: [] for s in SECTION}

    def type_link(self, kind, depth):
        item = vector_item(kind)
        if item:
            return f"Vector&lt;{self.type_link(item, depth)}&gt;"
        if kind in self.types:
            return f'<a href="{depth}{url("types", kind)}">{kind}</a>'
        if kind in self.lib.primitives:
            return f'<a href="{depth}index.html#{kind}">{"flag" if kind == "true" else kind}</a>'
        if kind in self.con_names:
            return f'<a href="{depth}{url("constructors", kind)}">{kind}</a>'
        return html.escape(kind)

    def definition(self, o, depth):
        head, result = o.tl.rstrip(";").rsplit(" = ", 1)
        tokens = []
        for token in head.split():
            m = re.match(r"^(\w+:(?:flags\d*\.\d+\?)?)(.+)$", token)
            if m and m.group(2) != "#" and not token.startswith("{"):
                tokens.append(m.group(1) + self.type_link(m.group(2), depth))
            else:
                tokens.append(html.escape(token))
        section = "functions" if o.is_method else "types"
        return f"<pre>---{section}---\n{' '.join(tokens)} = {self.type_link(result, depth)}</pre>"

    def table(self, section, objs, depth, cols=2):
        if not objs:
            return "<p>None.</p>"
        cells = [f'<td><a href="{depth}{url(section, o.name)}">{title(o.name)}</a></td>' for o in objs]
        rows = "".join(f"<tr>{''.join(cells[i:i + cols])}</tr>" for i in range(0, len(cells), cols))
        return f"<table>{rows}</table>"

    def params(self, o, depth):
        if not o.args:
            return "<p>This object takes no arguments.</p>"
        rows = []
        for a in o.args:
            note = f"<code>{html.escape(self.lib.arg_type(o, a))}</code>"
            if a.flag:
                note += f" Optional, <code>{a.flag}</code>."
            rows.append(f'<tr><td><b>{self.lib.arg(a.name)}</b></td><td style="text-align:center">'
                        f"{self.type_link(a.type, depth)}</td><td>{note}</td></tr>")
        return f"<table>{''.join(rows)}</table>"

    def write(self, rel, heading, crumbs, body, script=True):
        depth = "../" * rel.count("/")
        trail = f'<img src="{depth}img/arrow.svg" alt="/" />'.join(
            f'<li><a href="{depth}{href}">{label}</a></li>' for label, href in crumbs)
        nav = f'<ul class="horizontal">{trail}</ul>' if trail else ""
        search = (f'<script>prependPath = "{depth}";</script>'
                  f'<script src="{depth}js/search.js"></script>') if script else ""
        page = f"""<!DOCTYPE html>
<html>
<head>
    <meta charset="UTF-8">
    <title>{heading}</title>
    <meta name="viewport" content="width=device-width, initial-scale=1.0">
    <link id="style" href="{depth}css/docs.light.css" rel="stylesheet">
    <script>
    document.getElementById("style").href = "{depth}css/docs."
        + (localStorage.getItem("theme") || "light") + ".css";
    </script>
    <link href="https://fonts.googleapis.com/css?family=Nunito|Source+Code+Pro" rel="stylesheet">
</head>
<body>
<div id="main_div">{nav}<h1>{heading}</h1>{body}
<textarea id="c" class="invisible"></textarea><script>function cp(t){{var c=document.getElementById("c");c.value=t;c.select();document.execCommand("copy")}}</script></div>{search}<script src="{depth}js/code.js"></script></body></html>
"""
        path = self.out / rel
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(page, encoding="utf-8")

    def crumbs(self, section, name):
        ns = name.rpartition(".")[0]
        out = [("API", "index.html"), (SECTION[section], f"{section}/index.html")]
        if ns:
            out.append((title(ns), f"{section}/{ns}/index.html"))
        out.append((title(name), url(section, name)))
        return out

    def page(self, section, name, body):
        rel = url(section, name)
        self.search[section].append((title(name), rel))
        self.write(rel, title(name), self.crumbs(section, name), body)

    def copy_button(self, o):
        path = self.lib.path(o)
        return (f'<p><code>{path}</code></p><button onclick="cp(\'{path}\');">'
                "Copy path to the clipboard</button>")

    def object_page(self, o):
        section = "methods" if o.is_method else "constructors"
        depth = "../" * url(section, o.name).count("/")
        body = self.definition(o, depth) + self.copy_button(o)
        if o.is_method:
            item = vector_item(o.result)
            target = item or o.result
            body += f"<h3>Returns</h3><table><tr><td>{self.type_link(o.result, depth)}</td></tr></table>"
            if target in self.types:
                body += "<p>This type can be an instance of either:</p>"
                body += self.table("constructors", self.types[target], depth)
            body += "<h3>Parameters</h3>" + self.params(o, depth)
            code = self.lib.example(self.builder, o)
        else:
            body += f"<h3>Belongs to</h3><table><tr><td>{self.type_link(o.result, depth)}</td></tr></table>"
            body += "<h3>Members</h3>" + self.params(o, depth)
            code = f"{self.lib.import_line(o)}\n\nlet value = " if self.lib.key == "ferogram" else f"{self.lib.import_line(o)}\n\nvalue = "
            code += self.builder.construct(o) + (";" if self.lib.key == "ferogram" else "")
        if o.is_method and (deps := getattr(self.lib, "deps", "")):
            code_head = f"<p><code>Cargo.toml</code></p><pre data-file=\"Cargo.toml\">{html.escape(deps)}</pre><p><code>src/main.rs</code></p>"
        else:
            code_head = ""
        main_attr = ' data-file="src/main.rs"' if code_head else ""
        if code_head:
            code = f"// {page_url(o.name)}\n\n{code}"
        body += ('<h1 id="examples">Example</h1><p>Required arguments only, with placeholder values. '
                 f"Optional arguments are listed above.</p>{code_head}<pre{main_attr}>{html.escape(code)}</pre>")
        if code_head:
            body += manual_setup(o.name, self.lib.rev)
            path = self.out / example_path(o.name)
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text(code + "\n", encoding="utf-8")
        self.page(section, o.name, body)

    def type_page(self, name, cons):
        depth = "../" * url("types", name).count("/")

        def uses(o):
            return any((vector_item(a.type) or a.type) == name for a in o.args)

        body = f"<h3>Available constructors</h3><p>This type has {len(cons)} constructor(s).</p>"
        body += self.table("constructors", cons, depth)
        body += "<h3>Methods returning this type</h3>" + self.table(
            "methods", [m for m in self.methods if (vector_item(m.result) or m.result) == name], depth)
        body += "<h3>Methods accepting this type as input</h3>" + self.table(
            "methods", [m for m in self.methods if uses(m)], depth)
        body += "<h3>Other types containing this type</h3>" + self.table(
            "constructors", [c for c in self.cons if uses(c)], depth)
        self.page("types", name, body)

    def indexes(self):
        for section, names in (("methods", [o.name for o in self.methods]),
                               ("constructors", [o.name for o in self.cons]),
                               ("types", list(self.types))):
            groups = {}
            for name in sorted(names):
                groups.setdefault(name.rpartition(".")[0], []).append(name)
            for ns, members in groups.items():
                if not ns:
                    continue
                items = "".join(f'<li><a href="{snake(n.rpartition(".")[2])}.html">{title(n)}</a></li>' for n in members)
                self.write(f"{section}/{ns}/index.html", f"{title(ns)} {SECTION[section].lower()}",
                           [("API", "index.html"), (SECTION[section], f"{section}/index.html"),
                            (title(ns), f"{section}/{ns}/index.html")],
                           f'<ul class="together">{items}</ul>')
            spaces = "".join(f'<li><a href="{ns}/index.html">{title(ns)}</a></li>' for ns in groups if ns)
            items = "".join(f'<li><a href="{snake(n)}.html">{title(n)}</a></li>' for n in groups.get("", []))
            self.write(f"{section}/index.html", SECTION[section],
                       [("API", "index.html"), (SECTION[section], f"{section}/index.html")],
                       f'<h3>Namespaces</h3><ul class="together">{spaces}</ul><ul class="together">{items}</ul>')

    def root(self):
        lib = self.lib
        rows = "".join(f'<li id="{key}"><b>{key if key != "true" else "flag"}</b>: {text}</li>'
                       for key, text in lib.core.items())
        sample = next(m for m in self.methods if m.name == "help.getConfig")
        deps = f"<p><code>Cargo.toml</code></p><pre data-file=\"Cargo.toml\">{html.escape(lib.deps)}</pre>" if hasattr(lib, "deps") else ""
        main_attr = ' data-file="src/main.rs"' if deps else ""
        sample_code = lib.example(self.builder, sample)
        if deps:
            sample_code = f"// {page_url(sample.name)}\n\n{sample_code}"
        counts = (("methods", len(self.methods)), ("types", len(self.types)), ("constructors", len(self.cons)))
        index = "".join(f'<li><a href="#{k}">{SECTION[k]}</a> (<a href="{k}/index.html">full list</a>)</li>' for k, _ in counts)
        about = {
            "methods": f"Methods, also called requests, are how you talk to the Telegram API. You send them with <code>{lib.invoke}</code>. Only methods can be invoked.",
            "types": f"Types are the abstract results and arguments. One type can have several constructors. {lib.types_note}",
            "constructors": "Constructors are the concrete objects. Use them to build arguments, and expect them in results.",
        }
        sections = "".join(
            f'<h3 id="{k}">{SECTION[k]}</h3><p>There are <b>{n} {k}</b> in layer {self.layer}. '
            f'<a href="{k}/index.html">See the full list</a>.</p><p>{about[k]}</p>' for k, n in counts)
        body = (
            "<noscript>Enable JavaScript to use search.</noscript>"
            f"<p>Generated from the TL schema used by {lib.title}. The schema does not describe what each "
            "method does, but every method, type and constructor is here with its definition and arguments.</p>"
            '<p><a href="#" onclick="return theme(\'light\')">light</a> / '
            '<a href="#" onclick="return theme(\'dark\')">dark</a> theme.</p>'
            "<script>function theme(t){localStorage.setItem('theme',t);"
            "document.getElementById('style').href='css/docs.'+t+'.css';return false}</script>"
            "<p>When you see this:</p>"
            "<pre>---functions---\nusers.getUsers#0d91a548 id:Vector&lt;InputUser&gt; = Vector&lt;User&gt;</pre>"
            f"<p>it is the TL definition, not {lib.language} code. It is a short summary of the arguments and the result.</p>"
            f'<h3>Index</h3><ul>{index}<li><a href="#core">Core types</a></li><li><a href="#example">Full example</a></li></ul>'
            f'{sections}<h3 id="core">Core types</h3><p>The other types are built from these:</p><ul>{rows}</ul>'
            '<h3 id="example">Full example</h3><p>Every method page has one like this, with placeholder values.</p>'
            f"{deps}<pre{main_attr}>{html.escape(sample_code)}</pre>")
        if deps:
            body += manual_setup(sample.name, self.lib.rev)
        if self.skipped:
            names = "".join(f"<li><code>{html.escape(o.name)}</code></li>" for o in self.skipped)
            body += f"<h3>Not documented here</h3><p>{lib.omitted}</p><ul>{names}</ul>"
        self.write("index.html", f"{lib.title} API", [], body)
        self.write("404.html", "Not found", [("API", "index.html")], "<p>No such page.</p>", script=False)

    def assets_and_search(self):
        for folder in ("css", "img"):
            shutil.copytree(self.assets / folder, self.out / folder, dirs_exist_ok=True)
        js = (self.assets / "js/search.js").read_text(encoding="utf-8")
        for section, key in (("methods", "request"), ("types", "type"), ("constructors", "constructor")):
            entries = sorted(self.search[section])
            js = js.replace("{%s_names}" % key, json.dumps([n for n, _ in entries])[1:-1])
            js = js.replace("{%s_urls}" % key, json.dumps([u for _, u in entries])[1:-1])
        (self.out / "js").mkdir(parents=True, exist_ok=True)
        (self.out / "js/search.js").write_text(js, encoding="utf-8")
        shutil.copy(Path(__file__).with_name("code.js"), self.out / "js/code.js")

    def build(self):
        shutil.rmtree(self.out, ignore_errors=True)
        seen = {}
        for o in self.objs:
            rel = url("methods" if o.is_method else "constructors", o.name)
            if seen.setdefault(rel, o.name) != o.name:
                raise SystemExit(f"URL collision: {seen[rel]} and {o.name}")
            self.object_page(o)
        for name, cons in self.types.items():
            self.type_page(name, cons)
        self.indexes()
        self.root()
        self.assets_and_search()
        print(f"{self.lib.key}: layer {self.layer}, {len(self.methods)} methods, "
              f"{len(self.cons)} constructors, {len(self.types)} types, {len(self.skipped)} not generated")


def main():
    p = argparse.ArgumentParser()
    p.add_argument("lib", choices=["ferogram", "ferogram-py"])
    p.add_argument("--schema", required=True)
    p.add_argument("--assets", required=True, help="Telethon's telethon_generator/data/html")
    p.add_argument("--out", required=True)
    p.add_argument("--rev", default="", help="ferogram commit the examples are pinned to")
    p.add_argument("--repo", help="ferogram-py checkout")
    p.add_argument("--rust-out", help="OUT_DIR of the built ferogram-tl-types")
    a = p.parse_args()
    lib = Python(a.repo, a.schema) if a.lib == "ferogram-py" else Rust(a.rust_out, a.rev)
    layer, objs = parse_schema(a.schema)
    Site(lib, layer, objs, a.assets, a.out).build()


if __name__ == "__main__":
    main()
