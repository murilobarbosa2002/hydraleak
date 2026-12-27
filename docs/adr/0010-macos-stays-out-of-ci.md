# ADR-0010: O macOS fica fora do CI

## Status

Aceito (2026-12-27)

## Contexto

O plano do projeto cita binários para Linux, Windows e macOS. O CI precisaria testar os três.

O `wordlists-pt-br` tentou. Nos testes de 2026-12-23, os jobs em runners Apple Silicon ficaram até 20 minutos na fila
sem receber uma máquina, e o resultado do CI esperava por eles. Os runners Intel funcionaram, mas serão aposentados pelo
GitHub. Neste repositório o macOS não foi testado.

## Decisão

- A matriz do job `quality` tem só `ubuntu-latest` e `windows-latest`.
- A documentação diz que o macOS não é testado, em vez de prometer que funciona.
- Nenhuma versão traz um binário de macOS enquanto ninguém o testar.

## Consequências

- O código de hoje não usa nada próprio de um sistema e deve compilar no macOS, mas ninguém verifica. Um defeito só do
  macOS chega por uma issue.
- As dependências de rede, que ainda vão entrar ([ADR-0016](0016-hydraleak-only-requests-the-urls-it-receives.md)),
  podem mudar isso: as que o `wlbr` teve compilavam código em C, que depende mais do sistema.
- Quem usa macOS precisa compilar por conta própria.

## Rever quando

Um runner Apple Silicon passar a atender o repositório em poucos minutos, ou alguém se oferecer para testar no macOS. O
binário de macOS do plano depende disso: para publicá-lo, é preciso antes um jeito de compilá-lo e de testá-lo.
