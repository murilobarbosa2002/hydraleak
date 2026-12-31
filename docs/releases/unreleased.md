# Não lançado

- **Situação:** Em desenvolvimento
- **Resumo:** Uma chave secreta da Stripe, um token do GitHub e o identificador de uma chave da AWS são achados pela
  forma, com qualquer nome de chave. A página de instalação diz o que foi testado com a `0.1.0-rc.1` publicada.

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
muitos `x`, é acusado à toa. Numa resposta gravada, uma chave só de letras no caminho do endereço ainda aparece.

**Testes.** Cada forma debaixo de três nomes de chave, e os parecidos que não são achados, em `findings.rs`. Em 22
contratos públicos de API, em 2026-12-31, os achados foram de 1.391 para 1.406: os 15 novos são exemplos da documentação
da AWS e do GitHub, e nenhum sumiu. Em 752 MiB de código público, nenhum nome, enumeração ou identificador sorteado foi
acusado.

**Referências.** A emenda no
[ADR-0020](../adr/0020-a-rule-is-a-list-of-words-with-examples-that-prove-it.md#a-forma-de-um-valor).

**Para quem usa:** uma chave secreta da Stripe, um token do GitHub e o identificador de uma chave da AWS são achados com
qualquer nome de chave. Uma página que saía com o código 0 pode passar a sair com 1.

## Documentação

### A instalação, conferida com a versão publicada

A página de instalação diz que comandos foram testados com a `0.1.0-rc.1` publicada, em Windows e Linux, e ganha um
comando de download para um job de CI. A página de CI e o ADR-0015 dizem que o workflow publicou a primeira versão.

**Por quê.** Os comandos só tinham rodado com pacotes do CI que nunca foram publicados, e o do atestado, com um pacote
de outro projeto.

**Onde está.** [`docs/reference/install.md`](../reference/install.md#onde-foi-testado).

**Limites.** O atestado no Linux, o `sudo install`, a mudança do `Path` da conta no Windows e a compilação no Linux não
foram testados.
