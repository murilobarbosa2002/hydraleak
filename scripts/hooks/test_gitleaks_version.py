import re
from pathlib import Path

ROOT = Path(__file__).parents[2]
VERSION_OF_THE_COMMIT = re.compile(r"/gitleaks/gitleaks\n\s+rev: v(\S+)")
VERSION_OF_THE_CI = re.compile(
    r"/gitleaks-action@\S+\n\s+env:\n(?:\s+[A-Z_]+: .*\n)*?"
    r'\s+GITLEAKS_VERSION: "(\S+)"'
)


def find_versions(file: str, pattern: re.Pattern[str]) -> list[str]:
    return pattern.findall((ROOT / file).read_text(encoding="utf-8"))


def test_the_commit_and_the_ci_look_for_secrets_with_the_same_version():
    in_the_commit = find_versions(".pre-commit-config.yaml", VERSION_OF_THE_COMMIT)
    assert len(in_the_commit) == 1
    assert find_versions(".github/workflows/ci.yml", VERSION_OF_THE_CI) == in_the_commit
