# ADR-0001: Registrar as decisões de arquitetura

## Status

Aceito (2026-12-27)

## Contexto

Várias escolhas deste repositório não se explicam pelo código: o formato SHA-256, o macOS fora do CI, o Rust numa área
em que muitas ferramentas são em Go. Sem o motivo escrito, quem chega depois refaz a pergunta ou desfaz a escolha sem
saber o que ela evitava.

O [`wordlists-pt-br`](https://github.com/murilobarbosa2002/wordlists-pt-br), do mesmo mantenedor, registra as decisões
dele em ADRs desde 2026-12-23. Parte do que foi medido lá pesa aqui também, e os dois projetos seguem o mesmo fluxo.

## Decisão

- Uma decisão relevante ganha um ADR curto em `docs/adr/`. Relevante quer dizer que ela limita o trabalho futuro, é cara
  de reverter, ou uma pessoa razoável escolheria outra coisa.
- Só entra uma decisão **confirmada por quem mantém o repositório**. Uma proposta em aberto fica numa issue.
- O número é sequencial e nunca é reaproveitado. Uma decisão revertida ganha um ADR novo, e o antigo fica onde está, com
  o status apontando para ele.
- Cada ADR tem Status, Contexto, Decisão, Consequências e Rever quando. O modelo está na skill `create-adr`.
- **O que foi medido ou aconteceu no `wordlists-pt-br` é citado como de lá,** com a data. O que ainda não existe aqui é
  escrito como planejado.

## Consequências

- As páginas de `docs/contributing` dizem como o projeto trabalha; os ADRs dizem por quê.
- Uma escolha comum e fácil de desfazer não ganha ADR: ela aparece no código e no commit.
- Os 16 primeiros ADRs têm a mesma data e são anteriores ao primeiro extrator. O que eles dizem sobre extratores, regras
  e requisições ainda não foi posto à prova no código.
- Nenhuma ferramenta confere se uma decisão deixou de ser registrada. Quem revisa confere.

## Rever quando

Os ADRs deixarem de ser lidos antes das mudanças, ou ficarem tantos que o índice não ajude mais a achar o certo.
