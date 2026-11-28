# Sigstack explainer: voiceover script

Target length: about 1:54. About 270 words, read at a relaxed 150 words a minute.
Commands are spoken as plain words. The exact command appears on screen.

| # | Scene | Time | Voiceover | On screen |
|---|-------|------|-----------|-----------|
| 1 | Open | 0:00–0:13 | Your Signal group has members who speak different languages. Some of them send voice notes that others can't stop to play. Sigstack is one bot you add to the group so everyone can follow along. | A group chat fills with messages in English, Spanish and Swahili, plus a voice note. The Sigstack logo joins the chat. |
| 2 | What it does | 0:13–0:21 | It does three things: in-chat translation, Language Threads and voice transcription. All from one bot in your group. | Three labels stack up beside the logo. |
| 3 | In-chat translation | 0:21–0:36 | In-chat translation keeps everyone in one chat. Send translate all on with two languages. Sigstack replies to each message with a translation in the other language. To translate a single message, quote it and send translate. | `!translate-all-on es en`. Each message gets a quoted translation under it. `!translate fr` on one message. |
| 4 | Language Threads | 0:36–0:54 | Or give each language its own space with Language Threads. Someone who would rather read Spanish sends translate me thread, es. Sigstack opens a Spanish side group. Posts from the main group arrive there in Spanish. Replies go back translated. It supports 32 languages. | `!translate-me-thread es`. A side group opens beside the main one. A message crosses over in Spanish and a reply comes back in English. |
| 5 | Voice transcription | 0:54–1:05 | When someone sends a voice note, Sigstack can post the text under it. Send transcribe on for every note, or quote one note and send transcribe. | A voice note plays and a "Transcript" reply appears. `!transcribe-on` and `!transcribe`. |
| 6 | Privacy | 1:05–1:28 | Sigstack runs inside a trusted execution environment: sealed hardware the cloud host cannot read. Messages are decrypted only inside it. Translation and transcription also run on sealed hardware. Voice notes are stripped of Signal metadata before they leave. To check this yourself, send verify. Sigstack replies with a hardware attestation of the code it runs. | A sealed box around the bot. Messages unlock only inside it. A voice note drops its metadata tag. `!verify hello` and an attestation reply. |
| 7 | Get started | 1:28–1:46 | To get started, subscribe at sigstack dot x y z. Send link and your code to Sigstack in a direct message. Invite Sigstack to your group, then send enable sigstack there. Everyone in the group can now use all three products. | Four steps check off in order: Subscribe at sigstack.xyz, `!link <code>`, Invite, `!enable-sigstack`. |
| 8 | Close | 1:46–1:54 | Send the help command to see every menu. Get started at sigstack dot x y z. | `!help`, then the logo, the wordmark and sigstack.xyz. |

## Voiceover only (for Descript)

Your Signal group has members who speak different languages. Some of them send voice notes that others can't stop to play. Sigstack is one bot you add to the group so everyone can follow along.

It does three things: in-chat translation, Language Threads and voice transcription. All from one bot in your group.

In-chat translation keeps everyone in one chat. Send translate all on with two languages. Sigstack replies to each message with a translation in the other language. To translate a single message, quote it and send translate.

Or give each language its own space with Language Threads. Someone who would rather read Spanish sends translate me thread, es. Sigstack opens a Spanish side group. Posts from the main group arrive there in Spanish. Replies go back translated. It supports 32 languages.

When someone sends a voice note, Sigstack can post the text under it. Send transcribe on for every note, or quote one note and send transcribe.

Sigstack runs inside a trusted execution environment: sealed hardware the cloud host cannot read. Messages are decrypted only inside it. Translation and transcription also run on sealed hardware. Voice notes are stripped of Signal metadata before they leave. To check this yourself, send verify. Sigstack replies with a hardware attestation of the code it runs.

To get started, subscribe at sigstack dot x y z. Send link and your code to Sigstack in a direct message. Invite Sigstack to your group, then send enable sigstack there. Everyone in the group can now use all three products.

Send the help command to see every menu. Get started at sigstack dot x y z.
