#!/bin/bash
# Deploy the one-CVM product suite (one Signal number, no local Whisper).
#
# Live upgrades MUST use --cvm-id so volumes stay (registered phone + group prefs):
#   CVM_ID=02d70145-fac1-4831-8fe8-1abd9450e7ef ./scripts/deploy_phala.sh
#
# Do NOT `phala deploy -n` against the live CVM — that can create a
# replacement with empty volumes (lost Signal session + user prefs).
# See docs/one-cvm-architecture.md#cvm-storage-keep-intact
#
# First create (empty volumes) only when no CVM exists:
#   FIRST_CREATE=1 ./scripts/deploy_phala.sh
#
# Requires: phala CLI logged in; filled docker/.phala.env (never commit).
# Images must already be pushed (linux/amd64).
set -euo pipefail

if ! command -v phala &> /dev/null; then
  echo "Error: phala CLI not found. Install with: npm install -g phala"
  exit 1
fi

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
COMPOSE="${COMPOSE:-$ROOT/docker/phala.yaml}"
ENV_FILE="${ENV_FILE:-$ROOT/docker/.phala.env}"
NAME="${NAME:-sigstack-translation}"
INSTANCE_TYPE="${INSTANCE_TYPE:-tdx.medium}"
DISK_SIZE="${DISK_SIZE:-40G}"
# Surviving prod CVM.
CVM_ID="${CVM_ID:-02d70145-fac1-4831-8fe8-1abd9450e7ef}"
FIRST_CREATE="${FIRST_CREATE:-0}"
# Pin the PRODUCTION OS image. `phala deploy` without --image picks the newest
# release, and dev images (dstack-dev-*) run sshd, which gives root inside the TEE.
OS_IMAGE="${OS_IMAGE:-dstack-0.5.15}"
# `phala deploy` defaults to public logs. Keep them private until the bot stops
# logging group names/ids. Set PUBLIC_LOGS=1 to publish them. Private logs are
# also hidden from the owner's `phala logs`.
if [[ "${PUBLIC_LOGS:-0}" == "1" ]]; then LOGS_FLAG="--public-logs"; else LOGS_FLAG="--no-public-logs"; fi

if [[ "$OS_IMAGE" == dstack-dev-* ]]; then
  echo "Error: OS_IMAGE=$OS_IMAGE is a dev image (SSH into the TEE). Use a production dstack-* image."
  exit 1
fi

if [[ ! -f "$COMPOSE" ]]; then
  echo "Error: missing $COMPOSE"
  exit 1
fi
if [[ ! -f "$ENV_FILE" ]]; then
  echo "Error: missing $ENV_FILE (copy docker/.phala.env.example)"
  exit 1
fi

if [[ "$FIRST_CREATE" == "1" ]]; then
  echo "First-create $NAME ($INSTANCE_TYPE, disk $DISK_SIZE) — empty volumes; register phone after."
  phala deploy \
    -n "$NAME" \
    -c "$COMPOSE" \
    -e "$ENV_FILE" \
    -t "$INSTANCE_TYPE" \
    --disk-size "$DISK_SIZE" \
    --image "$OS_IMAGE" \
    "$LOGS_FLAG" \
    --wait
else
  echo "In-place upgrade of CVM $CVM_ID ($COMPOSE, $OS_IMAGE, $LOGS_FLAG)..."
  phala deploy \
    --cvm-id "$CVM_ID" \
    -c "$COMPOSE" \
    -e "$ENV_FILE" \
    --image "$OS_IMAGE" \
    "$LOGS_FLAG" \
    --wait
fi

# Removing the proxy service from the compose only stops its container if the
# upgrade removes orphans. Fail loudly if its admin API still answers.
if [[ "$FIRST_CREATE" != "1" ]] && ! grep -q 'signal-registration-proxy' "$COMPOSE"; then
  APP_ID="${APP_ID:-30c8c7f650c9e8a96d83ef0bdfd951e68b97a61e}"
  GATEWAY="${GATEWAY:-dstack-pha1-prod9.phala.network}"
  PROXY_URL="https://${APP_ID}-8081.${GATEWAY}/health"
  echo "Checking that the registration proxy is gone ($PROXY_URL)..."
  closed=0
  for _ in 1 2 3 4 5 6; do
    if ! curl -sf --max-time 10 -o /dev/null "$PROXY_URL"; then closed=1; break; fi
    sleep 10
  done
  if [[ "$closed" != "1" ]]; then
    echo "Error: the registration proxy still answers on :8081 after deploying $COMPOSE."
    echo "Its admin API is public. Stop it now (the upgrade did not remove the orphaned container)."
    exit 1
  fi
  echo "OK: :8081 does not answer."
fi

echo ""
echo "Done. Check status with: phala cvms list"
echo "The registered number stays on this CVM. Registration proxy :8081 only with"
echo "  COMPOSE=docker/phala-register.yaml (switch back when the job is done)."
echo ""
echo "Site Message button: after first register / username ensure (or re-register),"
echo "  phala logs --cvm-id $CVM_ID"
echo "Find 'Signal username ready' username_link, set GH Actions var"
echo "PUBLIC_SIGNAL_USERNAME_LINK, redeploy Pages."
echo "See .agents/docs/DEVELOPMENT.md#signal-username-site-message-button"
