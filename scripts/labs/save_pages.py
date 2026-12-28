from __future__ import annotations

import argparse
import json
import os
import re
import shutil
import subprocess
import sys
from collections.abc import Callable
from pathlib import Path
from urllib.parse import urlsplit

PROBLEMS_FOUND = 1
REPOSITORY = Path(__file__).resolve().parents[2]
LABS = REPOSITORY / "labs"
SAVED_PAGES = REPOSITORY / "testdata"
THIS_COMPUTER = "127.0.0.1"
COMPOSE_FILE = "compose.yaml"
PAGES_FILE = "pages.json"
PAGE_EXTENSION = ".html"
SECONDS_PER_PAGE = "30"
NEEDED_PROGRAMS = ("docker", "curl")

CLOSED_PORT = re.compile(rf"{re.escape(THIS_COMPUTER)}:([0-9]+):[0-9]+")
WORD_THAT_CAN_OPEN_THE_NETWORK = re.compile(r"\b(?:ports|network_mode|networks|extends|include)\b")

RunCommand = Callable[[list[str]], None]


def list_ports(compose_text: str) -> tuple[list[str], list[str]]:
    closed_ports = []
    problems = []
    is_in_ports = False
    for line in (line.strip() for line in compose_text.splitlines()):
        if not line or line.startswith("#"):
            continue
        if is_in_ports and line.startswith("-"):
            port = line.removeprefix("-").strip("\"' ")
            closed_port = CLOSED_PORT.fullmatch(port)
            if closed_port:
                closed_ports.append(closed_port[1])
            else:
                problems.append(port or line)
            continue
        is_in_ports = line == "ports:"
        if not is_in_ports and WORD_THAT_CAN_OPEN_THE_NETWORK.search(line):
            problems.append(line)
    return closed_ports, problems


def find_open_ports(compose_text: str) -> list[str]:
    return list_ports(compose_text)[1]


def read_pages(lab: Path) -> dict[str, str]:
    lab_ports, _ = list_ports((lab / COMPOSE_FILE).read_text(encoding="utf-8"))
    lab_addresses = [f"http://{THIS_COMPUTER}:{port}" for port in lab_ports]
    pages = json.loads((lab / PAGES_FILE).read_text(encoding="utf-8"))
    for name, url in pages.items():
        if Path(name).name != name or Path(name).suffix != PAGE_EXTENSION:
            raise ValueError(f"{name} precisa ser só o nome de um arquivo {PAGE_EXTENSION}")
        address = urlsplit(url)
        if f"{address.scheme}://{address.netloc}" not in lab_addresses:
            raise ValueError(f"{url} não é uma página deste lab, que ouve em {', '.join(lab_addresses)}")
    return pages


def save_lab_pages(lab: Path, output: Path, run: RunCommand) -> list[subprocess.CalledProcessError]:
    compose_file = lab / COMPOSE_FILE
    open_ports = find_open_ports(compose_file.read_text(encoding="utf-8"))
    if open_ports:
        raise ValueError(
            f"o lab vaza de propósito, e cada porta precisa ser {THIS_COMPUTER}:<porta>:<porta>, uma por linha; "
            f"não aceito: {', '.join(open_ports)}"
        )
    pages = read_pages(lab)
    output.mkdir(parents=True, exist_ok=True)
    compose = ["docker", "compose", "--file", str(compose_file)]
    failures = []
    try:
        run([*compose, "up", "--build", "--detach", "--wait"])
        for name, url in pages.items():
            run(
                ["curl", "--disable", "--noproxy", "*", "--fail", "--silent", "--show-error"]
                + ["--max-time", SECONDS_PER_PAGE, "--output", str(output / name), url]
            )
    except subprocess.CalledProcessError as error:
        failures.append(error)
    finally:
        try:
            run([*compose, "down"])
        except subprocess.CalledProcessError as error:
            failures.append(error)
    return failures


def run_command(command: list[str]) -> None:
    subprocess.run(command, check=True, stdin=subprocess.DEVNULL)


def describe_failure(failure: subprocess.CalledProcessError) -> str:
    message = f"falhou, com o código {failure.returncode}: {' '.join(failure.cmd)}"
    return f"{message}\no app pode continuar no ar: derrube-o à mão" if "down" in failure.cmd else message


def main(argv: list[str]) -> int:
    known_labs = sorted(compose_file.parent.name for compose_file in LABS.glob(f"*/{COMPOSE_FILE}"))
    parser = argparse.ArgumentParser(prog="save_pages")
    parser.add_argument("lab", choices=known_labs)
    lab = parser.parse_args(argv[1:]).lab
    missing_programs = [program for program in NEEDED_PROGRAMS if shutil.which(program) is None]
    if missing_programs:
        print(f"não encontrei {' nem '.join(missing_programs)} nesta máquina", file=sys.stderr)
        return PROBLEMS_FOUND
    try:
        failures = save_lab_pages(LABS / lab, SAVED_PAGES / lab, run_command)
    except ValueError as error:
        print(error, file=sys.stderr)
        return PROBLEMS_FOUND
    if failures:
        for failure in failures:
            print(describe_failure(failure), file=sys.stderr)
        return PROBLEMS_FOUND
    print(f"páginas salvas em testdata/{lab}: leia cada uma antes do commit")
    return os.EX_OK


if __name__ == "__main__":
    sys.exit(main(sys.argv))
