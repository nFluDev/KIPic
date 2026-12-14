# KIPic website

Static landing page (https://kipic.gamehost.dev) for [KIPic](https://github.com/nFluDev/KIPic) (branch `site`, separate from the app).
Plain HTML, CSS and JS; 22 hand-translated languages in `i18n/` (others via a Google Translate link), browser language first, English fallback; download buttons read the latest GitHub release at runtime.

- Local preview: `python3 -m http.server 4173`
- Deploy (Dokploy): Application › GitHub › repository `nFluDev/KIPic`, branch `site`, build type **Dockerfile**. Domain `kipic.gamehost.dev`, container port **8732**, HTTPS on (Let's Encrypt; TLS ends at Dokploy's Traefik, nginx serves plain HTTP inside).
- Font: Bricolage Grotesque (SIL OFL 1.1, `fonts/OFL.txt`). Code: MIT.
