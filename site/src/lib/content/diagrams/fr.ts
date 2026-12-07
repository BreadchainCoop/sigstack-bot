import type { DiagramText } from './types';

export const diagramsFr: DiagramText = {
	languageThreads: {
		srDescription:
			'Animation de Language Threads. D’abord, un message du groupe principal multilingue est diffusé vers les groupes annexes de chaque langue. Ensuite, une réponse publiée dans le groupe annexe espagnol est relayée dans le groupe principal et traduite dans les autres groupes annexes.',
		mainGroupLabel: 'Principal · multilingue',
		mainRelayTag: 'relayé depuis un fil',
		spanishThreadLabel: 'Espagnol · Stacked',
		englishThreadLabel: 'Anglais · Stacked',
		frenchThreadLabel: 'Français · Stacked',
		relayTag: 'relais',
		replyTag: 'réponse',
		translateTag: 'traduction',
		organizerName: 'Organisatrice',
		replierName: 'Ana',
		replierInMainLabel: 'Ana · espagnol',
		// Main is multilingual; the Spanish thread relays this message unchanged.
		organizerMessageMain: 'Hola equipo, meeting at 3',
		// Shown in the English thread: stays in English.
		organizerMessageEnglish: 'Hi team, meeting at 3',
		// Shown in the French thread: stays in French.
		organizerMessageFrench: 'Salut l’équipe, réunion à 15 h',
		// Ana's reply in the Spanish thread (also relayed into main): stays in Spanish.
		replyMessageSpanish: '¿A qué hora exactamente?',
		// Shown in the English thread: stays in English.
		replyMessageEnglish: 'What time exactly?',
		// Shown in the French thread: stays in French.
		replyMessageFrench: 'À quelle heure exactement ?',
		legendRelay: 'même langue → relais',
		legendTranslate: 'autre langue → traduction',
		legendLoop: 'En boucle : le groupe principal publie, puis le fil espagnol répond',
		ruleMainToSidecarsLabel: 'Principal → annexes :',
		ruleMainToSidecarsText: 'relais dans la même langue, traduction pour les autres',
		ruleSidecarToMainLabel: 'Annexe → principal :',
		ruleSidecarToMainText: 'relais uniquement (le principal reste multilingue)',
		ruleSidecarToSidecarsLabel: 'Annexe → autres annexes :',
		ruleSidecarToSidecarsText: 'traduction'
	},
	inChat: {
		srDescription:
			'Traduction dans le chat : un seul groupe Signal bilingue. Un message en français reste en place ; le bot y répond en le citant, avec une traduction en anglais.',
		groupLabel: 'Campagne · bilingue',
		sameGroupTag: 'même groupe',
		organizerName: 'Organisatrice',
		originalMessage: 'Réunion sur la place à 15 h',
		botReplyLabel: 'Sigstack · réponse citée',
		translatedMessage: '🇺🇸 Meeting at the plaza at 3',
		replyHint: 'l’original reste · la traduction en dessous',
		ruleSameGroupLabel: 'Même groupe :',
		ruleSameGroupText: 'la traduction est une réponse citée ; l’original reste en place',
		rulePairLabel: 'Paire :',
		rulePairText:
			'traduction automatique entre deux langues, pour tout le groupe ou pour vos propres messages',
		ruleManualLabel: 'Manuel :',
		ruleManualBefore: 'citez un message avec ',
		ruleManualAfter: ' à tout moment'
	},
	transcription: {
		srDescription:
			'Transcription vocale : une note vocale envoyée dans un groupe Signal devient une transcription publiée par le bot en réponse citée.',
		groupLabel: 'Entraide · transcription activée',
		speechToTextTag: 'voix → texte',
		memberName: 'Membre',
		voiceNoteLabel: '🎙 Note vocale · 0:18',
		botReplyLabel: 'Sigstack · réponse citée',
		transcriptMessage: '📝 Transcription : fournitures à la porte B',
		ruleOptInLabel: 'Sur activation :',
		ruleOptInBefore: 'mode auto désactivé jusqu’à activation ; ou citez avec ',
		ruleOptInAfter: '',
		rulePrivacySttLabel: 'Transcription respectueuse de la vie privée :',
		rulePrivacySttText: 'les métadonnées Signal sont retirées de l’audio avant la transcription',
		ruleComposesLabel: 'Compatible :',
		ruleComposesText:
			'la transcription peut passer par la traduction dans le chat ou par Language Threads, comme un message ordinaire'
	},
	privacyTrust: {
		srDescription:
			'Les messages du groupe Signal entrent dans le TEE scellé de Sigstack, puis dans un service scellé de traduction et de transcription, et les réponses reviennent dans le groupe.',
		title: 'Parcours de traitement',
		plaintextTag: 'texte en clair uniquement dans les boîtes scellées',
		signalGroupLabel: 'Groupe Signal',
		signalChatLine: 'Chat chiffré de bout en bout',
		signalVoiceLine: '+ notes vocales',
		sealedTeeLabel: 'TEE scellé',
		teeAppLine: 'Sigstack',
		teeDecryptLine: 'déchiffre ici',
		sealedServiceLabel: 'Service scellé',
		serviceTranslateLine: 'Traduction',
		serviceTranscribeLine: '+ transcription',
		ruleDecryptLabel: 'Déchiffrement dans le TEE :',
		ruleDecryptText: 'le texte Signal en clair n’existe qu’à l’intérieur du bot scellé',
		ruleStripMetadataLabel: 'Métadonnées retirées :',
		ruleStripMetadataText:
			'l’audio envoyé ne contient ni numéro de téléphone, ni identifiant de groupe, ni nom de fichier',
		ruleReturnLabel: 'Retour dans Signal :',
		ruleReturnText: 'les traductions et transcriptions sont publiées dans le groupe'
	},
	privacyTee: {
		srDescription:
			'Un hébergeur cloud entoure un TEE scellé. L’hébergeur ne peut pas lire la mémoire de la zone scellée où fonctionne Sigstack.',
		cloudHostLabel: 'Hébergeur cloud',
		cloudHostTag: 'loue la machine · ne peut pas lire à l’intérieur',
		teeLabel: 'Environnement d’exécution de confiance',
		encryptedMemoryLine: 'Mémoire chiffrée · scellée par la puce',
		runsHereLine: 'Sigstack fonctionne ici',
		hostBlockedHint: 'l’hébergeur ne peut pas lire le texte en clair',
		ruleIsolationLabel: 'Isolation :',
		ruleIsolationText: 'ni l’hébergeur ni l’hyperviseur ne peuvent lire la mémoire du TEE',
		ruleAttestationLabel: 'Attestation :',
		ruleAttestationText:
			'des tiers à distance peuvent vérifier quel logiciel est scellé à l’intérieur'
	},
	privacyPromise: {
		srDescription:
			'Comparaison entre une promesse écrite dans une politique et une preuve fondée sur le matériel, vérifiable depuis le chat.',
		title: 'Modèle de confiance',
		policyVsHardwareTag: 'politique ou matériel',
		typicalBotLabel: 'Bot cloud classique',
		privacyPolicyLine: 'Politique de confidentialité',
		legalAgreementLine: 'Accord juridique',
		trustVendorHint: 'vous faites confiance au fournisseur',
		sigstackLabel: 'Sigstack',
		teeIsolationLine: 'Isolation par TEE',
		verifyChallengeLine: 'défi !verify',
		checkBoxHint: 'vous pouvez vérifier la boîte',
		rulePromiseLabel: 'Promesse :',
		rulePromiseText:
			'des conditions écrites que l’hébergeur pourrait quand même enfreindre en pratique',
		ruleProofLabel: 'Preuve :',
		ruleProofBefore: 'mémoire scellée, plus ',
		ruleProofAfter: ' pour le code exécuté par Sigstack'
	}
};
