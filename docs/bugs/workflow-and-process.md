# Bugs: fluxo de trabalho

O índice, as severidades e o modelo de entrada estão no [README](README.md). O que deu errado no fluxo do projeto irmão
está no [registro dele](https://github.com/murilobarbosa2002/wordlists-pt-br/blob/main/docs/bugs/workflow-and-process.md).

## A página de montar a máquina não servia para o Ubuntu

- **Data:** 2026-12-28
- **Severidade:** média
- **Commit:** `e208d629`
- **Versão:** ainda não lançada

### O que aconteceu

A página mandava rodar `python -m pip install --user pre-commit pytest`. O Ubuntu não tem o comando `python`, e o `pip`
dele responde `externally-managed-environment`. Ela também não pedia um linker de C, sem o qual o Rust não compila, e
dizia que o `just hooks` roda todos os hooks.

### Causa raiz

O comando veio do projeto irmão, em que foi escrito e testado no Windows. Lá ele foi [corrigido][ubuntu-there] um dia
depois da cópia, e a daqui ficou como estava. Nada avisa quando uma página copiada muda no outro projeto.

[ubuntu-there]: https://github.com/murilobarbosa2002/wordlists-pt-br/blob/main/docs/bugs/workflow-and-process.md#a-página-de-montar-a-máquina-dava-um-comando-que-o-ubuntu-recusa

### Como foi encontrado

Na conferência do registro de bugs, ao procurar aqui o que o projeto irmão já tinha corrigido.

### Impacto

Nenhum conhecido. Quem seguisse a página num Ubuntu pararia antes do primeiro commit.

### Correção

A página traz os comandos de um ambiente virtual, pede o linker e diz o que o `just hooks` lê.

### Verificação

Num Ubuntu 26.04.1, o comando antigo foi recusado. Com o ambiente virtual, o `pre-commit install` instalou os três
hooks, a conferência do changelog passou e os 330 testes dos scripts também. O que nada confere: a instalação do pacote
`python3-venv`, que essa máquina já tinha, o linker, e o `just check` e o `just hooks` inteiros num Ubuntu 26.04.

## As convenções mandavam pôr o título de um pull request no log público

- **Data:** 2026-12-28
- **Severidade:** média
- **Commit:** `e208d629`
- **Versão:** ainda não lançada

### O que aconteceu

Três páginas diziam que, no CI, o título, o texto e a branch de um pull request passam por variável de ambiente. O
GitHub imprime essas variáveis no log, que é público.

### Causa raiz

A regra veio do projeto irmão, em que é de 2026-12-23. Ela protege de um texto interpolado no script, e a variável de
ambiente resolve isso. Dois dias depois, o `check_flow.py` de lá nasceu lendo o arquivo do evento, porque a variável sai
no log. A regra antiga ficou nas páginas: o `ci.md` só ganhou, ao lado dela, a frase nova. A cópia daqui trouxe as duas.

### Como foi encontrado

Na mesma conferência da entrada acima. O projeto irmão corrigiu as páginas dele no commit `4f0e7c30`, sem uma entrada no
registro.

### Impacto

Nenhum conhecido: nenhum workflow daqui segue a regra errada. O próximo a seguiria, e um dado escrito por engano no
título continuaria no log depois de o título ser editado.

### Correção

As três páginas mandam ler o arquivo do evento, `GITHUB_EVENT_PATH`.

### Verificação

Nenhum teste. O que nada confere: um workflow novo que ponha o título em `env`.
