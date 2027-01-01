# Princípios de desenho

A regra decide a partir de valores, e quem baixa, lê e mostra é o programa. Este é o princípio que mais pesa aqui. Todos
os desta página só valem quando deixam uma mudança mais fácil de achar, de testar ou de rever.

Onde cada coisa fica está em [arquitetura](architecture.md). A forma do código está em [estilo](code-style.md), e as
soluções prontas, em [design patterns](design-patterns.md). Aqui está como julgar um caso.

**De onde vêm os exemplos.** Um item que começa por **Exemplo** é inventado, e o código real pode usar outros nomes. Um
que cita o `wlbr` existe: é o CLI do projeto irmão,
[wordlists-pt-br](https://github.com/murilobarbosa2002/wordlists-pt-br), com a mesma arquitetura, e o link leva ao
arquivo. O `wlbr-lists`, do mesmo repositório, é o pacote com os comandos que geram as listas. Quem escrever o primeiro
caso real daqui troca o exemplo no mesmo pull request.

## A regra da dependência

Uma dependência aponta só para dentro. Dentro ficam as regras do projeto: reconhecer um framework, extrair o payload e
dizer que um campo não deveria estar ali. Elas não conhecem o programa: nem um caminho de arquivo, nem um argumento do
CLI, nem a tela, nem uma conexão. Que parte está de cada lado está em [arquitetura](architecture.md#camadas).

| O que se confere | Quem confere |
| --- | --- |
| A direção | O compilador. A biblioteca e o binário de um pacote são duas crates, e só o binário enxerga a outra |
| A pureza | O `clippy`, que recusa disco, tela, rede, ambiente e relógio na biblioteca, pelo `just lint` |

O que nenhuma ferramenta vê está no
[ADR-0014](../adr/0014-the-library-only-has-rules-and-the-program-lives-in-src-bin-hydraleak.md#consequências). O caso
mais comum é uma regra escrita dentro do programa: só a revisão pega.

## O núcleo puro

Uma função pura recebe valores e devolve valores. O trabalho tem três passos: ler, decidir e agir. Aqui, ler é baixar a
página, e agir é relatar. Só o do meio é regra.

O modelo é o caminho de uma página salva: `read_page`, em `bin/hydraleak/reading.rs`, lê o arquivo, `examine_page`, na
biblioteca, decide, e o `Report` relata. Os testes da regra não criam nenhuma pasta.

Ao escrever ou rever, pergunte:

- **Este `if` decide uma regra do projeto ou olha para o mundo?** "Este valor é um hash de senha?" vai para o núcleo. "O
  servidor respondeu?" e "a entrada é um terminal?" olham para o mundo e ficam no programa. Uma regra sobre a própria
  rede também fica: só requisitar as URLs recebidas
  ([ADR-0016](../adr/0016-hydraleak-only-requests-the-urls-it-receives.md)) é trabalho de quem baixa.
- **O teste desta regra precisa de um servidor ou de uma pasta temporária?** Então ela está presa à rede ou ao disco. O
  de um extrator precisa só do texto da página.
- **A função pura recebe outra que baixa ou lê?** Passe a página já baixada. A exceção é um arquivo HAR, grande demais
  para isso: o `har.rs` recebe um `Read`, que um teste troca por um texto
  ([ADR-0014](../adr/0014-the-library-only-has-rules-and-the-program-lives-in-src-bin-hydraleak.md#decisão)).

Não junte tudo de uma vez só para caber no molde. Uma lista de URLs pode ser grande, e baixar todas as páginas antes de
examinar a primeira guardaria todas na memória. O programa vai baixar e entregar uma página por vez. Com um arquivo HAR
já é assim: `examine_navigation` examina uma resposta antes de ler a próxima. No `wlbr-lists`, `visit_text_files`, em
[`text_files.rs`](https://github.com/murilobarbosa2002/wordlists-pt-br/blob/main/crates/wlbr-lists/src/bin/wlbr-lists/text_files.rs),
faz o mesmo com os arquivos do SecLists.

## SOLID

São perguntas sobre quem muda o quê e quem depende de quem. O código não tem nenhuma `trait` própria, então o L e o I
aparecem nas funções recebidas como argumento, nos módulos e nas assinaturas.

**S, responsabilidade única.** Junte o que muda pelo mesmo motivo e separe o que muda por motivos diferentes. O motivo é
uma pessoa que pede a mudança. "Fazer uma coisa só" é outra regra, a das funções.

- **Segue:** o `nuxt.rs` trata só de como o Nuxt escreve os dados. O `rules/rules.yaml` muda quando uma regra deixa
  passar um dado ou acusa à toa. O `json_lines.rs`, a pedido de quem lê o JSONL.
- **Exemplo que fere:** um extrator que descarta a chave `csrf_token` por conta própria. Ele passa a mudar também com as
  regras, e as dos outros frameworks não ficam sabendo.
- **No `wlbr`:** [`target.rs`](https://github.com/murilobarbosa2002/wordlists-pt-br/blob/main/crates/wlbr/src/target.rs)
  juntou a leitura de uma linha, a limpeza dos nomes e o aviso de dado sensível, e cada uma muda por um motivo
  diferente. Depois, teve de ser dividido em módulos, na pasta `target/`.
- Confere: a revisão. Diga quem pediria cada mudança do arquivo.
- Não aplique a um arquivo comprido com um motivo só. Ele continua inteiro.

**O, aberto e fechado.** Acrescente comportamento sem mexer no código que já está certo.

- **Segue:** um framework novo é um arquivo novo, como o `inertia.rs`. Uma regra nova é uma entrada em
  `rules/rules.yaml`.
- **Aceito:** um framework novo também entra no `enum` `Framework`, porque alguém precisa saber que ele existe.
- Confere: o compilador, porque um caso esquecido no `match` não compila, e o `clippy`, que recusa um `_` no `match` de
  um `enum`. A lista `Framework::ALL`, quem confere é o `tests/extractors.rs`.
- Não crie um sistema de plugins para um conjunto pequeno e fechado, como os frameworks que o binário conhece.

**L, substituição de Liskov.** Quem usa uma interface não pode ser surpreendido por uma implementação dela. Vale para
qualquer contrato, e não só para herança.

- **Exemplo que fere:** um extrator devolve um payload vazio quando não consegue ler o da página, e os outros devolvem
  um erro. Os dois compilam. O programa trata a página que ele não leu como uma página limpa.
- **No `wlbr`:** `has_number`, em
  [`pii.rs`](https://github.com/murilobarbosa2002/wordlists-pt-br/blob/main/crates/wlbr/src/pii.rs), entrega só dígitos
  à função que recebe. Uma que esperasse a pontuação do CPF compilaria sem achar nada.
- Confere: o compilador, a assinatura. O sentido, os mesmos casos de teste rodados em cada extrator.
- Não aplique onde não há o que trocar: sem `trait` e sem função recebida como argumento, a pergunta não existe.

**I, segregação de interfaces.** Mantenha a interface pequena, para ninguém depender do que não usa.

- **Exemplo que segue:** uma regra recebe a chave e o valor, e não a URL, os cabeçalhos nem os argumentos do programa.
- **Exemplo que fere:** um tipo usado por todos os extratores mora no arquivo do Next.js, e o do Nuxt importa um módulo
  de outro framework só por causa dele.
- Confere: a revisão. O sinal é importar um módulo de outro assunto só por causa de um tipo.
- Não crie um arquivo por função nem uma `trait` por método.

**D, inversão de dependência.** A regra não depende do detalhe. A dependência aponta para a regra.

- **Segue:** `extract`, em `inertia.rs`, recebe o texto da página e não sabe se ele veio da rede ou de `testdata/`. É
  por isso que o teste dele não precisa de um servidor. No `wlbr-lists`, `find_problems`, em
  [`verify.rs`](https://github.com/murilobarbosa2002/wordlists-pt-br/blob/main/crates/wlbr-lists/src/verify.rs), recebe
  bytes pelo mesmo motivo.
- **Exemplo que fere:** uma lista de chaves que não são problema escrita em `bin/hydraleak/`. Quem usar as regras por
  outro caminho teria de escrevê-la de novo.
- Confere: o `clippy` recusa a regra que busca o disco ou a rede, e o compilador, a que chama o programa. A que nasce
  dentro do programa nenhum dos dois vê, e ela fica com a revisão.
- Inverta passando o dado já lido, e não com uma `trait`.

## Código limpo

### Dividir uma função

O número de linhas não decide. Extraia um trecho quando as três respostas forem sim:

1. **O nome diz mais do que o código?** Exemplo: `is_bcrypt_hash` pode ter uma linha e vale a pena. Sem o nome, ninguém
   sabe por que um texto que começa por `$2y$` importa.
2. **O trecho faz menos que a função de onde sai?** Senão, só mudou de lugar.
3. **Dá para entendê-lo sem voltar a quem o chama?** `find_sensitive_data`, no `target.rs` do `wlbr`, recebe uma URL e
   responde sozinha.

Divida também a função em que um booleano escolhe entre dois trabalhos. No `wlbr-lists`, `run_generate` grava,
`run_generate_check` confere, e o `match` de `run`, em
[`main.rs`](https://github.com/murilobarbosa2002/wordlists-pt-br/blob/main/crates/wlbr-lists/src/bin/wlbr-lists/main.rs),
escolhe uma das duas.

Um booleano que é um dado não pede divisão. Ele vira um tipo com nome, como o `Plural`, de
[`variations.rs`](https://github.com/murilobarbosa2002/wordlists-pt-br/blob/main/crates/wlbr/src/variations.rs), no
`wlbr`, porque ninguém entende um `true` solto sem abrir a função.

Não divida:

- **O que só faz sentido junto.** O laço de `read_pieces`, em `html_pieces.rs`, atualiza o script aberto, os desenhos
  abertos e a posição do último pedaço. O corpo dele viraria uma função com vários argumentos mutáveis, e quem lê teria
  de ir e voltar.
- **Regras em que a ordem importa.** Em `pluralize`, de `variations.rs`, a primeira condição que casa vence. Em pedaços,
  a ordem some.

### O que o debate concluiu

Robert Martin e John Ousterhout discutiram isso entre setembro de 2024 e fevereiro de 2025. Os dois aceitam que dá para
dividir demais e que se deve evitar funções emaranhadas, em que é preciso ler uma para entender a outra. Discordam de
até onde ir: na dúvida, Martin divide, porque dá para juntar de novo, e Ousterhout acha a função inteira mais fácil de
ler do que as emaranhadas. Das três perguntas acima, as duas primeiras são o critério de Martin, e a terceira é a
objeção de Ousterhout.

Não cite *Clean Code* para defender um número de linhas. A segunda edição fala em "poucas linhas" e chama os princípios
de orientação, e não de lei. O limite de 100 linhas que o `just lint` cobra é do Clippy.

### Um nível de detalhe

A regra está em [estilo](code-style.md#funções). No `wlbr`, `create_target_lists` se lê como uma lista de passos:
escolhe os arquivos, monta as listas, grava e relata. `run_diff`, no
[`diff.rs`](https://github.com/murilobarbosa2002/wordlists-pt-br/blob/main/crates/wlbr-lists/src/bin/wlbr-lists/diff.rs)
do `wlbr-lists`, lê o SecLists e a lista, compara e escreve cada linha da tabela no mesmo corpo.

Só a revisão confere isso, porque o `clippy` conta linhas e não níveis. Tente dizer os passos da função numa frase. Se a
frase precisa de um detalhe, como o cabeçalho da tabela, ele pede uma função. Uma função com um passo só não precisa
disso.

### Nomes

As regras estão em [estilo](code-style.md#nomes), e só a revisão as confere. O princípio é um: o nome conta o que
surpreenderia quem chama. Exemplo: `find_leaks` não avisa se para no primeiro achado, e `find_first_leak` avisa. No
`wlbr`, `write_new_file` avisa que grava e que o arquivo tem de ser novo, mas não que uma lista vazia não cria arquivo.

A regra de não ter comentários é deste projeto ([ADR-0003](../adr/0003-code-is-in-english-and-has-no-comments.md)).
Martin e Ousterhout aceitam comentários, então não cite *Clean Code* para defendê-la.

## Prática profissional

De *The Clean Coder* e dos textos de Martin sobre o mesmo tema, o que já tem regra aqui:

| O que o autor diz | A regra daqui | O que confere |
| --- | --- | --- |
| Dizer que terminou sabendo que não terminou é talvez o pior comportamento. "Pronto" precisa de uma definição que não dependa de quem fez | `just check` e `just hooks` verdes até o fim, e o relato diz o que não foi rodado ([testes](testing.md#rodando)) | O CI confere os dois. O relato, a revisão |
| Um profissional sabe que o próprio código funciona | O teste de um bug falha sem o conserto, e você o viu falhar ([testes](testing.md)) | A revisão |
| Não deixar defeito se acumular de caso pensado, no comportamento nem na estrutura | Um problema achado no meio de outra tarefa vira outra issue ([fluxo](issues-branches-and-pull-requests.md#a-issue)) | Nada. Uma issue parada só registra o defeito: a fila precisa andar |
| Entregar em partes pequenas e frequentes | Uma issue e um assunto por pull request. Mover e mudar em commits separados ([arquitetura](architecture.md#arquivos-grandes)) | O `flow` confere a issue. O assunto, a revisão |

## O que estas ideias não pedem aqui

- **Uma `trait` com uma implementação só.** Quando ela se paga está em [design patterns](design-patterns.md).
- **Quatro camadas.** O próprio Martin diz que os círculos são um esquema e que o número pode ser outro. A direção é que
  não muda. O `wlbr` e o `hydraleak` têm dois lados, e isso basta: cada projeto tem mais de 6.000 linhas sem os testes.
- **Função de duas linhas.** Martin conta que as de 2 a 4 linhas do livro vinham de um programa de exemplo, e não de
  um limite.
- **Teste antes de todo código.** Para Martin, é o mínimo de um profissional. Aqui, o teste vem primeiro no
  conserto de um bug e antes de refatorar o que nenhum teste vê ([testes](testing.md#refatorar-com-segurança)).

## Fontes

Nenhum dos livros foi lido inteiro. O que está aqui vem de artigos e entrevistas dos autores, do debate e das amostras
que a editora publica. Antes de atribuir uma frase a um livro, ache-a num destes links, consultados em 2026-12-26.

- Robert C. Martin, no blog dele:
  [a regra da dependência](https://blog.cleancoder.com/uncle-bob/2012/08/13/the-clean-architecture.html),
  [SRP](https://blog.cleancoder.com/uncle-bob/2014/05/08/SingleReponsibilityPrinciple.html),
  [OCP](https://blog.cleancoder.com/uncle-bob/2014/05/12/TheOpenClosedPrinciple.html),
  [as cinco letras](https://blog.cleancoder.com/uncle-bob/2020/10/18/Solid-Relevance.html) e
  [o juramento do programador](https://blog.cleancoder.com/uncle-bob/2015/11/18/TheProgrammersOath.html).
- *Clean Code*, segunda edição: [trecho do capítulo 3](https://www.informit.com/articles/article.aspx?p=3222335).
- *The Clean Coder*:
  [amostra com o capítulo 4](https://ptgmedia.pearsoncmg.com/images/9780137081073/samplepages/0137081073.pdf) e
  [entrevista](https://www.informit.com/articles/article.aspx?p=1711821).
- [O debate entre Ousterhout e Martin](https://github.com/johnousterhout/aposd-vs-clean-code/blob/main/README.md).
- Núcleo puro: [Gary Bernhardt](https://www.destroyallsoftware.com/screencasts/catalog/functional-core-imperative-shell)
  e Mark Seemann, sobre [os três passos](https://blog.ploeh.dk/2020/03/02/impureim-sandwich/) e sobre
  [não injetar o que lê](https://blog.ploeh.dk/2017/02/02/dependency-rejection/).
- Booleano que escolhe o trabalho: [Martin Fowler](https://refactoring.com/catalog/removeFlagArgument.html).
- Quando uma `trait` se paga: [matklad](https://matklad.github.io/2020/08/15/concrete-abstraction.html).
