# Sigstack explainer: voiceover script

Target length: about 1:55. About 280 words, read at a relaxed 150 words a minute.
Commands are spoken as plain words. The exact command appears on screen.

| # | Scene | Time | Voiceover | On screen |
|---|-------|------|-----------|-----------|
| 1 | Open | 0:00–0:13 | Your Signal group has members who speak different languages. Some of them send voice notes that others can't stop to play. Sigstack is one bot you add to the group so everyone can follow along. | A group chat fills with messages in English, Spanish and Swahili, plus a voice note. The Sigstack logo joins the chat. |
| 2 | What it does | 0:13–0:21 | It does three things: Language Threads, in-chat translation and voice transcription. It isn't a chatbot or an AI assistant. | Three labels stack up beside the logo. |
| 3 | Language Threads | 0:21–0:39 | Language Threads keep your main group as the hub. Someone who would rather read Spanish sends translate me thread, es. Sigstack opens a Spanish side group. Posts from the main group arrive there in Spanish. Replies go back to the main group translated. Nobody has to post everything twice. It supports 32 languages. | `!translate-me-thread es`. A side group branches off the main one. A message crosses over in Spanish and a reply comes back in English. |
| 4 | In-chat translation | 0:39–0:54 | To stay in one chat instead, send translate all on with two languages. Sigstack replies to each message with a translation in the other language. To translate a single message, quote it and send translate. | `!translate-all-on es en`. Each message gets a quoted translation under it. |
| 5 | Voice transcription | 0:54–1:05 | When someone sends a voice note, Sigstack can post the text under it. Send transcribe on for every note, or quote one note and send transcribe. | A voice-note waveform turns into a "Transcript" reply. `!transcribe-on` and `!transcribe`. |
| 6 | Privacy | 1:05–1:28 | Sigstack runs inside a trusted execution environment, a sealed part of the server chip that the cloud host cannot read. Messages are decrypted only inside it. Translation and transcription use NEAR AI's private inference. Voice notes are stripped of Signal metadata before they leave. To check this yourself, send verify. Sigstack replies with a hardware attestation of the code it runs. | A sealed box around the bot. Messages unlock only inside it. `!verify hello` and an attestation reply. |
| 7 | Get started | 1:28–1:46 | To get started, subscribe on the Sigstack website or redeem an alpha code. Send link and your code to Sigstack in a direct message. Invite Sigstack to your group, then send enable sigstack there. Everyone in the group can now use all three products. | Four steps check off in order: Subscribe or alpha code, `!link <code>`, Invite, `!enable-sigstack`. |
| 8 | Close | 1:46–1:54 | Send the help command to see every menu. Get started at the Sigstack website. | `!help`, then the logo, the wordmark and the site address. |

## Voiceover only (for Descript)

Your Signal group has members who speak different languages. Some of them send voice notes that others can't stop to play. Sigstack is one bot you add to the group so everyone can follow along.

It does three things: Language Threads, in-chat translation and voice transcription. It isn't a chatbot or an AI assistant.

Language Threads keep your main group as the hub. Someone who would rather read Spanish sends translate me thread, es. Sigstack opens a Spanish side group. Posts from the main group arrive there in Spanish. Replies go back to the main group translated. Nobody has to post everything twice. It supports 32 languages.

To stay in one chat instead, send translate all on with two languages. Sigstack replies to each message with a translation in the other language. To translate a single message, quote it and send translate.

When someone sends a voice note, Sigstack can post the text under it. Send transcribe on for every note, or quote one note and send transcribe.

Sigstack runs inside a trusted execution environment, a sealed part of the server chip that the cloud host cannot read. Messages are decrypted only inside it. Translation and transcription use NEAR AI's private inference. Voice notes are stripped of Signal metadata before they leave. To check this yourself, send verify. Sigstack replies with a hardware attestation of the code it runs.

To get started, subscribe on the Sigstack website or redeem an alpha code. Send link and your code to Sigstack in a direct message. Invite Sigstack to your group, then send enable sigstack there. Everyone in the group can now use all three products.

Send the help command to see every menu. Get started at the Sigstack website.
