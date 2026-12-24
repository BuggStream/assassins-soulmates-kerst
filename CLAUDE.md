# Notes for Claude

A web app for a Christmas game of "assassins": Rust (axum, SQLite, Typst for the PDF) in `backend/`, SvelteKit (Svelte 5, no server-side rendering) in `frontend/`. Read "How it works" and "Who sees what" in `README.md` before changing how the game works or who can do what, and update the README when that changes.

## Rules

- **Language:** everything players see is in Dutch, in `frontend/src/lib/nl.ts` and, for the cards, `backend/templates/cards.typ`. Code, comments, commits and documentation are in English.
- **Secrets:** moderators play too. Until the game is over, the screens must never show them missions about themselves or give away who hunts whom, also not through an error message, a sort order or a code. The backend enforces this, not the interface: everything on a moderator's screen or the dashboard goes through `backend/src/visibility.rs`.
- **Migrations:** never change one that is on `main`, not even a comment, because the app then refuses to start on an existing database. One in an open pull request may already have run on the maintainer's computer. If you combine or change it, give them a one-time repair that keeps their data.
- **Database:** the pool has one connection. Inside a transaction, run every query on that transaction, or the request waits for itself.
- **Dialogs:** use `ask` from `frontend/src/lib/dialog.svelte.ts`, not the browser's `confirm` or `alert`.
- **Files from elsewhere:** the content security policy blocks them, so bundle fonts, images and scripts.
- **Older browsers:** the dashboard may run on an old TV or tablet, and the build doesn't add missing functions. Avoid recent ones such as `Array.with`, `findLast` and `toSorted`, and put a fallback before newer CSS units such as `dvh`.

## Way of working

- Start each task on a new branch from the latest `origin/main`. Check first that you're not still on the branch of a merged pull request.
- Give each branch a short name that describes the change, such as `claude/soulmates`. The prefix `claude/` is fine. Rename a branch with a generated name, such as `claude/nervous-zhukovsky-3e32f3`, before you push it.
- Before a task is done, run what CI runs:

  ```bash
  cd backend && cargo fmt --check && cargo clippy --all-targets --locked -- -D warnings && cargo test --locked
  ```

  ```bash
  cd frontend && npx prettier --check . && npm run check && npm test
  ```

- Look at interface changes in Firefox and Chromium, from a phone (320 px wide) to a TV. For changes to the cards, view the PDF from `cargo run --example sample_cards -- cards.pdf`, and don't commit it.
- The maintainer tests the Docker image themselves.

## In the sandbox

- **Git:** `origin` uses SSH, which doesn't work here. Use HTTPS for fetch and push:

  ```bash
  git -c url.https://github.com/.insteadOf=git@github.com: fetch origin
  ```

- **GitHub:** `gh pr checks` isn't allowed with this token. Use `gh api "repos/{owner}/{repo}/actions/runs?branch=<branch>"`. If `gh pr edit` fails too, use `gh api -X PATCH "repos/{owner}/{repo}/pulls/<number>" -F body=@<file>`.
- **Browser tests:** build the frontend, then start the backend with `CREATE_PASSWORD`, and `DATABASE_PATH` in a temporary folder. In that folder, install `playwright-core@1.66.1`, which needs a patch for Firefox:

  ```bash
  sed -i 's/\.send("emulation.setMediaFeaturesOverride"/.sendMayFail("emulation.setMediaFeaturesOverride"/' node_modules/playwright-core/lib/coreBundle.js
  ```

  Start Firefox with `firefox.launch({ channel: 'moz-firefox', executablePath: '/usr/bin/firefox-esr' })`, and Chromium with `chromium.launch({ executablePath: '/usr/bin/chromium', args: ['--no-sandbox'] })`. If they're missing, install `firefox-esr` and `chromium` with apt.
