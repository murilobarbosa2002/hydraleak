# ADR-0015: Uma tag assinada publica a versão, com hashes e atestado

## Status

Aceito (2026-12-27). Emendado (2026-12-31): a release imutável está ligada neste repositório, e o workflow já montou os
pacotes, sem publicar.

## Contexto

Sem um programa pronto, quem quer usar o `hydraleak` precisa instalar o Rust e compilar. Publicá-lo traz duas perguntas.

A primeira é de onde veio o arquivo. Um programa trocado roda na máquina de quem testa, ao lado dos dados do cliente. Um
arquivo de hashes na mesma página só mostra que o download não se corrompeu: quem troca um troca o outro.

A segunda é onde ele abre. Um binário comum de Linux depende da glibc da máquina que o compilou, e pode não abrir num
sistema mais antigo que ela. O de Windows, no alvo padrão do Rust, pede uma DLL do Visual C++, que nem todo Windows tem.
Embutir essa biblioteca resolveria, mas a lista do que a Microsoft permite redistribuir não cita esse uso, e a licença
exige que quem distribui e quem recebe aceitem termos que protejam o código dela (ver [aspectos
legais](../legal.md#código-de-terceiros-no-programa)).

O [`wordlists-pt-br`](https://github.com/murilobarbosa2002/wordlists-pt-br) respondeu às duas com o workflow que este
repositório usa. Em 2026-12-27, ele publicou lá a `0.1.0-rc.1` do `wlbr`, com os pacotes de Windows e Linux, os hashes e
o atestado. A versão anterior, a `0.1.0-rc.0`, levava dentro a biblioteca da Microsoft, e a release dela foi apagada.
Por isso o alvo de Windows aqui é o MinGW-w64 desde o começo.

Neste repositório, o `build` do workflow já rodou em pull requests. O que confere a tag e o que publica só rodam com uma
tag, e a primeira é a da `0.1.0-rc.1`.

## Decisão

- **Enviar uma tag `vX.Y.Z` publica a versão.** Quem mantém cria a tag com `just tag`, assinada e com um texto fixo. O
  `.github/workflows/release.yml` recusa uma tag sem assinatura que o GitHub reconheça ou que não bata com a versão.
  Depois testa, compila e publica.
- **São dois pacotes,** para Windows e Linux de 64 bits, os sistemas que o CI testa
  ([ADR-0010](0010-macos-stays-out-of-ci.md)). O de Linux leva a musl dentro. O de Windows é montado com o MinGW-w64, no
  alvo `x86_64-pc-windows-gnu`, e usa a biblioteca de C que vem no Windows 10 ou mais novo. Nenhum pede que se instale
  algo antes.
- **O pacote leva o programa e as licenças** do projeto e do código de terceiros que vai dentro dele.
- **Cada versão tem os hashes SHA-256 e um atestado do GitHub,** que liga cada arquivo ao commit e ao workflow que o
  fizeram.
- **Só o job que publica pode escrever,** e ele não baixa nem roda o código do repositório. No workflow só entram
  actions do GitHub, presas pelo hash do commit.
- **Uma versão publicada não se troca.** Um erro sai em outra versão. A release imutável do GitHub garante isso, e está
  ligada neste repositório desde 2026-12-31, antes da primeira versão. A exceção é um dado que identifica uma pessoa ou
  um cliente, ou uma credencial: as versões que o trazem são apagadas com a tag, e sai outra sem ele ([os
  passos](../contributing/privacy.md#numa-versão-publicada)).

## Consequências

- Quem baixa confere a origem com `gh attestation verify`, sem confiar na página de download.
- **Uma dependência de TLS obriga a conferir tudo de novo.** O `wlbr` que passou por este workflow não usa a rede. O
  hydraleak vai usar ([ADR-0016](0016-hydraleak-only-requests-the-urls-it-receives.md)), e o que se sabe até aqui é:
  - O [`rustls`](https://docs.rs/rustls/latest/rustls/) usa por padrão o `aws-lc-rs`, que
    [cita os dois alvos](https://aws.github.io/aws-lc-rs/platform_support.html) como suportados e pede um compilador de
    C. O workflow não prepara um para a musl.
  - O `aws-lc-rs` e o `ring`, a alternativa que o `rustls` traz, têm partes sob a licença ISC, que o `deny.toml` de hoje
    não aceita.
  - No pull request que trouxer a dependência, confira na musl e no MinGW-w64 que o programa compila, passa nos testes e
    abre sem pedir outra biblioteca, e que o pacote leva as licenças novas.
- O workflow e os scripts que rodam são os do commit da tag. Um commit fora da `main` que mudasse a conferência
  aprovaria a si mesmo: ela pega um engano, e quem barra o resto é a permissão de enviar uma tag.
- Com a release imutável ligada, o nome de uma tag publicada não se usa de novo, nem depois de apagar a release. E a tag
  não se move: limpar um dado do histórico obriga a apagar toda versão publicada depois dele. Por isso a limpeza é
  decidida caso a caso.
- O Rust testa menos o alvo com a musl que os outros, e o programa de Windows usa um alvo que não é o de quem
  desenvolve. Por isso os testes do projeto rodam nos dois alvos antes de publicar. O alvo de Windows é do nível mais
  alto de suporte, mas a [página dele](https://doc.rust-lang.org/rustc/platform-support/windows-gnu.html) diz que está
  sem mantenedores e pode ser rebaixado.
- O programa não tem a assinatura de código da Microsoft, que é paga: o Windows pode avisar que o autor é desconhecido.
- O workflow não confere o texto da tag, que já é público quando ele roda.
- Um pacote de terceiros sem nenhum arquivo de licença impede a publicação. O workflow também empacota, sem publicar,
  num pull request que muda o `Cargo.lock`, para isso aparecer antes.

## Rever quando

O projeto tiver uma segunda pessoa mantendo, um runner de macOS que atenda, ou quem use outra arquitetura. O Rust
rebaixar o alvo `x86_64-pc-windows-gnu`, um antivírus barrar o programa de Windows, ou a dependência de TLS não
funcionar com a musl ou com o MinGW-w64.
