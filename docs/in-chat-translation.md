# In-chat (group) translation

Status: **MVP implemented** on the unified Sigstack (hub menus, in-chat, Language Threads, and voice).

One **bilingual** Signal group (e.g. English + Spanish). The bot detects which side of the pair a message is on and quote-replies with the other language in the **same** main thread.

Distinct from [Language Threads](language-threads.md) (multilingual main + N sidecars) and [Bilingual Threads](bilingual-threads.md) (two assigned langs, one sidecar, both-way translate). In-chat stays in one Signal group; the thread products create sidecar groups. **In-chat auto, Language Threads, and Bilingual Threads are mutually exclusive** — enabling one while another is active refuses with a switch path (`!enable-in-chat` / `!enable-threads`).

## Setup

Menus: `!help` → `!translation-in-chat` (or legacy `!in-chat` / `!translation` redirect). Feature guide: `!help-in-chat`.

**Language catalog:** In-chat **auto** (`!translate-all-on`, `!translate-me-on`) accepts only codes from `!list-langs-in-chat` (30 languages the bot can detect locally). Quote-reply `!translate <lang>` accepts any `!list-langs` code, including Basque and Swahili. Attempting auto-translate with a non-detectable code is rejected with guidance to use Language Threads or manual `!translate`.

### Group-wide

```text
!translate-all-on es en
```

- Stores a bilingual pair for this group (`lang_a` ↔ `lang_b`)
- Order does not matter for detection (either side maps to the other)
- Aliases: `!translate-on`, `!translation-on`, `!translation-all-on`

Stop group-wide only:

```text
!translate-all-off
```

### Personal (per subscriber)

```text
!translate-me-on es en
```

- Auto-translates **that user’s** messages only (quote-reply in the same chat)
- Only while group-wide is off; refused if `!translate-all-on` is already active
- Other members’ messages are unchanged unless group-wide is on

Stop personal:

```text
!translate-me-off
```

Clear **all** in-chat auto (group-wide + every personal), and apply a pending Language Threads or Bilingual Threads subscribe if one was refused earlier:

```text
!enable-threads
```

## Behavior

| Mode | How | Effect |
|------|-----|--------|
| **Group auto** | `!translate-all-on` active | Every non-command group text: detect → if in pair → NEAR translate → quote-reply `{flag} {translation}`. Used for **every** author while group-wide is on. |
| **Personal auto** | `!translate-me-on` for author | Same as group auto, but only for that author’s messages, and **only while group-wide is off**. `!translate-me-on` is refused until `!translate-all-off`. A leftover personal pair applies again after group-wide is turned off. |
| **Manual** | Reply with `!translate <lang>` | Translate only that quoted message (always allowed; any `!list-langs` code) |

Not dual-post: the original stays as the human message; the bot only quote-replies the translation.

Skip when language is undetected or not in the pair. Rate-limited per group (`TRANSLATE_ALL__MAX_MESSAGES_PER_MINUTE`).

Short messages are where local detection fails: "That was in french" (English) and "No sé si se pueden hacer" (Spanish) both read as a third language at the same low confidence. So a message is skipped locally only when open detection is **confident** it is outside the pair. When the text fits the pair only through the pair-restricted detector but open detection's best guess is another language, the bot asks NEAR AI for the language (one short extra call with `reasoning_effort: "none"`, so a reasoning model such as DeepSeek V4 Flash answers instead of spending its token budget thinking; capped at 5 s with no retry) and skips if the answer is outside the pair. If that check fails or is slow, it falls back to the local pair result. Skips are logged at `info`.

Text messages in one group are handled one at a time in arrival order, so replies keep the order of the messages (different groups run in parallel). Voice notes (they wait on Whisper) and `!` commands (so `!translate-all-off` works during a NEAR slowdown) skip that queue. A queued message slower than 15 s keeps running while the next one starts, and a crash while handling one message does not affect the others. A redelivered message (same sender and timestamp) is answered once.

Voice notes: after STT this bot quote-replies `📝 Transcript:` then fans out spoken text in-process (one number does not receive its own posts). With `!translate-all-on` (or personal auto for the speaker), intercept uses the **original speaker**. The `📝 Transcript:` label is stripped before detect/translate (same as manual quote `!translate`). Bot translation replies are not re-translated.

## Persistence

`!translate-all-on` and `!translate-me-on` are stored in encrypted group prefs on the translation CVM (`group-prefs-translation` → `/data/group_prefs.enc`), not in TEE RAM. An **in-place** Phala upgrade keeps that volume: users do **not** re-enable after a routine image bump. A new CVM, volume wipe, or prefs decrypt failure starts empty. Same file also holds Language Threads bridges. Canonical ops: [one-cvm-architecture.md — CVM storage](one-cvm-architecture.md#cvm-storage-keep-intact).

## Key code

| Area | Path |
|------|------|
| Auto on/off + intercept | [`crates/signal-bot/src/commands/translate_all.rs`](../crates/signal-bot/src/commands/translate_all.rs) |
| Quote `!translate` | [`crates/signal-bot/src/commands/translate.rs`](../crates/signal-bot/src/commands/translate.rs) |
| Detect / format helpers | [`crates/signal-bot/src/commands/translate_service.rs`](../crates/signal-bot/src/commands/translate_service.rs) |
| Prefs (`GroupTranslateMode`, `translate_members`) | [`crates/signal-bot/src/group_preferences_store.rs`](../crates/signal-bot/src/group_preferences_store.rs) |
| Menus | [`crates/signal-bot/src/commands/menu_locale.rs`](../crates/signal-bot/src/commands/menu_locale.rs) (`!translation-in-chat`) |
