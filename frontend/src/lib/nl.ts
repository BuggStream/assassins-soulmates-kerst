/** All Dutch text in the app. The text on the cards is in backend/templates/cards.typ. */

const count = (n: number, one: string, many: string) => `${n} ${n === 1 ? one : many}`;
const list = (names: string[]) => new Intl.ListFormat('nl', { type: 'conjunction' }).format(names);

export const nl = {
	brand: 'Operatie Kerst',
	stamp: 'Topgeheim',
	loading: 'Dossier wordt geopend…',
	save: 'Opslaan',
	cancel: 'Annuleren',
	edit: 'Bewerken',
	remove: 'Verwijderen',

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

	badLink: {
		title: 'Deze link werkt niet',
		text: 'Misschien is de link niet volledig gekopieerd, of ben je geen moderator meer. Vraag de organisator om een nieuwe link.'
	},
	retry: 'Opnieuw proberen',

	greeting: (name: string, isOrganiser: boolean) =>
		`Je bent ingelogd als ${name}, ${isOrganiser ? 'organisator' : 'moderator'}.`,
	tabs: { players: 'Spelers', missions: 'Missies', start: 'Starten', play: 'Spelverloop' },
	tabsLabel: 'Onderdelen',

	players: {
		title: (n: number) => count(n, 'speler', 'spelers'),
		saveYourLink:
			'Bewaar je eigen link goed. Dat is de enige manier om terug te komen in dit spel.',
		shareHint:
			'Vink aan wie moderator is en stuur die persoon de eigen link. Deel een link nooit met iemand anders: wie hem opent, kan bijna alle missies lezen.',
		readOnly: 'Alleen de organisator kan spelers toevoegen of wijzigen.',
		locked: 'Het spel is gestart, dus de spelers staan vast.',
		newName: 'Naam van de speler',
		add: 'Toevoegen',
		moderator: 'Moderator',
		organiser: 'Organisator',
		you: 'jij',
		rename: 'Naam wijzigen',
		copyLink: 'Link kopiëren',
		copied: 'Gekopieerd',
		shareLink: 'Link delen',
		copyManually: 'Kopieer deze link:',
		shareText: (name: string, game: string) =>
			`Hoi ${name}, jij bent moderator van "${game}". Via deze geheime link kun je missies toevoegen. Niet doorsturen!`,
		confirmRemove: (name: string) =>
			`${name} verwijderen? De missies over ${name} worden ook verwijderd.`,
		confirmRevoke: (name: string) =>
			`${name} is dan geen moderator meer en de link werkt niet meer. Doorgaan?`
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
		confirm: 'Spel starten? Daarna staan de spelers en missies vast.',
		done: 'klaar',
		todo: 'nog niet klaar'
	},

	play: {
		printTitle: 'Kaarten printen',
		printWarning:
			'Pas op: in de pdf staan alle missies en doelwitten. Laat iemand die niet meespeelt de kaarten printen en knippen.',
		printHow:
			'Print op A4, dubbelzijdig, omslaan langs de lange zijde, op 100% (ware grootte). Maak eerst een testprint van één vel. Schrijf de code van elke kaart op een envelop en bewaar de overige kaarten als reserve.',
		download: 'Pdf downloaden',
		downloadConfirm: 'De pdf bevat alle missies en doelwitten. Toch downloaden?',
		fileName: 'missiekaarten.pdf',
		codesTitle: 'Wie krijgt welke envelop?',
		codesHint:
			'Dit zijn de kaarten bij de start van het spel. Als iemand wordt uitgeschakeld, gaat de kaart over naar een andere speler. Dat wordt hier niet bijgehouden.',
		replacedBy: 'vervangen door',
		swapTitle: 'Missie omruilen',
		swapHint:
			'Is een missie echt onhaalbaar? Vul de code van de kaart in. Je krijgt de code van een reservekaart die bij hetzelfde doelwit past.',
		spares: (n: number) => `Nog ${count(n, 'reservekaart', 'reservekaarten')} over.`,
		code: 'Code van de oude kaart',
		swapSubmit: 'Omruilen',
		swapConfirm: (code: string) => `Kaart ${code} omruilen? Dit kan niet ongedaan worden gemaakt.`,
		swapResult: (oldCode: string) => `Vervang kaart ${oldCode} door`,
		swapNext:
			'Geef de envelop met deze code aan de speler. Staat er geen doelwit op de nieuwe kaart? Laat de speler dan eerst de naam overnemen en neem daarna de oude kaart in.',
		reopenTitle: 'Loting ongedaan maken',
		reopenWarning:
			'Hiermee kun je spelers en missies weer aanpassen. Alle codes vervallen, dus al geprinte kaarten zijn niet meer geldig.',
		reopenConfirm: (name: string) => `Typ "${name}" om te bevestigen`,
		reopenSubmit: 'Loting ongedaan maken'
	},

	errors: {
		offline: 'Geen verbinding met de server. Probeer het zo nog eens.',
		internal: 'Er ging iets mis. Probeer het zo nog eens.',
		invalid_link: 'Deze link werkt niet (meer).',
		organiser_only: 'Alleen de organisator kan dit doen.',
		not_found: 'Dit bestaat niet meer. Misschien heeft iemand anders het verwijderd.',
		wrong_password: 'Het wachtwoord klopt niet.',
		too_many_attempts: 'Te veel pogingen. Wacht een minuut en probeer het opnieuw.',
		name_empty: 'Vul een naam in.',
		name_too_long: 'Deze naam is te lang (maximaal 40 tekens).',
		name_taken: 'Deze naam is al in gebruik. Voeg bijvoorbeeld een achternaam toe.',
		game_name_empty: 'Geef het spel een naam.',
		game_name_too_long: 'De naam van het spel is te lang (maximaal 60 tekens).',
		too_many_players: 'Er kunnen geen spelers meer bij.',
		organiser_is_fixed: 'De organisator kan niet worden verwijderd en blijft moderator.',
		mission_empty: 'Schrijf eerst een missie.',
		mission_too_long: 'Deze missie is te lang (maximaal 280 tekens).',
		mission_about_self: 'Je kunt geen missie over jezelf schrijven.',
		moderator_saw_mission:
			'Deze speler is moderator en kon de missie al lezen. Schrijf een nieuwe missie over deze speler.',
		unknown_target: 'Deze speler doet niet meer mee.',
		too_many_missions: 'Er kunnen geen missies meer bij.',
		already_started: 'Het spel is al gestart. Er kan niets meer worden aangepast.',
		not_started: 'Het spel is nog niet gestart.',
		not_ready: 'Het spel kan nog niet starten. Bekijk wat er nog ontbreekt.',
		unknown_code: 'Deze code bestaat niet in dit spel.',
		code_already_swapped: 'Deze kaart is al omgeruild. Kijk in de lijst voor de nieuwe code.',
		code_not_in_play: 'Dit is een reservekaart. Die is niet in het spel.',
		no_spare_left: 'Er is geen reservekaart meer die bij dit doelwit past.',
		wrong_confirmation: 'De naam van het spel klopt niet.'
	} as Record<string, string>
};
