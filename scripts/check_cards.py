# Card checker (usage: python scripts/check_cards.py).
import fnmatch, json, pathlib, re, sys
root = pathlib.Path(__file__).resolve().parent.parent
cards = json.loads((root / "tasks/board.json").read_text(encoding="utf-8"))
errors, created, seen, sessions = [], [], set(), []

def made_earlier(path):
    return any(fnmatch.fnmatch(path, pattern) for pattern in created)

for card in cards:
    cid = card["id"]
    text = (root / card["file"]).read_text(encoding="utf-8")
    for dep in card["deps"]:
        if dep not in seen:
            errors.append(f"{cid} : dependency {dep} missing or placed after")
    seen.add(cid)
    m = re.search(r"session ≈ (\d+)k", text)
    if not m or int(m.group(1)) > 60:
        errors.append(f"{cid} : missing session budget or above 60k")
    else:
        sessions.append(int(m.group(1)))
    if "**Mode**: APPLY" in text:
        files = text.split("## Files to create / modify", 1)[1].split("\n## ", 1)[0]
        created += [l[2:] for l in files.splitlines() if l.startswith("- ")]
        continue
    m = re.search(r"code ≈ (\d+) lines", text)
    if not m or int(m.group(1)) > 250:
        errors.append(f"{cid} : more than 250 lines of code")
    subs = text.split("## Subtasks", 1)[1].split("\n## ", 1)[0]
    if not 1 <= len(re.findall(r"^\d+\. \[ \]", subs, re.M)) <= 4:
        errors.append(f"{cid} : 1 to 4 subtasks required")
    section = text.split("## Read", 1)[1].split("\n## ", 1)[0]
    for line in section.splitlines()[1:]:
        if not line.startswith("- "):
            continue
        m = re.match(r"- (\S+) \((.+)\)$", line)
        if not m:
            errors.append(f"{cid} : unreadable line : {line}")
            continue
        path, info = m.groups()
        file = root / path
        if "previous card" in info:
            if not made_earlier(path) and not file.exists():
                errors.append(f"{cid} : {path} is not created by any previous card")
            continue
        if not file.is_file():
            if not made_earlier(path):
                errors.append(f"{cid} : {path} not found")
            continue
        count = len(file.read_text(encoding="utf-8", errors="replace").splitlines())
        r = re.match(r"lines (\d+)-(\d+)", info)
        if r:
            a, b = map(int, r.groups())
            if not 1 <= a <= b <= count:
                errors.append(f"{cid} : range {a}-{b} outside {path} ({count} lines)")
        elif count > 400:
            errors.append(f"{cid} : {path} ({count} lines) must be read by ranges")
    files = text.split("## Files to create / modify", 1)[1].split("\n## ", 1)[0]
    for line in files.splitlines():
        if line.startswith("- "):
            created.append(line[2:].split(" (")[0])

for e in errors:
    print(e)
if errors:
    sys.exit(1)
print(f"{len(cards)} cards OK ; max estimated session {max(sessions)}k, average {sum(sessions) // len(sessions)}k")
