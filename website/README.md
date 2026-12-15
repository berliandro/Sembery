# Website workspace

Source for the Sembery marketing/service landing site, live at **https://berliandro.github.io/Sembery/** (served by GitHub Pages from the `master` branch root; the old pre-reorg multi-page site was replaced and removed).

## Layout

| Path | What it is |
| --- | --- |
| [`site/`](site/) | The landing site source: `index.html`, `styles.css`, `script.js`, `favicon.svg`, `404.html`. Plain static HTML/CSS/JS, no build step, no external CDN, self-hosted Onest in `fonts/` (fetched fresh with the Impeccable font tool, not from the old site). Plain static HTML/CSS/JS, no build step, no external CDN. |
| [`publish.ps1`](publish.ps1) | Copies `site/*` to the repository root (`index.html`, `styles.css`, `script.js`, `favicon.svg`, `404.html`, `fonts/`) and creates `.nojekyll` so GitHub Pages serves it from `master /`. |
| [`content-plan.md`](content-plan.md) | Notes on the site's content and future pages. |

## Editing and publishing

1. Edit files in `website/site/`.
2. Run:

   ```powershell
   ./website/publish.ps1
   ```

3. Commit the `website/` changes together with the regenerated root files and push to `master`. GitHub Pages (legacy build, source `master /`) rebuilds automatically; check https://berliandro.github.io/Sembery/.

Preview locally without publishing:

```sh
# from website/site/
python -m http.server 8080    # or any static file server
```

## Rules

- This repository is public. Never put client data, private keys or anything private in the site.
- Grounded only in the project's foundation docs (README, PRODUCT.md, DESIGN.md, FEATURE_PARITY.md, PORTING.md) and the core service idea. Nothing from the removed old website was reused, including its fonts, palette, layout or wording.
- No external scripts, trackers or CDN dependencies: fonts are self-hosted (`Onest`, fetched fresh via Impeccable; never reused from the old site).
- Team/internal flow (client intake -> data handoff encrypted with age -> processing in the Sembery app -> report -> delivery) lives in `../operations/` and the root README, not on the public landing page.
- Keep copy in Indonesian, short, and accurate. Prices are quote-based until the owner sets public packages; do not invent figures or testimonials.
- The site currently opens consultation through GitHub Issues on `berliandro/Sembery` because no public business email/WhatsApp was confirmed in the foundation docs. Replace the `https://github.com/berliandro/Sembery/issues/new` links in `site/index.html` once the owner confirms the real contact channel.
- Sembery is independent and not affiliated with SmartPLS GmbH; keep that disclaimer in the footer.
