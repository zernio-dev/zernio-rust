import pathlib
import re
import sys

root = pathlib.Path(__file__).resolve().parent.parent

V2_DEPENDENCIES = {
    "reqwest-middleware": '{ version = "^0.5", features = ["json", "multipart", "query", "form"], optional = true }',
    "async-trait": '{ version = "^0.1", optional = true }',
    "anyhow": '{ version = "^1.0", optional = true }',
    "http": '{ version = "^1.0", optional = true }',
    "uuid": '{ version = "^1.8", features = ["serde", "v4"] }',
    "serde_with": '{ version = "^3.8", default-features = false, features = ["base64", "std", "macros"] }',
    "serde_repr": '"^0.1"',
}
MODULE_FEATURES = {
    "v1": "[]",
    "v2": '["dep:reqwest-middleware", "dep:async-trait", "dep:anyhow", "dep:http"]',
}
V2_DEV_DEPENDENCIES = {
    "tokio": '{ version = "^1.46.0", features = ["macros", "rt-multi-thread", "net", "io-util"] }',
}


def add_table_entries(manifest, *, table, entries):
    header = f"[{table}]"
    if header not in manifest:
        manifest = manifest.rstrip("\n") + f"\n\n{header}\n"
    start = manifest.index(header) + len(header)
    following = re.search(r"^\[", manifest[start:], flags=re.MULTILINE)
    end = start + following.start() if following else len(manifest)
    section = manifest[start:end].rstrip("\n") + "\n"
    for name, spec in entries.items():
        if re.search(rf"^{re.escape(name)}\s*=", section, flags=re.MULTILINE):
            continue
        section += f"{name} = {spec}\n"
    if following:
        section += "\n"
    return manifest[:start] + section + manifest[end:]


def add_default_feature(manifest, feature):
    match = re.search(r"^default = \[(.*)\]$", manifest, flags=re.MULTILINE)
    if not match:
        sys.exit("Cargo.toml has no default feature list")
    features = [item.strip() for item in match.group(1).split(",") if item.strip()]
    if f'"{feature}"' not in features:
        features.append(f'"{feature}"')
    return manifest[: match.start()] + f"default = [{', '.join(features)}]" + manifest[match.end() :]


def wire_manifest():
    path = root / "Cargo.toml"
    manifest = path.read_text()
    manifest = add_table_entries(manifest, table="dependencies", entries=V2_DEPENDENCIES)
    manifest = add_table_entries(manifest, table="features", entries=MODULE_FEATURES)
    manifest = add_default_feature(manifest, "v1")
    manifest = add_table_entries(manifest, table="dev-dependencies", entries=V2_DEV_DEPENDENCIES)
    path.write_text(manifest)


def gate_module(source, *, module, feature):
    gated = f'#[cfg(feature = "{feature}")]\npub mod {module};'
    if gated in source:
        return source
    if re.search(rf"^pub mod {module};$", source, flags=re.MULTILINE):
        return re.sub(rf"^pub mod {module};$", gated, source, count=1, flags=re.MULTILINE)
    return source.rstrip("\n") + "\n" + gated + "\n"


def wire_lib():
    path = root / "src" / "lib.rs"
    source = path.read_text()
    source = gate_module(source, module="apis", feature="v1")
    source = gate_module(source, module="models", feature="v1")
    source = gate_module(source, module="v2", feature="v2")
    path.write_text(source)


def wire_readme():
    path = root / "README.md"
    readme = path.read_text()
    section = (root / "scripts" / "readme-v2.md").read_text().rstrip("\n") + "\n\n"
    marker = "## Documentation for API Endpoints"
    if section.splitlines()[0] in readme.splitlines():
        return
    if marker not in readme:
        sys.exit("README.md has no '## Documentation for API Endpoints' heading to place the v2 section before")
    path.write_text(readme.replace(marker, section + marker, 1))


wire_manifest()
wire_lib()
wire_readme()
