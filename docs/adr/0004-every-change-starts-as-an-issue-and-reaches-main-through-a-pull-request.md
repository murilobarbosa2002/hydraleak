# ADR-0004: Toda mudança começa numa issue e entra na main por um pull request

## Status

Aceito (2026-12-27)

## Contexto

Com push direto, um commit com erro chega à `main` e só depois o CI avisa. E uma mudança sem issue deixa o motivo só na
cabeça de quem a fez.

Mais de uma pessoa ou agente pode trabalhar na mesma máquina. Trocar de branch na mesma pasta mistura os trabalhos.

O `wordlists-pt-br` segue este fluxo desde 2026-12-23, e desde 2026-12-25 com os mesmos scripts de conferência.

## Decisão

- **Toda mudança começa numa issue,** com o título no padrão `tipo(escopo): descrição`, em português. Um problema achado
  no meio de outra tarefa vira outra issue, e não entra escondido na branch aberta.
- **Cada issue ganha uma branch** `tipo/N-descricao`, numa worktree própria, a partir da `main` atualizada.
- **Ela entra na `main` só por um pull request,** cujo texto começa por `Closes #N`. Uma issue, um assunto, um PR.
- **O que já foi enviado não se reescreve:** nada de rebase, amend ou force push. Para trazer a `main`, faz-se o merge
  dela na branch.
- **Exceções:**
  - O primeiro envio, que cria a `main`, não tem pull request: o repositório está vazio, e não há branch que o receba.
    [Os passos](../contributing/ci.md#o-primeiro-envio) valem uma vez só.
  - Os PRs do Dependabot não têm issue.
  - Num PR vindo de um fork, o nome da branch fora do padrão só gera um aviso, porque trocá-lo fecharia o PR.
  - Uma falha de segurança começa num relatório privado, e a issue dela é aberta junto com o PR, quando o conserto está
    pronto: antes disso, a issue contaria a falha a todo mundo.

## Consequências

- Uma correção de uma linha custa uma issue, uma branch e um PR.
- O histórico guarda o motivo de cada mudança, ligado ao commit que a fez.
- O check `flow` confere o título, o `Closes #N`, a issue e o nome da branch (`scripts/hooks/check_flow.py`). Ele ainda
  não rodou neste repositório.
- Quem obriga o PR é a proteção da `main` ([ADR-0011](0011-main-is-protected-and-only-accepts-merge-commits.md)), que
  será ligada depois do primeiro envio. Até lá, só os hooks de cada máquina recusam um commit ou um envio direto.
- O botão "Revert" do GitHub cria uma branch fora do padrão, que o `flow` recusa. Desfazer algo também começa numa
  issue.

## Rever quando

O custo do processo passar a adiar correções pequenas, como erros de digitação na documentação.
