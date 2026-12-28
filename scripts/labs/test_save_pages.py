from __future__ import annotations

import json
import os
import subprocess
from pathlib import Path

import pytest

import save_pages
from save_pages import find_open_ports, main, read_pages, save_lab_pages

REPOSITORY = Path(__file__).resolve().parents[2]
LAB_FOLDERS = sorted(path for path in (REPOSITORY / "labs").iterdir() if path.is_dir())
CLOSED_COMPOSE = '    ports:\n      - "127.0.0.1:8100:8000"\n'


class FakeRun:
    def __init__(self, *failing_words: str) -> None:
        self.commands: list[list[str]] = []
        self.failing_words = failing_words

    def __call__(self, command: list[str]) -> None:
        self.commands.append(command)
        if any(word in command for word in self.failing_words):
            raise subprocess.CalledProcessError(1, command)

    def steps(self) -> list[str]:
        return [next(word for word in command if word in ("up", "curl", "down")) for command in self.commands]


def make_lab(folder: Path, pages: dict[str, str], compose: str = CLOSED_COMPOSE) -> Path:
    lab = folder / "labs" / "example"
    lab.mkdir(parents=True)
    (lab / "compose.yaml").write_text(compose, encoding="utf-8")
    (lab / "pages.json").write_text(json.dumps(pages), encoding="utf-8")
    return lab


def test_there_is_a_lab_to_check():
    assert LAB_FOLDERS


@pytest.mark.parametrize("lab", LAB_FOLDERS, ids=lambda path: path.name)
def test_every_lab_listens_only_on_this_computer(lab: Path):
    assert find_open_ports((lab / "compose.yaml").read_text(encoding="utf-8")) == []


@pytest.mark.parametrize("lab", LAB_FOLDERS, ids=lambda path: path.name)
def test_every_lab_has_one_compose_file(lab: Path):
    assert [path.relative_to(lab).as_posix() for path in lab.rglob("*compose*.y*ml")] == ["compose.yaml"]


@pytest.mark.parametrize("lab", LAB_FOLDERS, ids=lambda path: path.name)
def test_every_lab_has_pages_from_this_computer(lab: Path):
    assert read_pages(lab)


@pytest.mark.parametrize(
    "port",
    [
        '"8100:8000"',
        "8100:8000",
        '"0.0.0.0:8100:8000"',
        '"8000"',
        "'192.168.0.2:8100:8000'",
        '"[::]:8100:8000"',
        '"${ADDRESS}:8100:8000"',
    ],
)
def test_a_port_open_to_the_network_is_found(port: str):
    assert find_open_ports(f'services:\n  app:\n    ports:\n      - {port}\n      - "127.0.0.1:8101:8000"\n') == [
        port.strip("\"'")
    ]


@pytest.mark.parametrize("line_between", ["", "      # vite", "    # vite"])
def test_an_open_port_after_a_blank_line_or_a_comment_is_found(line_between: str):
    compose = f'    ports:\n      - "127.0.0.1:8100:8000"\n{line_between}\n      - "5173:5173"\n'
    assert find_open_ports(compose) == ["5173:5173"]


@pytest.mark.parametrize(
    "line",
    [
        'ports: ["8100:8000"]',
        "ports: *shared",
        "ports : ",
        '"ports":',
        'app: {ports: ["8100:8000"]}',
        "network_mode: host",
        "networks:",
        "extends:",
        "include:",
    ],
)
def test_a_form_that_is_not_understood_is_refused(line: str):
    assert find_open_ports(f"    {line}\n") == [line.strip()]


@pytest.mark.parametrize("item", ["- target: 8000\n        published: 8100", '-\n        "8100:8000"'])
def test_a_port_in_another_form_is_refused(item: str):
    assert find_open_ports(f"    ports:\n      {item}\n") != []


def test_the_pages_are_saved_and_the_lab_is_stopped(tmp_path: Path):
    lab = make_lab(tmp_path, {"leaky.html": "http://127.0.0.1:8100/conta", "safe.html": "http://127.0.0.1:8100/segura"})
    run = FakeRun()
    assert save_lab_pages(lab, tmp_path / "testdata" / "example", run) == []
    assert run.steps() == ["up", "curl", "curl", "down"]
    assert run.commands[1][-3:] == [
        "--output",
        str(tmp_path / "testdata" / "example" / "leaky.html"),
        "http://127.0.0.1:8100/conta",
    ]


def test_curl_ignores_the_settings_and_the_proxy_of_this_computer(tmp_path: Path):
    run = FakeRun()
    save_lab_pages(make_lab(tmp_path, {"leaky.html": "http://127.0.0.1:8100/conta"}), tmp_path / "testdata", run)
    assert run.commands[1][:4] == ["curl", "--disable", "--noproxy", "*"]
    assert "--fail" in run.commands[1]


@pytest.mark.parametrize("failing_word", ["up", "curl"])
def test_the_lab_is_stopped_when_a_step_fails(tmp_path: Path, failing_word: str):
    run = FakeRun(failing_word)
    lab = make_lab(tmp_path, {"leaky.html": "http://127.0.0.1:8100/conta"})
    failures = save_lab_pages(lab, tmp_path / "testdata", run)
    assert run.steps()[-1] == "down"
    assert len(failures) == 1


def test_the_lab_is_stopped_when_someone_interrupts(tmp_path: Path):
    commands = []

    def interrupted_run(command: list[str]) -> None:
        commands.append(command)
        if "up" in command:
            raise KeyboardInterrupt

    with pytest.raises(KeyboardInterrupt):
        save_lab_pages(
            make_lab(tmp_path, {"leaky.html": "http://127.0.0.1:8100/conta"}), tmp_path / "testdata", interrupted_run
        )
    assert "down" in commands[-1]


def test_an_open_lab_is_never_started(tmp_path: Path):
    lab = make_lab(tmp_path, {"leaky.html": "http://127.0.0.1:8100/conta"}, '    ports:\n      - "8100:8000"\n')
    run = FakeRun()
    with pytest.raises(ValueError, match="8100:8000"):
        save_lab_pages(lab, tmp_path / "testdata", run)
    assert run.commands == []


@pytest.mark.parametrize(
    "pages",
    [
        {"leaky.html": "https://loja.exemplo/conta"},
        {"leaky.html": "http://127.0.0.1.loja.exemplo:8100/conta"},
        {"leaky.html": "file://127.0.0.1/conta.html"},
        {"leaky.html": "http://127.0.0.1:3000/conta"},
        {"leaky.html": "http://127.0.0.1/conta"},
        {"../leaky.html": "http://127.0.0.1:8100/conta"},
        {"leaky.txt": "http://127.0.0.1:8100/conta"},
    ],
)
def test_a_page_from_another_app_or_saved_elsewhere_is_refused(tmp_path: Path, pages: dict[str, str]):
    with pytest.raises(ValueError):
        read_pages(make_lab(tmp_path, pages))


@pytest.fixture
def installed_programs(monkeypatch: pytest.MonkeyPatch) -> None:
    monkeypatch.setattr(save_pages.shutil, "which", lambda program: program)


def test_an_unknown_lab_is_wrong_usage(capsys: pytest.CaptureFixture[str]):
    with pytest.raises(SystemExit) as stopped:
        main(["save_pages.py", "../scripts"])
    assert stopped.value.code == 2
    assert "inertia" in capsys.readouterr().err


def test_a_missing_program_is_named(monkeypatch: pytest.MonkeyPatch, capsys: pytest.CaptureFixture[str]):
    monkeypatch.setattr(save_pages.shutil, "which", lambda program: None if program == "docker" else program)
    assert main(["save_pages.py", "inertia"]) == 1
    message = capsys.readouterr().err
    assert "docker" in message
    assert "curl" not in message


@pytest.mark.usefixtures("installed_programs")
def test_a_failed_step_is_reported(monkeypatch: pytest.MonkeyPatch, capsys: pytest.CaptureFixture[str]):
    monkeypatch.setattr(save_pages, "run_command", FakeRun("up"))
    assert main(["save_pages.py", "inertia"]) == 1
    message = capsys.readouterr().err
    assert " up " in message
    assert "no ar" not in message


@pytest.mark.usefixtures("installed_programs")
def test_the_first_failure_is_still_reported_when_the_lab_does_not_stop(
    monkeypatch: pytest.MonkeyPatch, capsys: pytest.CaptureFixture[str]
):
    monkeypatch.setattr(save_pages, "run_command", FakeRun("up", "down"))
    assert main(["save_pages.py", "inertia"]) == 1
    message = capsys.readouterr().err
    assert " up " in message
    assert "no ar" in message


@pytest.mark.usefixtures("installed_programs")
def test_a_finished_lab_exits_with_success(monkeypatch: pytest.MonkeyPatch):
    monkeypatch.setattr(save_pages, "run_command", FakeRun())
    assert main(["save_pages.py", "inertia"]) == os.EX_OK
