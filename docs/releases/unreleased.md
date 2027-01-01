# Não lançado

- **Situação:** Em desenvolvimento
- **Resumo:** Uma chave secreta da Stripe, um token do GitHub e o identificador de uma chave da AWS são achados pela
  forma, com qualquer nome de chave, e também uma URL com a senha dentro. Um CPF só com dígitos é achado numa chave de
  documento. Com o `--har`, uma chave de provedor só com letras não sai mais no endereço. A página de instalação diz o
  que foi testado com a `0.1.0-rc.1` publicada.

## Adicionado

### As chaves da Stripe, do GitHub e da AWS

Três regras apontam uma chave de provedor pela forma do valor, com qualquer nome de chave: `stripe-key-value` e
`github-token-value`, em `high`, e `aws-key-id-value`, em `low`.

**Por quê.** Com um nome como `stripe` ou `github`, a chave passava calada, e a página saía com o código 0.

**Como funciona.** Cada regra pede o prefixo que o provedor documenta e um tamanho mínimo. A da AWS pede os 20
caracteres exatos. O `ghs_` do GitHub é achado no formato antigo e no de 2026, com perto de 520 caracteres. A `pk_live_`
da Stripe, que é pública, não é achada.

**Onde está.** `rules/rules.yaml`.

**Limites.** Passam caladas a chave de teste da Stripe, uma chave no meio de um texto e as de outros provedores. O
segredo da AWS não tem forma própria, e só é achado pelo nome da chave. Um molde só de letras, como a chave seguida de
muitos `x`, é acusado à toa.

**Testes.** Cada forma debaixo de três nomes de chave, e os parecidos que não são achados, em `findings.rs`. Em 22
contratos públicos de API, em 2026-12-31, os achados foram de 1.391 para 1.406: os 15 novos são exemplos da documentação
da AWS e do GitHub, e nenhum sumiu. Em 752 MiB de código público, nenhum nome, enumeração ou identificador sorteado foi
acusado.

**Referências.** A emenda no
[ADR-0020](../adr/0020-a-rule-is-a-list-of-words-with-examples-that-prove-it.md#a-forma-de-um-valor).

**Para quem usa:** uma chave secreta da Stripe, um token do GitHub e o identificador de uma chave da AWS são achados com
qualquer nome de chave. Uma página que saía com o código 0 pode passar a sair com 1.

### A URL com usuário e senha

A regra `url-password-value`, em `high`, aponta uma URL com a senha dentro, como a de um banco de dados, com qualquer
esquema e qualquer nome de chave.

**Por quê.** `postgres://loja:senha@banco.exemplo/loja` passava calada, também debaixo de `databaseUrl`, e a página saía
com o código 0.

**Como funciona.** O valor inteiro tem de ser a URL. O usuário pode faltar, como no Redis, e também o host, como num
socket do PostgreSQL. Uma URL sem senha, uma senha mascarada com `***` e um molde como `[YOUR-PASSWORD]` não são
achados.

**Onde está.** `rules/rules.yaml`.

**Limites.** Passam caladas uma conexão escrita como `Server=banco;Pwd=senha`, a que leva a senha num parâmetro, como
`?password=`, uma URL com um token no lugar do usuário e uma senha com `/`, espaço ou acento sem codificar. Um exemplo
de documentação e uma URL com `REDACTED` no lugar da senha são acusados à toa.

**Testes.** Vinte e seis URLs com senha debaixo de três nomes de chave, e vinte e duas parecidas que não são achadas, em
`findings.rs`. Em 22 contratos públicos de API, em 2026-12-31, entraram 15 achados, todos de exemplos da documentação da
DigitalOcean: 11 são a conexão de um banco, e 4, o endereço de um destino de log. Em 430 MiB de código público, só foram
acusadas URLs com senha de exemplo.

**Referências.** A emenda no
[ADR-0020](../adr/0020-a-rule-is-a-list-of-words-with-examples-that-prove-it.md#a-forma-de-um-valor).

**Para quem usa:** uma URL com a senha dentro, como a de um banco de dados, é um achado `high`. Uma página que saía com
o código 0 pode passar a sair com 1.

### O CPF só com dígitos, numa chave de documento

A regra `cpf-document`, em `medium`, aponta um CPF sem pontos nem traço debaixo de um nome de documento, como
`document`, `numeroDocumento` ou `tax_id`, e em `sub`, onde o login do gov.br o devolve.

**Por quê.** Muitos sistemas brasileiros mandam o CPF assim. Ele só era achado debaixo de uma chave com `cpf` no nome.

**Como funciona.** O nome, os 11 dígitos e a conta do CPF têm de bater juntos. As palavras vêm da documentação pública
de meios de pagamento, de lojas, do Banco Central e do gov.br.

**Onde está.** `rules/rules.yaml`. O formato do arquivo não muda.

**Limites.** Um número de 11 dígitos que não é um CPF é acusado à toa em um de cada cem casos, e uma CNH, em perto de um
de cada onze. Passam calados um CPF num nome genérico, como `number` ou `codigo`, ou num objeto dentro da chave, um com
só parte da pontuação e, num número em JSON, o que começa por zero.

**Testes.** Quatorze nomes de chave, com texto, número e lista, e vinte casos que não são achados, em `findings.rs`. Em
22 contratos públicos de API, em 2026-12-31, entraram 9 achados, todos números de exemplo que passam na conta: 6 da VTEX
e 3 do Open Finance Brasil.

**Referências.** A emenda no
[ADR-0020](../adr/0020-a-rule-is-a-list-of-words-with-examples-that-prove-it.md#uma-regra-que-olha-a-chave-e-o-valor).

**Para quem usa:** um CPF só com dígitos é achado numa chave de documento, como `document` ou `tax_id`. Uma página que
saía com o código 0 pode passar a sair com 1.

## Corrigido

### Uma chave de provedor só com letras saía inteira no endereço

Com o `--har`, uma chave da Stripe, do GitHub ou da AWS que só tem letras vira `…` no endereço de uma resposta.

**Por quê.** O pedaço parecia uma palavra, e a chave inteira ia para o resultado e para as mensagens, também sem o
`--show-values`. No caminho, com algarismos no meio, ela já virava `…`. No host, saía também com eles.

**Como funciona.** Um pedaço do caminho ou do host com a forma de uma regra que só olha o valor não é mostrado, também
se a chave está colada a outra palavra. As formas das regras são procuradas juntas, numa expressão só.

**Onde está.** `address.rs`, `rules.rs` e `value_pattern.rs`. O `show_address` agora recebe as regras.

**Limites.** Ainda aparecem um token só de letras que nenhuma regra conhece, como uma chave de teste da Stripe, e, no
host, o identificador da AWS, que o navegador grava em minúsculas. Também aparece uma chave de provedor só com letras no
nome de uma chave do JSON, colada a outra palavra ou num pedaço de endereço, e, com o `--html`, colada a outra palavra
no endereço dos dados que faltam.

**Testes.** Cinco chaves inventadas em oito endereços, em `address.rs`, e a saída inteira do programa, em
`navigations.rs`.

**Referências.** A emenda no
[ADR-0022](../adr/0022-hydraleak-reads-a-recorded-navigation-with-har-and-shows-only-the-route.md#o-que-sai) e o
[registro do bug](../bugs/command-line.md#uma-chave-de-provedor-só-com-letras-saía-inteira-no-endereço).

**Para quem usa:** se você guardou um resultado do `--har` da `0.1.0-rc.1`, procure nele uma dessas chaves no endereço
das respostas.

## Documentação

### A instalação, conferida com a versão publicada

A página de instalação diz que comandos foram testados com a `0.1.0-rc.1` publicada, em Windows e Linux, e ganha um
comando de download para um job de CI. A página de CI e o ADR-0015 dizem que o workflow publicou a primeira versão.

**Por quê.** Os comandos só tinham rodado com pacotes do CI que nunca foram publicados, e o do atestado, com um pacote
de outro projeto.

**Onde está.** [`docs/reference/install.md`](../reference/install.md#onde-foi-testado).

**Limites.** O atestado no Linux, o `sudo install`, a mudança do `Path` da conta no Windows e a compilação no Linux não
foram testados.
