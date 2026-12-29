from __future__ import annotations

import argparse
import os
import re
import sys
from pathlib import Path
from typing import NamedTuple

PROBLEMS_FOUND = 1
INDEX = "README.md"
GUIDE = "docs/bugs/README.md#registrar-um-bug"
INDEX_SECTIONS = ["Índice", "Categorias"]
NONE = "não há"
SECTIONS = ["O que aconteceu", "Causa raiz", "Como foi encontrado", "Impacto", "Correção", "Verificação"]

DATE = r"(?P<date>\d{4}-(?:0[1-9]|1[0-2])-(?:0[1-9]|[12]\d|3[01]))"
SEVERITY = r"(?P<severity>baixa|média|alta|crítica)"
COMMIT = rf"(?P<commit>`[0-9a-f]{{8}}`(?:(?:, | e )`[0-9a-f]{{8}}`)*|{NONE})"
VERSION = rf"(?P<version>`\d+\.\d+\.\d+(?:-[\w.]+)?`|ainda não lançada|{NONE})"
FIELDS = re.compile(
    rf"\n- \*\*Data:\*\* {DATE}\n- \*\*Severidade:\*\* {SEVERITY}\n- \*\*Commit:\*\* {COMMIT}\n- \*\*Versão:\*\* {VERSION}\n"
)
ROW = re.compile(
    rf"\| {DATE} \| [^|]+ \| (?P<title>(?:\\\||[^|])+) \| {SEVERITY} \| {COMMIT} \| "
    r"\[(?P<name>[\w-]+)\]\((?P<file>(?P=name)\.md)\) \|",
    re.IGNORECASE,
)
CATEGORY = re.compile(r"^- \[`(?P<file>[^`]+)`\]\((?P=file)\)", re.MULTILINE)
CODE_BLOCK = re.compile(r"^```.*?^```$", re.DOTALL | re.MULTILINE)


class Entry(NamedTuple):
    file: str
    title: str
    date: str
    severity: str
    commit: str


def build_entry(file: str, title: str, fields: re.Match[str]) -> Entry:
    return Entry(file, title, fields["date"], fields["severity"].lower(), fields["commit"])


def split_sections(text: str, level: str) -> list[tuple[str, str]]:
    parts = re.split(rf"^{level} (.+)$", CODE_BLOCK.sub("(código)", text), flags=re.MULTILINE)
    return list(zip(parts[1::2], parts[2::2], strict=True))


def read_entries(file: str, text: str) -> tuple[list[Entry], list[str]]:
    entries, problems = [], []
    for title, content in split_sections(text, "##"):
        sections = split_sections(content, "###")
        if [section for section, _ in sections] != SECTIONS:
            problems.append(f"{file}: seções fora do modelo: {title}")
        problems += [f"{file}: seção sem texto: {title}: {section}" for section, text in sections if not text.strip()]
        fields = FIELDS.match(content.removeprefix("\n"))
        if fields and (fields["commit"] == NONE) == (fields["version"] == NONE):
            entries.append(build_entry(file, title, fields))
        else:
            problems.append(f"{file}: campos fora do modelo: {title}")
    return entries, problems


def read_rows(table: str) -> tuple[list[Entry], list[str]]:
    rows, problems = [], []
    for line in [line for line in table.splitlines() if line.startswith("|")][2:]:
        if row := ROW.fullmatch(line):
            rows.append(build_entry(row["file"], row["title"].replace(r"\|", "|"), row))
        else:
            problems.append(f"{INDEX}: linha do índice fora do formato: {line}")
    return rows, problems


def find_repeated(entries: list[Entry]) -> list[Entry]:
    titles = [(entry.file, entry.title) for entry in entries]
    return [entry for position, entry in enumerate(entries) if (entry.file, entry.title) in titles[:position]]


def find_problems(register: dict[str, str]) -> list[str]:
    index = dict(split_sections(register.get(INDEX, ""), "##"))
    if missing := [section for section in INDEX_SECTIONS if section not in index]:
        return [f"{INDEX}: falta a seção: {section}" for section in missing]
    rows, problems = read_rows(index["Índice"])
    listed = [category["file"] for category in CATEGORY.finditer(index["Categorias"])]
    files = sorted(register.keys() - {INDEX})
    entries = []
    for file in files:
        of_the_file, of_the_model = read_entries(file, register[file])
        entries += of_the_file
        problems += of_the_model
    if problems:
        return problems
    if [row.date for row in rows] != sorted(row.date for row in rows):
        problems.append(f"{INDEX}: as linhas do índice não estão em ordem de data")
    return [
        *problems,
        *(f"{INDEX}: categoria fora da lista: {file}" for file in files if file not in listed),
        *(f"{INDEX}: categoria sem arquivo: {file}" for file in listed if file not in files),
        *(f"{INDEX}: linha repetida: {row.title}" for row in find_repeated(rows)),
        *(f"{entry.file}: título repetido: {entry.title}" for entry in find_repeated(entries)),
        *(f"{INDEX}: linha sem uma entrada igual: {row.title}" for row in rows if row not in entries),
        *(f"{entry.file}: falta no índice a linha de: {entry.title}" for entry in entries if entry not in rows),
    ]


def main(argv: list[str]) -> int:
    parser = argparse.ArgumentParser(prog="check_bug_register")
    parser.add_argument("folder", nargs="?", type=Path, default=Path("docs/bugs"))
    folder = parser.parse_args(argv[1:]).folder
    problems = find_problems({path.name: path.read_text(encoding="utf-8") for path in folder.glob("*.md")})
    if not problems:
        return os.EX_OK
    print(f"Registro de bugs a corrigir (veja {GUIDE}):", file=sys.stderr)
    for problem in problems:
        print(f"  {problem}", file=sys.stderr)
    return PROBLEMS_FOUND


if __name__ == "__main__":
    sys.exit(main(sys.argv))
