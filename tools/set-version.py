#!/usr/bin/env python3
"""Stamp the release version into Cargo.toml and Cargo.lock before a CI build."""
import re
import sys

new = sys.argv[1].lstrip("v")
if not re.fullmatch(r"\d+\.\d+\.\d+", new):
    sys.exit(f"not a version: {new}")

toml = open("Cargo.toml", encoding="utf-8", newline="").read()
old = re.search(r'^version = "([^"]+)"', toml, re.M).group(1)
toml = toml.replace(f'version = "{old}"', f'version = "{new}"', 1)
open("Cargo.toml", "w", encoding="utf-8", newline="").write(toml)

# Only this workspace's own crates: they have no "source" line in the lock file.
blocks = open("Cargo.lock", encoding="utf-8", newline="").read().split("[[package]]")
for i, block in enumerate(blocks):
    if "\nsource = " not in block:
        blocks[i] = block.replace(f'version = "{old}"', f'version = "{new}"')
open("Cargo.lock", "w", encoding="utf-8", newline="").write("[[package]]".join(blocks))
print(f"version {old} -> {new}")
