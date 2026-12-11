"""Check the extension query against its pinned Tree-sitter grammar."""

from pathlib import Path
import re
import subprocess
import sys
from tempfile import TemporaryDirectory
import tomllib


ROOT = Path(__file__).resolve().parents[1]
FIXTURE = ROOT / "tests/highlights.hylo"
MODERN_FIXTURE = ROOT / "tests/modern-highlights.hylo"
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
    (9, "<", "punctuation.bracket"),
    (9, ">", "punctuation.bracket"),
    (13, "<", "punctuation.bracket"),
    (13, ">", "punctuation.bracket"),
    (14, "<", "operator"),
    (14, ">", "operator"),
}
# The pinned grammar predates these constructs. Assert the recovery captures
# separately from the fixture that is required to parse without errors.
MODERN_EXPECTED = {
    (1, "public", "attribute"),
    (1, "struct", "keyword"),
    (1, "PlanToken", "type"),
    (1, "is", "keyword"),
    (1, "Deinitializable", "trait"),
    (1, "Deinitializable", "preproc"),
    (1, "Deinitializable", "attribute"),
    (1, "&", "operator"),
    (1, "Movable", "trait"),
    (1, "Movable", "preproc"),
    (6, "public", "attribute"),
    (6, "struct", "keyword"),
    (6, "PlanResult", "type"),
    (6, "is", "keyword"),
    (6, "Deinitializable", "trait"),
    (6, "&", "operator"),
    (6, "Movable", "trait"),
    (6, "Copyable", "trait"),
    (11, "struct", "keyword"),
    (11, "Span", "type"),
    (15, "given", "keyword"),
    (15, "Span", "type"),
    (15, "is", "keyword"),
    (15, "Movable", "trait"),
    (16, "auto", "keyword"),
    (22, "extern_c_indirect", "attribute"),
    (23, "allocateBytes", "function"),
    (26, "Pointer", "type"),
    (26, "<", "punctuation.bracket"),
    (26, "UInt8", "type"),
    (26, ">", "punctuation.bracket"),
    (27, "self", "variable.special"),
    (27, "is_inline", "function"),
    (29, "while", "keyword"),
    (29, "<", "operator"),
    (30, "let", "keyword"),
    (30, "byte", "variable"),
    (31, "set", "keyword"),
    (31, "as*", "keyword"),
    (35, "yield", "keyword"),
    (35, "result", "variable"),
}
CAPTURE = re.compile(r" - ([\w.]+), start: \((\d+), \d+\), .* text: `(.*)`$", re.MULTILINE)


def check_highlights(grammar, fixture, expected, forbidden=()):
    output = subprocess.check_output(
        ["tree-sitter", "query", "--captures", QUERY, fixture], cwd=grammar, text=True
    )
    actual = {
        (int(row), token, category)
        for category, row, token in CAPTURE.findall(output)
    }
    missing = expected - actual
    unexpected = actual.intersection(forbidden)
    if missing or unexpected:
        for row, token, category in sorted(missing):
            print(f"{fixture.name}:{row + 1}: expected {token!r} as @{category}", file=sys.stderr)
        for row, token, category in sorted(unexpected):
            print(f"{fixture.name}:{row + 1}: unexpected {token!r} as @{category}", file=sys.stderr)
        sys.exit(1)
    print(f"Verified {len(expected)} highlight captures in {fixture.name}")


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
        subprocess.run(["tree-sitter", "parse", "--quiet", FIXTURE], cwd=checkout, check=True)
        check_highlights(checkout, FIXTURE, EXPECTED, {
            (14, "<", "punctuation.bracket"),
            (14, ">", "punctuation.bracket"),
        })
        check_highlights(checkout, MODERN_FIXTURE, MODERN_EXPECTED)


if __name__ == "__main__":
    main()
