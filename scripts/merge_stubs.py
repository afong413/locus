"""Replace classes and functions in generated stubs with hand-written ones.

usage: merge_stubs.py [-h] package_dir overrides parent_mod

positional arguments:
  package_dir  e.g. python/locus/_locus
  overrides    e.g. stubs/locus/_locus
  parent_mod   package containing package_dir, e.g. "locus" for locus._locus

options:
  -h, --help   show this help message and exit
"""

import ast
from argparse import ArgumentParser
from collections.abc import Sequence
from dataclasses import dataclass
from pathlib import Path

TYPE_PARAMS = {
    f"{module}.{name}"
    for module in ("typing", "typing_extensions")
    for name in ("TypeVar", "ParamSpec", "TypeVarTuple")
}


def module_of(path: Path, parent: Path) -> tuple[str, ...]:
    parts = path.relative_to(parent).with_suffix("").parts
    if parts[-1] == "__init__":
        parts = parts[:-1]
    return parts


def target_path(module: tuple[str, ...], parent: Path) -> Path:
    package = parent / Path(*module)
    for candidate in (package.with_suffix(".pyi"), package / "__init__.pyi"):
        if candidate.exists():
            return candidate
    raise FileNotFoundError(f"no generated stub for {'.'.join(module)}")


def imported_names(body: Sequence[ast.stmt]) -> dict[str, str]:
    names = {}
    for n in body:
        if isinstance(n, ast.Import):
            for a in n.names:
                top = a.name.split(".")[0]
                names[a.asname or top] = a.name if a.asname else top
        elif isinstance(n, ast.ImportFrom) and n.level == 0:
            for a in n.names:
                names[a.asname or a.name] = f"{n.module}.{a.name}"
    return names


def make_import_relative(imp: ast.ImportFrom, module: tuple[str, ...], is_package: bool) -> None:
    if not is_package:
        module = module[:-1]
    if imp.level > 0:
        module = module[len(module) + 1 - imp.level :]
    target_parts = (imp.module or "").split(".")

    common_len = 0
    for c, t in zip(module, target_parts, strict=False):
        if c == t:
            common_len += 1
        else:
            break

    imp.module = ".".join(target_parts[common_len:]) or None
    if imp.level > 0:
        imp.level -= common_len
    elif common_len > 0:
        imp.level = len(module) - common_len + 1


def is_submodule(package: Path, name: str) -> bool:
    return (package / f"{name}.pyi").exists() or (package / name / "__init__.pyi").exists()


def qualified_name(node: ast.expr, names: dict[str, str]) -> str | None:
    if isinstance(node, ast.Name):
        return names.get(node.id)
    if isinstance(node, ast.Attribute):
        base = qualified_name(node.value, names)
        return f"{base}.{node.attr}" if base else None
    return None


def is_type_param(node: ast.stmt, names: dict[str, str]) -> bool:
    return (
        isinstance(node, ast.Assign)
        and isinstance(node.value, ast.Call)
        and qualified_name(node.value.func, names) in TYPE_PARAMS
    )


def is_docstring(node: ast.stmt) -> bool:
    return (
        isinstance(node, ast.Expr)
        and isinstance(node.value, ast.Constant)
        and isinstance(node.value.value, str)
    )


def first_line(node: ast.stmt) -> int:
    decorators = getattr(node, "decorator_list", [])
    return min([node.lineno, *(d.lineno for d in decorators)])


def lines_of(source: str, nodes: Sequence[ast.stmt]) -> str:
    lines = source.splitlines(keepends=True)
    return "".join(
        "".join(lines[first_line(n) - 1 : n.end_lineno]).rstrip("\n") + "\n" for n in nodes
    )


def merge(generated: Path, override: Path, module: tuple[str, ...]) -> str:
    g_is_package = generated.parts[-1] == "__init__.pyi"
    o_is_package = override.parts[-1] == "__init__.pyi"
    module_str = ".".join(module)

    source = generated.read_text(encoding="utf-8")
    body = ast.parse(source).body
    extra_source = override.read_text(encoding="utf-8")
    extra_body = ast.parse(extra_source).body
    names_in_scope = imported_names(extra_body)

    extra_imports = []
    rest = []
    replaced: dict[str, list[ast.stmt]] = {}
    for n in extra_body:
        if isinstance(n, ast.Import):
            names = []
            for a in n.names:
                if a.name == module_str:
                    raise ImportError("do not directly import the file you are overriding")
                if a.asname and a.name.startswith(module[0] + "."):
                    parts = a.name.split(".")
                    mod = ".".join(parts[:-1])
                    name = ast.alias(parts[-1], a.asname)
                    imp = ast.ImportFrom(mod, [name], 0)
                    make_import_relative(imp, module, g_is_package)
                    extra_imports.append(imp)
                    continue
                names.append(a)
            if names:
                n.names = names
                extra_imports.append(n)
        elif isinstance(n, ast.ImportFrom):
            if n.level > 0:
                n.level += g_is_package - o_is_package
                if n.level == 0:
                    raise ImportError(
                        "override is a package but the generated stub is a module: do not use "
                        "first-level relative imports"
                    )
            make_import_relative(n, module, g_is_package)
            imported = {a.name for a in n.names}
            if n.module is None and n.level == 1 + g_is_package and module[-1] in imported:
                raise ImportError("do not directly import the file you are overriding")
            if not g_is_package and n.level == 1 and n.module == module[-1]:
                if any(a.asname not in (None, a.name) for a in n.names):
                    raise ImportError("do not alias names from the file you are overriding")
                continue
            if g_is_package and n.level == 1 and n.module is None:
                n.names = [a for a in n.names if is_submodule(generated.parent, a.name)]
                if not n.names:
                    continue
            extra_imports.append(n)
        elif isinstance(n, ast.ClassDef | ast.FunctionDef):
            replaced.setdefault(n.name, []).append(n)
        elif is_type_param(n, names_in_scope):
            rest.append(n)
        else:
            raise RuntimeError(
                f"{override}:{n.lineno}: override file should only declare imports, classes, "
                "functions, and TypeVars"
            )

    head: list[ast.stmt] = []
    for i, n in enumerate(body):
        if isinstance(n, ast.Import | ast.ImportFrom) or (i == 0 and is_docstring(n)):
            head.append(n)
        else:
            break
    split = (head[-1].end_lineno or 0) if head else 0

    lines = source.splitlines(keepends=True)
    merged = lines[:split]
    merged.append("".join([ast.unparse(n) + "\n" for n in extra_imports]))
    merged.append("".join([ast.unparse(n) + "\n" for n in rest]))

    found = set()
    start = split
    for n in body:
        if isinstance(n, ast.ClassDef | ast.FunctionDef) and n.name in replaced:
            merged.extend(lines[start : first_line(n) - 1])
            if n.name not in found:
                merged.append(lines_of(extra_source, replaced[n.name]))
                found.add(n.name)
            start = n.end_lineno or n.lineno
    merged.extend(lines[start:])

    if missing := replaced.keys() - found:
        raise RuntimeError(f"cannot override items that do not exist: {missing}")

    return "".join(merged)


@dataclass(frozen=True)
class Args:
    package_dir: Path
    overrides: Path
    parent_mod: str


def main():
    parser = ArgumentParser(description=__doc__.split("\n\n", 1)[0])
    parser.add_argument("package_dir", type=Path, help="e.g. python/locus/_locus")
    parser.add_argument("overrides", type=Path, help="e.g. stubs/locus/_locus")
    parser.add_argument(
        "parent_mod", type=str, help='package containing package_dir, e.g. "locus" for locus._locus'
    )
    args = Args(**vars(parser.parse_args()))
    root = (*args.parent_mod.split("."), args.package_dir.resolve().name)
    to_write: dict[Path, str] = {}
    for override in sorted(args.overrides.rglob("*.pyi")):
        module = module_of(override, args.overrides)
        generated = target_path(module, args.package_dir)
        if generated in to_write:
            raise RuntimeError(f"multiple overrides for {generated}")
        to_write[generated] = merge(generated, override, (*root, *module))
    for path, merged in to_write.items():
        path.write_text(merged, encoding="utf-8")


if __name__ == "__main__":
    main()
