from pathlib import Path

import pytest
from check_bug_register import find_problems, main

SECTIONS = ["O que aconteceu", "Causa raiz", "Como foi encontrado", "Impacto", "Correção", "Verificação"]
ROW = "| 2026-12-28 | Regras | Um `title` errado | Média | `0a1b2c3d` | [rules](rules.md) |"
ENTRY = "\n\n".join(
    [
        "# Bugs: regras",
        "## Um `title` errado",
        "- **Data:** 2026-12-28\n- **Severidade:** média\n- **Commit:** `0a1b2c3d`\n- **Versão:** ainda não lançada",
        *(f"### {section}\n\nTexto." for section in SECTIONS),
    ]
)


def build_index(*rows: str, categories: tuple[str, ...] = ("rules.md",)) -> str:
    return "\n".join(
        [
            "# Registro de bugs\n\n## Índice\n",
            "| Data | Categoria | Título | Severidade | Commit | Arquivo |",
            "| --- | --- | --- | --- | --- | --- |",
            *rows,
            "\n## Categorias\n",
            *(f"- [`{name}`]({name}): o que ela guarda." for name in categories),
            "\n## Severidade\n",
        ]
    )


def test_an_entry_with_its_row_and_its_category_is_right():
    assert find_problems({"README.md": build_index(ROW), "rules.md": ENTRY}) == []


@pytest.mark.parametrize("value", ["`0.1.0`", "`0.1.0-rc.1`"])
def test_the_version_can_be_a_number(value: str):
    entry = ENTRY.replace("ainda não lançada", value)
    assert find_problems({"README.md": build_index(ROW), "rules.md": entry}) == []


def test_a_fix_without_a_commit_has_no_version():
    entry = ENTRY.replace("`0a1b2c3d`", "não há").replace("ainda não lançada", "não há")
    assert find_problems({"README.md": build_index(ROW.replace("`0a1b2c3d`", "não há")), "rules.md": entry}) == []


@pytest.mark.parametrize("value", ["`0a1b2c3d` e `4e5f6a7b`", "`0a1b2c3d`, `4e5f6a7b` e `8c9d0e1f`"])
def test_the_fix_can_have_many_commits(value: str):
    register = {
        "README.md": build_index(ROW.replace("`0a1b2c3d`", value)),
        "rules.md": ENTRY.replace("`0a1b2c3d`", value),
    }
    assert find_problems(register) == []


def test_a_title_can_have_the_bar_that_separates_the_cells():
    register = {
        "README.md": build_index(ROW.replace("`title`", r"`a \| b`")),
        "rules.md": ENTRY.replace("`title`", "`a | b`"),
    }
    assert find_problems(register) == []


def test_an_entry_without_a_row_is_a_problem():
    problems = find_problems({"README.md": build_index(), "rules.md": ENTRY})
    assert problems == ["rules.md: falta no índice a linha de: Um `title` errado"]


def test_a_row_without_an_entry_is_a_problem():
    problems = find_problems({"README.md": build_index(ROW), "rules.md": "# Bugs: regras\n"})
    assert problems == ["README.md: linha sem uma entrada igual: Um `title` errado"]


@pytest.mark.parametrize(
    ("right", "wrong"),
    [("2026-12-28", "2026-12-27"), ("Média", "Baixa"), ("`0a1b2c3d`", "`4e5f6a7b`"), ("[rules](rules.md)", "[cli](cli.md)")],
)
def test_a_row_that_says_something_else_is_a_problem(right: str, wrong: str):
    register = {"README.md": build_index(ROW.replace(right, wrong)), "rules.md": ENTRY}
    assert find_problems(register) == [
        "README.md: linha sem uma entrada igual: Um `title` errado",
        "rules.md: falta no índice a linha de: Um `title` errado",
    ]


def test_a_repeated_row_is_a_problem():
    problems = find_problems({"README.md": build_index(ROW, ROW), "rules.md": ENTRY})
    assert problems == ["README.md: linha repetida: Um `title` errado"]


@pytest.mark.parametrize("row", ["| ontem | Regras |", ROW.replace("(rules.md)", "(cli.md)"), ROW.replace("-12-28", "-28-12")])
def test_a_row_out_of_the_format_is_a_problem(row: str):
    problems = find_problems({"README.md": build_index(ROW, row), "rules.md": ENTRY})
    assert problems == [f"README.md: linha do índice fora do formato: {row}"]


def test_two_entries_with_the_same_title_are_a_problem():
    problems = find_problems({"README.md": build_index(ROW), "rules.md": f"{ENTRY}\n{ENTRY}"})
    assert problems == ["rules.md: título repetido: Um `title` errado"]


def test_the_rows_are_in_order_of_date():
    older = ROW.replace("2026-12-28", "2026-12-27").replace("errado", "antigo")
    entries = ENTRY + "\n" + ENTRY.replace("2026-12-28", "2026-12-27").replace("errado", "antigo")
    assert find_problems({"README.md": build_index(older, ROW), "rules.md": entries}) == []
    problems = find_problems({"README.md": build_index(ROW, older), "rules.md": entries})
    assert problems == ["README.md: as linhas do índice não estão em ordem de data"]


def test_a_category_out_of_the_list_is_a_problem():
    register = {"README.md": build_index(ROW, categories=()), "rules.md": ENTRY}
    assert find_problems(register) == ["README.md: categoria fora da lista: rules.md"]


def test_a_category_with_the_name_of_another_is_out_of_the_list():
    index = build_index(ROW).replace("[`rules.md`]", "[`cli.md`]")
    assert find_problems({"README.md": index, "rules.md": ENTRY}) == ["README.md: categoria fora da lista: rules.md"]


def test_a_listed_category_without_a_file_is_a_problem():
    register = {"README.md": build_index(ROW, categories=("rules.md", "cli.md")), "rules.md": ENTRY}
    assert find_problems(register) == ["README.md: categoria sem arquivo: cli.md"]


@pytest.mark.parametrize(
    ("right", "wrong"),
    [
        ("- **Data:** 2026-12-28\n", ""),
        ("2026-12-28", "28/12/2026"),
        ("2026-12-28", "2026-28-12"),
        ("2026-12-28", "2026-12-32"),
        ("média", "grave"),
        ("`0a1b2c3d`", "0a1b2c3d"),
        ("`0a1b2c3d`", "`0a1b2c3`"),
        ("\n- **Versão:** ainda não lançada", ""),
        ("ainda não lançada", "0.1.0"),
        ("ainda não lançada", "não há"),
        ("`0a1b2c3d`", "não há"),
    ],
)
def test_an_entry_with_a_wrong_field_is_a_problem(right: str, wrong: str):
    problems = find_problems({"README.md": build_index(ROW), "rules.md": ENTRY.replace(right, wrong)})
    assert problems == ["rules.md: campos fora do modelo: Um `title` errado"]


@pytest.mark.parametrize("section", SECTIONS)
def test_an_entry_without_a_section_is_a_problem(section: str):
    entry = ENTRY.replace(f"### {section}\n", "")
    problems = find_problems({"README.md": build_index(ROW), "rules.md": entry})
    assert problems == ["rules.md: seções fora do modelo: Um `title` errado"]


@pytest.mark.parametrize("section", SECTIONS)
def test_a_section_without_text_is_a_problem(section: str):
    entry = ENTRY.replace(f"### {section}\n\nTexto.", f"### {section}\n")
    problems = find_problems({"README.md": build_index(ROW), "rules.md": entry})
    assert problems == [f"rules.md: seção sem texto: Um `title` errado: {section}"]


def test_a_block_of_code_is_text():
    entry = ENTRY.replace("Texto.", "```text\n## saída\n```")
    assert find_problems({"README.md": build_index(ROW), "rules.md": entry}) == []


@pytest.mark.parametrize("section", ["Índice", "Categorias"])
def test_an_index_without_a_section_is_a_problem(section: str):
    index = build_index(ROW).replace(f"## {section}\n", "")
    assert find_problems({"README.md": index, "rules.md": ENTRY}) == [f"README.md: falta a seção: {section}"]


def test_a_folder_without_an_index_is_a_problem():
    assert find_problems({}) == ["README.md: falta a seção: Índice", "README.md: falta a seção: Categorias"]


def test_the_problems_go_to_the_error_output(tmp_path: Path, capsys: pytest.CaptureFixture[str]):
    (tmp_path / "README.md").write_text(build_index(), encoding="utf-8")
    (tmp_path / "rules.md").write_text(ENTRY, encoding="utf-8")
    assert main(["check_bug_register", str(tmp_path)]) == 1
    output = capsys.readouterr()
    assert output.out == ""
    assert "rules.md: falta no índice a linha de: Um `title` errado" in output.err
