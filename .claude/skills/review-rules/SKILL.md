---
name: review-rules
description: Revisar uma mudança nas regras do hydraleak (rules/rules.yaml, os testes delas, o testdata que as prova e os labs que o geram) antes do pull request. Use sempre que o diff toca rules/, testdata/ ou labs/.
---

# Revisar regras

Uma regra decide o que a ferramenta acusa. Uma que acusa demais faz quem testa parar de ler a saída, e uma que não acusa
deixa um vazamento passar. A revisão tem cinco partes: o acerto, o falso positivo, a severidade, a origem e o formato.

As regras estão em `docs/contributing/extractors-and-rules.md`. Leia-as antes.

1. **Positivo e negativo.** Cada regra nova ou mudada tem um caso que ela acusa, em `found`, e um parecido que ela deixa
   passar, em `ignored`. Cada palavra nova tem um exemplo que só passa por causa dela. Tire
   a regra e veja o caso positivo falhar. Afrouxe-a e veja o negativo falhar. Se só um dos dois existe, falta um teste.
2. **Falso positivo.** Rode as regras contra as páginas seguras de `testdata/`: o resultado é zero achados. Depois
   procure, para cada nome de chave, o uso inofensivo dele:
   - o nome dentro de outro, como `token` em `csrf_token` e `password` em `password_reset_url`;
   - a chave de um formulário ou de uma tradução, como `errors.password` ou `labels.senha`;
   - a palavra com outro sentido, como `role` num atributo de acessibilidade;
   - um valor nulo, vazio ou booleano: numa regra de nome, o `findings.rs` já o cala. Numa que olha o nome e o valor,
     confira se a expressão regular só aceita o valor que interessa.

   Uma regra de valor confere o que der para conferir, como os dígitos verificadores de um CPF, e não só o tamanho. Nem
   isso basta: um em cada cem números de 11 dígitos passa na conta do CPF. A expressão regular usa só o subconjunto do
   ADR-0020, que Rust, Go e Java leem igual.
3. **Severidade.** Ela diz o que alguém consegue com o dado, e não quanto o nome assusta. Compare com as regras que já
   existem: duas que expõem a mesma coisa têm a mesma. Um PR que muda uma severidade diz de quanto para quanto e por
   quê, porque muda o que a ferramenta acusa para quem já a usa.
4. **Origem.** O padrão de um token vem da documentação de quem o emite, com o link no PR. Não copie a expressão de
   outra ferramenta: ela traz a licença de lá, e tudo aqui é MIT. Nenhuma regra nasce de um teste, de um cliente ou de
   um sistema real, como o nome de um campo que só existe numa empresa. Chame o agente `privacy-reviewer` com o diff.
5. **Formato.** O mesmo arquivo foi planejado para servir a uma extensão de Burp e a templates Nuclei. Acrescentar uma
   regra não muda o formato, se ela usa os campos e as construções de expressão regular que já existem. Trocar o nome, o
   tipo ou o sentido de um campo, ou aceitar uma construção nova, muda, e quebra quem o lê: combine antes com o
   mantenedor e diga isso no PR. Renomear ou apagar uma regra muda a saída, que traz o nome dela em cada achado: isso
   vai na linha "Para quem usa" do changelog.
6. **Os exemplos são inventados.** O valor que prova uma regra não é uma credencial que funciona nem o dado de uma
   pessoa, e o `testdata/` só tem HTML dos `labs/`.
7. **Revisão do mantenedor.** Um PR de regras não é mergeado sem o ok dele. Diga no texto do PR o que cada regra passa a
   acusar, de onde veio, a severidade e o que ainda não foi testado.

Relate o que rodou, o resultado e o que ficou em dúvida, sem repetir dado sensível.
