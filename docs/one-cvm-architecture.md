# One CVM, one Signal number

Prod runs hub, translation, and voice on **one** Phala CVM as **one** Signal member (the surviving translation number, phone B). Users add **one** bot to a group. STT is remote **NEAR AI Whisper Large V3**; after a transcript, in-chat and Language Threads fan out **in-process** (Signal does not echo this bot’s own posts).

See also: the architecture learning [CPU TEE Whisper does not scale](solutions/architecture-patterns/2026-08-13-cpu-tee-whisper-does-not-scale.md).

## Bot

| Bot | Phone | Duty |
|-----|-------|------|
| **Sigstack** | Registered number on this CVM | Hub menus (`!help`, `!info`, `!privacy`), Language Threads, Bilingual Threads, in-chat translation, voice (`!transcription` menu, `!transcribe*`), `!verify` (one reply) |

Voice crate [`crates/signal-bot-voice`](../crates/signal-bot-voice); pairing / `PEER_PHONE` / a second Signal number do not exist.

## Diagram

```mermaid
flowchart LR
  Users[Signal_group] --> sigApi[signal-api_phone_B]
  sigApi --> bot[signal-bot]
  bot -->|"audio bytes only"| NearWhisper[NEAR_AI_Whisper_large_v3]
  NearWhisper -->|text| bot
  bot -->|"text"| NearChat[NEAR_AI_chat]
```

## Rules

- **One phone number**, one bot in the group. Auto-accepts invites (`AcceptAll`).
- No local Whisper sidecar. Voice audio is decrypted in this TEE, stripped of Signal metadata, and sent to **NEAR AI Whisper Large V3** (GPU TEE). Translation text uses the same vendor.
- Per-message `tokio::spawn` so an STT wait cannot stall other handlers in the same process.
- After STT, fan out spoken text in-process so in-chat auto, Language Threads, and Bilingual Threads still see transcripts.
- Same `signal-bot` image (Whisper + NEAR required).
- Do not reintroduce `whisper-api` or put Whisper on a larger CPU TEE as the scale path.

## Local stack

```bash
cp docker/.env.example docker/.env
# Set SIGNAL_PHONE; NEAR_AI_API_KEY (chat + Whisper STT)

docker compose -f docker/compose.yaml --env-file docker/.env up -d
```

Register the number against this stack’s `signal-api` (or the registration proxy on host port `8081`; local compose only, see [Registration proxy on demand](#registration-proxy-on-demand) for prod).

## Phala (prod)

| Compose | CVM | Contents |
|---------|-----|----------|
| [`docker/phala.yaml`](../docker/phala.yaml) | 4 GB (`tdx.medium`) | `signal-api` + `signal-bot` + commerce `:8082`. **No Whisper sidecar, no registration proxy.** Day-to-day prod. |
| [`docker/phala-register.yaml`](../docker/phala-register.yaml) | same CVM | `phala.yaml` + registration proxy `:8081`. Ops jobs only; switch back when done. |

Live CVM: `sigstack-translation` **`02d70145-fac1-4831-8fe8-1abd9450e7ef`** (app `30c8c7f650c9e8a96d83ef0bdfd951e68b97a61e`, gateway `dstack-pha1-prod9.phala.network`) in the Phala workspace `bread`. It replaced CVM `0e82fa77-8b15-4dbd-89c4-9045ab911353` in the old `bread-coop` workspace, because Phala cannot move a CVM between workspaces; the bot's Signal identity is a phone-numberless account linked as a secondary device (see [Link a phone-numberless account](#link-a-phone-numberless-account)). The former transcription CVM `eba19afc-0c26-4409-b026-f757928d2ef8` was deleted (idle Whisper bill). The retired second number is not re-registered; groups that still list it can remove that contact.

Upgrade **in place** only:

```bash
phala deploy --cvm-id 02d70145-fac1-4831-8fe8-1abd9450e7ef \
  -c docker/phala.yaml -e docker/.phala.env \
  --image dstack-0.5.15 --no-public-logs --wait
```

Always pass both flags (`scripts/deploy_phala.sh` does):

- `--image dstack-0.5.15`: without it `phala deploy` picks the newest release. Never use a `dstack-dev-*` image in prod: dev images run sshd, which means root inside the TEE, so anyone holding an authorized key can read plaintext. Prod moved off `dstack-dev-0.5.15` on 2026-12-10.
- `--no-public-logs`: `phala deploy` defaults to public logs, and the bot currently logs Signal group names and ids. Private logs are hidden from the owner's `phala logs` too, so debugging needs a temporary redeploy with logs on.

### Registration proxy on demand

Prod does not run the registration proxy. Its admin API (register, verify, profile, username) would otherwise sit on the public Phala gateway all the time. For an ops job (register or re-link phone B, set the Signal profile or username):

1. Upgrade in place to the maintenance compose: `COMPOSE=docker/phala-register.yaml ./scripts/deploy_phala.sh` (same `--image` / `--no-public-logs` flags as above). Its proxy image digest is pinned in that file.
2. Do the job against `https://<app-id>-8081.<gateway>/` (same API as local `:8081`). Registration: `scripts/register_phala_phone.sh`.
3. Upgrade in place back to `docker/phala.yaml`. `deploy_phala.sh` then checks that `:8081` no longer answers and fails if it does.

Both files deploy to the same CVM and declare the same volumes, so the Signal identity, prefs and entitlements survive the switch. Keep every non-proxy service in the two files identical.

**Proxy registry.** The proxy encrypts `registry.enc` with dstack `GetKey`, which does not depend on the compose, so the registry survives switches. Images before the GetKey fix used a key built from the compose hash, so a registry written by them is empty after any compose change. Profile and username jobs need a `Verified` record for the number. If it is missing, re-create it from the already-registered Signal account, without re-registering:

```bash
curl -sS -X POST "https://<app-id>-8081.<gateway>/v1/accounts/<phone>/adopt" \
  -H 'Content-Type: application/json' -d '{"ownership_secret":"<secret>"}'
```

Check with `GET /v1/accounts`.

[`scripts/deploy_phala.sh`](../scripts/deploy_phala.sh) defaults to that `--cvm-id`. Do not `phala deploy -n` against the live CVM.

Commerce (`signal-commerce` `:8082`) shares `group-prefs-translation` with the bot. Its image digest is pinned in `docker/phala.yaml`. Before the first commerce-bearing upgrade, set Stripe test secrets, Price IDs, and prod `SITE_*` in `docker/.phala.env`. Keep `ENTITLEMENTS_ENFORCE=false` until the commerce E2E checklist is green; then set `true` and redeploy in place. Public checkout base for Pages: `https://30c8c7f650c9e8a96d83ef0bdfd951e68b97a61e-8082.dstack-pha1-prod9.phala.network` (confirm after deploy if the app id changes).

### Link a phone-numberless account

Signal sells accounts with no phone number. Such an account has an Account ID (ACI) and a Recovery Key instead. signal-cli-rest-api 0.102 can link to one as a secondary device by QR code, with the Android app staying the primary device. The bot lists the account by its ACI and polls it like a numbered one.

**Image requirement:** the link endpoint and ACI account listing need the bot and proxy images built from the commit that added them. Pin those digests in `docker/phala.yaml` and `docker/phala-register.yaml` before following these steps; older images return 404 for the link endpoint and ignore the numberless account.

1. Set a long random `LINK_TOKEN` in `docker/.phala.env` and deploy the registration compose (see [Registration proxy on demand](#registration-proxy-on-demand)). The link endpoint is off when the token is empty.
2. Fetch the QR code and open it:
   ```bash
   curl -sSf -H "Authorization: Bearer $LINK_TOKEN" \
     "https://<app-id>-8081.<gateway>/v1/link/qrcode?device_name=sigstack-bot" -o link.png
   ```
3. The account holder scans it from Signal → Settings → Linked devices within about a minute. Fetch a new code if it expires.
4. Set `SIGNAL_PHONE` to the Account ID shown in the app, as a lowercase UUID with dashes (8-4-4-4-12 characters). Leave it empty only on a fresh CVM where this is the only Signal account: with it empty, the bot accepts group invites for the first account signal-cli lists and polls every listed account.
5. Clear `LINK_TOKEN`, switch back to `docker/phala.yaml`, and confirm the bot replies to a DM and to a group message.

Trade-offs while the app stays primary:

- **The primary phone sees every message the bot sees,** in plaintext and outside the TEE.
- **The phone must stay active.** Signal unlinks a linked device after about 30 days without activity, and losing the phone loses the account. Keep the Account ID and Recovery Key in the team password manager.
- **The proxy cannot manage it.** Its adopt, profile and username routes take only E.164 numbers. Set the profile and username in the app.
- **Only the primary sets the username.** The bot's startup username claim may fail on a linked device; that is logged and not fatal. Set the username in the app, and take the site token from the app's username link (the part after `#eu/`).

Moving the account into signal-cli as the primary device, with the Recovery Key, removes these trade-offs. It is tracked in the [GitHub work index](../.agents/docs/github-work-index.md).

### Signal username → site Message button

After deploy (or re-register), read CVM logs for `Signal username ready` / `username_token` (or DM `!bot-username`), set GitHub Actions variable `PUBLIC_SIGNAL_USERNAME_TOKEN`, and redeploy Pages so alpha / checkout **Message Sigstack** works. Discriminator and token can change after re-register; routine in-place upgrades that keep `signal-config-translation` usually keep the username. Full checklist: [`.agents/docs/DEVELOPMENT.md` — Signal username → site Message button](../.agents/docs/DEVELOPMENT.md#signal-username-site-message-button).

### CVM storage (keep intact)

The suite stays cohesive only if the live CVM keeps disk state. **TEE RAM is wiped** on every restart or upgrade; that is expected. User prefs and Signal identity are **not** in RAM — they live on named Docker volumes that Phala reattaches on an in-place upgrade.

| Volume | Compose | What it holds | If wiped |
|--------|---------|---------------|----------|
| `signal-config-translation` | `signal-api` (phone B) | Bot **registered Signal phone** | Bot disappears from Signal until ops re-register |
| `group-prefs-translation` | `signal-bot` → `/data/group_prefs.enc` and `/data/entitlements.enc` | Encrypted feature prefs (`!translate-me-on`, `!translate-all-on`, Language Threads, menu language) **and** encrypted entitlements (paid/alpha plans, pending link tokens) | Users must re-enable features; paid/alpha access is lost until Stripe backfill / re-link |
| `registry-data` | registration proxy | Ops registration helper state | Re-register via proxy; does not by itself drop Signal CLI |

Do **not** rename `signal-config-translation` / `group-prefs-translation` / `registry-data`. Do not migrate `group-prefs-transcription` (`!transcribe-on` default off is the product). Unused transcription volumes from the old two-phone compose may remain on disk; they are not attached. Do **not** add a separate entitlements volume — both encrypted files share `group-prefs-translation` → `/data`.

**Upgrade the live CVM in place** (`phala deploy --cvm-id 02d70145-fac1-4831-8fe8-1abd9450e7ef` or the dashboard compose update). Do **not** create a replacement CVM or `down -v` for a routine image bump. First bring-up of a **new** CVM is the exception (empty volumes; register the phone there).

| Event | Volumes | Users re-enable prefs? | Re-register phone? |
|-------|---------|------------------------|---------------------|
| In-place CVM upgrade (`--cvm-id`) | Kept (Phala reattaches) | No | No |
| Container / CVM restart, same compose | Kept | No | No |
| New CVM / `phala cvms delete` / volume rename | Empty | Yes | Yes |
| Prefs decrypt fail (key mismatch) | File present, unreadable | Yes (bot starts empty) | No (Signal volume is separate) |

Prefs are encrypted with a key from dstack `GetKey` (path `signal-bot/group-preferences`). dstack derives it from this app's KMS root key, so only code in this app's TEE can get it, and it does not change with restarts or compose/image upgrades. Entitlements use the same pattern at path `signal-bot/entitlements` (`/data/entitlements.enc`); the bot and commerce derive the same key.

Older images used the dstack `DeriveKey` call, which does not exist on dstack 0.5, so they fell back to an **AppInfo key** built from the public app id (earlier still, mixed with the compose hash). The current code still decrypts those files. On the first load it keeps the old file as `<file>.appinfo-bak` and re-encrypts with the GetKey key. Blobs from the old `compose_hash` mix decrypt when the current compose hash matches or `GROUP_PREFERENCES_LEGACY_COMPOSE_HASH` / `ENTITLEMENTS_LEGACY_COMPOSE_HASH` names it.

Writes only ever use the GetKey key. If GetKey is unavailable, saves fail (`not saving … without the TEE key`, logged as an error) rather than fall back to the public AppInfo key, and the next save asks GetKey again.

If a file exists but no key decrypts it, saves to it are blocked, so the data on disk is never replaced by an empty store:
- While GetKey does not answer (the guest agent can be slow after a reboot), boot retries for a few seconds. A file that does not decrypt even with the GetKey key fails at once, without stalling startup.
- After boot, prefs retry the load every minute and unblock when it succeeds; the file on disk wins over anything changed while blocked. Entitlements unblock at their next periodic reload.
- The registration proxy exits instead of serving a registry it cannot save; Docker restarts it.

**Rolling back** to an image older than the GetKey fix needs `<file>.appinfo-bak` copied over the main file first; that image cannot read GetKey-encrypted files. The backup is rewritten on every migration (so it holds the newest pre-GetKey data) and deleted automatically 30 days after it was written, once the main file loads with the GetKey key. It is encrypted with the old public-derived key, like the files it replaces.

After upgrade, logs should show `Loaded group preferences for N groups` and `Loaded N entitlement records`, not `starting fresh` or `blocked`. Confirm Signal accounts still listed on `signal-api`.

#### Entitlement plan composition

Access is **all-access per enabled Signal group** (Language Threads + In-chat + Transcription for every member in that group). Catalog:

| SKU | Source | Group cap |
|-----|--------|-----------|
| `bundle-all-alpha` | Alpha code | Unlimited |
| `all-access-3` | Stripe | 3 groups |
| `all-access-10` | Stripe | 10 groups |

While active/past_due and unexpired, alpha and paid packs grant the same feature set. A **paid** (`stripe`) entitlement that overlaps a feature **replaces** alpha for that feature only; non-overlapping alpha coverage remains. Subscribers enable groups with `!enable-sigstack` (paid packs enforce `max_groups`). Feature prefs (`group_prefs.enc`) stay separate from access records (`entitlements.enc`). Stripe Price IDs: [`docs/commerce/stripe-catalog.md`](commerce/stripe-catalog.md).

Do not change volume names in [`docker/phala.yaml`](../docker/phala.yaml) without a deliberate migration.

## Products on this CVM

| Product | Process | Doc |
|---------|---------|-----|
| Voice transcription | Same `signal-bot` | [voice-transcription.md](voice-transcription.md) |
| In-chat (group) translation | Same `signal-bot` | [in-chat-translation.md](in-chat-translation.md) |
| Language Threads | Same `signal-bot` | [language-threads.md](language-threads.md) |
| Bilingual Threads | Same `signal-bot` | [bilingual-threads.md](bilingual-threads.md) |

### Interoperability

- **Voice** quote-replies `📝 Transcript:` then fans out spoken text to in-chat / Language Threads / Bilingual Threads as the **original speaker** (not the bot).
- **In-chat** translates inside one group thread (quote-reply). Bot translation replies are not re-translated.
- **Language Threads** bridges a multilingual main to N monolingual sidecars (`!translate-me-thread <lang>`).
- **Bilingual Threads** assigns a language to main and to one sidecar and translates both ways (`!translate-me-thread es en`). Mutually exclusive with Language Threads and in-chat auto.

## Why one process (not two phones)

Two **processes** used to keep translation off the STT wait, with two Signal numbers so the translation bot could *see* transcripts as another member’s posts. One number does not receive its own group sends, so transcripts must fan out in-process. Per-message `tokio::spawn` replaces the second process for latency isolation. Do not re-home Whisper in this CVM.
