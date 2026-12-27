---
name: refactor
description: Mudar a estrutura do código do hydraleak sem mudar o que ele faz, com prova a cada passo. Use para mover uma função, dividir um arquivo ou trocar um tipo.
---

# Refatorar sem mudar o comportamento

Refatorar muda a forma e deixa igual tudo o que se vê de fora: o texto em stdout e em stderr, byte a byte, a ordem dos
achados, as requisições que saem e o código de saída. Se algum deles muda, não é refatoração: é outra issue.

Leia antes `docs/contributing/architecture.md`, `docs/contributing/testing.md` e, se o código vai mudar de arquivo,
`docs/adr/0014-the-library-only-has-rules-and-the-program-lives-in-src-bin-hydraleak.md`.

1. **Escreva numa frase o que a forma atual atrapalha,** com um caso. "Mudar o texto de um erro de conexão exige
   abrir o arquivo que também monta a saída" serve. "O arquivo está grande" não serve. Sem a frase, pare aqui. Mostre o
   plano ao mantenedor antes de editar.
2. **Siga os passos de "Refatorar com segurança",** em `docs/contributing/testing.md`: gravar a saída com
   `scripts/refactoring/cli_snapshot.py`, completar o teste que falta, mover antes de mudar e comparar a cada passo.
3. **Feche.** Procure com `git grep` cada função movida e o caminho antigo, inclusive em `docs` e `.claude`, e corrija
   as páginas que os citam, a começar pelas tabelas "quero mudar isto" e "Camadas" de `architecture.md`. Siga com
   `record-change` e `pr-self-review`.

Um defeito achado no caminho vira uma issue, e a saída errada continua igual até lá. A exceção é dado pessoal ou de
cliente: pare e avise o mantenedor.

## O que parece igual e não é

O programa ainda é um esqueleto, e esta seção só tem o que já dá para dizer. Ao descobrir outro par no meio de uma
refatoração, acrescente-o aqui.

- **Não é deste framework, o payload saiu vazio e não consegui ler:** os três casos de um extrator terminam sem achado,
  mas só o segundo diz que não há dado no payload. Juntar dois deles esconde uma falha.
- **Dois valores iguais:** só junte numa constante os que mudam pelo mesmo motivo. O limite do corpo de uma página e o
  de um arquivo de regras podem ter o mesmo número hoje e assuntos diferentes.
- **A ordem dos achados faz parte da saída.** Quem compara duas execuções vê uma mudança de ordem como uma diferença.
- **Uma mensagem e o código de saída:** quem usa o programa num script decide pelo código. Trocar um erro de lugar pode
  mudar o código sem mudar a frase.
