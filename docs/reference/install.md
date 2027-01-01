# Instalar

Como baixar o `hydraleak`, conferir se ele é o verdadeiro e chamá-lo de qualquer pasta. O que cada situação quer dizer
está no [índice](README.md#o-que-cada-situação-quer-dizer).

**A versão atual é a `0.1.0`.** Se um programa seu lê o formato `jsonl`, veja antes de trocar de versão [o que pode
mudar](output.md#o-que-pode-mudar).

## Baixar uma versão

**Situação:** Existe
([ADR-0015](../adr/0015-a-signed-tag-publishes-the-version-with-hashes-and-an-attestation.md#decisão)).

Cada [versão publicada](https://github.com/murilobarbosa2002/hydraleak/releases) traz o programa pronto para Windows 10
ou mais novo e para Linux, os dois de 64 bits (x86_64). Nenhum pede que você instale algo antes. O pacote tem o
programa, com as regras dentro dele, e as licenças.

Baixe o `SHA256SUMS` e o pacote do seu sistema, que termina em `-windows-x86_64.zip` ou em `-linux-x86_64.tar.gz`. O
"Source code" que o GitHub mostra ao lado é o código, e não o programa.

Use uma pasta nova para cada versão, e abra o terminal nela. Os comandos abaixo rodam ali, e usam `*` no lugar da
versão. Com duas na mesma pasta, alguns falham, e o do hash pode conferir só uma delas sem avisar.

Num job de CI, o `curl` baixa os dois arquivos, sem conta do GitHub:

```bash
base=https://github.com/murilobarbosa2002/hydraleak/releases/download/v0.1.0
curl --fail --location --remote-name-all "$base/hydraleak-0.1.0-linux-x86_64.tar.gz" "$base/SHA256SUMS"
```

## Conferir o que veio

**Situação:** Existe
([ADR-0015](../adr/0015-a-signed-tag-publishes-the-version-with-hashes-and-an-attestation.md#decisão)).

O hash diz se o arquivo chegou inteiro. O `gh attestation verify` diz se ele saiu deste repositório. Ele pede o
[`gh`](https://cli.github.com) 2.49 ou mais novo, com uma conta do GitHub: na primeira vez, rode `gh auth login` antes.
O `gh` que o `apt` do Ubuntu 26.04 instala é o 2.46, que não tem esse comando. Nesse caso, siga a instalação do site do
`gh`.

No Linux:

```bash
sha256sum --check --ignore-missing SHA256SUMS
gh attestation verify hydraleak-*-linux-x86_64.tar.gz --repo murilobarbosa2002/hydraleak
```

No Windows, no PowerShell:

```powershell
Select-String (Get-FileHash hydraleak-*-windows-x86_64.zip).Hash SHA256SUMS
gh attestation verify (Get-Item hydraleak-*-windows-x86_64.zip) --repo murilobarbosa2002/hydraleak
```

| Comando | O arquivo está certo | Não use o arquivo |
| --- | --- | --- |
| Hash, no Linux | `OK` ao lado do nome, ou `SUCESSO` num sistema em português | `FAILED`, ou `FALHOU` |
| Hash, no Windows | A linha do `SHA256SUMS` com o nome do pacote | Não aparece nada |
| Atestado | `Verification succeeded!` | `HTTP 404: Not Found`, ou outro erro sobre o atestado |

Num job de CI, ou com a saída num arquivo, o `gh` não escreve nada quando o atestado está certo: olhe o código de saída,
que é 0 se ele confere e outro número se não. No GitHub Actions, em vez do `gh auth login`, ponha o token do job na
variável `GH_TOKEN`.

Se o Linux disser `no file was verified`, ou o PowerShell, que o `Pattern` é nulo, o arquivo não foi conferido: o
navegador pode ter mudado o nome dele, como em `… (1).zip`. Volte ao nome original e confira de novo.

## Descompactar e rodar

**Situação:** Existe
([ADR-0015](../adr/0015-a-signed-tag-publishes-the-version-with-hashes-and-an-attestation.md#decisão)).

O programa fica numa pasta com o nome da versão. Com ela no `PATH`, o `hydraleak` roda de qualquer pasta, mas só nessa
janela do terminal.

No Linux:

```bash
tar -xzf hydraleak-*-linux-x86_64.tar.gz
cd hydraleak-*-linux-x86_64
export PATH="$PWD:$PATH"
hydraleak --version
```

No Windows, no PowerShell:

```powershell
Get-Item hydraleak-*-windows-x86_64.zip | Expand-Archive -DestinationPath . -Force
Set-Location hydraleak-*-windows-x86_64
$env:Path = "$PWD;$env:Path"
hydraleak --version
```

### Para valer em todo terminal

Copie o programa para uma pasta que não muda de nome a cada versão. Os comandos rodam dentro da pasta do programa, onde
os de cima terminaram.

**No Linux,** com a senha de administrador:

```bash
sudo install -m 755 hydraleak /usr/local/bin/
```

Sem ela, copie para uma pasta da sua conta:

```bash
install -D -m 755 hydraleak ~/.local/bin/hydraleak
```

O Ubuntu põe `~/.local/bin` no `PATH` quando você entra de novo na sessão. Em outro sistema, veja se ela aparece em
`echo "$PATH"`.

**No Windows,** no PowerShell:

```powershell
$folder = "$env:USERPROFILE\AppData\Local\Programs\hydraleak"
New-Item -ItemType Directory -Force $folder
Copy-Item hydraleak.exe $folder
```

Depois, uma vez só, abra "Editar as variáveis de ambiente para sua conta" no menu Iniciar. Em `Path`, acrescente
`%USERPROFILE%\AppData\Local\Programs\hydraleak`, e abra outro terminal.

**Para trocar de versão,** baixe, confira e descompacte a nova, e repita a cópia na pasta dela: ela substitui a antiga.

**Para desinstalar,** apague o que você copiou e, no Windows, tire a pasta do `Path`. O programa não grava configuração
nem usa outra pasta.

### Se o Windows desconfiar do programa

O Windows pode avisar que o autor é desconhecido, porque o programa não tem uma assinatura de código que ele reconheça.
Um antivírus também pode acusar um programa novo por engano. Nos dois casos, confira o hash e o atestado, e não desligue
o antivírus. Se os dois batem e ele continua acusando, [abra uma
issue](https://github.com/murilobarbosa2002/hydraleak/issues/new/choose) com o nome da detecção.

## Compilar

**Situação:** Existe.

Para usar o código de agora, ou num sistema sem pacote, compile com o [Rust](https://rustup.rs) 1.85 ou mais novo e um
linker de C ([o que instalar](../contributing/setup.md#o-que-instalar)):

```bash
git clone https://github.com/murilobarbosa2002/hydraleak.git
cd hydraleak
cargo install --locked --path crates/hydraleak
hydraleak --version
```

O repositório usa o formato SHA-256 do Git, que um Git anterior ao 2.29 não lê. O programa fica em `.cargo/bin`, na sua
pasta de usuário. Para atualizar, rode `git pull` na pasta do repositório e o `cargo install` de novo. Para tirar, use
`cargo uninstall hydraleak`.

Se você também instalou uma versão publicada, pode ser ela que roda, e o `hydraleak --version` pode ser igual nas duas.
Para saber qual é, veja em que pasta ele está, com `command -v hydraleak` ou, no PowerShell, `(Get-Command
hydraleak).Source`.

## Onde foi testado

O CI roda os testes em Linux e Windows. A tabela diz que comandos desta página rodaram, em 2027-01-01, com a
`0.1.0` publicada. Nas 33 páginas de `testdata/` e num arquivo HAR inventado, o programa de Windows e o de Linux deram o
mesmo resultado, byte a byte.

| O quê | Windows 11, com o PowerShell 5.1 | Ubuntu 26.04, no WSL |
| --- | --- | --- |
| Baixar com o `curl` | Não testado | Testado |
| Conferir o hash, descompactar e rodar | Testado | Testado |
| Copiar para uma pasta fixa | Testado. O `Path` da conta não foi mudado | Testado em `~/.local/bin`. O `sudo install` não foi rodado |
| Conferir o atestado | Testado, com os três arquivos | Não testado: o `gh` instalado nele é o 2.46 |
| Compilar com o `cargo install` | Testado, com um clone novo da `main` | Não testado. O CI compila o programa em Linux |

O Microsoft Defender examinou o `hydraleak.exe` do pacote e não o acusou. O macOS não é testado.
