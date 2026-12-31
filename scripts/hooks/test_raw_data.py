import os
import re
import subprocess
from pathlib import Path

import pytest

ROOT = Path(__file__).parents[2]
FILES_OF_THE_HOOK = re.compile(r"- id: block-raw-data\n(?:\s+[a-z_]+: .*\n)*?\s+files: (\S+)\n")
CLEAN_ENVIRONMENT = {
    **{name: value for name, value in os.environ.items() if not name.startswith("GIT_")},
    "GIT_CONFIG_GLOBAL": os.devnull,
    "GIT_CONFIG_NOSYSTEM": "1",
}

NEVER_COMMITTED = [
    "data/page.html",
    "findings/result.jsonl",
    "session.har",
    "testdata/inertia/session.har",
    "SESSION.HAR",
    "session.har.zip",
    "session.harp",
    "session.harp.zip",
    "session.har/page.html",
    "session (1).har",
    "session.har(1).zip",
    "session.har - Copia.zip",
    "session.har~",
    "session.zhar",
]
COMMITTED = [
    "testdata/inertia/page.html",
    "crates/hydraleak/src/har.rs",
    "docs/har.md",
    "docs/data.md",
    "harp.txt",
    "session.hard",
    "session.har2",
    "session.harpoon.txt",
]


@pytest.fixture
def repository(tmp_path):
    (tmp_path / ".gitignore").write_bytes((ROOT / ".gitignore").read_bytes())
    run_git("init", "-q", folder=tmp_path)
    run_git("config", "core.ignorecase", "false", folder=tmp_path)
    run_git("config", "core.excludesFile", "", folder=tmp_path)
    return tmp_path


def run_git(*arguments, folder):
    return subprocess.run(
        ["git", *arguments],
        cwd=folder,
        env=CLEAN_ENVIRONMENT,
        stdin=subprocess.DEVNULL,
        capture_output=True,
        text=True,
        encoding="utf-8",
    )


def is_refused_by_the_hook(path: str) -> bool:
    patterns = FILES_OF_THE_HOOK.findall((ROOT / ".pre-commit-config.yaml").read_text(encoding="utf-8"))
    assert len(patterns) == 1
    return re.search(patterns[0], path) is not None


def is_ignored_by_git(path: str, folder: Path) -> bool:
    answer = run_git("check-ignore", "--quiet", path, folder=folder)
    assert answer.returncode in (0, 1), answer.stderr
    return answer.returncode == 0


@pytest.mark.parametrize("path", NEVER_COMMITTED)
def test_what_is_only_for_this_machine_is_ignored_and_refused(path, repository):
    assert is_refused_by_the_hook(path)
    assert is_ignored_by_git(path, repository)


@pytest.mark.parametrize("path", COMMITTED)
def test_a_file_with_a_similar_name_is_neither_ignored_nor_refused(path, repository):
    assert not is_refused_by_the_hook(path)
    assert not is_ignored_by_git(path, repository)
