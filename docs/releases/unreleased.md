# Não lançado

- **Situação:** Em desenvolvimento
- **Resumo:** Uma conexão com a senha num parâmetro, como `Pwd=`, é achada. A senha de uma URL codificada ou de um
  endereço `jdbc:` some do endereço de uma resposta e do dos dados que faltam numa página. A página de instalação diz o
  que foi testado com a `0.1.0` publicada.

## Adicionado

### A conexão com a senha num parâmetro

A regra `connection-value`, em `high`, aponta uma conexão, um endereço ou um formulário com a senha num parâmetro, como
`Server=banco.exemplo;Uid=loja;Pwd=senha` e `jdbc:postgresql://banco.exemplo/loja?user=loja&password=senha`, com quase
qualquer nome de chave. Se a conexão é o nome de uma chave, ele não sai mais no caminho.

**Por quê.** Essas formas passavam caladas, e a página saía com o código 0. Como nome de uma chave, a senha separada por
`;` saía em claro no caminho, também sem o `--show-values`.

**Como funciona.** O parâmetro se chama `password`, `passwd`, `pwd` ou `senha`, e vem depois de um `?`, de um `&` ou de
um `;`, ou abre o texto, se outro parâmetro vem em seguida. Num endereço, `pwd` não conta, porque é o nome da senha no
link de uma reunião do Zoom. Uma senha vazia, mascarada com `****` ou um molde como `{password}` não conta.
`{inven;tada}` conta, porque é como o ODBC escreve uma senha com sinais. As expressões das regras de valor só rodam num
texto que tem os sinais que elas exigem, como o `=` e o `@`.

**Onde está.** `rules/rules.yaml` e `value_pattern.rs`.

**Limites.** Passam caladas a conexão do Oracle na forma `loja/senha@banco`, a do Go sem `://`, a que separa os
parâmetros por espaço, vírgula ou parênteses, a que tem um acento ou uma quebra de linha, a senha com espaço e um
segredo com outro nome, como `AccountKey=`. Se uma delas é o nome de uma chave, a senha ainda aparece no caminho. Um
exemplo de documentação, uma conexão com `REDACTED`, um molde sem chaves, como `:password`, e `?password=false` são
acusados à toa. Um endereço com `?password=` usado como nome de chave sai só com a posição, e a rota dele não aparece
mais. Os outros casos estão no ADR-0020.

**Testes.** Vinte e seis conexões debaixo de três nomes de chave, trinta e três textos parecidos que não são achados e
cinco nomes de chave em que a senha some do caminho, em `findings.rs`, e os sinais que uma expressão exige, em
`value_pattern.rs`. Em 25 arquivos montados com contratos de API e documentação públicos, em 2027-01-02, a regra não
acusou nada, e os 1.886 achados das outras ficaram iguais. Em 176 MiB de código público em Python e em Rust, também não
acusou nada, e outras linguagens não foram medidas. Nenhuma de 73.467 rotas de contratos públicos de API, nem os 35.619
pedaços delas usados como nome de chave, mudou na saída. Com outros programas rodando na máquina, uma página com 200 mil
valores curtos foi de 2,3 para 1,2 segundo, e um HAR com cem mil endereços, de 5,4 para 2,9. Um valor de 10 MB cheio de
`pwd=`, feito para gastar tempo, foi de 0,5 para 4,0.

**Referências.** A emenda no
[ADR-0020](../adr/0020-a-rule-is-a-list-of-words-with-examples-that-prove-it.md#a-forma-de-um-valor).

**Para quem usa:** uma conexão com a senha num parâmetro, como `Pwd=`, ou um endereço com `?password=` ou `?senha=`, é
um achado `high`. Uma página que saía com o código 0 pode passar a sair com 1. Se você guardou um resultado de uma
versão anterior, procure `Pwd=` e `Password=` nos caminhos: uma senha que apareça ali precisa ser trocada por quem é
dono dela.

## Corrigido

### A senha de uma URL codificada ou de um `jdbc:` aparecia no endereço

A senha de uma URL codificada que está dentro do caminho de outra e a de um endereço `jdbc:` somem do endereço de uma
resposta, com o `--har`, e do endereço dos dados que faltam numa página, com o `--html`.
`postgres%3A//loja%3Asenha/forte%40banco.exemplo/loja`, que saía como `postgres%3A//loja%3Asenha/…/loja` com o `--html`,
sai como `postgres%3A//…/loja`. De um `jdbc:`, só sai o começo, como `jdbc:oracle:…`.

**Por quê.** O programa só conhecia `esquema://usuario:senha@servidor`, sem codificar. Com o `--har`, um pedaço de uma
senha com barra parecia uma rota. Com o `--html`, a senha podia sair inteira.

**Como funciona.** O `:`, a `/` e o `@` contam também como `%3A`, `%2F` e `%40`, se o `esquema:/` está codificado. De um
`jdbc:`, some tudo depois do nome do banco, até o fim do endereço, porque cada banco põe a senha num lugar.
`jdbc:mysql://usuario:senha@servidor/loja`, que saía como `jdbc:mysql://…/loja`, sai como `jdbc:mysql:…`.

**Onde está.** `hide_the_passwords`, em `address.rs`.

**Limites.** Ainda aparece um pedaço de uma senha com `?` ou `#` que, antes dele, tem um `@`, começa por uma barra ou
parece uma porta. Aparece também a de uma URL codificada duas vezes ou só em parte, e a que está num parâmetro fora de
um `jdbc:`, como em `sqlserver://banco;password=`. Some à toa uma rota codificada com a forma de uma senha, como já
acontecia sem codificar: o resto de `at%3A//did%3Aplc%3Aexemplo/posts` e, numa URL com porta e um `%40` adiante, o que
está entre os dois. Os outros casos estão no ADR-0022.

**Testes.** Nove URLs codificadas, vinte e oito endereços `jdbc:` e dezessete rotas que ficam como eram, em
`address.rs`, e a saída inteira do programa, em `navigations.rs` e em `saved_pages.rs`. Em 2027-01-01, cada uma de
quatorze formas, com 8 mil senhas sorteadas, deu sempre o mesmo endereço, sem nenhum pedaço delas, com o `--har` e com o
`--html`. Nas formas sem codificar, o sorteio não tinha `?` nem `#`. De 73.467 rotas de contratos públicos de API,
sozinhas ou dentro de uma URL codificada, só mudam 33, que têm um `@`, e só se a URL tem uma porta. Cem mil endereços
levam 1,9 segundo nas duas versões.

**Referências.** As emendas no
[ADR-0022](../adr/0022-hydraleak-reads-a-recorded-navigation-with-har-and-shows-only-the-route.md#o-que-sai) e no
[ADR-0019](../adr/0019-a-key-path-reads-like-code-and-no-two-places-share-one.md#decisão), e o [registro do
bug](../bugs/command-line.md#a-senha-de-uma-url-codificada-ou-de-um-jdbc-aparecia-no-endereço).

**Para quem usa:** a senha de uma URL codificada, ou de um endereço `jdbc:`, podia aparecer no endereço de uma resposta,
com o `--har`, ou no dos dados que faltam numa página, com o `--html`. Se você guardou um resultado de uma versão
anterior, procure nos endereços, também nas mensagens, um `jdbc:`, um `%3A`, um `//` no meio ou um pedaço que você não
reconhece depois de um `…`. Uma senha que apareça ali, mesmo só um pedaço, precisa ser trocada por quem é dono dela.
Agora, de um `jdbc:` só sai o começo, como `jdbc:oracle:…`. Ainda pode aparecer um pedaço de uma senha com `?` ou `#`, a
de uma URL codificada duas vezes ou só em parte, e a que está num parâmetro fora de um `jdbc:`.

## Documentação

### A instalação, conferida com a `0.1.0`

A tabela "Onde foi testado" falava da `0.1.0-rc.1`. Ela passa a falar da `0.1.0`, com os mesmos comandos repetidos nos
pacotes publicados, no Windows e no Linux.

**Onde está.** [`docs/reference/install.md`](../reference/install.md#onde-foi-testado).

**Limites.** O download com o `curl` no Windows, o atestado no Linux, o `sudo install`, a mudança do `Path` da conta no
Windows e a compilação no Linux continuam sem teste.
