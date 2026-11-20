"""Check the extension query against its pinned Tree-sitter grammar."""

from pathlib import Path
import re
import subprocess
import sys
from tempfile import TemporaryDirectory
import tomllib


ROOT = Path(__file__).resolve().parents[1]
FIXTURE = ROOT / "tests/highlights.hylo"
QUERY = ROOT / "languages/hylo/highlights.scm"

# The CLI reports zero-based rows. Check the function call and variable uses
# on their own lines so declaration captures cannot satisfy these checks.
EXPECTED = {
    (0, "// Highlighting regression fixture", "comment"),
    (1, "Int", "type.builtin"),
    (1, "->", "operator"),
    (1, "{", "punctuation.bracket"),
    (2, "a", "variable"),
    (6, "&", "keyword"),
    (6, "value", "variable"),
    (6, "add", "function"),
    (6, "(", "punctuation.bracket"),
    (6, ",", "punctuation.delimiter"),
    (6, ")", "punctuation.bracket"),
}
CAPTURE = re.compile(r" - ([\w.]+), start: \((\d+), \d+\), .* text: `(.*)`$", re.MULTILINE)


def check_highlights(grammar):
    subprocess.run(["tree-sitter", "parse", "--quiet", FIXTURE], cwd=grammar, check=True)
    output = subprocess.check_output(
        ["tree-sitter", "query", "--captures", QUERY, FIXTURE], cwd=grammar, text=True
    )
    actual = {
        (int(row), token, category)
        for category, row, token in CAPTURE.findall(output)
    }
    missing = EXPECTED - actual
    if missing:
        for row, token, category in sorted(missing):
            print(f"{FIXTURE.name}:{row + 1}: expected {token!r} as @{category}", file=sys.stderr)
        sys.exit(1)
    print(f"Verified {len(EXPECTED)} highlight captures")


def main():
    if len(sys.argv) > 2:
        sys.exit(f"Usage: {sys.argv[0]} [grammar-checkout]")
    with (ROOT / "extension.toml").open("rb") as manifest:
        grammar = tomllib.load(manifest)["grammars"]["hylo"]

    with TemporaryDirectory() as directory:
        checkout = Path(sys.argv[1]).resolve() if len(sys.argv) == 2 else Path(directory)
        if len(sys.argv) == 1:
            subprocess.run(["git", "init", "--quiet", checkout], check=True)
            subprocess.run(
                ["git", "fetch", "--quiet", "--depth=1", grammar["repository"], grammar["rev"]],
                cwd=checkout, check=True,
            )
            subprocess.run(["git", "checkout", "--quiet", "--detach", "FETCH_HEAD"], cwd=checkout, check=True)
        revision = subprocess.check_output(["git", "rev-parse", "HEAD"], cwd=checkout, text=True).strip()
        if revision != grammar["rev"]:
            sys.exit(f"Expected grammar {grammar['rev']}, got {revision}")
        check_highlights(checkout)


if __name__ == "__main__":
    main()
