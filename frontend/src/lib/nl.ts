/** All Dutch text in the app. The text on the cards is in backend/templates/cards.typ. */

const count = (n: number, one: string, many: string) => `${n} ${n === 1 ? one : many}`;
export const list = (names: string[]) =>
	new Intl.ListFormat('nl', { type: 'conjunction' }).format(names);

export const nl = {
	brand: 'Assassins & Soulmates: Kerst editie',
	stamp: 'Topgeheim',
	loading: 'Dossier wordt geopend…',
	save: 'Opslaan',
	cancel: 'Annuleren',
	proceed: 'Doorgaan',
	close: 'Sluiten',
	edit: 'Bewerken',
	remove: 'Verwijderen',
	undo: 'Ongedaan maken',
	copyLink: 'Link kopiëren',
	copied: 'Gekopieerd',
	copyManually: 'Kopieer deze link:',
	renameGame: 'Naam wijzigen',

	home: {
		title: 'Nieuw spel',
		intro:
			'Iedereen krijgt een geheime missie en een doelwit. Lukt het om je doelwit de missie te laten uitvoeren zonder dat die het doorheeft? Dan ligt je doelwit eruit en neem jij de volgende missie over. Wie als laatste overblijft, wint.',
		gameName: 'Naam van het spel',
		gameNameHint: 'Bijvoorbeeld: Kerst bij oma',
		yourName: 'Jouw naam',
		yourNameHint: 'Jij wordt organisator, moderator en speler.',
		password: 'Wachtwoord',
		passwordHint: 'Alleen nodig om een nieuw spel te maken.',
		submit: 'Spel maken'
	},

	recent: {
		title: 'Recent geopend',
		role: (name: string, isOrganiser: boolean) =>
			`${name}, ${isOrganiser ? 'organisator' : 'moderator'}`,
		dashboard: 'Scorebord',
		hint: 'Deze lijst staat alleen in deze browser en kan verdwijnen. Bewaar je links dus ook ergens anders.',
		confirmForget: (game: string) =>
			`"${game}" uit deze lijst halen? Het spel zelf blijft bestaan, maar je hebt de link nodig om het weer te openen.`
	},

	badLink: {
		title: 'Deze link werkt niet',
		text: 'Misschien is de link niet volledig gekopieerd, of ben je geen moderator meer. Vraag de organisator om een nieuwe link.'
	},
	retry: 'Opnieuw proberen',

	greeting: (name: string, isOrganiser: boolean) =>
		`Je bent ingelogd als ${name}, ${isOrganiser ? 'organisator' : 'moderator'}.`,
	tabs: {
		players: 'Spelers',
		missions: 'Missies',
		start: 'Starten',
		play: 'Spel',
		cards: 'Kaarten',
		soulmates: 'Soulmates',
		manage: 'Beheer'
	},
	tabsLabel: 'Onderdelen',

	players: {
		title: (n: number) => count(n, 'speler', 'spelers'),
		saveYourLink:
			'Bewaar je eigen link goed. Dat is de enige zekere manier om terug te komen in dit spel.',
		shareHint:
			'Vink aan wie moderator is en stuur die persoon de eigen link. Deel een link nooit met iemand anders: wie hem opent, kan bijna alle missies lezen.',
		notOrganiser:
			'Jij kunt ook spelers toevoegen, wijzigen en verwijderen, behalve andere moderators. De organisator kiest wie moderator is.',
		locked: 'Het spel is gestart, dus de spelers staan vast.',
		lockedSoulmates:
			'De soulmates zijn geloot, dus de spelers staan vast. Iemand die bij Soulmates helpt, kan die loting ongedaan maken.',
		helpsHint:
			'Vink ook aan welke moderators bij Soulmates helpen. Zij bedenken de codewoorden en zien wie bij wie hoort, dus dat spel spelen ze zelf niet mee.',
		helps: 'Helpt bij Soulmates',
		confirmStopHelping: (name: string) =>
			`${name} speelt Soulmates dan zelf mee, maar heeft misschien al codewoorden gezien. Doorgaan?`,
		newName: 'Naam van de speler',
		add: 'Toevoegen',
		importTitle: 'Meerdere spelers tegelijk toevoegen',
		importLabel: 'Namen, gescheiden door komma’s',
		importPlaceholder: 'Anna, Bram, Cees, Daan',
		importHint:
			'Elke naam op een eigen regel mag ook. Namen die al in de lijst staan, worden overgeslagen.',
		importTooLong: (names: string[]) => `Te lang (maximaal 40 tekens): ${list(names)}`,
		importSubmit: (n: number) => (n === 0 ? 'Toevoegen' : `${count(n, 'naam', 'namen')} toevoegen`),
		importResult: (added: number, skipped: string[]) =>
			`${count(added, 'speler', 'spelers')} toegevoegd.` +
			(skipped.length > 0 ? ` Overgeslagen, want dubbel: ${list(skipped)}.` : ''),
		dashboardTitle: 'Laat iedereen zien wie er meedoet',
		dashboardHint:
			'Op het scorebord staan nu alle spelers en de spelregels. Zet het op een tv of deel de link met de groep, dan ziet iedereen of de lijst klopt. Er staan geen geheimen op. Na de start toont dezelfde link de stand.',
		moderator: 'Moderator',
		organiser: 'Organisator',
		you: 'jij',
		rename: 'Naam wijzigen',
		shareLink: 'Link delen',
		shareText: (name: string, game: string) =>
			`Hoi ${name}, jij bent moderator van "${game}". Via deze geheime link kun je missies toevoegen. Niet doorsturen!`,
		confirmRemove: (name: string) =>
			`${name} verwijderen? De missies over ${name} worden ook verwijderd.`,
		confirmRevoke: (name: string) =>
			`${name} is dan geen moderator meer en de link werkt niet meer. Doorgaan?`,
		confirmRevokeHelper: (name: string) =>
			`${name} is dan geen moderator meer en de link werkt niet meer. ${name} speelt ook Soulmates dan zelf mee, maar heeft misschien al codewoorden gezien. Doorgaan?`
	},

	missions: {
		add: 'Missie toevoegen',
		about: 'Voor welk doelwit?',
		general: 'Algemeen (past bij iedereen)',
		text: 'Wat moet het doelwit doen?',
		placeholder: 'Laat je doelwit een pantoffel in de oven leggen',
		textHint: 'Schrijf het op voor de speler die de missie uitvoert.',
		left: (n: number) => `nog ${count(n, 'teken', 'tekens')}`,
		moderatorsHint:
			'Een bestaande missie kun je niet aan een moderator koppelen, want die kon hem al lezen.',
		hidden: (n: number) =>
			n === 0
				? 'Er zijn nog geen geheime missies over jou.'
				: n === 1
					? 'Er is 1 geheime missie over jou. Die krijg je niet te zien.'
					: `Er zijn ${n} geheime missies over jou. Die krijg je niet te zien.`,
		title: (n: number) => count(n, 'missie', 'missies'),
		filter: 'Toon',
		all: 'Alle missies',
		onlyGeneral: 'Alleen algemene missies',
		aboutPlayer: (name: string) => `Over ${name}`,
		generalLabel: 'Algemeen',
		by: (name: string) => `door ${name}`,
		empty: 'Hier staan nog geen missies.',
		confirmRemove: 'Deze missie verwijderen?'
	},

	start: {
		title: 'Klaar voor de start?',
		players: (have: number, need: number) => `Minstens ${need} spelers (nu ${have})`,
		moderators: 'Over elke moderator is een eigen missie geschreven',
		moderatorsMissing: (names: string[]) =>
			`Nog geen missie over ${list(names)}. Een andere moderator moet die schrijven.`,
		needSecondModerator:
			'Wijs eerst een tweede moderator aan: niemand schrijft een missie over zichzelf.',
		general: 'Genoeg algemene missies voor de overige spelers',
		generalCount: (have: number, need: number) => `${have} geschreven, ${need} nodig`,
		sparesHint:
			'Schrijf liever wat extra missies. Die worden ook geprint, als reserve voor missies die onhaalbaar blijken.',
		explanation:
			'Bij de start worden de doelwitten en missies geloot. Daarna kun je geen spelers of missies meer aanpassen en zijn de missies hier niet meer te lezen.',
		submit: 'Spel starten en loten',
		confirmSubmit: 'Spel starten',
		confirm: 'Spel starten? Daarna staan de spelers en missies vast.',
		done: 'klaar',
		todo: 'nog niet klaar'
	},

	soulmates: {
		secret:
			'Alleen wie bij Soulmates helpt, ziet dit onderdeel. Andere moderators spelen mee, dus vertel ze niets.',
		wordsTitle: (n: number) => count(n, 'codewoord', 'codewoorden'),
		newWord: 'Nieuw codewoord',
		wordHint:
			'Kies woorden die je ongemerkt in een gesprek kunt gebruiken, maar die daar niet vanzelf al in voorkomen.',

		drawTitle: 'Klaar om te loten?',
		players: (have: number, need: number) => `Minstens ${need} spelers (nu ${have})`,
		even: 'Een even aantal spelers',
		odd: 'Laat de organisator één moderator meer of minder laten helpen, of zet hieronder iemand op afwezig.',
		enoughWords: 'Een codewoord voor elk paar',
		wordCount: (have: number, need: number) => `${have} bedacht, ${need} nodig`,
		sparesHint:
			'Bedenk liever een paar codewoorden extra. Die worden reserveparen, voor als er iemand niet komt opdagen.',
		absentTitle: (n: number) => (n === 0 ? 'Is er iemand niet bij?' : `Niet bij: ${n}`),
		absentHint: 'Wie afwezig is, doet niet mee met de loting van Soulmates.',
		absent: 'Afwezig',
		absentLabel: (name: string) => `${name} is afwezig`,
		isAbsent: 'afwezig',
		drawExplanation: (started: boolean) =>
			'Bij de loting krijgt iedereen een soulmate en elk paar een codewoord. Daarna staan de codewoorden vast' +
			(started ? '.' : ', en de spelers ook.'),
		drawConfirm: 'Soulmates loten? Daarna kun je de kaarten printen.',
		drawSubmit: 'Soulmates loten',

		codesTitle: 'Wie krijgt welke kaart?',
		codesHint:
			'Deel de enveloppen uit volgens deze lijst. Vink aan wie er niet is, dan zie je wie daardoor geen soulmate meer heeft.',
		alone: (names: string[]) =>
			`${list(names)} ${names.length === 1 ? 'heeft' : 'hebben'} nu geen soulmate.`,
		replaceHint:
			'Je kunt ze twee aan twee een reservepaar geven. Vink eerst iedereen aan die er niet is.',
		replaceSubmit: 'Reservekaarten geven',
		replaceConfirm:
			'Reservekaarten geven? De huidige kaarten van deze spelers vervallen. Dit kan niet ongedaan worden gemaakt.',
		onlyOne: 'Er is niemand anders zonder soulmate. Dit kan wel:',
		noSpares: 'Er zijn geen reserveparen meer. Dit kan wel:',
		standIn: (name: string, code: string) =>
			`Val zelf in als soulmate van ${name}, met kaart ${code}. Daar staat hetzelfde codewoord op.`,
		withoutCard: 'geen kaart',
		noCard: (name: string, spares: boolean) =>
			spares
				? `Val zelf in als soulmate van ${name}. Jullie krijgen dan samen een reservepaar.`
				: `${name} was er niet bij de loting en heeft geen kaart. Meedoen kan pas na een nieuwe loting.`,
		standInSubmit: 'Ik val in',
		standInLabel: (name: string) => `Ik val in als soulmate van ${name}`,
		standsIn: (helper: string, helperCode: string, name: string, code: string) =>
			`${helper} valt in als soulmate van ${name}. ${name} heeft kaart ${code}, ${helper} heeft kaart ${helperCode}.`,
		standInHint:
			'Komt de echte soulmate toch nog? Haal dan het vinkje bij Afwezig weg en geef de kaart terug.',
		stopStandIn: 'Stoppen met invallen',
		stopStandInLabel: (helper: string, name: string) => `${helper} valt niet meer in voor ${name}`,
		isStandIn: 'valt in',
		replaced:
			'Bij een pijl is de oude kaart vervallen. Neem die in en geef de envelop met de nieuwe code.',

		printTitle: 'Kaarten printen',
		printHow:
			'Print op A4, dubbelzijdig, omslaan langs de lange zijde, op 100% (ware grootte). Knip met de speluitleg naar boven, dan zie je de codewoorden niet. Schrijf de code van elke kaart op een envelop. Codes van Soulmates beginnen met S-. Houd de reserveparen apart.',
		fileName: 'soulmateskaarten.pdf',

		pairsTitle: 'Wie hoort bij wie?',
		pairsHint:
			'Hiermee kijk je de antwoordformulieren na. Lees de paren voor als alle formulieren binnen zijn.',
		sparesTitle: (n: number) => `Reserveparen (${n})`,
		sparesDrawnHint: 'Deze kaarten zitten ook in de pdf. Deel ze niet uit bij de start.',

		endTitle: 'Is Soulmates afgelopen?',
		endHint:
			'Haal eerst alle antwoordformulieren op. Daarna geef je hier aan wie elkaar hebben gevonden en wat er goed is geraden, en laat je de scores stap voor stap zien op een groot scherm.',
		endSubmit: 'Soulmates beëindigen',
		endConfirm:
			'Soulmates beëindigen? Daarna kun je niemand meer op afwezig zetten, geen reservekaarten meer geven en niet meer invallen.',

		undoTitle: 'Loting van Soulmates ongedaan maken',
		undoWarning:
			'Alle codes en paren vervallen, en al geprinte kaarten van Soulmates zijn niet meer geldig. De codewoorden blijven staan. Aan Assassins verandert niets.'
	},

	scoring: {
		step: (n: number) => `Stap ${n} van 3`,
		resume: 'Toch verder spelen',
		resumeConfirm:
			'Verder spelen? Alles wat jullie na het einde hebben aangevinkt en ingevuld, vervalt.',

		foundTitle: 'Wie hebben elkaar gevonden?',
		foundHint:
			'Vink de paren aan die elkaar hebben gevonden. Zij leveren samen één formulier in en hun scores worden opgeteld. Alle anderen hebben een eigen formulier.',
		foundLabel: (names: string[]) => `${list(names)} hebben elkaar gevonden`,
		found: 'Gevonden',
		aloneTitle: 'Spelen alleen, want hun soulmate is er niet',
		foundClears: (names: string[]) =>
			`De ingevulde formulieren van ${list(names)} vervallen dan. Doorgaan?`,
		toForms: 'Verder naar de formulieren',

		formsTitle: 'Wat is er goed geraden?',
		formsHint:
			'Open elk formulier en vink iedereen aan bij wie het juiste codewoord staat. Is er niets goed, of is er geen formulier ingeleverd? Sla het dan leeg op.',
		formsProgress: (checked: number, total: number) => `${checked} van ${total} nagekeken`,
		checked: 'nagekeken',
		unchecked: 'nog nakijken',
		unsaved: 'nog niet opgeslagen',
		formSummary: (words: number, pairs: number) =>
			`${count(words, 'codewoord', 'codewoorden')} goed, ${count(pairs, 'compleet paar', 'complete paren')}`,
		formEmpty: 'Niets goed',
		wholePair: 'compleet paar',
		backToFound: 'Terug naar de paren',
		toReveal: 'Verder naar de uitslag',
		notAllChecked: 'Kijk eerst alle formulieren na.',
		saveFirst: 'Sla eerst alle wijzigingen op.',

		revealTitle: 'Laat de uitslag zien',
		revealHint:
			'Open het scherm met de uitslag op een tv of laptop. Daar verschijnt alleen wat jij hier laat zien, van de laatste tot de eerste plaats. Een gelijke score verschijnt tegelijk.',
		openScreen: 'Uitslag openen',
		copyScreen: 'Link van uitslag kopiëren',
		progress: (revealed: number, steps: number) => `${revealed} van ${steps} stappen getoond`,
		next: 'Volgende',
		previous: 'Vorige',
		nextPlace: (rank: number, teams: number) =>
			teams > 1 ? `Hierna: plaats ${rank}, gedeeld door ${teams}` : `Hierna: plaats ${rank}`,
		nextFinalists: 'Hierna: wie er in de finale staan, nog zonder score',
		nextWinner: 'Hierna: de scores van de finale en de winnaar',
		nextGuesses: 'Hierna: wie raadde wiens codewoord?',
		allShown: 'Alles is getoond. Het scherm blijft laten zien wie wie heeft geraden.',
		spoilerTitle: 'Alle scores bekijken (verklapt de uitslag)',
		backToForms: 'Terug naar de formulieren',
		backToFormsConfirm:
			'Terug naar de formulieren? De uitslag verdwijnt dan van het grote scherm, en begint daarna opnieuw.'
	},

	soulmatesBoard: {
		title: 'Uitslag van Soulmates',
		/** On the scoreboard of Assassins. */
		link: 'Uitslag van Soulmates',
		back: 'Naar het scorebord',
		playing: 'Soulmates is nog bezig. Heb jij je soulmate al gevonden?',
		checking: 'De formulieren worden nagekeken. Nog even geduld…',
		ready: 'De scores zijn bekend. Wie kent wie het best?',
		teams: (n: number) => count(n, 'team', 'teams'),
		ranking: 'Stand',
		toCome: (n: number) => `Nog ${count(n, 'team', 'teams')} geheim`,
		place: (rank: number) => `Plaats ${rank}`,
		shared: (rank: number) => `Gedeelde plaats ${rank}`,
		finale: 'De finale',
		finalistsHint: 'Wie van hen wint Soulmates?',
		secret: 'Score nog geheim',
		points: (n: number) => `${n} ${Math.abs(n) === 1 ? 'punt' : 'punten'}`,
		parts: {
			start: 'Start',
			soulmate: 'Soulmate gevonden',
			codewords: 'Codewoorden geraden',
			pairs: 'Complete paren',
			guessed: 'Zelf geraden'
		},
		wins: (teams: string[][]) =>
			`${list(teams.flat())} ${teams.flat().length === 1 ? 'wint' : 'winnen'}!`,
		manyWin: (teams: number) => `${teams} teams winnen samen!`
	},

	guesses: {
		title: 'Wie raadde wie?',
		intro: 'Elke pijl wijst naar iemand van wie het codewoord is geraden.',
		none: 'Niemand heeft een codewoord geraden.',
		foundLine: 'Soulmates die elkaar vonden',
		missedLine: 'Soulmates die elkaar niet vonden',
		guessed: (team: string[], people: string[]) =>
			`${list(team)} ${team.length === 1 ? 'raadde' : 'raadden'}: ${list(people)}`,
		guessedNobody: (team: string[]) =>
			`${list(team)} ${team.length === 1 ? 'raadde' : 'raadden'} niemand`,
		guessedBy: (teams: string[][]) => `Geraden door: ${teams.map(list).join('; ')}`,
		guessedByNobody: 'Door niemand geraden',
		show: (name: string) => `Laat zien wie ${name} raadde`,
		overview: 'Alle pijlen',
		pause: 'Pauzeren',
		resume: 'Verder afspelen',
		back: 'Vorige',
		next: 'Volgende'
	},

	play: {
		outTitle: 'Uitschakeling melden',
		victim: 'Wie is uitgeschakeld?',
		killer: 'Door wie?',
		choose: 'Kies een speler',
		nobody: 'Niemand, deze speler stopt ermee',
		killersOut: 'Zelf inmiddels uitgeschakeld',
		outSubmit: 'Melden',
		outConfirm: (victim: string, killer?: string) =>
			killer
				? `${victim} is uitgeschakeld door ${killer}. Klopt dat?`
				: `${victim} stopt met het spel. Klopt dat?`,
		outDone: (victim: string, killer: string) =>
			`Genoteerd. ${killer} neemt de kaart van ${victim} over.`,
		outDoneLate: (victim: string, killer: string) =>
			`Genoteerd. ${killer} was zelf al uit het spel, maar krijgt de uitschakeling van ${victim} erbij. Kijk bij Kaarten wie nu welke kaart heeft.`,
		stopDone: (victim: string, code: string) =>
			`Genoteerd. De kaart van ${victim} (${code}) gaat naar de speler die op ${victim} jaagde. Kijk bij Kaarten wie nu code ${code} heeft.`,
		outList: (n: number) => count(n, 'speler uitgeschakeld', 'spelers uitgeschakeld'),
		nobodyOut: 'Iedereen doet nog mee.',
		by: (name: string) => `door ${name}`,
		stopped: 'gestopt',
		undoConfirm: (name: string) => `${name} doet dan weer mee. Doorgaan?`,
		lastOne:
			'Daarmee is het spel afgelopen. Het scorebord laat dan meteen alle missies zien, aan iedereen die de link heeft.',

		endTitle: 'Is de tijd om?',
		endHint:
			'Beëindig het spel als er nog meer spelers over zijn. Wie van hen de meeste doelwitten heeft uitgeschakeld, wint. Meld dus eerst alle uitschakelingen.',
		endNobody: 'Dit kan pas als iemand die nog meedoet een doelwit heeft uitgeschakeld.',
		endSubmit: 'Spel beëindigen',
		endConfirm:
			'Het spel beëindigen? Het scorebord laat dan meteen alle missies zien, aan iedereen die de link heeft.',
		ended:
			'De tijd is om. Er kan niets meer worden gemeld of omgeruild, en het scorebord laat zien hoe het spel is verlopen.',
		resume: 'Toch verder spelen',

		swapTitle: 'Missie omruilen',
		swapHint:
			'Is een missie echt onhaalbaar? Vul de code van de kaart in. Je krijgt de code van een reservekaart die bij hetzelfde doelwit past.',
		spares: (n: number) =>
			`Nog ${count(n, 'reservekaart', 'reservekaarten')} over, maar niet elke reservekaart past bij elk doelwit.`,
		code: 'Code van de oude kaart',
		swapSubmit: 'Omruilen',
		swapConfirm: (code: string) => `Kaart ${code} omruilen? Dit kan niet ongedaan worden gemaakt.`,
		swapResult: (oldCode: string) => `Vervang kaart ${oldCode} door`,
		swapNext:
			'Geef de envelop met deze code aan de speler. Staat er geen doelwit op de nieuwe kaart? Laat de speler dan eerst de naam overnemen en neem daarna de oude kaart in.',

		dashboardTitle: 'Scorebord',
		dashboardHint:
			'Zet het scorebord op een tv of tablet. Tijdens het spel staan er geen geheimen op, dus deze link mag iedereen hebben. Na afloop laat het zien hoe het spel is verlopen, met alle missies.'
	},

	cards: {
		codesTitle: 'Wie heeft welke kaart?',
		codesHint:
			'Deel bij de start de enveloppen uit volgens deze lijst. Na elke gemelde uitschakeling zie je hier wie welke kaart heeft.',
		replacedBy: 'vervangen door',
		printTitle: 'Kaarten printen',
		printWarning:
			'Pas op: in de pdf staan alle missies en doelwitten. Laat iemand die niet meespeelt de kaarten printen en knippen.',
		printHow:
			'Print op A4, dubbelzijdig, omslaan langs de lange zijde, op 100% (ware grootte). Maak eerst een testprint van één vel. De kniplijnen staan op beide kanten: leg de kant die je niet wilt zien naar beneden. Schrijf de code van elke kaart op een envelop en bewaar de overige kaarten als reserve.',
		download: 'Pdf downloaden',
		downloadSubmit: 'Downloaden',
		downloadConfirm: 'De pdf bevat alle missies en doelwitten. Toch downloaden?',
		fileName: 'missiekaarten.pdf'
	},

	manage: {
		copyTitle: 'Nieuw spel op basis van dit spel',
		copyHint:
			'Maak een kopie met dezelfde spelers, moderators en missies. In de kopie kun je alles weer aanpassen en opnieuw loten. Dit spel blijft gewoon bestaan. Let op: zodra dit spel is afgelopen, staan de missies ervan op het scorebord. Iedereen met die link kan ze dan lezen, ook als de kopie nog bezig is.',
		copyCodewords: 'De codewoorden van Soulmates gaan ook mee.',
		copyNoCodewords:
			'De codewoorden van Soulmates gaan niet mee, want jij mag ze niet zien. Wil je ze houden? Laat dan iemand die bij Soulmates helpt de kopie maken.',
		copyOrganiser: 'Jij wordt de organisator van de kopie.',
		copyLinks: 'De kopie heeft nieuwe links, ook voor jou. Bewaar die van jou meteen.',
		copyName: 'Naam van het nieuwe spel',
		copySubmit: 'Kopie maken',
		reopenTitle: 'Loting ongedaan maken',
		reopenWarning:
			'Hiermee kun je spelers en missies in dit spel weer aanpassen. Alle codes en gemelde uitschakelingen vervallen, en al geprinte kaarten zijn niet meer geldig.',
		reopenSoulmates:
			'De soulmates blijven geloot. Daardoor blijven de spelers vaststaan, tot iemand die bij Soulmates helpt ook die loting ongedaan maakt.',
		reopenConfirm: (name: string) => `Typ "${name}" om te bevestigen`,
		reopenSubmit: 'Loting ongedaan maken'
	},

	dashboard: {
		title: 'Scorebord',
		open: 'Scorebord openen',
		// Not just "Link kopiëren", which copies a secret link elsewhere on the same screen.
		copyLink: 'Link van scorebord kopiëren',
		signedUp: (n: number) => `Wie doet er mee? (${n})`,
		checkNames:
			'Sta jij erbij? Mis je iemand, of hoort iemand hier niet? Zeg het tegen een moderator.',
		waiting: 'Het spel begint binnenkort.',
		leaderboard: 'Topagenten',
		noKills: 'Nog niemand is uitgeschakeld. Verdacht rustig…',
		kills: (n: number) => count(n, 'uitschakeling', 'uitschakelingen'),
		living: (n: number) => `Nog in het spel (${n})`,
		out: (n: number) => `Uitgeschakeld (${n})`,
		nobodyOut: 'Nog niemand',
		stopped: 'gestopt',
		rulesTitle: 'Zo werkt het',
		rules: [
			'Op je kaart staan een geheime missie en je doelwit.',
			'Laat je doelwit de missie uitvoeren zonder dat die het doorheeft.',
			'Gelukt? Dan ligt je doelwit eruit en krijg jij die kaart, met je volgende missie en doelwit.',
			'Meld elke uitschakeling bij een moderator.',
			'Is je missie echt onhaalbaar? Vraag een moderator om een andere.',
			'Wie als laatste overblijft, wint.',
			'Is de tijd om? Dan wint van de overgebleven spelers wie de meeste doelwitten heeft uitgeschakeld.'
		],
		winner: (names: string[]) => `${list(names)} ${names.length === 1 ? 'wint' : 'winnen'}!`,
		stale: (time: string) => `Geen verbinding. Stand van ${time}.`,
		badLink: 'Dit scorebord bestaat niet. Vraag een moderator om de juiste link.'
	},

	replay: {
		title: 'Zo verliep het spel',
		start: (n: number) => `Zo begon het: ${count(n, 'speler', 'spelers')}`,
		arrows: 'Elke pijl wijst naar een doelwit.',
		step: (n: number, total: number) => `Stap ${n} van ${total}`,
		hunts: 'jaagde op',
		target: 'Doelwit:',
		out: 'Uitgeschakeld',
		stop: (name: string) => `${name} stopte ermee`,
		stopped: 'Gestopt',
		swapped: 'Deze missie was te lastig en is omgeruild:',
		unused: 'Deze missie is nooit gelukt:',
		stillOpen: 'Aan deze missie ontbrak nog de tijd:',
		survived: (name: string) => `Niemand kreeg ${name} te pakken`,
		timeUp: (players: number) =>
			`De tijd is om. Van de ${players} overgebleven spelers de meeste uitschakelingen:`,
		awardsTitle: 'Eervolle vermeldingen',
		awards: {
			streak: { title: 'Op dreef', why: (n: number) => `${n} uitschakelingen op rij` },
			chain: {
				title: 'Kettingreactie',
				why: () => 'elke jager was zelf het volgende slachtoffer'
			},
			bigFish: {
				title: 'Grote vis',
				why: (n: number) => `ving een agent met ${count(n, 'uitschakeling', 'uitschakelingen')}`
			},
			elusive: { title: 'Ongrijpbaar', why: (n: number) => `overleefde ${n} jagers` },
			persistent: {
				title: 'Doorzetter',
				why: (n: number) => `voltooide een missie die ${n} anderen niet lukte`
			},
			quiet: { title: 'Stille overlever', why: () => 'hield het lang vol zonder uitschakeling' },
			truce: {
				title: 'Kerstbestand',
				why: (n: number) => `${n} buren op rij zonder één uitschakeling`
			},
			shortLived: {
				title: 'Kort maar krachtig',
				why: (n: number) => `lag er vroeg uit, maar met ${n} uitschakelingen`
			},
			lateBloomer: {
				title: 'Laatbloeier',
				why: (n: number) => `begon laat, maar kwam nog tot ${n} uitschakelingen`
			},
			hardTarget: {
				title: 'Lastig doelwit',
				why: (n: number) => `missie ${n === 1 ? 'één keer' : `${n} keer`} omgeruild`
			}
		},
		back: 'Vorige stap',
		pause: 'Pauzeren',
		resume: 'Verder afspelen',
		next: 'Volgende stap'
	},

	admin: {
		title: 'Alle spellen',
		intro: 'Dit deel is alleen voor de beheerder van deze website.',
		password: 'Beheerderswachtwoord',
		logIn: 'Inloggen',
		logOut: 'Uitloggen',
		spoilers:
			'Speel je zelf mee? Klap je eigen spel dan niet open: je ziet meteen alle missies en doelwitten, ook die over jou. Ben je niet zelf de organisator, open het dan ook niet als organisator.',
		openAsOrganiser: 'Openen als organisator',
		empty: 'Er zijn nog geen spellen.',
		status: { setup: 'In voorbereiding', started: 'Bezig', finished: 'Afgelopen' },
		created: (at: string) =>
			`gemaakt op ${new Date(at).toLocaleDateString('nl', { dateStyle: 'long' })}`,
		counts: (game: { players: number; missions: number; out: number }) =>
			`${count(game.players, 'speler', 'spelers')}, ${count(game.missions, 'missie', 'missies')}` +
			(game.out > 0 ? `, ${game.out} uitgeschakeld` : ''),
		confirmRemove: (name: string) =>
			`"${name}" definitief verwijderen? Alle spelers, missies en links van dit spel verdwijnen. Dit kan niet ongedaan worden gemaakt.`,
		hunts: (name: string) => `Jaagt op ${name}:`,
		killedBy: (name: string) => `Uitgeschakeld door ${name}`,
		stopped: 'Gestopt',
		missionState: {
			spare: 'reserve',
			inPlay: 'in het spel',
			done: 'klaar',
			swapped: 'omgeruild'
		}
	},

	errors: {
		offline: 'Geen verbinding met de server. Probeer het zo nog eens.',
		internal: 'Er ging iets mis. Probeer het zo nog eens.',
		invalid_link: 'Deze link werkt niet (meer).',
		organiser_only: 'Alleen de organisator kan dit doen.',
		not_found: 'Dit bestaat niet meer. Misschien heeft iemand anders het verwijderd.',
		wrong_password: 'Het wachtwoord klopt niet.',
		admin_disabled: 'Het beheer staat uit. Stel op de server eerst een ADMIN_PASSWORD in.',
		logged_out: 'Je bent niet meer ingelogd. Vul het wachtwoord opnieuw in.',
		too_many_attempts: 'Te veel pogingen. Wacht een minuut en probeer het opnieuw.',
		helpers_only: 'Alleen moderators die bij Soulmates helpen, kunnen dit doen.',
		name_empty: 'Vul een naam in.',
		name_too_long: 'Deze naam is te lang (maximaal 40 tekens).',
		name_taken: 'Deze naam is al in gebruik. Voeg bijvoorbeeld een achternaam toe.',
		game_name_empty: 'Geef het spel een naam.',
		game_name_too_long: 'De naam van het spel is te lang (maximaal 60 tekens).',
		too_many_players: 'Er kunnen geen spelers meer bij.',
		organiser_is_fixed: 'De organisator kan niet worden verwijderd en blijft moderator.',
		mission_empty: 'Schrijf eerst een missie.',
		mission_too_long: 'Deze missie is te lang (maximaal 280 tekens).',
		mission_changed:
			'Iemand anders heeft deze missie intussen gewijzigd. Bekijk eerst de nieuwe versie in de lijst. Was je aan het bewerken? Annuleer dan eerst.',
		mission_about_self: 'Je kunt geen missie over jezelf schrijven.',
		moderator_saw_mission:
			'Deze speler is moderator en kon de missie al lezen. Schrijf een nieuwe missie over deze speler.',
		unknown_target: 'Deze speler doet niet meer mee.',
		too_many_missions: 'Er kunnen geen missies meer bij.',
		too_many_games:
			'Er staan te veel spellen op deze server. Vraag de beheerder om oude spellen te verwijderen.',
		codeword_empty: 'Vul een codewoord in.',
		codeword_too_long: 'Dit codewoord is te lang (maximaal 28 tekens).',
		codeword_taken: 'Dit codewoord staat al in de lijst.',
		too_many_codewords: 'Er kunnen geen codewoorden meer bij.',
		soulmates_drawn:
			'De soulmates zijn al geloot. Maak eerst die loting ongedaan om dit aan te passen.',
		soulmates_not_drawn: 'De soulmates zijn nog niet geloot.',
		soulmates_ended:
			'Soulmates is al beëindigd. Kies eerst "Toch verder spelen" om dit aan te passen.',
		soulmates_other_stage:
			'Iemand anders is al een stap verder of terug gegaan. Bekijk het scherm opnieuw.',
		soulmates_nobody: 'Er doet niemand mee met Soulmates.',
		forms_missing: 'Nog niet alle formulieren zijn nagekeken.',
		own_codeword: 'Het eigen codewoord telt niet mee op een formulier.',
		soulmates_not_ready: 'De soulmates kunnen nog niet worden geloot. Bekijk wat er nog ontbreekt.',
		not_alone: 'Deze speler heeft al een soulmate, of is afwezig.',
		nobody_to_pair: 'Er zijn geen twee spelers zonder soulmate.',
		no_spare_pair_left: 'Er zijn geen reserveparen meer.',
		already_started: 'Het spel is al gestart. Er kan niets meer worden aangepast.',
		not_started: 'Het spel is nog niet gestart.',
		not_ready: 'Het spel kan nog niet starten. Bekijk wat er nog ontbreekt.',
		unknown_code: 'Deze code bestaat niet in dit spel.',
		code_already_swapped: 'Deze kaart is al omgeruild. Kijk in de lijst voor de nieuwe code.',
		card_finished: 'Het doelwit van deze kaart is al uit het spel. Deze kaart is klaar.',
		unknown_player: 'Deze speler zit niet in dit spel.',
		already_out: 'Deze speler is al uit het spel.',
		game_finished: 'Het spel is afgelopen: er is nog maar één speler over.',
		game_ended: 'Het spel is beëindigd. Kies bij Spel eerst "Toch verder spelen".',
		nobody_scored: 'Dit kan pas als iemand die nog meedoet een doelwit heeft uitgeschakeld.',
		wrong_killer:
			'Dit klopt niet met de loting: deze speler had het slachtoffer niet als doelwit. Controleer beide namen. Is er nog een eerdere uitschakeling niet gemeld? Meld die dan eerst.',
		not_latest: 'Je kunt alleen de laatste uitschakeling ongedaan maken.',
		code_not_in_play: 'Dit is een reservekaart. Die is niet in het spel.',
		no_spare_left: 'Er is geen reservekaart meer die bij dit doelwit past.',
		wrong_confirmation: 'De naam van het spel klopt niet.'
	} as Record<string, string>
};
