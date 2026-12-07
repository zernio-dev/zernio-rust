import pathlib
import re
import sys

root = pathlib.Path(__file__).resolve().parent.parent

V2_DEPENDENCIES = {
    "reqwest-middleware": '{ version = "^0.5", features = ["json", "multipart", "query", "form"] }',
    "async-trait": '"^0.1"',
    "anyhow": '"^1.0"',
    "http": '"^1.0"',
    "uuid": '{ version = "^1.8", features = ["serde", "v4"] }',
    "serde_with": '{ version = "^3.8", default-features = false, features = ["base64", "std", "macros"] }',
    "serde_repr": '"^0.1"',
}
V2_DEV_DEPENDENCIES = {
    "tokio": '{ version = "^1.46.0", features = ["macros", "rt-multi-thread", "net", "io-util"] }',
}


def add_table_entries(manifest, table, entries):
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


def wire_manifest():
    path = root / "Cargo.toml"
    manifest = path.read_text()
    manifest = add_table_entries(manifest, "dependencies", V2_DEPENDENCIES)
    manifest = add_table_entries(manifest, "dev-dependencies", V2_DEV_DEPENDENCIES)
    path.write_text(manifest)


def wire_lib():
    path = root / "src" / "lib.rs"
    source = path.read_text()
    if not re.search(r"^pub mod v2;$", source, flags=re.MULTILINE):
        path.write_text(source.rstrip("\n") + "\npub mod v2;\n")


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
