# Bugs: CI e GitHub

O índice, as severidades e o modelo de entrada estão no [README](README.md). O que deu errado no CI do projeto irmão está
no [registro dele](https://github.com/murilobarbosa2002/wordlists-pt-br/blob/main/docs/bugs/ci-and-github.md).

## O gitleaks do commit e o do CI eram de versões diferentes

- **Data:** 2026-12-29
- **Severidade:** baixa
- **Commit:** `94ed5baf`
- **Versão:** ainda não lançada

### O que aconteceu

O gitleaks rodava na v8.22.1 no commit e na 8.24.3 no CI. As regras das duas são diferentes: um texto inventado, com 40
letras entre a primeira e a última linha de uma chave privada, era recusado no commit e aceito no CI. O contrário também
podia acontecer.

### Causa raiz

A versão do hook veio copiada do `wordlists-pt-br`. A do CI nunca foi escolhida: sem `GITLEAKS_VERSION`, a
`gitleaks-action` usa a que ela traz. Nada comparava as duas.

### Como foi encontrado

No plano da regra da chave privada, na issue #64, ao procurar um exemplo que o gitleaks aceitasse. Virou a issue #66.

### Impacto

Nenhum conhecido: em 2026-12-29, a 8.24.3 não achou segredo em nenhum commit do repositório.

### Correção

As duas usam a 8.24.3, fixada nos dois lugares. O motivo de não ser a mais nova está no
[ADR-0013](../adr/0013-gitleaks-stays-out-of-the-hooks-job.md#consequências).

### Verificação

`test_the_commit_and_the_ci_look_for_secrets_with_the_same_version`, em `scripts/hooks/test_gitleaks_version.py`, falha
sem o conserto, também com a variável comentada ou em outro job. O que nada confere: se a action obedece à variável. O
código da `gitleaks-action` v3 a lê (`src/index.js`, em 2026-12-29), mas o log do job `secrets` não prova isso, porque a
versão padrão dela também é a 8.24.3.
