# Sigstack explainer: voiceover script

Target length: about 2:00. About 295 words, read at a relaxed 150 words a minute.
Commands are spoken as plain words. The exact command appears on screen.

| # | Scene | Time | Voiceover | On screen |
|---|-------|------|-----------|-----------|
| 1 | Open | 0:00–0:17 | Are you part of a Signal group where more than one language is spoken? Or where people share voice messages that not everyone can listen to? Sigstack is a translation bot for your group chat that helps everyone follow along and keeps your messages private. | "Does your Signal group speak more than one language?" over a chat filling with English, Spanish and Swahili and a voice note. Sigstack joins the chat: "A translation bot that keeps your chat private". |
| 2 | What it does | 0:17–0:25 | It auto-translates your chat, gives each language its own thread, and turns voice messages into text. All from one bot. | Three labels stack up beside the logo: In-chat translation, Language Threads, Voice transcription. |
| 3 | In-chat translation | 0:25–0:40 | In-chat translation keeps everyone in one chat. Send translate all on with two languages. Sigstack replies to each message in real time with a translation in the other language. To translate a single message, quote it and send translate. | `!translate-all-on es en`. Each message gets a quoted translation under it. `!translate fr` on one message. |
| 4 | Language Threads | 0:40–0:58 | Or give each language its own space with Language Threads. Someone who would rather read Spanish sends translate me thread, es. Sigstack opens a Spanish side group. Posts from the main group arrive there in Spanish. Replies go back translated. It supports 32 languages. | `!translate-me-thread es`. A side group opens beside the main one. A message crosses over in Spanish and a reply comes back in English. |
| 5 | Voice transcription | 0:58–1:09 | When someone sends a voice message, Sigstack can post the text under it. Send transcribe on for every message, or quote one and send transcribe. | A voice note plays and a "Transcript" reply appears. `!transcribe-on` and `!transcribe`. |
| 6 | Privacy | 1:09–1:32 | Sigstack runs inside a trusted execution environment: sealed hardware the cloud host cannot read. Messages are decrypted only inside it. Translation and transcription also run on sealed hardware. Voice notes are stripped of Signal metadata before they leave. To check this yourself, send verify. Sigstack replies with a hardware attestation of the code it runs. | A sealed box around the bot. Messages unlock only inside it. A voice note drops its metadata tag. `!verify hello` and an attestation reply. |
| 7 | Get started | 1:32–1:50 | To get started, subscribe at sigstack dot x y z. Send link and your code to Sigstack in a direct message. Invite Sigstack to your group, then send enable sigstack there. Everyone in the group can now use all three products. | Four steps check off in order: Subscribe at sigstack.xyz, `!link <code>`, Invite, `!enable-sigstack`. |
| 8 | Close | 1:50–2:00 | Send the help command to see every menu. Avoid getting lost in translation and keep your privacy. Get started at sigstack dot x y z. | `!help`, then the logo, "Avoid getting lost in translation and keep your privacy" and sigstack.xyz. |

## Voiceover only (for Descript)

Are you part of a Signal group where more than one language is spoken? Or where people share voice messages that not everyone can listen to? Sigstack is a translation bot for your group chat that helps everyone follow along and keeps your messages private.

It auto-translates your chat, gives each language its own thread, and turns voice messages into text. All from one bot.

In-chat translation keeps everyone in one chat. Send translate all on with two languages. Sigstack replies to each message in real time with a translation in the other language. To translate a single message, quote it and send translate.

Or give each language its own space with Language Threads. Someone who would rather read Spanish sends translate me thread, es. Sigstack opens a Spanish side group. Posts from the main group arrive there in Spanish. Replies go back translated. It supports 32 languages.

When someone sends a voice message, Sigstack can post the text under it. Send transcribe on for every message, or quote one and send transcribe.

Sigstack runs inside a trusted execution environment: sealed hardware the cloud host cannot read. Messages are decrypted only inside it. Translation and transcription also run on sealed hardware. Voice notes are stripped of Signal metadata before they leave. To check this yourself, send verify. Sigstack replies with a hardware attestation of the code it runs.

To get started, subscribe at sigstack dot x y z. Send link and your code to Sigstack in a direct message. Invite Sigstack to your group, then send enable sigstack there. Everyone in the group can now use all three products.

Send the help command to see every menu. Avoid getting lost in translation and keep your privacy. Get started at sigstack dot x y z.

## Search wording

Translation and transcription bots for Telegram describe themselves with a small set of phrases: a bot that "translates messages in groups", "auto-translate", "multilingual group chat", "real-time translation", "voice message transcription" and "voice to text", usually with a language count. The script now says "translation bot", "group chat", "auto-translates", "in real time", "voice messages" and "32 languages" out loud, so auto-captions and transcripts pick them up.

Most of those bots send messages to an outside translation service. Sigstack's sealed hardware is the difference, so the privacy line belongs in the title and the first lines of any description.

Suggested title:

> Sigstack: auto-translate your Signal group chat and turn voice messages into text

Suggested description:

> Sigstack is a private translation bot for Signal group chats. Add it to a multilingual group and it translates messages in real time, gives each language its own thread, and turns voice messages into text. It supports 32 languages.
>
> Sigstack runs on sealed hardware (a trusted execution environment), so the cloud host cannot read your messages. Send !verify in your group to check the attestation yourself.
>
> Get started at sigstack.xyz
>
> 0:00 Multilingual Signal groups
> 0:25 In-chat translation
> 0:40 Language Threads
> 0:58 Voice message transcription
> 1:09 Privacy and !verify
> 1:32 Get started

Suggested tags: Signal translation bot, Signal group chat translation, auto translate group chat, multilingual group chat, voice message transcription, voice to text, private translation bot, Signal bot.
