# Bugs: hooks e testes

O índice, as severidades e o modelo de entrada estão no [README](README.md). O que deu errado nos hooks do projeto irmão
está no [registro dele](https://github.com/murilobarbosa2002/wordlists-pt-br/blob/main/docs/bugs/hooks-and-tests.md).

## O teste da página de 50 MiB falhava com a máquina ocupada

- **Data:** 2026-12-29
- **Severidade:** média
- **Commit:** `a2ac8cbb`
- **Versão:** ainda não lançada

### O que aconteceu

O teste do limite de 50 MiB passava dos seus 60 segundos quando outra suíte ocupava o processador. O hook de commit roda
os testes, então o commit era recusado. A falha parecia um achado, porque no Windows um programa encerrado pelo limite
de tempo sai com 1:

```text
assertion `left == right` failed
  left: Some(1)
 right: Some(0)
```

### Causa raiz

A página do teste tinha um payload e espaços até completar 50 MiB. O programa separava as tags dela inteira quatro
vezes, uma por extrator e uma para os frameworks ainda não lidos, e isso levava uns 15 segundos na versão de teste, com
a máquina livre. O limite de tamanho, que é o que o teste prova, é conferido antes disso.

### Como foi encontrado

Nas conferências da issue #58: o teste falhou três vezes no mesmo dia, sempre com a máquina cheia. Virou a issue #69.

### Impacto

Três rodadas refeitas. Nenhum commit errado entrou.

### Correção

A página do teste só tem espaços. O programa a lê inteira e responde que ela está vazia; com um limite menor,
responderia que ela passa dele. E um teste que passa do limite de tempo diz isso.

**O que se perde:** nenhum teste passa mais uma página de 50 MiB pelos extratores.

### Verificação

`a_file_of_exactly_fifty_mebibytes_does_not_pass_the_limit`, em `crates/hydraleak/tests/saved_pages.rs`, falha com o
limite em 49 MiB, e o vizinho dele, `a_page_that_was_not_read_gives_2_even_beside_a_clean_one`, em 51. À mão, com a
máquina cheia, o programa levou 2,7 s nesta página e 19,6 s na de antes, e com o limite de tempo em 0,3 s a falha disse
que passou do tempo. A demora de mais de 60 segundos não se repetiu nessa medida. O que nada confere: que um teste novo
não volte a demorar, a mensagem de tempo, e quanto uma página grande de verdade leva.
