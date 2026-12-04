"""Combine Windows-target Cargo metadata with npm's runtime CycloneDX bill of materials."""
import json
from pathlib import Path
import sys

cargo_path, npm_path, destination = map(Path, sys.argv[1:])
cargo = json.loads(cargo_path.read_text(encoding="utf-8-sig"))
npm = json.loads(npm_path.read_text(encoding="utf-8-sig"))
packages = {package["id"]: package for package in cargo["packages"]}
nodes = {node["id"]: node for node in cargo["resolve"]["nodes"]}

# Start at the packaged desktop executable. Workspace-only tooling is excluded.
root = next(package["id"] for package in packages.values() if package["name"] == "genomeplus")
selected = set()
todo = [root]
while todo:
    package = todo.pop()
    if package in selected:
        continue
    selected.add(package)
    todo.extend(dep["pkg"] for dep in nodes[package]["deps"]
                if any(kind["kind"] != "dev" for kind in dep["dep_kinds"]))

def ref(package):
    return f'pkg:cargo/{package["name"]}@{package["version"]}'

components = {}
dependencies = {}
for identifier in sorted(selected):
    package = packages[identifier]
    component = {"bom-ref": ref(package), "name": package["name"], "version": package["version"],
                 "type": "application" if identifier == root else "library", "purl": ref(package)}
    if package["license"]:
        component["licenses"] = [{"expression": package["license"]}]
    components[ref(package)] = component
    dependencies[ref(package)] = sorted({ref(packages[dep["pkg"]]) for dep in nodes[identifier]["deps"]
                                         if dep["pkg"] in selected and
                                         any(kind["kind"] != "dev" for kind in dep["dep_kinds"])})

for component in npm["components"]:
    components[component["bom-ref"]] = component
for node in npm["dependencies"]:
    dependencies[node["ref"]] = node.get("dependsOn", [])
npm_root = npm["metadata"]["component"]
components[npm_root["bom-ref"]] = npm_root
dependencies[ref(packages[root])].append(npm_root["bom-ref"])
metadata = {"component": components.pop(ref(packages[root])),
            "properties": [{"name": "genomeplus:scope", "value": "Windows desktop build and bundled frontend"}]}
assert all(ref_id in components or ref_id == metadata["component"]["bom-ref"] for ref_id in dependencies)
document = {"bomFormat": "CycloneDX", "specVersion": "1.6", "version": 1, "metadata": metadata,
            "components": list(components.values()),
            "dependencies": [{"ref": dep, "dependsOn": refs} for dep, refs in dependencies.items()]}
destination.write_text(json.dumps(document, indent=2) + "\n", encoding="utf-8")
print(f"{len(components)} components")
