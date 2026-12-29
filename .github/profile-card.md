A **Rust** CLI to find sensitive data leaked in the **hydration payloads** of server-rendered web apps: password hashes, tokens, CPFs, other users' emails and admin flags that reach the HTML without ever showing on screen.{{^release}} *In development, no release yet.*{{/release}}{{#release}} *In development.* Current version: **{{release}}**.{{/release}}

- **Works today:** reads saved **Inertia**, **Livewire** (3 and 4), **Next.js** (Pages Router) and **Nuxt** (3 and 4) pages (`--html`), walks every nested key and flags sensitive data by key name and by the shape of the value (bcrypt and argon2 hashes, PEM private keys, two-factor setup URLs, JWTs, valid CPFs, emails), plus administrator flags that are on (`is_admin: true`), showing the severity and the key path (`props.user.password`), never the value
- **Next:** SvelteKit, Angular SSR, SolidStart and more; more rules (CPFs without punctuation, Django hashes, Stripe and GitHub keys) and your own rules in YAML; JSONL output and a `wlbr` format with routes and field names, never values, for `wlbr target` from [wordlists-pt-br](https://github.com/murilobarbosa2002/wordlists-pt-br)
- Offline today; the planned URL mode requests only the URLs it is given: no crawling, no path guessing

`Rust` `Inertia.js` `Laravel` `Livewire` `Next.js` `Nuxt` `SSR Hydration` `Sensitive Data Exposure` `AppSec` `Offensive Security`
