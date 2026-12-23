# Assassins & Soulmates: Kerst editie

A small web app to set up a Christmas game of "assassins" for a big group. Everyone secretly gets a target and a mission: something the target must be made to do without noticing. If it works, the target is out and hands over their card, which holds your next mission and target. The last one standing wins. If time runs out first, the player with the most kills wins.

The app handles the setup (players, missions, the random draw and printable cards) and keeps score during the game. The game itself is played with the paper cards. The interface and the cards are in Dutch.

## How it works

- Targets form one closed circle, so nobody ever draws themselves.
- A mission is either **personal** (about one target) or **general**. A target gets a random personal mission if there is one, otherwise a random general one.
- Moderators play too. They never see missions about themselves, only how many there are.
- Starting requires at least 3 players, a personal mission about every moderator, and enough general missions for everyone else without a personal one. Nobody can write about themselves, so **you need at least 2 moderators**.
- Every mission, spares included, gets a 4-character code. The codes leave out `0 O 1 I L`.
- After the start, moderators see only which code each player holds, sorted by name.
- Moderators report eliminations. The app follows the cards as they change hands, and shows the score on a dashboard anyone may see.

## Running with Docker

```bash
cp .env.example .env
```

Set `CREATE_PASSWORD` in `.env` to a long random password. Then either use the [published image](#published-image), or build it from the sources:

```bash
docker compose up -d --build
```

The app listens on `127.0.0.1:8080`. Put your own HTTPS proxy in front of it. Don't expose the app directly: it closes requests that stall halfway after 30 seconds, but leaves connections that never send complete headers to the proxy.

**The links are the only login.** Anyone who has a `/spel/...` link can use it, so always use HTTPS and keep paths under `/spel/` out of your proxy's access logs. The home page lists the links opened in that browser, so remove them from the list on a shared device.

| Variable | Default | Meaning |
|---|---|---|
| `CREATE_PASSWORD` | none, required | Password for creating a new game |
| `ADMIN_PASSWORD` | none, admin panel off | Password for the [admin panel](#admin-panel). Must differ from `CREATE_PASSWORD` |
| `DATABASE_PATH` | `kerst.db` (image: `/data/kerst.db`) | SQLite file |
| `PORT` | `8080` | Port to listen on |
| `STATIC_DIR` | `../frontend/build` (image: `/srv/www`) | Built frontend |

### Published image

Every change on `main` that passes the tests is published as `ghcr.io/buggstream/assassins-soulmates-kerst`, for `linux/amd64`. The package is private, so a server has to log in once. GitHub only accepts a [personal access token (classic)](https://github.com/settings/tokens/new?scopes=read:packages) for this. Give it the `read:packages` scope and nothing else, and paste it when asked for a password:

```bash
docker login ghcr.io -u BuggStream
```

The server only needs `compose.yaml` and `.env`. To install or update:

```bash
docker compose pull && docker compose up -d
```

To go back to an older version, replace `latest` in `compose.yaml` with the full commit hash of that version.

### Admin panel

Set `ADMIN_PASSWORD` to a long random password, restart the app and open `/admin`. It lists every game on the server: being prepared, in progress or finished. Click a game to see its players, missions, codes, eliminations and who hunts whom. You can also delete a game there, which cannot be undone and stops all its links from working.

**Open as organiser** ("Openen als organisator") takes you into a game with the link of its organiser. You can then do everything the organiser can, and it looks to everyone as if the organiser did it. The link also ends up in the list of recent games on the home page, where it keeps working after you log out. Remove it there on a shared device.

If you play along yourself, don't expand your own game: it shows the missions about you. Opening it as the organiser does so too, unless you are the organiser. You can delete a game without expanding it.

You stay logged in until you close the browser tab, for at most 12 hours. Restarting the app logs everybody out.

### Backup

Recent changes can sit in a separate file next to the database, so don't copy `kerst.db` while the app is running. Stop it briefly instead:

```bash
docker compose stop && docker compose cp app:/data ../kerst-backup-$(date +%F-%H%M) && docker compose start
```

The backup contains all missions and links, so keep it private and out of Git. `docker compose down` keeps the data. `docker compose down -v` deletes it.

## Organising a game

1. **Create the game** with the shared password. You become the organiser, a moderator and a player. Save your own link; it cannot be recovered without it.
2. **Add the players**, one by one or as a comma-separated list, and make at least one other person a moderator. Names must be unique, because the cards show only a name.
3. **Send each moderator their own link** privately. Links are personal: they decide which missions stay hidden.
4. **Write missions** together. Aim for at least two personal missions per moderator and some extra general ones, so there are spares to swap in.
5. **Start** once the checklist is complete. Any moderator can do this. Players and missions are then locked.
6. **Print the PDF**: A4, double-sided, **flip on long edge**, at **100% scale** (not "fit to page"). Print the first two pages as a test and check that front and back line up and carry the same code.
7. **Cut the cards**, put each in an envelope and write its code on the outside. Keep the spares apart.
8. **Hand out the envelopes** using the list of names and codes in the app.

Preferably have someone who isn't playing do steps 6 and 7, since the PDF contains every mission and target.

### During the game

**Reporting an elimination:** a moderator picks who is out and who did it. The app refuses a combination that doesn't match the draw. A kill may be reported late, also when the killer has been caught since: they are listed separately under "Door wie?". If someone stops playing, choose "Niemand" instead: nobody scores, and the card list shows which player now needs their card. Only the latest report can be undone.

**Dashboard:** open the link under "Scorebord" on a TV or tablet. It updates itself and shows the leaderboard, who is still in, who is out and a short summary of the rules. It contains no secrets and gives no access to anything else.

**Swapping a mission:** enter the code of the current card. The app answers with the code of the spare to hand over. If the new card has no name on the back, the player copies it from the old card.

**Someone drops out before the evening:** the organiser can undo the draw. This discards all codes and reported eliminations, so cards already printed become invalid.

**Playing again:** any moderator can copy a started or finished game under a new name, and becomes the organiser of the copy. The previous organiser stays a moderator. Players and missions come along and can be edited again. The copy has new links for everyone, which its organiser shares.

**Several games at once:** the home page lists the games and dashboards you opened before, newest first. Click the title at the top of any page to get there, also on the dashboard. On a shared TV, anyone can then open the links in that browser's list. The list is stored only in your browser, which may clear it, so keep your links somewhere else too.

## Who sees what

| | Moderator | Organiser |
|---|---|---|
| Missions about others, and general ones, before the start | Yes | Yes |
| Missions about themselves | Only the number | Only the number |
| Start, download the PDF, swap, report eliminations | Yes | Yes |
| Name and code list after the start | Yes | Yes |
| Copy the game after the start | Yes | Yes |
| Manage players and moderators, see all links, rename the game, undo the draw | No | Yes |

Players who are not moderators only see the dashboard. Whoever has the admin password sees everything in every game, and can open it as its organiser.

## Known limits

- Any moderator can download the PDF, which reveals everything.
- The organiser has all moderator links, and could open someone else's view. This includes a moderator who made a copy, which has the same missions.
- A moderator who is the target of a swapped mission may get a general mission they recognise if there is no personal spare left.
- The check on eliminations can confirm a guess about who hunts whom. So can reporting that someone stopped and undoing it, which briefly shows who inherits their card. Moderators are trusted not to use it that way.
- After 10 wrong passwords within a minute, nobody can create a new game until a minute has passed. Existing games keep working. The admin password has the same limit of its own.

## Development

You need Rust 1.94 or newer, a C compiler and Node 24.

Backend, on port 8080:

```bash
cd backend && CREATE_PASSWORD=dev cargo run
```

Frontend, with live reload; `/api` is forwarded to the backend:

```bash
cd frontend && npm install && npm run dev
```

Tests and checks:

```bash
cd backend && cargo test && cargo clippy --all-targets
```

```bash
cd frontend && npm run check
```

GitHub Actions runs these for every pull request, and builds the image. See `.github/workflows/ci.yml`.

The game rules are in `backend/src/draft.rs`, and everything about what a moderator may see is in `backend/src/visibility.rs`.
