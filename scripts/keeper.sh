#!/usr/bin/env bash
# Keeper bot: polls ledger sequence and calls execute_batch when interval is reached.
# Usage: ./scripts/keeper.sh
set -euo pipefail

CONTRACT_ID=${CONTRACT_ID:?Set CONTRACT_ID env var}
KEEPER_KEY=${KEEPER_KEY:?Set KEEPER_KEY env var (secret key)}
DEX_CONTRACT=${DEX_CONTRACT:?Set DEX_CONTRACT env var}
ASSET_OUT=${ASSET_OUT:?Set ASSET_OUT env var}
NETWORK=${NETWORK:-testnet}
POLL_SECONDS=${POLL_SECONDS:-30}

echo "▶ Keeper started for contract $CONTRACT_ID on $NETWORK"

while true; do
  NEXT=$(soroban contract invoke \
    --id "$CONTRACT_ID" \
    --network "$NETWORK" \
    --source "$KEEPER_KEY" \
    -- next_batch_at 2>/dev/null || echo 0)

  NOW=$(soroban network status --network "$NETWORK" 2>/dev/null \
    | grep -oP '(?<=sequence: )\d+' || echo 0)

  echo "  ledger now=$NOW  next_batch=$NEXT"

  if [ "$NOW" -ge "$NEXT" ]; then
    echo "▶ Executing batch..."
    soroban contract invoke \
      --id "$CONTRACT_ID" \
      --network "$NETWORK" \
      --source "$KEEPER_KEY" \
      -- execute_batch \
      --dex_contract "$DEX_CONTRACT" \
      --asset_out "$ASSET_OUT"
    echo "✅ Batch executed at ledger $NOW"
  fi

  sleep "$POLL_SECONDS"
done
