# Assassins Kerst

A small web app to set up a Christmas game of "assassins" for a big group. Everyone secretly gets a target and a mission: something the target must be made to do without noticing. If it works, the target is out and hands over their card, which holds your next mission and target. The last one standing wins.

The app only handles the setup: players, missions, the random draw, printable cards and swapping a mission that turns out to be impossible. The game itself is played on paper. The interface and the cards are in Dutch.

## How it works

- Targets form one closed circle, so nobody ever draws themselves.
- A mission is either **personal** (about one target) or **general**. A target gets a random personal mission if there is one, otherwise a random general one.
- Moderators play too. They never see missions about themselves, only how many there are.
- Starting requires at least 3 players, a personal mission about every moderator, and enough general missions for everyone else without a personal one. Nobody can write about themselves, so **you need at least 2 moderators**.
- Every mission, spares included, gets a 4-character code. The codes leave out `0 O 1 I L`.
- After the start, moderators see only which code each player received, sorted by name.

## Running with Docker

```bash
cp .env.example .env
```

Set `CREATE_PASSWORD` in `.env`, then:

```bash
docker compose up -d --build
```

The app listens on `127.0.0.1:8080`. Put your own HTTPS proxy in front of it.

**The links are the only login.** Anyone who has a `/spel/...` link can use it, so always use HTTPS and keep paths under `/spel/` out of your proxy's access logs.

| Variable | Default | Meaning |
|---|---|---|
| `CREATE_PASSWORD` | none, required | Password for creating a new game |
| `DATABASE_PATH` | `kerst.db` (image: `/data/kerst.db`) | SQLite file |
| `PORT` | `8080` | Port to listen on |
| `STATIC_DIR` | `../frontend/build` (image: `/srv/www`) | Built frontend |

### Backup

Recent changes can sit in a separate file next to the database, so don't copy `kerst.db` while the app is running. Stop it briefly instead:

```bash
docker compose stop && docker compose cp app:/data ../kerst-backup-$(date +%F-%H%M) && docker compose start
```

The backup contains all missions and links, so keep it private and out of Git. `docker compose down` keeps the data. `docker compose down -v` deletes it.

## Organising a game

1. **Create the game** with the shared password. You become the organiser, a moderator and a player. Save your own link; it cannot be recovered without it.
2. **Add the players** and make at least one other person a moderator. Names must be unique, because the cards show only a name.
3. **Send each moderator their own link** privately. Links are personal: they decide which missions stay hidden.
4. **Write missions** together. Aim for at least two personal missions per moderator and some extra general ones, so there are spares to swap in.
5. **Start** once the checklist is complete. Any moderator can do this. Players and missions are then locked.
6. **Print the PDF**: A4, double-sided, **flip on long edge**, at **100% scale** (not "fit to page"). Print the first two pages as a test and check that front and back line up and carry the same code.
7. **Cut the cards**, put each in an envelope and write its code on the outside. Keep the spares apart.
8. **Hand out the envelopes** using the list of names and codes in the app.

Preferably have someone who isn't playing do steps 6 and 7, since the PDF contains every mission and target.

**Swapping a mission during the game:** enter the code of the current card. The app answers with the code of the spare to hand over. If the new card has no name on the back, the player copies it from the old card.

**Someone drops out before the evening:** the organiser can undo the draw. This discards all codes, so cards already printed become invalid.

## Who sees what

| | Moderator | Organiser |
|---|---|---|
| Missions about others, and general ones, before the start | Yes | Yes |
| Missions about themselves | Only the number | Only the number |
| Start, download the PDF, swap | Yes | Yes |
| Name and code list after the start | Yes | Yes |
| Manage players and moderators, see all links, undo the draw | No | Yes |

Players who are not moderators don't use the app.

## Known limits

- Any moderator can download the PDF, which reveals everything.
- The organiser has all moderator links, and could open someone else's view.
- A moderator who is the target of a swapped mission may get a general mission they recognise if there is no personal spare left.
- The app doesn't track who has been eliminated. The list shows who received each card at the start.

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

The game rules are in `backend/src/draft.rs`, and everything about what a moderator may see is in `backend/src/visibility.rs`.
