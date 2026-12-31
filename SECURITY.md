# Política de segurança

## Versões com suporte

Nenhuma versão foi publicada ainda. As correções entram na `main` e saem na próxima versão. Uma versão já publicada não é refeita. Se trouxer um dado de uma pessoa ou de um cliente, ou uma credencial, ela pode ser apagada ([os casos](#dado-real-no-repositório)).

## Como reportar uma falha

Falhas no próprio projeto (o `hydraleak`, os pacotes publicados, scripts, workflows de CI, dependências, ou um arquivo com dado pessoal ou sensível de verdade) não vão numa issue. São exemplos uma página ou um arquivo HAR que faz a ferramenta requisitar um endereço que ninguém passou, travar ou mostrar um cookie, o valor de um cabeçalho ou o corpo de uma requisição. Mostrar o valor de um achado só é falha sem a opção `--show-values`. As demoras já conhecidas estão em [pontos fracos conhecidos](docs/contributing/security.md#pontos-fracos-conhecidos).

Para reportar em particular:

1. Abra o repositório no GitHub, aba **Security**, e use **Report a vulnerability** (relatório privado de vulnerabilidade).
2. Descreva o problema, como reproduzir e o impacto. Reproduza com uma página ou um arquivo HAR inventado. Um HAR de um site real não se anexa, nem aqui: ele leva a senha digitada no login e os tokens de quem gravou, e pode levar os cookies.

Não abra issue pública para isso.

## Prazos

- Confirmação do recebimento em até 7 dias. O prazo da lei para um dado pessoal pode ser mais curto: comece o título do relato por "Dado pessoal".
- Correção ou plano de correção em até 30 dias, conforme a gravidade.
- Divulgação coordenada: com o conserto pronto, quem mantém o projeto abre a issue e o pull request dele, e o relato é publicado depois do merge. Um relato sobre dado pessoal, dado de cliente ou credencial é fechado sem ser publicado.

## Dado real no repositório

Todo dado daqui tem de ser inventado, inclusive o HTML dos testes. A exceção são os arquivos que travam as dependências dos `labs/`, com o nome e o e-mail que os autores dos pacotes já publicaram ([aspectos legais](docs/legal.md#licença-do-projeto)): eles não são reportados nem apagam uma versão. Se achar CPF, CNPJ, e-mail, telefone, credencial, uma página de um site real, um arquivo HAR ou qualquer dado que identifique uma pessoa ou uma empresa, reporte pelo canal acima, com o arquivo e a linha, sem copiar o dado. Ele sai da `main`. Limpar o histórico é decidido caso a caso, e o GitHub pode guardar uma cópia nas referências dos pull requests.

**Nas versões já publicadas:** se o dado identifica uma pessoa ou um cliente, ou é uma credencial, as versões que o trazem são apagadas, e sai outra sem ele. Enquanto o histórico não for limpo, o código de uma versão apagada ainda abre pelo hash do commit. Não dá para apagar o que alguém já baixou nem um fork.

## Fora de escopo

- **Um vazamento que a ferramenta achou num sistema de terceiros.** Este projeto não recebe esse relato: avise quem administra o sistema.
- **O uso da ferramenta contra um sistema sem autorização.** Veja o aviso legal no [README](README.md).
- **Um achado errado ou que faltou,** que é um problema comum: abra uma issue, com uma página ou uma resposta em JSON, inventada, que o repita.
