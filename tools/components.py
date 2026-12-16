"""Validate the catalog against source declarations and emit a portable search index.

This is a source locator. Compilation of examples and integration tests remains
the check for visibility, conditional exports and behavior.
"""
from pathlib import Path
import collections
import json
import re

ROOT = Path(__file__).resolve().parents[1]


def declarations():
    index = collections.defaultdict(list)
    files = sorted((ROOT / "crates").glob("*/src/**/*.rs")) + sorted((ROOT / "src/visual").glob("*.rs"))
    for path in files:
        source = path.read_text()
        owner = ""
        for line_no, line in enumerate(source.splitlines(), 1):
            if line.startswith("}"):
                owner = ""
            impl = re.match(r"impl(?:<.*?>)? (\w+)", line)
            if impl:
                owner = impl[1]
            declaration = re.match(r"\s*pub (?:const )?(fn|struct|enum|trait) (\w+)", line)
            if not declaration:
                continue
            kind, name = declaration.groups()
            key = f"{owner}::{name}" if owner and kind == "fn" else name
            index[key].append((str(path.relative_to(ROOT)), line_no))
    return index


def catalog():
    index = declarations()
    result = {}
    examples = {str(p.relative_to(ROOT)): p.read_text() for folder in ("examples", "tests")
                for p in sorted((ROOT / folder).rglob("*.rs"))}
    for line in (ROOT / "docs/component-catalog.md").read_text().splitlines():
        if line.startswith("## "):
            category = line[3:]
        if not line.startswith("| ") or line.startswith("| Search term"):
            continue
        term, api, decision, behavior = (v.strip() for v in line[1:-1].split("|"))
        words = re.sub(r"([A-Z]+)([A-Z][a-z])", r"\1_\2", term)
        key = re.sub(r"([a-z])([A-Z0-9])", r"\1_\2", words).lower()
        if key in result or not re.fullmatch("[a-z][a-z0-9_]*", key):
            raise ValueError(key)
        entry = dict(name=term, category=category, decision=decision, behavior=behavior)
        result[key] = entry
        if api == "-":
            if decision != "deferred":
                raise ValueError(term)
            continue
        prefix = api.split("::")[0]
        feature = {"visual": "visualization", "Canvas": "visualization", "editor": "editor",
                   "viewport": "viewport-3d", "CustomPaint": "cpu-headless or desktop-cpu or desktop-gpu"}.get(prefix, "default")
        symbol = api.split("::", 1)[1] if prefix in {"workspace","editor","plot","visual","viewport"} else api
        places = index[symbol]
        if len(places) != 1:
            raise ValueError((api,places))
        file, line_no = places[0]
        text = (ROOT / file).read_text().splitlines()
        signature = " ".join(" ".join(text[line_no-1:line_no+15]).split("{",1)[0].split(";")[0].split())
        entry.update(api="lutara::"+api, feature=feature, source=file, line=line_no,
                     signature=signature, references=[p for p,s in examples.items() if symbol in s])
    if not result:
        raise ValueError("empty catalog")
    return result


if __name__ == "__main__":
    print(json.dumps(catalog(), indent=2, ensure_ascii=False))
