# Cloudflare Pages deployment

ChatCraft keeps GitHub Pages as a fallback while Cloudflare Pages is introduced.
Both hosts receive the same `dist/` output from the existing World Playground
build; Cloudflare does not compile the Rust/WASM engine or rebuild the wikis.

## One-time GitHub settings

In **Settings → Secrets and variables → Actions**, add:

- Repository variable `CLOUDFLARE_ACCOUNT_ID`: the Cloudflare account ID.
- Repository secret `CLOUDFLARE_API_TOKEN`: an API token scoped to this
  account with **Cloudflare Pages: Edit** permission.

Then add the repository variable:

- `CLOUDFLARE_PAGES_DEPLOY`: set to the exact string `true` to enable
  production deployments. Leave it unset (or set it to anything else) to keep
  the Cloudflare job skipped.

The API token is used only by the deployment job and must never be committed
to the repository or printed in workflow logs.

## Deployment behavior

- Pull requests run the existing build and checks only. They do not upload a
  Cloudflare artifact or deploy to either host.
- A push to `main` builds the site once, then uploads the same `dist/`
  directory for GitHub Pages and Cloudflare Pages.
- Cloudflare deployment is opt-in through `CLOUDFLARE_PAGES_DEPLOY`; it does
  not add build work to normal development.
- GitHub Pages remains enabled as a fallback. Do not remove it as part of this
  migration.

The Cloudflare project is `chatcraft`, published at
`https://chatcraft-54x.pages.dev`. The output preserves the Playground at
`/`, Technical Wiki at `/docs/`, and Game Wiki at `/docs/game/`.
