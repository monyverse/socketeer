#!/usr/bin/env bash

# Seed a few real orders and trades into Orbitex so the UI shows data from the API
# Requirements:
# - Backend running at http://127.0.0.1:3333
# - Two valid user JWTs with trading permission (USER1_TOKEN, USER2_TOKEN)
# - Users should have sufficient balances for the chosen MARKET

set -euo pipefail

API_BASE="${API_BASE:-http://127.0.0.1:3333}"
MARKET="${MARKET:-btcusdt}"
VOLUME="${VOLUME:-0.05}"
PRICE="${PRICE:-42000}"

if [[ -z "${USER1_TOKEN:-}" || -z "${USER2_TOKEN:-}" ]]; then
  echo "ERROR: Please export USER1_TOKEN and USER2_TOKEN with valid bearer tokens." >&2
  echo "Example: export USER1_TOKEN=eyJ...; export USER2_TOKEN=eyJ..." >&2
  exit 1
fi

echo "Seeding trades on market: $MARKET (API: $API_BASE)"

post_order() {
  local TOKEN="$1"
  local SIDE="$2"
  local ORD_TYPE="$3"
  local PRICE_ARG="$4"
  local VOL="$5"
  curl -sS -X POST "$API_BASE/api/api_v2/market/orders" \
    -H "Content-Type: application/json" \
    -H "Authorization: Bearer $TOKEN" \
    -d "{\"market\":\"$MARKET\",\"side\":\"$SIDE\",\"ord_type\":\"$ORD_TYPE\"$PRICE_ARG,\"volume\":\"$VOL\"}"
}

echo "Placing SELL (ask) limit order @ $PRICE ..."
post_order "$USER2_TOKEN" "sell" "limit" ",\"price\":\"$PRICE\"" "$VOLUME" | jq . || true

sleep 1

echo "Placing BUY (bid) limit order @ $PRICE ... (should match the sell)"
post_order "$USER1_TOKEN" "buy" "limit" ",\"price\":\"$PRICE\"" "$VOLUME" | jq . || true

sleep 1

echo "Placing a few standing book orders to show depth..."
for p in $(seq 1 3); do
  # asks above price
  A_PRICE=$((PRICE + p * 50))
  post_order "$USER2_TOKEN" "sell" "limit" ",\"price\":\"$A_PRICE\"" "$VOLUME" > /dev/null || true
  # bids below price
  B_PRICE=$((PRICE - p * 50))
  post_order "$USER1_TOKEN" "buy" "limit" ",\"price\":\"$B_PRICE\"" "$VOLUME" > /dev/null || true
done

echo "Done. Verify via:"
echo "  curl -s \"$API_BASE/api/api_v2/public/markets/$MARKET/trades?limit=10\" | jq ."
echo "  curl -s \"$API_BASE/api/api_v2/public/markets/$MARKET/depth?limit=10\" | jq ."


