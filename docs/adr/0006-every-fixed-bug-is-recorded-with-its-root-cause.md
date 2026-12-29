# ADR-0006: Todo bug corrigido é registrado com a causa raiz, em docs/bugs

## Status

Aceito (2026-12-27). Emendado (2026-12-28): a entrada diz a primeira versão com o conserto, e um hook confere o modelo e
o índice.

## Contexto

O commit diz o que mudou, e o changelog, o que uma versão traz. Nenhum dos dois guarda como um bug foi encontrado, por
que ele existia e o que prova que ele sumiu.

Dois casos do `wordlists-pt-br` mostram o custo, e os hooks de lá são os mesmos daqui. O hook que barra nomes de
clientes [passava sem checar nada dentro de uma
worktree](https://github.com/murilobarbosa2002/wordlists-pt-br/blob/main/docs/bugs/hooks-and-tests.md#o-bloqueio-de-nomes-de-clientes-não-checava-nada-numa-worktree),
em silêncio. E um teste que roda `git` [herdou as variáveis do hook e agiu no repositório
real](https://github.com/murilobarbosa2002/wordlists-pt-br/blob/main/docs/bugs/hooks-and-tests.md#um-teste-que-roda-git-agiu-no-repositório-real).
Quem escreve o próximo hook ou o próximo teste não descobre isso lendo o código.

## Decisão

- Todo bug corrigido ganha uma entrada em `docs/bugs/`, na mesma branch da correção: o que aconteceu, a causa raiz, como
  foi encontrado, o impacto, a correção, a primeira versão com ela e como saber que ele não voltou.
- Um índice lista todas, e ele é lido antes de um trabalho que não seja trivial.
- O hook `check-bug-register` recusa uma entrada fora do modelo ou sem a linha dela no índice, e uma linha sem a
  entrada.
- O que o registro da época não diz fica dito, em vez de ser inventado.
- Um bug aberto fica numa issue. Uma falha de segurança segue o [`SECURITY.md`](../../SECURITY.md) e só é registrada
  aqui depois de corrigida.
- Um bug do `wordlists-pt-br` fica no registro de lá. Quando a lição vale aqui, a página aponta para ele.

## Consequências

- Cada correção custa mais uma entrada, além do changelog.
- Fechar uma versão custa mais um passo: trocar "ainda não lançada" pelo número. Nada confere isso sozinho.
- **Nenhuma ferramenta cobra a entrada que falta.** A skill `record-change` e o modelo de PR a pedem, e a revisão
  confere. Das doze primeiras, quatro foram escritas depois: nenhuma veio de uma branch `fix`.

## Rever quando

As entradas deixarem de ser escritas ou lidas.
