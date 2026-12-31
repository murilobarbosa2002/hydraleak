---
paths:
  - "rules/**"
  - "testdata/**"
  - "labs/**"
  - "docs/framework-sources.md"
---

# Extratores e regras

Convenções completas em `docs/contributing/extractors-and-rules.md` e `docs/contributing/privacy.md`.

- Os extratores do Inertia, do Livewire 3 e 4, do Next.js com Pages Router e do Nuxt 3 e 4 e as regras existem, e o
  programa os usa com `--html` e com `--har`. Os outros extratores são planejados: não os cite como prontos.
- Uma página de `testdata/` é salva com `just lab <framework>`, e nunca editada à mão. Mude o lab e salve de novo.
- Um extrator por framework, um arquivo cada, todos com a mesma interface: reconhecer e extrair. Ele recebe o texto da
  página e devolve uma `Extraction` (ADR-0018): não baixa nada, não lê arquivo e não conhece outro extrator. Use a skill
  `add-extractor`.
- Onde o framework põe os dados vem da documentação oficial ou do código dele, com o link e a data da consulta em
  `docs/framework-sources.md`. O que foi visto num site real não é fonte.
- `testdata/<framework>/` só recebe o HTML salvo dos apps de `labs/`, com dados fictícios. **Nunca o HTML de um site
  real**, nem anonimizado, e nada do que a ferramenta achou: use o agente `privacy-reviewer` antes do PR.
- Cada app de `labs/` ouve só em `127.0.0.1` e tem uma página que vaza e uma segura.
- Cada extrator tem teste com `testdata/` e fuzzing: um HTML quebrado não derruba a ferramenta. As páginas seguras ficam
  com zero achados.
- As regras ficam em `rules/rules.yaml`, no formato do ADR-0020. Cada palavra e cada expressão regular tem um exemplo. O
  mesmo arquivo vai servir a uma extensão de Burp e a templates Nuclei: mudar o formato afeta outros projetos.
- Um PR que mexe em regras ou em `testdata/` usa a skill `review-rules`. Se mexe em `rules/`, `testdata/` ou `labs/`, só
  é mergeado depois do ok do mantenedor.
