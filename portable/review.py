"""Offline report only: compare already-fetched stable tags. Never update a ref."""
import re
import subprocess
import sys
from pathlib import Path

root = Path(__file__).resolve().parents[1]
def git(*args):
    return subprocess.check_output(["git", *args], cwd=root, text=True)

def resolve(tag):
    if not re.fullmatch(r"v[0-9]+\.[0-9]+\.[0-9]+", tag):
        raise SystemExit("Expected stable tag vX.Y.Z")
    return git("rev-parse", "--verify", f"refs/tags/{tag}^{{commit}}").strip()

base, old = (root / "portable/base.txt").read_text().split()
if resolve(base) != old:
    raise SystemExit("Recorded base tag moved; stop and investigate")
if len(sys.argv) != 2:
    raise SystemExit("Usage: python portable/review.py vX.Y.Z")
new = resolve(sys.argv[1])
print(base, old, "->", sys.argv[1], new)
groups = {
    "Shipped model / volume policy": r"rf-core/|rf-win/src/organize|rf-win/src/fileops",
    "Transfers / deletion": r"copy|move|transfer|rename|undo|recycle|trash|delete|remove|overwrite|fileops|fastcopy|ops\.rs",
    "Updater / packaging": r"updat|velopack|installer|releases?|packaging",
    "Cloud / add-ons": r"hyperdrive|rclone|addons|onedrive|sharepoint|access_scopes",
    "Network": r"https?[:_]|reqwest|socket|tcp|udp|ftp|cloud|nearby|network|dns|smb|webdav|download|weather|torrent",
    "Permissions / identity": r"regist|hkey|privilege|elevat|admin|access|permission|acl\b|pipe|mutex|portable|dialog|taskbar|shell|hotkey|appdata|startup",
    "Dependencies / execution": r"cargo\.|\.lock|build\.rs|vendor/|\.github|scripts/|\.ps1|\.cmd|\.sh|unsafe\b|command::",
}
diff = git("diff", "--no-ext-diff", "--no-textconv", "-U0", old, new, "--")
matches = {key: set() for key in groups}
file = ""
for line in diff.splitlines():
    if line.startswith("diff --git "):
        file = line[11:]
    elif not line.startswith(("+", "-")):
        continue
    for key, pattern in groups.items():
        if re.search(pattern, line, re.I):
            matches[key].add(file)
for key, files in matches.items():
    print(f"\n{key}: {len(files)}")
    for file in sorted(files):
        print(" ", file)
print("\nAll files, including unclassified changes:")
print(git("diff", "--no-ext-diff", "--no-textconv", "--stat", old, new, "--"))
