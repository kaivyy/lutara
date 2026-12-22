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
    contracts = {}
    in_contract_table = False
    for line in (ROOT / "docs/api-design-guidelines.md").read_text().splitlines():
        if line.startswith("| API | Semantics |"):
            in_contract_table = True
            continue
        if not line.startswith("|"):
            in_contract_table = False
        if in_contract_table and line.startswith("| "):
            api, roles, interaction, cost = (v.strip() for v in line[1:-1].split("|"))
            if api in contracts:
                raise ValueError(f"duplicate contract: {api}")
            contracts[api] = dict(semantics=roles, interaction=interaction, cost=cost)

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
            entry["kind"] = "deferred"
            if decision != "deferred":
                raise ValueError(term)
            continue
        if decision in {"new", "enhanced"} and api not in contracts:
            raise ValueError(f"missing interaction contract: {api}")
        if api in contracts:
            entry.update(contracts[api])
        entry["contract_version"] = (
            "0.1.0-dev.6" if behavior.startswith("**Added in 0.1.0-dev.6.**")
            else "unreleased" if behavior.startswith("**Unreleased entry point.**")
            else "0.1.0-dev.5" if api in contracts else "0.1.0-dev.4"
        )
        prefix = api.split("::")[0]
        feature = {"visual": "visualization", "Canvas": "visualization", "editor": "editor",
                   "viewport": "viewport-3d", "CustomPaint": "visualization or cpu-headless or desktop-cpu or desktop-gpu"}.get(prefix, "default")
        symbol = api.split("::", 1)[1] if prefix in {"workspace","editor","plot","visual","viewport"} else api
        receiver = symbol.split("::")[0]
        if decision == "composed":
            kind = "recipe"
        elif prefix in {"editor", "plot", "visual", "viewport", "workspace"}:
            kind = "model or drawing operation"
        elif receiver in {"Column", "Row", "List", "Overlay"} and "::new" not in symbol:
            kind = "composition"
        elif receiver in {"Stack", "Column", "Row", "Canvas", "CustomPaint", "Icon", "WindowChrome", "WindowAction"}:
            kind = "primitive"
        else:
            kind = "control or view"
        entry.update(kind=kind, canonical=receiver, state="application-owned committed values")
        places = index[symbol]
        if len(places) != 1:
            raise ValueError((api,places))
        file, line_no = places[0]
        text = (ROOT / file).read_text().splitlines()
        start = line_no - 1
        declaration = text[start]
        if "fn " in declaration:
            declaration = " ".join(text[start:start+16])
        signature = " ".join(declaration.split("{", 1)[0].split())
        doc = []
        while start and text[start-1].lstrip().startswith("///"):
            start -= 1
            doc.append(text[start].strip()[3:].strip())
        patterns = [symbol]
        if "::" in symbol and not symbol.endswith("::new"):
            patterns.append("." + symbol.split("::")[-1] + "(")
        entry.update(owner=file.split("/")[1] if file.startswith("crates/") else "lutara",
                     rustdoc=" ".join(reversed(doc)))
        entry.update(api="lutara::"+api, feature=feature, source=file, line=line_no,
                     signature=signature, references=[p for p,s in examples.items() if any(k in s for k in patterns)])
    unused = set(contracts) - {v["api"].removeprefix("lutara::") for v in result.values() if "api" in v}
    if unused:
        raise ValueError(f"unknown contract entries: {sorted(unused)}")
    if not result:
        raise ValueError("empty catalog")
    for entry in result.values():
        if "api" in entry:
            entry["related_terms"] = [k for k, other in result.items()
                                      if other is not entry and other.get("api") == entry["api"]]
    return result


if __name__ == "__main__":
    print(json.dumps(catalog(), indent=2, ensure_ascii=False))
