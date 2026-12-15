#!/usr/bin/env python3
"""Dump the public surface of a generated SIRIUS SDK to a normalized JSON snapshot.

The snapshot is what ``sdk_compat_check.py`` diffs. It deliberately contains only what a user can
touch - classes, public methods and their parameter order, model fields with their wire aliases,
enum constants and their values, package exports - and no timestamps, versions or generator noise
inside the body, so a diff is about the surface and nothing else.

Every API method is joined back to the operation it calls, using the ``METHOD`` + resource path that
both generators embed in the request code. That join is exact and survives generator renaming, which
matters because the whole point of this snapshot is to catch generator induced renames. The spec is
then asked whether that operation was marked unstable ([EXPERIMENTAL] / [INTERNAL] / [DEPRECATED] /
``deprecated: true`` / an operationId ending in "Experimental"); the flag is stored in the snapshot,
so the committed baseline carries the *previous* release's markers - exactly what the policy asks
about when something disappears.

Usage:
    sdk_symbols.py python -o .updater/api/sdk-surface-python.json
    sdk_symbols.py r      -o .updater/api/sdk-surface-r.json
    sdk_symbols.py rust   -o .updater/api/sdk-surface-rust.json
"""
from __future__ import annotations

import argparse
import ast
import json
import os
import re
import subprocess
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)

from api_compat_check import _closure, is_unstable, operations, refs, stable_reachable  # noqa: E402

SNAPSHOT_VERSION = 1

# A parser that silently stops matching would report the whole SDK as removed. Refuse to write a
# snapshot that is obviously the result of a broken extraction rather than of a shrinking SDK.
MIN_CLASSES = 40


# --------------------------------------------------------------------------- spec side

def load(path: str) -> dict:
    with open(path, encoding="utf-8") as handle:
        return json.load(handle)


def operation_index(spec: dict) -> dict[str, dict]:
    """"POST /api/..." -> {operationId, unstable}"""
    out = {}
    for key, op in operations(spec).items():
        out[key] = {"operation_id": op["operationId"], "unstable": is_unstable(op)}
    return out


def schema_index(spec: dict) -> dict[str, dict]:
    """schema name -> stability

    ``unstable``: reachable only from operations marked unstable, so the model class exists solely
    for endpoints users were told not to rely on. ``orphan``: not reachable from any operation -
    generator noise that the SDKs regain and lose without anything in the API changing.
    """
    stable = stable_reachable(spec)
    unstable_seeds: set[str] = set()
    for op in operations(spec).values():
        if is_unstable(op):
            refs(op, unstable_seeds)
    from_unstable = _closure(spec, unstable_seeds)
    out = {}
    for name in ((spec.get("components") or {}).get("schemas") or {}):
        reachable_stable = name in stable
        out[name] = {"unstable": not reachable_stable and name in from_unstable,
                     "orphan": not reachable_stable and name not in from_unstable}
    return out


# --------------------------------------------------------------------------- python side

def _params(node: ast.FunctionDef) -> list[dict]:
    args = node.args
    out: list[dict] = []
    positional = list(args.posonlyargs) + list(args.args)
    defaults = list(args.defaults)
    first_default = len(positional) - len(defaults)
    for index, arg in enumerate(positional):
        if arg.arg in ("self", "cls"):
            continue
        out.append({"name": arg.arg, "required": index < first_default, "kind": "positional"})
    if args.vararg:
        out.append({"name": "*" + args.vararg.arg, "required": False, "kind": "vararg"})
    for arg, default in zip(args.kwonlyargs, args.kw_defaults):
        out.append({"name": arg.arg, "required": default is None, "kind": "keyword"})
    if args.kwarg:
        out.append({"name": "**" + args.kwarg.arg, "required": False, "kind": "kwarg"})
    return out


def _field(node: ast.AnnAssign) -> dict | None:
    """a pydantic model attribute: name, wire alias, annotation and whether it must be supplied"""
    if not isinstance(node.target, ast.Name):
        return None
    name = node.target.id
    if name.startswith("_") or name == "model_config":
        return None
    alias, required = None, node.value is None
    if isinstance(node.value, ast.Call) and getattr(node.value.func, "id", "") == "Field":
        keywords = {kw.arg: kw.value for kw in node.value.keywords}
        if "alias" in keywords and isinstance(keywords["alias"], ast.Constant):
            alias = keywords["alias"].value
        required = "default" not in keywords and not node.value.args
    return {"name": name, "alias": alias or name,
            "type": ast.unparse(node.annotation), "required": required}


def _request_targets(cls: ast.ClassDef) -> dict[str, dict]:
    """base method name -> {http_method, path}, read out of the generated ``_x_serialize`` bodies"""
    out: dict[str, dict] = {}
    for node in cls.body:
        if not isinstance(node, ast.FunctionDef):
            continue
        if not (node.name.startswith("_") and node.name.endswith("_serialize")):
            continue
        found: dict[str, str] = {}
        for call in ast.walk(node):
            if not isinstance(call, ast.Call):
                continue
            for keyword in call.keywords:
                if keyword.arg in ("method", "resource_path") and isinstance(keyword.value, ast.Constant):
                    found.setdefault(keyword.arg, keyword.value.value)
        if "method" in found and "resource_path" in found:
            out[node.name[1:-len("_serialize")]] = {"http_method": found["method"],
                                                    "path": found["resource_path"]}
    return out


def _origin_for(base: str, targets: dict[str, dict], ops: dict[str, dict]) -> dict | None:
    target = targets.get(base)
    if not target:
        return None
    key = f"{target['http_method'].upper()} {target['path']}"
    op = ops.get(key)
    return {"type": "operation", "endpoint": key,
            "operation_id": op["operation_id"] if op else None,
            "unstable": bool(op and op["unstable"])}


def _compat_aliases(path: str) -> list[tuple[str, str, str, list[str]]]:
    """(class, old name, new name, old parameters) declared in pysirius_compat.py

    The aliases are attached to the generated classes at import time, so ``ast`` alone does not see
    them - but they are public surface, and a snapshot without them would not notice when they are
    eventually deleted. Read the declaration instead of importing anything.
    """
    if not os.path.exists(path):
        return []
    tree = ast.parse(open(path, encoding="utf-8").read())
    out = []
    for node in tree.body:
        if not isinstance(node, ast.Assign):
            continue
        if not any(isinstance(t, ast.Name) and t.id.startswith("RENAMED_IN") for t in node.targets):
            continue
        for element in getattr(node.value, "elts", []):
            values = getattr(element, "elts", [])
            if len(values) != 4 or not isinstance(values[0], ast.Name):
                continue
            params = [c.value for c in getattr(values[3], "elts", [])
                      if isinstance(c, ast.Constant)]
            out.append((values[0].id, values[1].value, values[2].value, params))
    return out


def _variants(path: str) -> list[str]:
    if not os.path.exists(path):
        return [""]
    tree = ast.parse(open(path, encoding="utf-8").read())
    for node in tree.body:
        if isinstance(node, ast.Assign) and any(
                isinstance(t, ast.Name) and t.id == "VARIANTS" for t in node.targets):
            return [c.value for c in getattr(node.value, "elts", []) if isinstance(c, ast.Constant)]
    return [""]


def extract_python(root: str, extra: list[str], spec: dict) -> dict:
    ops, schemas = operation_index(spec), schema_index(spec)
    classes: dict[str, dict] = {}
    exports: list[str] = []

    files = [(os.path.join(root, "api", name), "api")
             for name in sorted(os.listdir(os.path.join(root, "api"))) if name.endswith(".py")]
    files += [(os.path.join(root, "models", name), "model")
              for name in sorted(os.listdir(os.path.join(root, "models"))) if name.endswith(".py")]
    files += [(os.path.join(root, name), "core")
              for name in ("api_client.py", "api_response.py", "configuration.py", "exceptions.py",
                           "rest.py")]
    files += [(path, "handwritten") for path in extra]

    for path, kind in files:
        if not os.path.exists(path):
            continue
        tree = ast.parse(open(path, encoding="utf-8").read())
        if os.path.basename(path) == "__init__.py":
            continue
        for cls in tree.body:
            if not isinstance(cls, ast.ClassDef) or cls.name.startswith("_"):
                continue
            bases = [ast.unparse(base) for base in cls.bases]
            is_enum = any(base.endswith("Enum") for base in bases)
            targets = _request_targets(cls) if kind == "api" else {}

            methods, fields, members = {}, {}, {}
            for node in cls.body:
                if isinstance(node, ast.FunctionDef):
                    if node.name.startswith("_") and node.name != "__init__":
                        continue
                    base = node.name
                    for suffix in ("_with_http_info", "_without_preload_content"):
                        if base.endswith(suffix):
                            base = base[:-len(suffix)]
                    methods[node.name] = {"params": _params(node),
                                          "origin": _origin_for(base, targets, ops)}
                elif isinstance(node, ast.AnnAssign):
                    field = _field(node)
                    if field:
                        fields[field["name"]] = field
                elif is_enum and isinstance(node, ast.Assign):
                    for target in node.targets:
                        if isinstance(target, ast.Name) and isinstance(node.value, ast.Constant):
                            members[target.id] = node.value.value

            classes[cls.name] = {
                "kind": "enum" if is_enum else kind,
                "bases": bases,
                "methods": methods,
                "fields": fields,
                "enum_members": members,
                "origin": ({"type": "schema", "name": cls.name,
                            "unstable": schemas[cls.name]["unstable"],
                            "orphan": schemas[cls.name]["orphan"]}
                           if cls.name in schemas else None),
            }

    compat = os.path.join(root, "pysirius_compat.py")
    for cls_name, old_name, new_name, old_parameters in _compat_aliases(compat):
        cls = classes.get(cls_name)
        if not cls:
            continue
        for variant in _variants(compat):
            old, new = old_name + variant, new_name + variant
            if new not in cls["methods"] or old in cls["methods"]:
                continue
            # the wrapper forwards **kwargs, so the generator's own request options
            # (_request_timeout, _headers, ...) still reach the new method
            options = [p for p in cls["methods"][new]["params"] if p["name"].startswith("_")]
            cls["methods"][old] = {
                "params": [{"name": name, "required": index == 0, "kind": "positional"}
                           for index, name in enumerate(old_parameters)] + options,
                "origin": cls["methods"][new].get("origin"),
                "deprecated_alias_for": new,
            }

    init = os.path.join(root, "__init__.py")
    if os.path.exists(init):
        for node in ast.walk(ast.parse(open(init, encoding="utf-8").read())):
            if isinstance(node, ast.Assign) and any(
                    isinstance(t, ast.Name) and t.id == "__all__" for t in node.targets):
                exports = [e.value for e in node.value.elts if isinstance(e, ast.Constant)]

    return {"classes": classes, "exports": sorted(set(exports))}


# --------------------------------------------------------------------------- r side

def extract_r(root: str, extra: list[str], spec: dict) -> dict:
    ops, schemas = operation_index(spec), schema_index(spec)
    files = [os.path.join(root, "R", name)
             for name in sorted(os.listdir(os.path.join(root, "R"))) if name.endswith(".R")]
    files += [os.path.join(root, "NAMESPACE")]
    files += [path for path in extra if os.path.exists(path)]

    script = os.path.join(HERE, "sdk_symbols_r.R")
    raw = subprocess.run(["Rscript", script, *files], capture_output=True, text=True)
    if raw.returncode != 0:
        # Most likely the generated R does not parse - the raw generator output only becomes valid R
        # after client-api_r/patches/list_syntax_fix.sh has run. Say so instead of dumping a traceback.
        raise SystemExit(f"ERROR: the R surface extractor could not parse the generated package.\n"
                         f"Run it after the R patch scripts (patches/list_syntax_fix.sh); if a "
                         f"generator upgrade produced R that no longer parses, that is itself the "
                         f"finding.\n\n{raw.stderr.strip()}")
    if raw.stderr.strip():
        print(raw.stderr.strip(), file=sys.stderr)
    parsed = json.loads(raw.stdout)

    classes: dict[str, dict] = {}
    for name, cls in (parsed["classes"] or {}).items():
        raw_methods = cls.get("methods") or {}
        if isinstance(raw_methods, list):  # base R writes an empty named list as []
            raw_methods = {}
        methods = {}
        for method_name, method in raw_methods.items():
            # the thin wrapper delegates to the WithHttpInfo variant that holds the request details
            source = method
            if not source.get("path") and method.get("delegates_to"):
                source = raw_methods.get(method["delegates_to"], method)
            origin = None
            if source.get("path") and source.get("http_method"):
                key = f"{source['http_method'].upper()} {source['path']}"
                op = ops.get(key)
                origin = {"type": "operation", "endpoint": key,
                          "operation_id": op["operation_id"] if op else None,
                          "unstable": bool(op and op["unstable"])}
            methods[method_name] = {
                "params": [{"name": p["name"], "required": bool(p.get("required")),
                            "kind": "positional"} for p in method.get("params") or []],
                "origin": origin,
            }
        is_api = any(m.get("origin") for m in methods.values())
        classes[name] = {
            "kind": "api" if is_api else ("model" if name in schemas else "core"),
            "bases": ["R6Class"],
            "methods": methods,
            "fields": {field: {"name": field, "alias": field, "type": None, "required": False}
                       for field in (cls.get("fields") or [])},
            "enum_members": {},
            "origin": ({"type": "schema", "name": name, "unstable": schemas[name]["unstable"],
                        "orphan": schemas[name]["orphan"]} if name in schemas else None),
        }
    return {"classes": classes, "exports": sorted(set(parsed.get("exports") or []))}


# --------------------------------------------------------------------------- rust side
#
# Rust has no keyword arguments: every parameter of a generated API method is positional and has to
# be passed, Option or not. So all Rust parameters are recorded as required - a new optional query
# parameter in the spec is a new argument every caller has to add, and the check reports it as
# breaking. Parameter and return types are recorded as well, because a changed type also stops
# existing calls from compiling.

def _rust_mask(text: str) -> str:
    """the source with comments and the contents of string and char literals blanked out

    Offsets stay the same, so structure (braces, commas, keywords) can be found in the masked text
    and attribute values read from the original at the same position.
    """
    out = list(text)
    i, n = 0, len(text)

    def blank(start: int, end: int) -> None:
        for k in range(start, end):
            if out[k] != "\n":
                out[k] = " "

    while i < n:
        c = text[i]
        if text.startswith("//", i):
            end = text.find("\n", i)
            end = n if end < 0 else end
            blank(i, end)
            i = end
        elif text.startswith("/*", i):
            end = text.find("*/", i + 2)
            end = n if end < 0 else end + 2
            blank(i, end)
            i = end
        elif c == "r" and re.match(r'r(#*)"', text[i:i + 10]) and not (text[i - 1:i].isalnum() or text[i - 1:i] == "_"):
            hashes = re.match(r'r(#*)"', text[i:]).group(1)
            close = '"' + hashes
            end = text.find(close, i + 2 + len(hashes))
            end = n if end < 0 else end
            blank(i + 2 + len(hashes), end)
            i = end + len(close)
        elif c == '"':
            j = i + 1
            while j < n and text[j] != '"':
                j += 2 if text[j] == "\\" else 1
            blank(i + 1, j)
            i = j + 1
        elif c == "'" and re.match(r"'(\\.[^']*|[^\\'])'", text[i:i + 12]):
            end = i + re.match(r"'(\\.[^']*|[^\\'])'", text[i:]).end()
            blank(i + 1, end - 1)
            i = end
        else:
            i += 1
    return "".join(out)


_PAIRS = {"{": "}", "(": ")", "[": "]", "<": ">"}


def _rust_close(masked: str, start: int) -> int:
    """index just past the bracket that closes the one at ``start``"""
    opening, closing = masked[start], _PAIRS[masked[start]]
    depth = 0
    for k in range(start, len(masked)):
        ch = masked[k]
        if ch == "-" and masked[k + 1:k + 2] == ">":  # the arrow of a return type is no bracket
            continue
        if ch == ">" and opening == "<" and masked[k - 1] == "-":
            continue
        if ch == opening:
            depth += 1
        elif ch == closing:
            depth -= 1
            if depth == 0:
                return k + 1
    raise ValueError(f"unbalanced {opening!r} at offset {start}")


def _rust_split(masked: str, start: int, end: int) -> list[tuple[int, int]]:
    """spans of the comma separated parts between start and end, at bracket depth 0"""
    parts, depth, begin = [], 0, start
    for k in range(start, end):
        ch = masked[k]
        if ch in "([{" or (ch == "<" and masked[k + 1:k + 2] != "="):
            depth += 1
        elif ch in ")]}" or (ch == ">" and masked[k - 1] != "-"):
            depth -= 1
        elif ch == "," and depth == 0:
            parts.append((begin, k))
            begin = k + 1
    if masked[begin:end].strip():
        parts.append((begin, end))
    return parts


def _rust_type(text: str) -> str:
    """a type with lifetimes and whitespace normalized away, so lifetime renames are no change"""
    text = re.sub(r"'\w+\s*\+?\s*", "", text)
    text = re.sub(r"\s+", " ", text).strip()
    text = re.sub(r"\s*([<>(),&:\[\]])\s*", r"\1", text)
    return text.replace(",", ", ")


def _rust_functions(text: str, masked: str, start: int, end: int, public_only: bool) -> dict[str, dict]:
    """fn name -> {params, returns, body: (start, end) | None} for the fns directly in the span"""
    out = {}
    pattern = re.compile(r"(?m)^[ \t]*(pub(?:\([\w ]+\))?\s+)?(?:async\s+)?(?:unsafe\s+)?fn\s+(\w+)")
    for match in pattern.finditer(masked, start, end):
        if public_only and not match.group(1):
            continue
        k = match.end()
        if masked[k] == "<":
            k = _rust_close(masked, k)
        paren = masked.index("(", k)
        close = _rust_close(masked, paren)
        params = []
        for p_start, p_end in _rust_split(masked, paren + 1, close - 1):
            param = masked[p_start:p_end].strip()
            if re.fullmatch(r"&?\s*('\w+\s+)?(mut\s+)?self", param) or ":" not in param:
                continue
            name, kind = param.split(":", 1)
            params.append({"name": name.strip().removeprefix("mut ").strip(), "required": True,
                           "kind": "positional", "type": _rust_type(kind)})
        body_or_end = re.compile(r"[{;]").search(masked, close)
        signature_tail = masked[close:body_or_end.start()]
        returns = signature_tail.split("->", 1)[1].split(" where ")[0] if "->" in signature_tail else "()"
        body = None
        if body_or_end.group() == "{":
            body = (body_or_end.start(), _rust_close(masked, body_or_end.start()))
        out[match.group(2)] = {"params": params, "returns": _rust_type(returns), "body": body}
    return out


def _rust_endpoint(text: str, body: tuple[int, int] | None) -> str | None:
    """"METHOD /path" of a generated request function, read out of its body"""
    if not body:
        return None
    code = text[body[0]:body[1]]
    path = re.search(r'format!\("\{\}(/[^"]*)"', code)
    method = re.search(r"reqwest::Method::([A-Z]+)", code)
    if not (path and method):
        return None
    return f"{method.group(1)} {path.group(1)}"


def _rust_attribute(text: str, name: str) -> str | None:
    match = re.search(name + r'\s*=\s*"([^"]*)"', text)
    return match.group(1) if match else None


def extract_rust(root: str, spec: dict) -> dict:
    ops, schemas = operation_index(spec), schema_index(spec)
    src = os.path.join(root, "src")
    files = [(os.path.join(src, "apis", name), "core" if name in ("mod.rs", "configuration.rs") else "api")
             for name in sorted(os.listdir(os.path.join(src, "apis"))) if name.endswith(".rs")]
    files += [(os.path.join(src, "models", name), "model")
              for name in sorted(os.listdir(os.path.join(src, "models")))
              if name.endswith(".rs") and name != "mod.rs"]
    files += [(os.path.join(src, name), "handwritten")
              for name in ("sirius_sdk.rs", "sirius_api.rs", "non_finite.rs")]

    classes: dict[str, dict] = {}
    endpoints: dict[str, dict[str, str]] = {}  # trait -> fn -> endpoint, from `impl Trait for Client`

    # the generator camel cases acronyms: schema DBLink becomes struct DbLink
    schema_names = {name.lower(): name for name in schemas}

    def origin_of(name: str) -> dict | None:
        schema = schema_names.get(name.lower())
        if schema is None:
            return None
        return {"type": "schema", "name": schema, "unstable": schemas[schema]["unstable"],
                "orphan": schemas[schema]["orphan"]}

    for path, kind in files:
        if not os.path.exists(path):
            continue
        text = open(path, encoding="utf-8").read().replace("\r\n", "\n")
        masked = _rust_mask(text)
        module = os.path.splitext(os.path.relpath(path, src))[0].replace(os.sep, "::").removesuffix("::mod")

        for match in re.finditer(r"(?m)^pub (struct|enum|trait) (\w+)", masked):
            item, name = match.groups()
            brace = re.compile(r"[{;(]").search(masked, match.end())
            if brace.group() != "{":
                body = (brace.start() + 1, _rust_close(masked, brace.start()) - 1) if brace.group() == "(" else None
            else:
                body = (brace.start() + 1, _rust_close(masked, brace.start()) - 1)
            is_error = kind == "api" and item == "enum"
            cls = classes.setdefault(name, {
                "kind": ("api" if item == "trait" and kind == "api" else
                         "error" if is_error else
                         "core" if kind == "api" else
                         "enum" if item == "enum" and kind == "model" else
                         "model" if kind == "model" else kind),
                "bases": [item], "methods": {}, "fields": {}, "enum_members": {},
                "origin": origin_of(name) if kind == "model" else None,
            })
            if not body:
                continue
            if item == "struct" and brace.group() == "{":
                for f_start, f_end in _rust_split(masked, *body):
                    part = masked[f_start:f_end]
                    field = re.search(r"\bpub(?:\([\w ]+\))?\s+(?:r#)?(\w+)\s*:(.*)$", part, re.S)
                    if not field:
                        continue
                    field_type = _rust_type(field.group(2))
                    cls["fields"][field.group(1)] = {
                        "name": field.group(1),
                        "alias": _rust_attribute(text[f_start:f_end], "rename") or field.group(1),
                        "type": field_type, "required": not field_type.startswith("Option<")}
            elif item == "enum":
                for v_start, v_end in _rust_split(masked, *body):
                    part = re.sub(r"#\[.*?\]", "", masked[v_start:v_end], flags=re.S).strip()
                    variant = re.match(r"(\w+)", part)
                    if not variant:
                        continue
                    wire = _rust_attribute(text[v_start:v_end], "rename")
                    cls["enum_members"][variant.group(1)] = wire if wire is not None else _rust_type(part)
            elif item == "trait":
                for fn, signature in _rust_functions(text, masked, *body, public_only=False).items():
                    cls["methods"][fn] = {"params": signature["params"], "returns": signature["returns"],
                                          "origin": None}

        for match in re.finditer(r"(?m)^impl(?:<[^>{]*>)?\s+(?:([\w:]+)(?:<[^>{]*>)?\s+for\s+)?(\w+)", masked):
            trait, target = match.groups()
            brace = masked.index("{", match.end())
            body = (brace + 1, _rust_close(masked, brace) - 1)
            if trait:
                trait = trait.split("::")[-1]
                for fn, signature in _rust_functions(text, masked, *body, public_only=False).items():
                    endpoint = _rust_endpoint(text, signature["body"])
                    if endpoint:
                        endpoints.setdefault(trait, {})[fn] = endpoint
                continue
            if target not in classes:
                continue
            for fn, signature in _rust_functions(text, masked, *body, public_only=True).items():
                classes[target]["methods"][fn] = {"params": signature["params"],
                                                  "returns": signature["returns"], "origin": None}

        free = _rust_functions(text, masked, 0, len(masked), public_only=True)
        free = {fn: sig for fn, sig in free.items()
                if re.search(r"(?m)^pub(?:\([\w ]+\))?\s+(?:async\s+)?fn\s+" + fn + r"\b", masked)}
        if free:
            classes[f"mod {module}"] = {
                "kind": "module", "bases": ["mod"], "fields": {}, "enum_members": {}, "origin": None,
                "methods": {fn: {"params": sig["params"], "returns": sig["returns"], "origin": None}
                            for fn, sig in free.items()}}

    for trait, functions in endpoints.items():
        for fn, endpoint in functions.items():
            method = (classes.get(trait) or {}).get("methods", {}).get(fn)
            if method is None:
                continue
            op = ops.get(endpoint)
            method["origin"] = {"type": "operation", "endpoint": endpoint,
                                "operation_id": op["operation_id"] if op else None,
                                "unstable": bool(op and op["unstable"])}

    exports: list[str] = []
    lib = open(os.path.join(src, "lib.rs"), encoding="utf-8").read()
    for line in re.findall(r"(?m)^pub (?:mod|use) ([^;]+);", lib):
        line = line.strip()
        if "{" in line:
            exports += [name.strip() for name in line.split("{", 1)[1].rstrip("}").split(",") if name.strip()]
        else:
            exports.append(line.split("::")[-1].split(" as ")[-1].strip())
    return {"classes": classes, "exports": sorted(set(exports))}


# --------------------------------------------------------------------------- main

def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__,
                                     formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("language", choices=["python", "r", "rust"])
    parser.add_argument("-o", "--output", required=True)
    parser.add_argument("--repo-root", default=".")
    parser.add_argument("--spec", help="defaults to the docs the language is generated from")
    parser.add_argument("--min-classes", type=int, default=MIN_CLASSES,
                        help="abort if fewer classes are found; guards against a broken extractor")
    args = parser.parse_args()

    root = os.path.abspath(args.repo_root)
    if args.language == "python":
        spec_path = args.spec or os.path.join(root, ".updater/api/api-docs-enums.json")
        package = os.path.join(root, "client-api_python/generated/PySirius")
        extra = [os.path.join(root, "client-api_python", name)
                 for name in ("pysirius_sdk.py", "pysirius_api.py", "pysirius_helper.py")]
        spec = load(spec_path)
        surface = extract_python(package, extra, spec)
    elif args.language == "rust":
        spec_path = args.spec or os.path.join(root, ".updater/api/api-docs-enums.json")
        package = os.path.join(root, "client-api_rust/generated")
        spec = load(spec_path)
        surface = extract_rust(package, spec)
    else:
        spec_path = args.spec or os.path.join(root, ".updater/api/api-docs-strings.json")
        package = os.path.join(root, "client-api_r/generated")
        extra = [os.path.join(root, "client-api_r", name)
                 for name in ("rsirius_sdk.R", "rsirius_helper.R")]
        spec = load(spec_path)
        surface = extract_r(package, extra, spec)

    if len(surface["classes"]) < args.min_classes:
        print(f"ERROR: only {len(surface['classes'])} classes extracted from {package}; the "
              f"extractor is probably broken. Refusing to write a snapshot that would look like a "
              f"mass removal.", file=sys.stderr)
        return 2

    version_file = os.path.join(root, ".updater/api/packageVersion.txt")
    package_version = (open(version_file).read().strip()
                       if os.path.exists(version_file) else None)
    snapshot = {
        "snapshot_version": SNAPSHOT_VERSION,
        "language": args.language,
        "meta": {
            "package_version": package_version,
            "api_version": (spec.get("info") or {}).get("version"),
            "generator_version": generator_version(root, args.language),
        },
        **surface,
    }
    with open(args.output, "w", encoding="utf-8") as handle:
        json.dump(snapshot, handle, indent=1, sort_keys=True)
        handle.write("\n")
    print(f"{args.output}: {len(surface['classes'])} classes, "
          f"{sum(len(c['methods']) for c in surface['classes'].values())} methods, "
          f"{len(surface['exports'])} exports")
    return 0


def generator_version(root: str, language: str) -> str | None:
    """the generator pin lives in the workflow; read it there so an upgrade shows up in the diff"""
    workflow = os.path.join(root, ".github/workflows/NewUpdate.yml")
    if not os.path.exists(workflow):
        return None
    jar = {"python": "openapi-generator-cli-7.16.jar", "r": "openapi-generator-cli-7.10.jar",
           "rust": "openapi-generator-cli-7.27.jar"}[language]
    for line in open(workflow, encoding="utf-8"):
        if jar in line and "openapi-generator-cli/" in line:
            return line.split("openapi-generator-cli/")[1].split("/")[0]
    return None


if __name__ == "__main__":
    sys.exit(main())
