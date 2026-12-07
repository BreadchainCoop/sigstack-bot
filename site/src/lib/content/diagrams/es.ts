import type { DiagramText } from './types';

export const diagramsEs: DiagramText = {
	languageThreads: {
		srDescription:
			'Animación de Language Threads. Primero, un mensaje del grupo principal multilingüe se reparte a los grupos paralelos de cada idioma. Después, una respuesta en el grupo paralelo en español se reenvía al principal y se traduce a los otros grupos paralelos.',
		mainGroupLabel: 'Principal · multilingüe',
		mainRelayTag: 'reenvío del hilo',
		spanishThreadLabel: 'Español · Stacked',
		englishThreadLabel: 'Inglés · Stacked',
		frenchThreadLabel: 'Francés · Stacked',
		relayTag: 'reenvío',
		replyTag: 'respuesta',
		translateTag: 'traducción',
		organizerName: 'Organizadora',
		replierName: 'Ana',
		replierInMainLabel: 'Ana · español',
		// Main is multilingual; the Spanish thread relays this message unchanged.
		organizerMessageMain: 'Hola equipo, meeting at 3',
		// Shown in the English thread: stays in English.
		organizerMessageEnglish: 'Hi team, meeting at 3',
		// Shown in the French thread: stays in French.
		organizerMessageFrench: "Salut l'equipe, reunion 15h",
		// Ana's reply in the Spanish thread (also relayed into main): stays in Spanish.
		replyMessageSpanish: '¿A qué hora exactamente?',
		// Shown in the English thread: stays in English.
		replyMessageEnglish: 'What time exactly?',
		// Shown in the French thread: stays in French.
		replyMessageFrench: 'A quelle heure exactement?',
		legendRelay: 'mismo idioma → reenvío',
		legendTranslate: 'otro idioma → traducción',
		legendLoop: 'Ciclo: publica el principal, responde el hilo en español',
		ruleMainToSidecarsLabel: 'Principal → paralelos:',
		ruleMainToSidecarsText: 'reenvía al grupo del mismo idioma y traduce para los demás',
		ruleSidecarToMainLabel: 'Paralelo → principal:',
		ruleSidecarToMainText: 'solo reenvío (el principal sigue siendo multilingüe)',
		ruleSidecarToSidecarsLabel: 'Paralelo → otros paralelos:',
		ruleSidecarToSidecarsText: 'traducción'
	},
	inChat: {
		srDescription:
			'Traducción en el chat: un solo grupo de Signal bilingüe. Un mensaje en español se queda donde está; el bot responde citándolo con una traducción al inglés.',
		groupLabel: 'Campaña · bilingüe',
		sameGroupTag: 'mismo grupo',
		organizerName: 'Organizadora',
		originalMessage: 'Reunión en la plaza a las 3',
		botReplyLabel: 'Sigstack · respuesta citada',
		translatedMessage: '🇺🇸 Meeting at the plaza at 3',
		replyHint: 'original arriba · traducción abajo',
		ruleSameGroupLabel: 'Mismo grupo:',
		ruleSameGroupText: 'la traducción es una respuesta citada; el original se queda',
		rulePairLabel: 'Par:',
		rulePairText: 'traducción automática entre dos idiomas, para todo el grupo o solo para ti',
		ruleManualLabel: 'Manual:',
		ruleManualBefore: 'cita con ',
		ruleManualAfter: ' cuando quieras'
	},
	transcription: {
		srDescription:
			'Transcripción de voz: una nota de voz en un grupo de Signal se convierte en una transcripción que el bot publica como respuesta citada.',
		groupLabel: 'Ayuda mutua · voz activa',
		speechToTextTag: 'voz → texto',
		memberName: 'Miembro',
		voiceNoteLabel: '🎙 Nota de voz · 0:18',
		botReplyLabel: 'Sigstack · respuesta citada',
		transcriptMessage: '📝 Transcripción: Insumos en la puerta B',
		ruleOptInLabel: 'Opcional:',
		ruleOptInBefore: 'lo automático está apagado hasta que lo actives; o cita con ',
		ruleOptInAfter: '',
		rulePrivacySttLabel: 'Transcripción pensada para la privacidad:',
		rulePrivacySttText: 'al audio se le quitan los metadatos de Signal antes de transcribirlo',
		ruleComposesLabel: 'Se combina:',
		ruleComposesText:
			'la transcripción puede pasar a la traducción en el chat o a Language Threads como cualquier publicación'
	},
	privacyTrust: {
		srDescription:
			'Los mensajes del grupo de Signal entran al TEE sellado de Sigstack, luego a un servicio sellado de traducción y transcripción, y las respuestas vuelven al grupo.',
		title: 'Ruta de procesamiento',
		plaintextTag: 'texto legible solo dentro de cajas selladas',
		signalGroupLabel: 'Grupo de Signal',
		signalChatLine: 'Chat cifrado E2E',
		signalVoiceLine: '+ notas de voz',
		sealedTeeLabel: 'TEE sellado',
		teeAppLine: 'Sigstack',
		teeDecryptLine: 'descifra aquí',
		sealedServiceLabel: 'Servicio sellado',
		serviceTranslateLine: 'Traduce',
		serviceTranscribeLine: '+ transcribe',
		ruleDecryptLabel: 'Descifrado en el TEE:',
		ruleDecryptText: 'el texto legible de Signal solo existe dentro del bot sellado',
		ruleStripMetadataLabel: 'Sin metadatos:',
		ruleStripMetadataText: 'la voz que sale no lleva teléfono, ID de grupo ni nombre de archivo',
		ruleReturnLabel: 'De vuelta a Signal:',
		ruleReturnText: 'las traducciones y transcripciones se publican en el grupo'
	},
	privacyTee: {
		srDescription:
			'Un proveedor de la nube rodea un TEE sellado. El proveedor no puede leer la memoria dentro de la zona sellada donde funciona Sigstack.',
		cloudHostLabel: 'Proveedor de la nube',
		cloudHostTag: 'alquila la máquina · no puede leer adentro',
		teeLabel: 'Entorno de ejecución confiable',
		encryptedMemoryLine: 'Memoria cifrada · sellada por el chip',
		runsHereLine: 'Sigstack funciona aquí',
		hostBlockedHint: 'el proveedor no puede leer el texto legible',
		ruleIsolationLabel: 'Aislamiento:',
		ruleIsolationText: 'ni el proveedor ni el hipervisor pueden leer la memoria del TEE',
		ruleAttestationLabel: 'Atestación:',
		ruleAttestationText:
			'cualquiera, a distancia, puede verificar qué software está sellado adentro'
	},
	privacyPromise: {
		srDescription:
			'Comparación entre la promesa de una política y una prueba respaldada por hardware, con verificación desde el chat.',
		title: 'Modelo de confianza',
		policyVsHardwareTag: 'política o hardware',
		typicalBotLabel: 'Bot típico en la nube',
		privacyPolicyLine: 'Política de privacidad',
		legalAgreementLine: 'Acuerdo legal',
		trustVendorHint: 'confías en la empresa',
		sigstackLabel: 'Sigstack',
		teeIsolationLine: 'Aislamiento TEE',
		verifyChallengeLine: 'Desafío !verify',
		checkBoxHint: 'puedes verificar la caja',
		rulePromiseLabel: 'Promesa:',
		rulePromiseText: 'términos escritos que el proveedor igual podría violar en la práctica',
		ruleProofLabel: 'Prueba:',
		ruleProofBefore: 'memoria sellada más ',
		ruleProofAfter: ' para el código que ejecuta Sigstack'
	}
};
