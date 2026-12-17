import type { SiteContent } from './types';

/** Monthly prices, shared by the Plans offers and the FAQ so they cannot drift. */
const PRICE_3_GROUPS = '$10';
const PRICE_10_GROUPS = '$25';
const PRICE_3_GROUPS_YEARLY = '$100';
const PRICE_10_GROUPS_YEARLY = '$250';
const PRICE_3_GROUPS_LIFETIME = '$299';
const PRICE_10_GROUPS_LIFETIME = '$749';

export const fr: SiteContent = {
	meta: {
		siteName: 'Sigstack',
		tagline: 'Traduction privée pour les groupes Signal',
		description:
			'Sigstack est un bot de traduction privé pour les groupes Signal. Il traduit automatiquement les messages, donne à chaque langue son propre fil et transforme les messages vocaux en texte, le tout dans du matériel scellé.'
	},
	pages: {
		home: {
			title: 'Votre groupe Signal parle plus d’une langue ?',
			lead: 'Sigstack est un bot de traduction privé pour les groupes Signal. Il traduit la conversation en temps réel, donne à chaque langue son propre fil et transforme les messages vocaux en texte, le tout dans du matériel scellé que l’hébergeur cloud ne peut pas lire.',
			notChat:
				'Sigstack n’est pas un chatbot. Il traduit et transcrit directement dans Signal, pour que les organisateurs et organisatrices puissent animer des groupes multilingues sans quitter l’application.'
		},
		features: {
			title: 'Fonctionnalités',
			lead: 'Choisissez la formule qui convient à votre groupe Signal. La traduction dans le chat garde tout le monde dans une seule conversation bilingue, avec des réponses citées. Language Threads garde un groupe principal multilingue avec un fil par langue. La transcription transforme les notes vocales en texte. Language Threads et la traduction automatique dans le chat ne peuvent pas fonctionner en même temps : choisissez un mode de traduction. La transcription vocale fonctionne avec l’un comme avec l’autre.',
			sections: [
				{
					id: 'in-chat',
					title: 'Traduction dans le chat',
					blurb:
						'Restez dans un seul groupe bilingue. Le bot répond en citant chaque message, traduit dans l’autre langue, dans la même conversation.',
					lead: 'Pour une campagne ou un groupe d’entraide bilingue qui veut rester dans une seule conversation Signal, le bot répond à chaque message en le citant, traduit dans l’autre langue. Les membres qui ne parlent qu’une langue suivent tout dans la conversation : pas de groupes annexes, et les organisateurs n’ont pas à tout publier deux fois. La traduction automatique prend en charge 30 langues détectables (!list-langs-in-chat) ; la commande !translate en citation peut viser n’importe quelle langue de Language Threads (!list-langs).'
				},
				{
					id: 'language-threads',
					title: 'Language Threads',
					blurb:
						'Un groupe principal multilingue, plus un groupe annexe par langue. Le meilleur choix par défaut pour s’organiser en plusieurs langues.',
					lead: 'Gardez un groupe Signal multilingue comme point central de votre campagne ou de votre réseau d’entraide, et donnez à chaque langue son propre fil. Les organisateurs et les membres bilingues publient dans le groupe principal ; les personnes qui préfèrent l’espagnol, l’anglais, le basque, le swahili ou une autre langue rejoignent un Language Thread pour lire et répondre dans cette langue, sans que personne ait à tout publier deux fois à la main. Language Threads prend en charge 32 langues (!list-langs), soit plus que la traduction automatique dans le chat.'
				},
				{
					id: 'transcription',
					title: 'Transcription',
					blurb:
						'Transformez les notes vocales en texte dans le groupe. Fonctionne avec l’un ou l’autre mode de traduction.',
					lead: 'Quand quelqu’un envoie une note vocale, le bot peut publier une transcription écrite, pour que les personnes qui ne peuvent pas l’écouter suivent quand même ce qui se passe. Activez le mode automatique, ou citez une note pour la transcrire une seule fois ; les transcriptions fonctionnent dans les mêmes groupes que vos fonctions de traduction.'
				}
			]
		},
		privacy: {
			title: 'Confidentialité et confiance',
			lead: 'Sigstack fonctionne dans un environnement d’exécution de confiance (TEE) : du matériel scellé que l’hébergeur cloud ne peut pas lire. La confidentialité est garantie par la puce, pas seulement par une politique.',
			sections: [
				{
					id: 'what-is-a-tee',
					title: 'Qu’est-ce qu’un TEE ?',
					lead: 'Un TEE, ou environnement d’exécution de confiance, est une zone verrouillée à l’intérieur du processeur du serveur. Le code et les messages qui s’y trouvent restent chiffrés en mémoire par la puce elle-même, si bien que l’entreprise qui exploite le serveur ne peut pas voir à l’intérieur.'
				},
				{
					id: 'how-sigstack',
					title: 'Comment Sigstack l’utilise',
					lead: 'Un seul numéro Signal dans un seul TEE. Les textes et les messages vocaux ne sont déchiffrés qu’à l’intérieur. La traduction et la transcription fonctionnent elles aussi sur du matériel scellé, et les messages vocaux n’en sortent que sous forme d’audio, débarrassés de leurs métadonnées Signal.'
				},
				{
					id: 'promise-vs-proof',
					title: 'Promesse ou preuve',
					lead: 'Beaucoup de services vous demandent de faire confiance à une politique de confidentialité. Nous utilisons une isolation matérielle que vous pouvez mettre à l’épreuve dans Signal avec !verify.'
				},
				{
					id: 'limits',
					title: 'Limites',
					lead: 'Les membres du groupe voient toujours chaque message, y compris les réponses de Sigstack. Les opérateurs peuvent voir des métadonnées, comme l’heure des messages, leur taille et les numéros de téléphone, mais pas leur contenu. Le service de traduction et de transcription traite le texte et l’audio des messages pour faire son travail. !verify prouve quel code Sigstack exécute ; cette vérification ne couvre pas le code du service de traduction lui-même. Tous les détails figurent dans la Politique de confidentialité.'
				}
			]
		},
		faq: {
			title: 'Questions fréquentes',
			lead: 'Comment Sigstack fonctionne, ce qu’il coûte, et comment le matériel scellé protège les messages de votre groupe.',
			groups: [
				{
					id: 'basics',
					title: 'L’essentiel',
					items: [
						{
							q: 'Qu’est-ce que Sigstack ?',
							a: [
								'Sigstack est un bot que vous ajoutez à un groupe Signal. Il traduit les messages pour que des personnes qui parlent des langues différentes puissent suivre la même conversation, et il transforme les messages vocaux en texte.',
								'Il fonctionne dans du matériel scellé, si bien que l’entreprise qui héberge le serveur ne peut pas lire vos messages.'
							]
						},
						{
							q: 'Sigstack est-il un chatbot ?',
							a: [
								'Non. On ne discute pas avec lui. Il agit uniquement selon les fonctionnalités que votre groupe active : traduire les messages, faire tourner Language Threads et transcrire les messages vocaux. Des commandes comme `!help` affichent ses menus.'
							]
						},
						{
							q: 'Comment fonctionne la traduction ?',
							a: [
								'Sigstack envoie chaque message à des modèles de traduction automatique et de reconnaissance vocale. Ces modèles fonctionnent eux aussi sur du matériel scellé, et les métadonnées Signal des messages vocaux sont supprimées avant leur transcription.',
								'La traduction automatique peut faire des erreurs, surtout avec l’argot, les noms propres et les messages très courts. Pour tout ce qui est important, vérifiez auprès de la personne qui a écrit le message.'
							]
						},
						{
							q: 'Quelle différence entre la traduction dans le chat et Language Threads ?',
							a: [
								'La traduction dans le chat garde tout le monde dans un seul groupe. Sigstack répond à chaque message avec une traduction, en citant l’original. Activez-la pour tout le groupe avec `!translate-all-on es en`, ou seulement pour vos propres messages avec `!translate-me-on`.',
								'Language Threads garde votre groupe principal comme point central et donne à chaque langue son propre groupe annexe. Une personne qui préfère l’espagnol envoie `!translate-me-thread es`, y lit tout en espagnol, et ses réponses sont renvoyées traduites dans le groupe principal.',
								'Un groupe utilise l’un ou l’autre, pas les deux. La transcription vocale fonctionne avec les deux.'
							]
						},
						{
							q: 'Quelles langues sont prises en charge ?',
							a: [
								'Language Threads prend en charge 32 langues, et la traduction automatique dans le chat en prend en charge 30. Envoyez `!list-langs` ou `!list-langs-in-chat` dans Signal pour obtenir les listes à jour, ou consultez la section Fonctionnalités plus haut.'
							]
						},
						{
							q: 'Comment fonctionne la transcription vocale ?',
							a: [
								'Elle est désactivée tant que vous ne l’activez pas. Envoyez `!transcribe-on` pour transcrire tous les messages vocaux du groupe, ou citez un seul message vocal et envoyez `!transcribe`. Le texte apparaît en réponse sous le message vocal.'
							]
						}
					]
				},
				{
					id: 'setup',
					title: 'Se lancer',
					items: [
						{
							q: 'Comment ajouter Sigstack à mon groupe ?',
							a: [
								'Abonnez-vous sur la page Tarifs. Envoyez `!link` suivi de votre code à Sigstack en message privé, invitez Sigstack dans votre groupe Signal, puis envoyez `!enable-sigstack` dans ce groupe. La page Premiers pas détaille chaque étape.'
							]
						},
						{
							q: 'Est-ce que chaque membre du groupe a besoin d’un compte ou d’un abonnement ?',
							a: [
								'Non. Une seule personne s’abonne et active le groupe, et chaque membre de ce groupe peut utiliser toutes les fonctionnalités. Les membres n’ont rien à installer et n’ont pas à s’inscrire.'
							]
						},
						{
							q: 'Combien ça coûte ?',
							a: [
								`Les formules mensuelles coûtent ${PRICE_3_GROUPS} par mois pour trois groupes au maximum, ou ${PRICE_10_GROUPS} par mois pour dix groupes au maximum. Les formules annuelles coûtent ${PRICE_3_GROUPS_YEARLY} et ${PRICE_10_GROUPS_YEARLY} par an, soit deux mois offerts.`,
								`Pour une durée limitée, il existe aussi une formule à vie\u00a0: un seul paiement, ${PRICE_3_GROUPS_LIFETIME} ou ${PRICE_10_GROUPS_LIFETIME}, sans renouvellement. Consultez la page Tarifs pour les détails.`
							]
						},
						{
							q: 'Comment désactiver des fonctionnalités ou retirer Sigstack ?',
							a: [
								'Envoyez `!translate-all-off`, `!translate-me-off` ou `!transcribe-off` pour désactiver une fonctionnalité, ou `!leave` pour quitter un Language Thread. Vous pouvez aussi retirer Sigstack du groupe comme n’importe quel autre membre.'
							]
						}
					]
				},
				{
					id: 'privacy',
					title: 'Confidentialité et TEE',
					items: [
						{
							q: 'Qu’est-ce qu’un TEE ?',
							a: [
								'Un environnement d’exécution de confiance (TEE) est une zone isolée et verrouillée à l’intérieur du processeur d’un ordinateur. Le code qui s’y exécute travaille sur des données en mémoire chiffrées par la puce elle-même.',
								'Tout ce qui se trouve en dehors de cette zone, y compris le système d’exploitation et l’entreprise propriétaire du serveur, ne voit que des données chiffrées. Même une personne qui contrôle entièrement la machine ne peut pas lire ce que traite le TEE.'
							]
						},
						{
							q: 'Comment un TEE protège-t-il mes messages ?',
							a: [
								'Les messages Signal sont chiffrés de bout en bout, et Sigstack est membre de votre groupe : il doit donc déchiffrer les messages pour les traduire. Il ne le fait qu’à l’intérieur du TEE.',
								'Vos messages ne sont donc lisibles que dans une mémoire scellée, le temps de les traduire ou de les transcrire. L’hébergeur cloud, les personnes qui ont accès au serveur et quiconque s’y introduirait ne voient que des données chiffrées. Les modèles de traduction et de transcription fonctionnent eux aussi sur du matériel scellé.'
							]
						},
						{
							q: 'Les personnes qui gèrent Sigstack peuvent-elles lire mes messages ?',
							a: [
								'Non. Le contenu des messages n’est déchiffré qu’à l’intérieur du TEE, où nous ne pouvons pas regarder. Nous pouvons voir des métadonnées techniques, comme l’heure d’arrivée des messages, leur taille et les comptes Signal concernés, mais pas ce qu’ils disent.'
							]
						},
						{
							q: 'Comment le vérifier par moi-même ?',
							a: [
								'Envoyez `!verify` suivi d’un texte quelconque dans un groupe où se trouve Sigstack. Il répond par une attestation : un rapport signé par le processeur qui prouve quel code s’exécute dans le TEE. N’importe qui peut comparer ce rapport au code open source publié de Sigstack.',
								'Une politique de confidentialité est une promesse. Une attestation est une preuve que vous pouvez vérifier.'
							]
						},
						{
							q: 'Sigstack conserve-t-il mes messages ?',
							a: [
								'Non. Il lit un message, publie la traduction ou la transcription, et n’en garde aucune copie. Il enregistre en revanche vos réglages, par exemple les fonctionnalités activées et les Language Threads que vous avez rejoints, sous forme chiffrée, pour qu’ils soient conservés après un redémarrage.'
							]
						},
						{
							q: 'Quelles sont les limites de cette protection ?',
							a: [
								'Tous les membres du groupe voient les réponses de Sigstack, comme n’importe quel autre message. Un TEE protège les données pendant leur traitement. Il ne masque pas les métadonnées comme l’heure ou la taille des messages, et il repose sur la solidité de la conception du fabricant de la puce. `!verify` prouve le code de Sigstack lui-même ; le matériel du service de traduction est scellé, mais son code n’est pas couvert par cette vérification.',
								'La Politique de confidentialité donne tous les détails.'
							]
						}
					]
				}
			]
		},
		getStarted: {
			title: 'Premiers pas',
			lead: 'Payez ou utilisez un code alpha, associez votre compte Signal, invitez Sigstack, puis activez chaque groupe. Chaque membre d’un groupe activé a accès à toutes les fonctionnalités.',
			eyebrow: 'Configuration',
			steps: [
				{
					title: 'Abonnez-vous ou utilisez un code alpha',
					body: 'Sur la page Tarifs, abonnez-vous à une formule accès complet, ou utilisez un code alpha. Vous recevez un code d’association sur la page de confirmation ou la page alpha.'
				},
				{
					title: 'Associez votre compte dans Signal',
					body: 'Ouvrez une conversation privée avec Sigstack et envoyez !link <code> (le code de votre page de confirmation de paiement ou de votre code alpha). L’association relie votre compte Signal : ce n’est pas la même chose qu’inviter le bot dans un groupe.'
				},
				{
					title: 'Invitez Sigstack',
					body: 'Créez ou ouvrez un groupe Signal et invitez Sigstack (il accepte automatiquement). L’invitation seule ne débloque aucune fonctionnalité tant que vous n’avez pas associé votre compte et activé le groupe.'
				},
				{
					title: 'Activez le groupe',
					body: 'Dans ce groupe, envoyez !enable-sigstack pour que tous les membres de la conversation puissent utiliser Language Threads, la traduction dans le chat et la transcription. Envoyez ensuite !help pour afficher les menus des fonctionnalités.'
				}
			],
			hubCommandsHeading: 'Commandes principales',
			hubCommands: [
				{ command: '!help / !info', where: 'Partout', effect: 'Menus principaux de Sigstack' },
				{
					command: '!privacy',
					where: 'Partout',
					effect: 'Confidentialité, TEE et !verify en une seule réponse'
				},
				{ command: '!translation-threads', where: 'Partout', effect: 'Menu Language Threads' },
				{
					command: '!translation-in-chat',
					where: 'Partout',
					effect: 'Menu de la traduction dans le chat'
				},
				{ command: '!transcription', where: 'Partout', effect: 'Menu de la transcription vocale' }
			]
		},
		plans: {
			title: 'Tarifs',
			lead: 'Commencez avec un code alpha, ou abonnez-vous pour un accès complet dans vos groupes Signal. Chaque membre d’un groupe activé a accès à Language Threads, à la traduction dans le chat et à la transcription.',
			alphaBand: {
				eyebrow: 'Alpha',
				title: 'Essayez Sigstack gratuitement avec un code alpha',
				lead: 'Accès complet pendant 90 jours, sans paiement. Utilisez votre code, ajoutez Sigstack à un groupe Signal, puis envoyez-y `!enable-sigstack <code>`.',
				ctaLabel: 'Utiliser un code alpha'
			},
			paid: {
				eyebrow: 'Abonnement',
				title: 'Formules accès complet',
				lead: 'Un seul abonnement débloque toutes les fonctionnalités pour tous les membres des groupes que vous activez.',
				note: 'Language Threads et la traduction automatique dans le chat ne peuvent pas fonctionner en même temps : choisissez un mode de traduction. La transcription vocale fonctionne avec l’un comme avec l’autre.',
				offers: [
					{
						id: 'all-access-3',
						name: 'Accès complet · 3 groupes',
						badge: 'Jusqu’à 3 groupes',
						blurb:
							'Activez Sigstack dans trois groupes Signal au maximum. Chaque membre de ces conversations a accès à toutes les fonctionnalités.',
						priceLabel: PRICE_3_GROUPS,
						period: '/mois',
						ctaLabel: 'S’abonner'
					},
					{
						id: 'all-access-10',
						name: 'Accès complet · 10 groupes',
						badge: 'Jusqu’à 10 groupes',
						blurb:
							'Le même accès complet pour les collectifs plus grands : jusqu’à dix groupes, tous les membres inclus.',
						priceLabel: PRICE_10_GROUPS,
						period: '/mois',
						ctaLabel: 'S’abonner',
						featured: true
					}
				],
				yearlyOffers: [
					{
						id: 'all-access-3-yearly',
						name: 'Accès complet · 3 groupes',
						badge: 'Jusqu’à 3 groupes',
						blurb:
							'Activez Sigstack dans trois groupes Signal au maximum. Chaque membre de ces conversations a accès à toutes les fonctionnalités.',
						priceLabel: PRICE_3_GROUPS_YEARLY,
						period: '/an',
						ctaLabel: 'S’abonner à l’année'
					},
					{
						id: 'all-access-10-yearly',
						name: 'Accès complet · 10 groupes',
						badge: 'Jusqu’à 10 groupes',
						blurb:
							'Le même accès complet pour les collectifs plus grands : jusqu’à dix groupes, tous les membres inclus.',
						priceLabel: PRICE_10_GROUPS_YEARLY,
						period: '/an',
						ctaLabel: 'S’abonner à l’année',
						featured: true
					}
				],
				billing: {
					label: 'Facturation',
					monthly: 'Mensuelle',
					yearly: 'Annuelle',
					yearlyNote: '2 mois offerts'
				},
				refundSummary:
					'Résiliez à tout moment et conservez l’accès jusqu’à la fin de la période payée. Les paiements ne sont pas remboursables, à quelques exceptions près.',
				refundLinkLabel: 'Politique de remboursement',
				ctaLoadingLabel: 'Ouverture du paiement…',
				checkoutNotConfigured:
					'Le paiement n’est pas configuré pour cette version du site. Définissez PUBLIC_COMMERCE_API_BASE_URL et redéployez.',
				checkoutFailed: 'Impossible de lancer le paiement. Réessayez dans un instant.'
			},
			lifetime: {
				eyebrow: 'Offre limitée',
				title: 'Accès à vie',
				lead: 'Payez une seule fois au lieu de chaque mois. Il s’agit d’une offre limitée : elle n’est disponible que tant qu’elle figure sur cette page, et nous pouvons y mettre fin à tout moment.',
				terms:
					'Vente définitive : non remboursable, sauf dans les cas prévus par la Politique de remboursement. « À vie » signifie aussi longtemps que Sigstack est exploité, avec la même limite de groupes et le même usage raisonnable que les autres formules.',
				offers: [
					{
						id: 'lifetime-3',
						name: 'À vie · 3 groupes',
						badge: 'Jusqu’à 3 groupes',
						blurb:
							'Payez une seule fois et gardez Sigstack dans trois groupes Signal au maximum, sans renouvellement.',
						priceLabel: PRICE_3_GROUPS_LIFETIME,
						period: ' une seule fois',
						ctaLabel: 'Acheter l’accès à vie'
					},
					{
						id: 'lifetime-10',
						name: 'À vie · 10 groupes',
						badge: 'Jusqu’à 10 groupes',
						blurb:
							'Payez une seule fois et gardez Sigstack dans dix groupes Signal au maximum, sans renouvellement.',
						priceLabel: PRICE_10_GROUPS_LIFETIME,
						period: ' une seule fois',
						ctaLabel: 'Acheter l’accès à vie',
						featured: true
					}
				]
			},
			footnote:
				'L’alpha est gratuite avec un code. L’abonnement payant ouvre la page de paiement Stripe ; après le paiement, envoyez !link en message privé dans Signal, invitez Sigstack, puis envoyez !enable-sigstack. La page Premiers pas détaille tout le parcours.'
		},
		checkoutSuccess: {
			title: 'Votre abonnement est actif',
			lead: 'Prochaine étape : associez Sigstack à votre compte Signal pour débloquer votre formule dans la conversation.',
			eyebrow: 'Paiement',
			planPurchased: 'Formule achetée : {plan}.',
			planPurchasedGeneric: 'Votre formule est prête.',
			linkHeading: 'Associez votre compte dans Signal',
			linkBody:
				'Copiez la commande, ouvrez Sigstack, puis collez-la et envoyez-la en message privé.',
			copyLabel: 'Copier la commande',
			copyDoneLabel: 'Copiée',
			messageCta: 'Écrire à Sigstack',
			signalLinkMissing:
				'Le lien Signal n’est pas encore configuré. Demandez à la personne qui organise votre groupe comment écrire à Sigstack en privé.',
			signalSearchUsername: 'Pour ouvrir Sigstack dans Signal, recherchez {username}.',
			missingCode:
				'Nous n’avons pas trouvé de code d’association dans l’adresse de cette page. Cherchez `!link <code>` dans l’e-mail de reçu Stripe, puis envoyez cette commande en message privé à Sigstack.',
			portalCta: 'Gérer la facturation',
			portalComingSoon: 'Gérer la facturation (bientôt disponible)',
			getStartedCta: 'Toutes les étapes de configuration'
		},
		checkoutCancel: {
			title: 'Paiement annulé',
			lead: 'Aucun montant n’a été débité et aucun droit d’accès n’a été créé. Vous pouvez choisir une formule quand vous voulez.',
			eyebrow: 'Paiement',
			plansCta: 'Retour aux tarifs',
			getStartedCta: 'Toutes les étapes de configuration'
		},
		alpha: {
			title: 'Alpha',
			lead: 'Saisissez votre code, ajoutez Sigstack à un groupe Signal, puis activez-le en une seule commande.',
			eyebrow: 'Alpha',
			codeLabel: 'Code alpha',
			codePlaceholder: 'Saisissez votre code',
			submitLabel: 'Continuer',
			errorEmpty: 'Saisissez un code alpha pour continuer.',
			errorTooLong: 'Ce code est trop long. Vérifiez le code que vous avez reçu et réessayez.',
			linkHeading: 'Activez Sigstack dans votre groupe',
			linkBody:
				'Ouvrez Sigstack dans Signal, touchez son nom, puis Ajouter à un groupe. Dans ce groupe, collez et envoyez cette commande.',
			copyLabel: 'Copier la commande',
			copyDoneLabel: 'Copiée',
			messageCta: 'Ouvrir Sigstack dans Signal',
			signalLinkMissing:
				'Dans Signal, trouvez Sigstack grâce à son nom d’utilisateur et ajoutez-le à un groupe. Collez et envoyez ensuite cette commande dans ce groupe.',
			signalSearchUsername: 'Pour ouvrir Sigstack dans Signal, recherchez {username}.',
			enableNext:
				'Tous les membres de ce groupe peuvent ensuite utiliser Sigstack. Pour l’activer dans un autre groupe, ajoutez-y Sigstack et envoyez la même commande.'
		}
	},
	ui: {
		trustLabel: 'Ce que fait Sigstack',
		trust: [
			{
				title: 'Confidentiel par conception matérielle.',
				body: 'Fonctionne dans un environnement d’exécution de confiance (TEE). Vérifiez-le avec `!verify`.'
			},
			{
				title: 'La traduction à votre façon.',
				body: 'Des réponses citées dans une seule conversation, ou un fil pour chaque langue.'
			},
			{
				title: 'Les messages vocaux en texte.',
				body: 'Une transcription sous chaque note vocale, dans le même groupe.'
			}
		],
		moreAbout: 'En savoir plus sur {feature}',
		video: {
			title: 'Voir comment ça marche',
			lead: 'Un tour de deux minutes de la traduction, de Language Threads, de la transcription et du matériel scellé qui les fait tourner.',
			languageNote: 'La vidéo est en anglais, avec des sous-titres en anglais.',
			label: 'Vidéo explicative : comment fonctionne Sigstack',
			captionsLabel: 'Sous-titres en anglais'
		},
		chatDemo: {
			caption:
				'Exemple de groupe Signal : Sigstack répond à chaque message avec une traduction et publie une transcription sous un message vocal.',
			groupMeta: '24 membres · Sigstack activé',
			voiceMessage: 'Message vocal',
			voiceQuote: 'message vocal',
			transcriptLabel: 'Transcription :'
		},
		catalog: {
			calloutTitle: 'Des fonctionnalités différentes, des listes de langues différentes.',
			calloutBody:
				'Language Threads prend en charge plus de langues que la traduction automatique dans le chat. La traduction automatique doit détecter la langue de chaque message : le basque et le swahili ne sont donc disponibles que dans Language Threads et avec la commande manuelle `!translate`.',
			showFor: 'Afficher les langues pour',
			count: '{count} langues',
			inSignal: 'Dans Signal :',
			listLabel: 'Langues : {feature}',
			features: {
				threads: {
					label: 'Language Threads',
					hint: '`!translate-me-thread`, Bilingual Threads, `!list-langs`'
				},
				inChatAuto: {
					label: 'Traduction automatique dans le chat',
					hint: '`!translate-all-on`, `!translate-me-on`, `!list-langs-in-chat`'
				},
				manual: {
					label: 'Traduction manuelle (réponse citée)',
					hint: 'Répondez avec `!translate <code>`, même liste que Language Threads'
				}
			}
		}
	},
	legalPrivacy: {
		title: 'Politique de confidentialité',
		updated: 'Décembre 2026',
		sections: [
			{
				title: 'Qui nous sommes',
				body: [
					'Sigstack est un bot Signal de traduction de groupe et de transcription vocale, exploité par Bread Cooperative DAO LLC, une DAO LLC à but non lucratif enregistrée dans la République des Îles Marshall (n° d’enregistrement 10204-25) (« nous »). Cette politique explique quelles informations Sigstack et ce site traitent, pourquoi, et quels choix s’offrent à vous.',
					'Pour toute question sur cette politique ou sur vos informations, écrivez à contact@bread.coop.'
				]
			},
			{
				title: 'Comment Sigstack est conçu pour vous protéger',
				body: [
					'Sigstack fonctionne dans un environnement d’exécution de confiance (TEE) : du matériel scellé où les messages sont déchiffrés et traités dans une mémoire chiffrée que l’entreprise qui héberge le serveur ne peut pas lire. Le service de traduction et de transcription qu’il utilise fonctionne lui aussi sur du matériel scellé. Vous pouvez demander à Sigstack de prouver quel code il exécute en envoyant !verify dans un groupe.',
					'Sigstack ne conserve pas d’historique de vos messages. Il lit un message, effectue la tâche que vous avez activée, publie la réponse, et passe au suivant.'
				]
			},
			{
				title: 'Informations que nous traitons',
				body: 'Selon les fonctionnalités activées par un groupe, Sigstack traite :',
				items: [
					'Le texte des messages dans les groupes où la traduction est activée, afin de pouvoir le traduire.',
					'Les messages vocaux dans les groupes où la transcription est activée, afin de pouvoir les transformer en texte. Les métadonnées Signal sont supprimées de l’audio avant sa transcription.',
					'Les identifiants Signal (identifiants de compte, numéros de téléphone lorsque Signal les fournit, identifiants de groupe et noms affichés) nécessaires pour lire les messages et publier les réponses.',
					'Les réglages que vous choisissez, comme les fonctionnalités activées, vos langues et les Language Threads que vous avez rejoints.',
					'Les données d’abonnement : votre formule, son statut et sa date d’expiration, les groupes que vous avez activés, un code d’association à usage unique, et les identifiants client et d’abonnement fournis par notre prestataire de paiement.'
				]
			},
			{
				title: 'Informations que nous ne collectons pas',
				items: [
					'Un historique de vos messages, traductions, transcriptions ou messages vocaux.',
					'Vos coordonnées bancaires ou de carte. Les paiements sont gérés par notre prestataire de paiement, qui ne nous transmet que les identifiants mentionnés ci-dessus.',
					'Des données publicitaires ou de suivi. Sigstack et ce site n’utilisent ni publicité, ni outils d’analyse d’audience, ni cookies de suivi.'
				]
			},
			{
				title: 'Comment nous utilisons ces informations',
				items: [
					'Pour fournir les fonctionnalités que votre groupe a activées : traduction, Language Threads et transcription.',
					'Pour mémoriser vos réglages et les groupes couverts par votre abonnement.',
					'Pour gérer les abonnements, l’état de la facturation et les demandes d’assistance.',
					'Pour assurer le fonctionnement et la sécurité du service, par exemple en repérant les abus ou les pannes.'
				]
			},
			{
				title: 'Qui peut voir quoi',
				items: [
					'Les membres d’un groupe voient les réponses, traductions et transcriptions de Sigstack, comme n’importe quel autre message de ce groupe.',
					'Le service qui effectue la traduction et la transcription traite le texte et l’audio qui lui sont envoyés, sur du matériel scellé, et uniquement pour renvoyer un résultat.',
					'Notre hébergeur fait fonctionner le serveur, mais ne peut pas lire l’intérieur du matériel scellé.',
					'Les personnes qui exploitent Sigstack peuvent voir des métadonnées techniques, comme l’heure d’arrivée des messages, leur taille et les identifiants Signal concernés, mais pas le contenu des messages.',
					'Nous ne vendons pas vos informations et ne les partageons pas à des fins publicitaires.'
				]
			},
			{
				title: 'Durée de conservation',
				items: [
					'Les messages et les messages vocaux sont traités en mémoire et ne sont pas conservés après l’envoi de la réponse.',
					'Les réglages sont conservés, chiffrés, jusqu’à ce que vous ou votre groupe désactiviez la fonctionnalité ou retiriez Sigstack, ou jusqu’à ce que vous nous demandiez de les supprimer.',
					'Les données d’abonnement sont conservées tant que votre abonnement est actif, puis aussi longtemps que nécessaire pour nos obligations de facturation, comptables et légales.',
					'Les journaux techniques ne sont conservés que le temps nécessaire au fonctionnement et à la sécurité du service.'
				]
			},
			{
				title: 'Vos choix et vos droits',
				body: [
					'Vous pouvez désactiver des fonctionnalités à tout moment depuis Signal, par exemple avec !translate-me-off, !translate-all-off ou !transcribe-off, et vous pouvez retirer Sigstack d’un groupe. Vous pouvez quitter un Language Thread avec !leave.',
					'Selon l’endroit où vous vivez, vous pouvez avoir le droit d’accéder à vos informations, de les rectifier ou de les supprimer, de vous opposer à leur utilisation ou d’en demander la limitation, et d’introduire une réclamation auprès d’une autorité de protection des données. Pour faire une demande, écrivez à contact@bread.coop. Nous pourrons avoir besoin de vérifier que vous contrôlez le compte Signal concerné.'
				]
			},
			{
				title: 'Ce site',
				body: 'Ce site est statique. Il mémorise votre choix de thème et de langue dans votre navigateur, pour que le site reste tel que vous l’avez laissé. Les polices sont chargées depuis Google Fonts, qui reçoit votre adresse IP au chargement de la page. Les pages de paiement vous redirigent vers notre prestataire de paiement, dont la propre politique de confidentialité s’applique alors.'
			},
			{
				title: 'Enfants',
				body: 'Sigstack n’est pas destiné aux enfants de moins de 13 ans, ni aux personnes n’ayant pas l’âge minimum requis pour utiliser Signal là où elles vivent, et nous ne traitons pas sciemment leurs informations.'
			},
			{
				title: 'Modifications de cette politique',
				body: 'Nous mettrons cette page à jour lorsque la façon dont Sigstack traite les informations changera, et nous modifierons la date indiquée en haut. Si un changement est important, nous l’annoncerons aussi via Sigstack ou ce site.'
			},
			{
				title: 'Contact',
				body: 'Écrivez à contact@bread.coop pour toute question ou demande liée à la confidentialité.'
			}
		]
	},
	legalRefund: {
		title: 'Politique de remboursement',
		updated: 'Décembre 2026',
		sections: [
			{
				title: 'Résumé',
				body: 'Les paiements pour Sigstack ne sont pas remboursables une fois effectués, sauf dans les cas indiqués ci-dessous. Vous pouvez résilier une formule mensuelle ou annuelle à tout moment.'
			},
			{
				title: 'Résilier une formule mensuelle ou annuelle',
				items: [
					'La résiliation met fin aux renouvellements futurs. Vous conservez l’accès jusqu’à la fin du mois ou de l’année déjà payés.',
					'Nous ne remboursons pas la partie non utilisée d’une période de facturation.',
					'Pour résilier, écrivez à contact@bread.coop.'
				]
			},
			{
				title: 'L’offre à vie',
				items: [
					'L’accès à vie est une offre limitée. Il n’est disponible que tant qu’il figure sur la page Tarifs, et nous pouvons y mettre fin à tout moment.',
					'Il s’agit d’une vente définitive : il n’est pas remboursable, sauf dans les cas indiqués ci-dessous.',
					'« À vie » signifie aussi longtemps que Sigstack est exploité, avec la même limite de groupes et le même usage raisonnable que les autres formules.'
				]
			},
			{
				title: 'Quand nous remboursons',
				items: [
					'Un paiement vous a été débité deux fois, ou débité par erreur.',
					'Un paiement vous a été débité après votre résiliation.',
					'Sigstack n’a jamais fonctionné dans votre groupe à cause d’un problème de notre côté, et vous nous le signalez dans les 30 jours suivant le paiement.',
					'La loi qui s’applique à vous impose un remboursement.'
				]
			},
			{
				title: 'Comment demander un remboursement',
				body: [
					'Écrivez à contact@bread.coop en indiquant la date du paiement et la formule concernée. Nous répondons sous quelques jours ouvrés. Les remboursements acceptés sont versés sur le moyen de paiement d’origine ; le délai dépend de votre banque.',
					'En cas de problème, merci de nous contacter avant de contester le paiement auprès de votre banque, afin que nous puissions le régler rapidement.'
				]
			},
			{
				title: 'Modifications',
				body: 'Si nous modifions cette politique, nous mettrons à jour cette page et la date indiquée en haut. Les modifications ne s’appliquent pas aux paiements effectués avant elles.'
			}
		]
	},
	legalTerms: {
		title: 'Conditions d’utilisation',
		updated: 'Décembre 2026',
		sections: [
			{
				title: 'Qui nous sommes',
				body: 'Sigstack est exploité par Bread Cooperative DAO LLC, une DAO LLC à but non lucratif enregistrée dans la République des Îles Marshall (n° d’enregistrement 10204-25). Contact : contact@bread.coop.'
			},
			{
				title: 'Service',
				body: 'Sigstack est fourni comme un outil d’automatisation Signal pour la traduction et la transcription. Sa disponibilité dépend du déploiement de l’opérateur.'
			},
			{
				title: 'Utilisation acceptable',
				body: 'N’utilisez pas le bot pour harceler, enfreindre les conditions de Signal ou traiter des contenus illicites. Les organisateurs sont responsables de la composition du groupe et du consentement de ses membres.'
			},
			{
				title: 'Absence de garantie',
				body: 'Les traductions et les transcriptions peuvent contenir des erreurs. Le service est fourni en l’état, sans garantie d’exactitude ni de disponibilité.'
			},
			{
				title: 'Modifications',
				body: 'Nous pouvons mettre à jour ces conditions lorsque le service évolue. La date indiquée en haut correspond à leur dernière révision.'
			},
			{
				title: 'Paiements, renouvellements et remboursements',
				body: 'Les formules mensuelles et annuelles se renouvellent automatiquement jusqu’à leur résiliation. La formule à vie est une offre limitée payée une seule fois ; « à vie » signifie aussi longtemps que Sigstack est exploité. Les remboursements sont régis par la Politique de remboursement.'
			},
			{
				title: 'Contact',
				body: 'Écrivez à contact@bread.coop pour toute question sur ces conditions.'
			}
		]
	}
};
