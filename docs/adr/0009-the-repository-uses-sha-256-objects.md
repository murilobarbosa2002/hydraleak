# ADR-0009: O repositório usa o formato de objetos SHA-256

## Status

Aceito (2026-12-27). Emendado (2026-12-27): o CI e o CodeQL rodaram neste repositório. A decisão é a mesma.

## Contexto

O Git grava cada objeto com um hash SHA-1, de 40 caracteres, ou SHA-256, de 64. O formato é escolhido quando o
repositório é criado, e trocá-lo depois obriga a reescrever e reenviar todo o histórico.

O `wordlists-pt-br` usa SHA-256 e mostrou o que isso custa. No primeiro envio, em 2026-12-23, [todos os jobs do CI
falharam](https://github.com/murilobarbosa2002/wordlists-pt-br/blob/main/docs/bugs/ci-and-github.md#todos-os-jobs-falhavam-no-checkout):
o `actions/checkout` na v4 não encontrava o commit. Com a v7, os mesmos jobs passaram.

Este repositório já foi criado em SHA-256, no GitHub e na máquina de quem o mantém, com a v7 nos workflows desde o
começo.

## Decisão

- O repositório continua em SHA-256.
- Todo workflow usa `actions/checkout` na **v7 ou mais nova**.

## Consequências

- Um script que supõe hashes de 40 caracteres não funciona aqui.
- Uma ferramenta que só conhece SHA-1 pode falhar aqui, e o erro costuma parecer outra coisa, como um commit que não
  existe. Ao adotar uma, teste num push real antes de confiar.
- **Com os hooks instalados, `git push origin --delete` falha:** o `pre-commit` 4.7.0 só reconhece o hash zero de 40
  dígitos, como foi visto no `wordlists-pt-br`, e o
  [relato](https://github.com/pre-commit/pre-commit/issues/3664) continuava aberto em 2026-12-27. O formato fica, porque
  há saída: o GitHub apaga a branch no merge, e para as outras há um comando em
  [issues, branches e pull requests](../contributing/issues-branches-and-pull-requests.md#depois-do-merge). Um hook
  próprio que corrigisse o hash seria mais um passo de instalação em cada clone.
- Em dezembro de 2026, não foi encontrada uma página oficial do GitHub que garanta o suporte a SHA-256. O que há é a
  prova prática do `wordlists-pt-br`: push, pull request, merge, Actions, CodeQL, release imutável e atestado funcionam
  lá. Aqui, o CI e o CodeQL rodaram no primeiro envio, em 2026-12-27.

## Rever quando

O GitHub limitar esse formato, ou uma ferramenta de que o projeto precisa não funcionar com ele. Quando o `pre-commit`
corrigir o relato acima, tire da página do fluxo o que ela diz sobre `git push origin --delete`.
