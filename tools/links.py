# Lists the relative Markdown links whose file or #anchor does not exist.
#
# Documented in: docs/engineering/toolchain-and-build.md, section "The development box"
#
# Usage: python3 -I -B tools/links.py [repository root]   (default: the current directory)
# Checks every Markdown file Git tracks or would track (untracked files that .gitignore does not
# exclude). An anchor is compared with the slug of each heading, by the rules of slug() below.
# Exit status: 0 with no broken link, 1 otherwise.
import os
import re
import subprocess
import sys

LINK = re.compile(r"\]\(([^)\s]+)\)|^\[[^\]]+\]:\s*(\S+)", re.M)
FENCE = re.compile(r"^```.*?^```", re.M | re.S)


def slug(heading):
    text = heading.strip().lower()
    text = re.sub(r"\[([^\]]*)\]\([^)]*\)", r"\1", text)
    text = text.replace("`", "").replace("*", "")
    # An underscore inside a word stays, as in GitHub anchors; an emphasis underscore goes.
    text = re.sub(r"(?<!\w)_+|_+(?!\w)", "", text)
    text = re.sub(r"[^\w\- ]", "", text)
    return text.replace(" ", "-")


def anchors(path):
    text = FENCE.sub("", open(path, encoding="utf-8").read())
    seen, out = {}, set()
    for heading in re.findall(r"^#{1,6}\s+(.*?)\s*#*\s*$", text, re.M):
        base = slug(heading)
        count = seen.get(base, 0)
        out.add(base if count == 0 else f"{base}-{count}")
        seen[base] = count + 1
    return out


def main():
    root = sys.argv[1] if len(sys.argv) > 1 else "."
    files = subprocess.run(
        ["git", "-C", root, "ls-files", "--cached", "--others", "--exclude-standard", "*.md"],
        capture_output=True, text=True, check=True,
    ).stdout.split()
    bad = 0
    for name in files:
        path = os.path.join(root, name)
        # A fence becomes its own count of newlines, so the line numbers stay right.
        text = FENCE.sub(lambda m: "\n" * m.group(0).count("\n"),
                         open(path, encoding="utf-8").read())
        for match in LINK.finditer(text):
            target = match.group(1) or match.group(2)
            if re.match(r"^[a-z]+:", target) or target.startswith("<"):
                continue
            file_part, _, anchor = target.partition("#")
            dest = path
            if file_part:
                dest = os.path.normpath(os.path.join(os.path.dirname(path), file_part))
            line = text[: match.start()].count("\n") + 1
            if not os.path.exists(dest):
                print(f"{name}:{line}: missing file {target}")
                bad += 1
            elif anchor and dest.endswith(".md") and anchor not in anchors(dest):
                print(f"{name}:{line}: missing anchor {target}")
                bad += 1
    print(f"{bad} broken")
    return 1 if bad else 0


if __name__ == "__main__":
    sys.exit(main())
