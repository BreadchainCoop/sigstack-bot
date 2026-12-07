/**
 * Visible and screen-reader text for the product and privacy diagrams.
 *
 * Caption rules render as `<strong>{label}</strong> {text}`. Rules that wrap a
 * literal bot command in `<code>` split their text into `...Before` / `...After`
 * around the command, which stays inline in the component (commands are not
 * translated). Keep the leading/trailing spaces in those pieces.
 */
export type DiagramText = {
	languageThreads: {
		/** Screen-reader description of the whole animation. */
		srDescription: string;
		mainGroupLabel: string;
		/** Tag on the main card while the Spanish reply is relayed back. */
		mainRelayTag: string;
		spanishThreadLabel: string;
		englishThreadLabel: string;
		frenchThreadLabel: string;
		/** Tag on a sidecar that receives same-language messages as-is. */
		relayTag: string;
		/** Tag on the Spanish sidecar when its member replies. */
		replyTag: string;
		/** Tag on a sidecar that receives translated messages. */
		translateTag: string;
		organizerName: string;
		/** Sender name of the Spanish-thread member. */
		replierName: string;
		/** Sender label for the Spanish reply as relayed into main. */
		replierInMainLabel: string;
		/**
		 * Sample chat messages. Each one is deliberately in the language of the
		 * thread it appears in (main is multilingual): keep the per-thread
		 * languages consistent with the thread labels above.
		 */
		organizerMessageMain: string;
		organizerMessageEnglish: string;
		organizerMessageFrench: string;
		replyMessageSpanish: string;
		replyMessageEnglish: string;
		replyMessageFrench: string;
		legendRelay: string;
		legendTranslate: string;
		legendLoop: string;
		ruleMainToSidecarsLabel: string;
		ruleMainToSidecarsText: string;
		ruleSidecarToMainLabel: string;
		ruleSidecarToMainText: string;
		ruleSidecarToSidecarsLabel: string;
		ruleSidecarToSidecarsText: string;
	};
	inChat: {
		srDescription: string;
		groupLabel: string;
		sameGroupTag: string;
		organizerName: string;
		/** The original message, in the page's language. */
		originalMessage: string;
		botReplyLabel: string;
		/** The bot's translation of `originalMessage`, into another language (with its flag). */
		translatedMessage: string;
		replyHint: string;
		ruleSameGroupLabel: string;
		ruleSameGroupText: string;
		rulePairLabel: string;
		rulePairText: string;
		ruleManualLabel: string;
		/** Text before the `!translate` command. */
		ruleManualBefore: string;
		/** Text after the `!translate` command. */
		ruleManualAfter: string;
	};
	transcription: {
		srDescription: string;
		groupLabel: string;
		speechToTextTag: string;
		memberName: string;
		voiceNoteLabel: string;
		botReplyLabel: string;
		transcriptMessage: string;
		ruleOptInLabel: string;
		/** Text before the `!transcribe` command. */
		ruleOptInBefore: string;
		/** Text after the `!transcribe` command. */
		ruleOptInAfter: string;
		rulePrivacySttLabel: string;
		rulePrivacySttText: string;
		ruleComposesLabel: string;
		ruleComposesText: string;
	};
	privacyTrust: {
		srDescription: string;
		title: string;
		plaintextTag: string;
		signalGroupLabel: string;
		signalChatLine: string;
		signalVoiceLine: string;
		sealedTeeLabel: string;
		teeAppLine: string;
		teeDecryptLine: string;
		sealedServiceLabel: string;
		serviceTranslateLine: string;
		serviceTranscribeLine: string;
		ruleDecryptLabel: string;
		ruleDecryptText: string;
		ruleStripMetadataLabel: string;
		ruleStripMetadataText: string;
		ruleReturnLabel: string;
		ruleReturnText: string;
	};
	privacyTee: {
		srDescription: string;
		cloudHostLabel: string;
		cloudHostTag: string;
		teeLabel: string;
		encryptedMemoryLine: string;
		runsHereLine: string;
		hostBlockedHint: string;
		ruleIsolationLabel: string;
		ruleIsolationText: string;
		ruleAttestationLabel: string;
		ruleAttestationText: string;
	};
	privacyPromise: {
		srDescription: string;
		title: string;
		policyVsHardwareTag: string;
		typicalBotLabel: string;
		privacyPolicyLine: string;
		legalAgreementLine: string;
		trustVendorHint: string;
		sigstackLabel: string;
		teeIsolationLine: string;
		verifyChallengeLine: string;
		checkBoxHint: string;
		rulePromiseLabel: string;
		rulePromiseText: string;
		ruleProofLabel: string;
		/** Text before the `!verify` command. */
		ruleProofBefore: string;
		/** Text after the `!verify` command. */
		ruleProofAfter: string;
	};
};
