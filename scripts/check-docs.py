"""Check local documentation links and mirrored public guide paths."""

from pathlib import Path
import re
import subprocess

root = Path(__file__).resolve().parents[1]
paths = subprocess.check_output(
    ["git", "-C", str(root), "ls-files", "-z"]
).decode().split("\0")
errors = []
references = 0
for name in filter(None, paths):
    file = root / name
    if file.suffix != ".md" and file.name != "llms.txt":
        continue
    for link in re.findall(r"\]\(([^)]+)\)", file.read_text(encoding="utf-8")):
        if "://" in link or link.startswith("#"):
            continue
        references += 1
        if not (file.parent / link.split("#", 1)[0]).exists():
            errors.append(f"{name}: {link}")
en = root / "docs/public/en"
es = root / "docs/public/es"
english = {p.relative_to(en) for p in en.rglob("*.md")}
spanish = {p.relative_to(es) for p in es.rglob("*.md")}
if not english or english != spanish:
    errors.append("Public documentation paths do not match")
if errors:
    raise SystemExit("\n".join(errors))
print(f"PASS: {references} local references")
print(f"PASS: {len(english)} mirrored bilingual documents")
