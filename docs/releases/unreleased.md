# Não lançado

- **Situação:** Em desenvolvimento
- **Resumo:** A página de instalação diz o que foi testado com a `0.1.0-rc.1` publicada.

## Documentação

### A instalação, conferida com a versão publicada

A página de instalação diz que comandos foram testados com a `0.1.0-rc.1` publicada, em Windows e Linux, e ganha um
comando de download para um job de CI. A página de CI e o ADR-0015 dizem que o workflow publicou a primeira versão.

**Por quê.** Os comandos só tinham rodado com pacotes do CI que nunca foram publicados, e o do atestado, com um pacote
de outro projeto.

**Onde está.** [`docs/reference/install.md`](../reference/install.md#onde-foi-testado).

**Limites.** O atestado no Linux, o `sudo install`, a mudança do `Path` da conta no Windows e a compilação no Linux não
foram testados.
