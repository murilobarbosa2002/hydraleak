from __future__ import annotations

import argparse
import os
import shutil
import subprocess
import sys
from collections.abc import Sequence
from pathlib import Path

REPOSITORY = Path(__file__).resolve().parents[2]
EXIT_CODES_FILE = "exit-codes.txt"
PROBLEMS_FOUND = 1
CASES = (
    ("", 1),
    ("--version", 0),
    ("--help", 0),
)


def find_folder_problem(folder: Path) -> str | None:
    if folder.resolve().is_relative_to(REPOSITORY):
        return "grave fora do repositório: a saída do programa não entra num commit"
    if folder.exists() and not (folder / EXIT_CODES_FILE).exists():
        return f"{folder} já existe e não é uma gravação: escolha outra pasta"
    return None


def record(program: Sequence[str], folder: Path, cases: Sequence[tuple[str, int]] = CASES) -> list[str]:
    folder_problem = find_folder_problem(folder)
    if folder_problem:
        return [folder_problem]
    if folder.exists():
        shutil.rmtree(folder)
    folder.mkdir(parents=True)
    problems = []
    exit_codes = []
    for number, (arguments, expected_code) in enumerate(cases, start=1):
        result = subprocess.run(
            [*program, *arguments.split()], cwd=folder, stdin=subprocess.DEVNULL, capture_output=True
        )
        (folder / f"{number:02}.stdout").write_bytes(result.stdout)
        (folder / f"{number:02}.stderr").write_bytes(result.stderr)
        exit_codes.append(f"{number:02} {result.returncode} {arguments}\n")
        if result.returncode != expected_code:
            problems.append(f"o caso {number:02} ({arguments}) saiu com {result.returncode}, e não com {expected_code}")
    (folder / EXIT_CODES_FILE).write_bytes("".join(exit_codes).encode())
    return problems


def files_in(folder: Path) -> set[Path]:
    return {path.relative_to(folder) for path in folder.rglob("*") if path.is_file()}


def compare(before: Path, after: Path) -> list[str]:
    for folder in (before, after):
        if not (folder / EXIT_CODES_FILE).exists():
            return [f"{folder} não é uma gravação"]
    files_before, files_after = files_in(before), files_in(after)
    differences = [f"sumiu: {path.as_posix()}" for path in sorted(files_before - files_after)]
    differences += [f"apareceu: {path.as_posix()}" for path in sorted(files_after - files_before)]
    differences += [
        f"mudou: {path.as_posix()}"
        for path in sorted(files_before & files_after)
        if (before / path).read_bytes() != (after / path).read_bytes()
    ]
    return differences


def report(problems: list[str], success: str) -> int:
    for problem in problems:
        print(problem, file=sys.stderr)
    if problems:
        return PROBLEMS_FOUND
    print(success)
    return os.EX_OK


def run_record(arguments: argparse.Namespace) -> int:
    program = shutil.which(arguments.program.resolve())
    if program is None:
        return report([f"não encontrei o programa {arguments.program}"], "")
    return report(record([program], arguments.folder), f"{len(CASES)} casos gravados em {arguments.folder}")


def run_compare(arguments: argparse.Namespace) -> int:
    return report(compare(arguments.before, arguments.after), "nada mudou")


def main(argv: list[str]) -> int:
    parser = argparse.ArgumentParser(prog="cli_snapshot")
    commands = parser.add_subparsers(dest="command", required=True)
    record_parser = commands.add_parser("record", help="roda os casos do hydraleak e grava tudo o que sai deles")
    record_parser.set_defaults(run=run_record)
    record_parser.add_argument("program", type=Path)
    record_parser.add_argument("folder", type=Path)
    compare_parser = commands.add_parser("compare", help="mostra o que mudou entre duas gravações")
    compare_parser.set_defaults(run=run_compare)
    compare_parser.add_argument("before", type=Path)
    compare_parser.add_argument("after", type=Path)
    arguments = parser.parse_args(argv[1:])
    return arguments.run(arguments)


if __name__ == "__main__":
    sys.exit(main(sys.argv))
