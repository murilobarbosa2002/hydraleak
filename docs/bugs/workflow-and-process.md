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

## As páginas mandavam rodar só o `just check`, e o CI roda mais

- **Data:** 2026-12-27
- **Severidade:** média
- **Commit:** `9db997f3`
- **Versão:** ainda não lançada

### O que aconteceu

O `CLAUDE.md`, a página do fluxo e a skill de revisão mandavam rodar só o `just check` antes de dar uma mudança como
pronta, e a de montar a máquina dizia que ele "é o que o CI roda". Ele não roda os hooks: uma mudança só de texto
passava nele e podia falhar no job `hooks`.

O ADR-0007 e a skill `record-change` também proibiam editar a página de uma versão fechada, e a de
[privacidade](../contributing/privacy.md#numa-versão-publicada) manda tirar dela um dado que não devia estar lá.

### Causa raiz

As páginas foram copiadas do projeto irmão, e ninguém as comparou com a tabela de jobs do `ci.md`, da mesma cópia. O
projeto irmão corrigiu as dele no mesmo dia, minutos depois.

### Como foi encontrado

Ao comparar as convenções daqui com as do projeto irmão, já corrigidas, na issue #3.

### Impacto

Nenhum conhecido.

### Correção

As páginas pedem o `just check` e o `just hooks`, e as três regras sobre a versão fechada dizem a mesma exceção.

### Verificação

Nenhum teste compara as páginas entre si. Três páginas ainda descreviam mal o `just hooks`, e isso só foi corrigido no
dia seguinte, no `e208d629`.

## Duas linhas de uma tabela apareciam partidas

- **Data:** 2026-12-28
- **Severidade:** baixa
- **Commit:** `c345e345`
- **Versão:** ainda não lançada

### O que aconteceu

Na página de extratores e regras, duas linhas da tabela que ensina a escolher entre regra de nome e de valor apareciam
no GitHub partidas em quatro, com o texto na coluna errada.

### Causa raiz

Um ajuste para 120 colunas quebrou as linhas da tabela, no commit `ade8dc2a`. Uma linha de tabela não pode ser
quebrada.

### Como foi encontrado

Ao mexer na mesma página, para escrever as regras de nome de chave. O texto do pull request #23 diz que ela estava
quebrada desde o primeiro commit, e isso está errado: ela estava inteira antes do `ade8dc2a`.

### Impacto

Só a aparência. A página ficou assim entre dois pull requests.

### Correção

As duas linhas voltaram a ser uma só cada, dentro do commit que criou as regras.

### Verificação

Uma busca em todos os commits não achou outra tabela partida. Nenhuma ferramenta confere isso.

## Quebrar o código de propósito deu um resultado falso

- **Data:** 2026-12-28
- **Severidade:** média
- **Commit:** não há
- **Versão:** não há

### O que aconteceu

Para provar os testes que reconhecem um framework ainda não lido, 24 quebras foram feitas numa cópia do projeto. Só 6
pareceram ser pegas. Uma das outras, refeita à mão, fazia o teste falhar como devia.

### Causa raiz

Não foi isolada. A suspeita é o programa antigo ter rodado: a cópia ia para uma pasta já compilada e guardava a data
original dos arquivos, e o `cargo` decide o que recompilar por essa data. Um projeto mínimo repetiu o efeito, sem nenhum
aviso. Mas o arquivo quebrado era gravado com a data de agora, e isso a suspeita não explica.

### Como foi encontrado

Pelo número, baixo demais para aqueles testes.

### Impacto

Uma rodada refeita. No sentido contrário, o erro daria como provado um teste que não prova nada.

### Correção

O script passou a atualizar a data de cada arquivo copiado e a acusar uma rodada em que nenhum teste rodou. Na seguinte,
as 24 quebras foram pegas. A regra está em [testes](../contributing/testing.md).

### Verificação

Nenhum teste: o script é de uso local. Uma primeira rodada sem quebra só pega um programa quebrado que sobrou. O sinal do
programa antigo é passar uma quebra que se sabe ser pega.

## A descrição do projeto no GitHub dava frameworks planejados como lidos

- **Data:** 2026-12-28
- **Severidade:** baixa
- **Commit:** `4fdedda3`
- **Versão:** ainda não lançada

### O que aconteceu

A descrição do repositório no GitHub dizia que o programa acha dados no Inertia, no Livewire, no Next.js e no Nuxt, e os
três últimos estavam nos tópicos. O programa só lia o Inertia.

### Causa raiz

A descrição e os tópicos ficam fora do repositório. A página de documentação em dia já mandava revisar a descrição, mas
pedia só "os frameworks", sem separar os lidos dos planejados. Os tópicos não estavam em página nenhuma.

### Como foi encontrado

A issue #34 não diz.

### Impacto

Quem lesse só a descrição esperaria uma leitura que não existia. O `README.md` dizia o que era planejado.

### Correção

A descrição diz o que o programa lê e o que vem depois, e um framework só ganha o seu tópico quando passa a ser lido. A
regra está em [documentação em dia](../contributing/documentation.md#a-descrição-no-github).

### Verificação

As leituras periódicas da documentação conferem os dois. Nenhum job avisa.
