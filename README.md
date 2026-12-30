# Assassins & Soulmates: Kerst editie

A small web app to set up a Christmas game of "assassins" for a big group. Everyone secretly gets a target and a mission: something the target must be made to do without noticing. If it works, the target is out and hands over their card, which holds your next mission and target. The last one standing wins. If time runs out first, the remaining player with the most kills wins.

The app handles the setup (players, missions, the random draw and printable cards) and keeps score during the game. The game itself is played with the paper cards. The interface and the cards are in Dutch.

The same group can play **Soulmates** alongside it: everybody secretly shares a codeword with one other player, and has to find them without the others noticing. The app draws the pairs and makes the cards. Guesses are written on paper forms, which moderators enter at the end. A big screen then reveals the scores step by step. See [Organising Soulmates](#organising-soulmates).

## What it looks like

![The scoreboard on a TV: "Oma Riet wint!" next to a circle of players, with the mission that Oma Riet had for Milan](docs/replay.png)

*Once there is a winner, the scoreboard replays the whole game, mission by mission.*

<table>
  <tr>
    <td width="33%"><img src="docs/missions.png" alt="A phone with a form for a new mission about Tante Els. Below it: there are 2 secret missions about you, which you don't get to see."></td>
    <td width="67%"><img src="docs/cards.png" alt="Four printed cards: a mission, the name of the target, a codeword of Soulmates, and the rules of Soulmates"></td>
  </tr>
  <tr>
    <td><b>Think up missions</b> with the other moderators, on your phone. The ones about you stay hidden.</td>
    <td><b>Print the cards</b>: a mission with its target on the back, and a codeword with the rules of Soulmates on the back.</td>
  </tr>
</table>

<table>
  <tr>
    <td width="50%"><img src="docs/scoreboard.png" alt="The scoreboard during a game: the players with the most kills, who is still in, who is out, and the rules"></td>
    <td width="50%"><img src="docs/soulmates.png" alt="The finale of Soulmates: Bram and Noor win with 28 points, and Daan and Ruben are second with 24"></td>
  </tr>
  <tr>
    <td><b>Follow the game</b> on a TV: who is still in, and who has the most kills.</td>
    <td><b>Reveal the scores</b> of Soulmates step by step, up to the finale.</td>
  </tr>
</table>

The game in these pictures is made up.

## How it works

- Targets form one closed circle, so nobody ever draws themselves.
- A mission is either **personal** (about one target) or **general**. A target gets a random personal mission if there is one, otherwise a random general one.
- Moderators play too. They never see missions about themselves, only how many there are.
- Starting requires at least 3 players, a personal mission about every moderator, and enough general missions for everyone else without a personal one. Nobody can write about themselves, so **you need at least 2 moderators**.
- Every mission, spares included, gets a 4-character code. The codes leave out `0 O 1 I L`.
- After the start, moderators see only which code each player holds, sorted by name.
- Moderators report eliminations. The app follows the cards as they change hands, and shows the score on a dashboard anyone may see. Once the game is over, the dashboard replays it with every mission.

## Running with Docker

```bash
cp .env.example .env
```

Set `CREATE_PASSWORD` in `.env` to a long random password. Then either use the [published image](#published-image), or build it from the sources:

```bash
docker compose up -d --build
```

The app listens on `127.0.0.1:8080`. Put your own HTTPS proxy in front of it, for example [Caddy](#on-the-internet-behind-caddy). Don't expose the app directly: it closes requests that stall halfway after 30 seconds, but leaves connections that never send complete headers to the proxy.

**The links are the only login.** Anyone who has a `/spel/...` link can use it, so always use HTTPS and keep paths under `/spel/` and `/dashboard/` out of your proxy's access logs. The home page lists the links opened in that browser, so remove them from the list on a shared device.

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

The image is also rebuilt every Monday morning with the latest fixes in its base images, so update now and then even if the app itself didn't change. [Make a backup](#backup) first: an older version may refuse a database that a newer one has opened.

To go back to an older version, replace `latest` in `compose.yaml` with the full commit hash of that version.

### On the internet, behind Caddy

This assumes that Caddy runs in a container of its own. Give the app a network that it shares with only Caddy, and that leads nowhere else. Even someone who breaks into the app then can't reach the internet, the server or your other containers. This needs Docker 28 or newer:

```bash
docker network create --internal -o com.docker.network.bridge.gateway_mode_ipv4=isolated proxy_kerst
```

In `compose.yaml`, remove `ports`, which doesn't work on such a network, and connect the app to it. Keep the other settings: they limit what an intruder could do inside the container.

```yaml
services:
  app:
    # ...
    networks: [proxy_kerst]

networks:
  proxy_kerst:
    external: true
```

Connect Caddy to the same network, next to a normal one that it needs for its own traffic. A minimal site in the `Caddyfile`:

```
kerst.example.com {
	encode zstd gzip
	header Strict-Transport-Security "max-age=31536000"
	request_body {
		max_size 128KB
	}
	# Links contain secrets, so keep them out of the log.
	@links path /spel/* /dashboard/*
	log_skip @links
	reverse_proxy app:8080
}
```

Before you open it to everyone:

- Use long random passwords that you use nowhere else. An intruder in the container could read them.
- The app can still reach the sites that Caddy serves. If one of those trusts visitors from private addresses, exclude the app's network there.
- Never mount `docker.sock` into a container that is reachable from outside.
- Install updates for the server and Docker automatically. A bug in those is the main way left from the container to the server.
- Turn on two-factor authentication for GitHub. Whoever can change `main` decides what your server runs after the next update.
- Wrong passwords are counted per visitor, using the address that Caddy passes on. If another proxy or a CDN sits in front of Caddy, set `trusted_proxies` there, or all visitors count as one.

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

To restore a backup, put it back under the user id that the app runs as. This replaces everything in the current database:

```bash
docker compose stop && tar -C ../kerst-backup-<date> --owner=10001 --group=10001 -c . | docker compose cp - app:/data && docker compose start
```

## Organising a game

1. **Create the game** with the shared password. You become the organiser, a moderator and a player. Save your own link; it cannot be recovered without it.
2. **Add the players**, one by one or as a comma-separated list, and make at least one other person a moderator. Names must be unique, because the cards show only a name. Moderators can help to add players, but only you decide who is a moderator. Share the dashboard ("Laat iedereen zien wie er meedoet") so that everybody can check the list of players.
3. **Send each moderator their own link** privately. Links are personal: they decide which missions stay hidden.
4. **Write missions** together. Aim for at least two personal missions per moderator and some extra general ones, so there are spares to swap in.
5. **Start** once the checklist is complete. Any moderator can do this. Players and missions are then locked.
6. **Print the PDF**: A4, double-sided, **flip on long edge**, at **100% scale** (not "fit to page"). Print the first two pages as a test and check that front and back line up and carry the same code.
7. **Cut the cards.** Both sides have cutting lines, so keep the side you don't want to read face down. Put each in an envelope and write its code on the outside. Keep the spares apart.
8. **Hand out the envelopes** using the list of names and codes in the app.

Preferably have someone who isn't playing do steps 6 and 7, since the PDF contains every mission and target.

### Organising Soulmates

Soulmates is optional and has a draw of its own, before or after the start of Assassins. Some moderators have to help instead of playing it, because they know all the codewords and pairs. They still play Assassins.

1. **Choose the helpers.** The organiser ticks "Helpt bij Soulmates" for one or more moderators, possibly themselves. Helpers get an extra tab, "Soulmates". Everybody else plays, and that has to be an even number of at least 4: one helper more or less makes it even.
2. **Think up codewords**, one for every pair. Add a few more: each extra one becomes a spare pair.
3. **Draw.** The checklist shows what is missing. The draw locks the codewords, the helpers and the players. It doesn't look at who hunts whom.
4. **Print the PDF** like the mission cards. Cut the cards with the rules facing up, so you don't see the codewords, and put them in envelopes with their code on the outside. These codes start with `S-`, and the two cards of a pair have different ones. Keep the spare pairs apart; the tab lists their codes.
5. **Hand out the envelopes** using the list of names and codes.
6. **At the end**, collect the answer forms first. Then choose "Soulmates beëindigen" and follow [the steps to the scores](#the-scores-of-soulmates).

**Someone doesn't show up:** tick them as absent. The app shows who has no soulmate now. With two or more of those, "Reservekaarten geven" pairs them up again with spare cards, so tick everybody who is absent first. Take back their old cards and give them the envelopes with the new codes. If one person is left over, a helper can take their soulmate's place with "Ik val in". The app then names both cards, and counts them as a pair. Unticking the absent player ends that, because they play with their own card again. Somebody who was absent during the draw and shows up later can be paired up in the same way.

**Drawing again:** a helper can undo the draw. This voids all Soulmates cards, but not the mission cards. Undoing the draw of Assassins leaves the soulmates as they are. The players stay locked until both are undone.

### The scores of Soulmates

Ending Soulmates locks absences, spare cards and standing in. "Toch verder spelen" undoes that, and discards what was entered since. Assassins has nothing to do with it, and can still be going on.

1. **Mark who found each other.** They hand in one form together, and are one team. Everybody else is a team of their own.
2. **Check the forms.** Open each form and tick everybody whose codeword is right on it. The app adds the points. Save a form with nothing ticked if nothing is right or nobody handed it in.
3. **Reveal the scores.** Open "Uitslag openen" on a TV or laptop, or use the link on the scoreboard. A helper then presses "Volgende" on their phone for every step. Look at "Alle scores bekijken" first if you want to check them.

The points are the ones on the cards:

| | Points |
|---|---|
| Start | 10 for each person |
| Found their soulmate | 5 more for each of them |
| The right codeword with a person | 1 |
| Both people of a pair right on one form | 2 extra |
| Somebody has your codeword right | 2 less for every form |

A pair that found each other adds up: they start with 30, and lose 2 points for each of them on every form that has them right. Two players who didn't find each other get no points for each other's name. A helper who stands in counts like any other player.

The screen goes from the last place to the first. Teams with the same score share a place, and appear together. The first and second place are the finale: first only the names, and then the scores of all of them at the same time. The last step shows who guessed whose codeword.

### During the game

**Reporting an elimination:** a moderator picks who is out and who did it. The app refuses a combination that doesn't match the draw. A kill may be reported late, also when the killer has been caught since: they are listed separately under "Door wie?". If someone stops playing, choose "Niemand" instead: nobody scores, and the card list shows which player now needs their card. Only the latest report can be undone.

**Dashboard:** open the link under "Scorebord" on a TV or tablet. It updates itself and shows the leaderboard, who is still in, who is out and a short summary of the rules. Before the start, the same link shows who signed up. It gives no access to anything else, and shows no missions or targets until the game is over.

**When there is a winner**, the dashboard replays the whole game: the circle of targets, every elimination with its mission, the missions that were swapped or never happened, and a few awards. This starts by itself and keeps repeating, so you can leave it on the TV. From then on, everybody with the link can read those missions.

**Time is up:** any moderator can end the game under "Spel" once somebody who is still in has scored. Of the players who are still in, whoever has the most eliminations wins, and a tie gives several winners. Reporting, undoing and swapping are then locked. Choose "Toch verder spelen" to continue, for example to add a late report.

**Swapping a mission:** enter the code of the current card. The app answers with the code of the spare to hand over. If the new card has no name on the back, the player copies it from the old card.

**Someone drops out before the evening:** the organiser can undo the draw. This discards all codes and reported eliminations, so cards already printed become invalid.

**Playing again:** any moderator can copy a started or finished game under a new name, and becomes the organiser of the copy. The previous organiser stays a moderator. Players, missions and Soulmates helpers come along and can be edited again. The codewords only come along if a helper makes the copy: anyone else could use it to read the codewords of a game they are still playing. As soon as the first game is over, its dashboard shows those missions to everybody with the link, also while the copy is still being played. Replace them where that matters. The copy has new links for everyone, which its organiser shares.

**Several games at once:** the home page lists the games and dashboards you opened before, newest first. Click the title at the top of any page to get there, also on the dashboard. On a shared TV, anyone can then open the links in that browser's list. The list is stored only in your browser, which may clear it, so keep your links somewhere else too.

## Who sees what

| | Moderator | Organiser |
|---|---|---|
| Missions about others, and general ones, before the start | Yes | Yes |
| Missions about themselves | Only the number | Only the number |
| Start, download the PDF, swap, report eliminations, end the game | Yes | Yes |
| Name and code list after the start | Yes | Yes |
| Copy the game after the start | Yes | Yes |
| Add, rename and remove players before the start | Yes, except moderators | Yes |
| Choose moderators and Soulmates helpers, see all links, rename the game, undo the draw | No | Yes |
| Everything about Soulmates: codewords, pairs, codes, PDF, absences, drawing, undoing, ending and scores | Only helpers | Only as a helper |

Players who are not moderators only see the dashboard. When the game is over, it shows everybody all missions that were on a player's card, also to moderators. The screen with the scores of Soulmates uses the same link, and holds only what a helper has revealed so far. It never shows codewords. Whoever has the admin password sees everything about Assassins in every game, and can open it as its organiser. The admin panel shows nothing about Soulmates.

## Known limits

- Any moderator can download the PDF with the mission cards, which reveals everything about Assassins.
- The organiser has all moderator links, and could open someone else's view. This includes a moderator who made a copy, which has the same missions. An organiser who plays Soulmates could look at a helper's screen in the same way.
- Somebody who stops being a helper before the draw may have read codewords already. The app only warns the organiser about that. Codewords in a copied game are also known to everybody who heard them in the first one.
- A moderator who is the target of a swapped mission may get a general mission they recognise if there is no personal spare left.
- The check on eliminations can confirm a guess about who hunts whom. So can reporting that someone stopped and undoing it, which briefly shows who inherits their card. Moderators are trusted not to use it that way.
- Everybody with the link of the scoreboard can follow the scores of Soulmates on their own phone, but not look ahead.
- Two helpers can check forms at the same time, but not the same one: whoever saves last wins.
- After 10 wrong passwords within a minute, a visitor has to wait a minute before creating a new game. Existing games keep working. The admin password has the same limit of its own. After 1000 wrong ones within a minute from all visitors together, everybody has to wait.
- The replay follows the draw. A kill that was reported after its killer was out appears right before that killer's own elimination.
- There can be 100 games at a time. Delete old ones in the admin panel.
- Cards are made for one game at a time. A second PDF waits for the first, which takes seconds at most.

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
cd frontend && npm run check && npm test
```

GitHub Actions runs these for every pull request, and builds the image. See `.github/workflows/ci.yml`.

The rules of the draws are in `backend/src/draft.rs` and `backend/src/soulmates.rs`, the scores of Soulmates are in `backend/src/scores.rs`, and everything about what a moderator may see is in `backend/src/visibility.rs`.

## License

Copyright (C) 2026 BuggStream. Licensed under the [GNU Affero General Public License, version 3](LICENSE). You may use, change and share this app. If you share it, or let others use a changed version over the internet, you must offer them the source code under the same license.

The font Noto Emoji in `backend/fonts/` has [its own license](backend/fonts/NotoEmoji-OFL.txt).
