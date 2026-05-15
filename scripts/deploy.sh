#!/usr/bin/env bash
# Usage: ./scripts/deploy.sh <ADMIN_ADDR> <USDC_ADDR>
set -euo pipefail

ADMIN=${1:?Usage: deploy.sh <ADMIN_ADDR> <USDC_ADDR>}
USDC=${2:?Usage: deploy.sh <ADMIN_ADDR> <USDC_ADDR>}
NETWORK=${NETWORK:-testnet}
WASM=target/wasm32-unknown-unknown/release/stellar_vortex.wasm

echo "▶ Building..."
cargo build --release --target wasm32-unknown-unknown

echo "▶ Deploying to $NETWORK..."
CONTRACT_ID=$(soroban contract deploy \
  --wasm "$WASM" \
  --network "$NETWORK" \
  --source "$ADMIN")

echo "▶ Contract ID: $CONTRACT_ID"

echo "▶ Initializing..."
soroban contract invoke \
  --id "$CONTRACT_ID" \
  --network "$NETWORK" \
  --source "$ADMIN" \
  -- initialize \
  --admin "$ADMIN" \
  --token "$USDC"

echo "✅ Done. CONTRACT_ID=$CONTRACT_ID"
echo "$CONTRACT_ID" > .soroban/contract_id.txt
