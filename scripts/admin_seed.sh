#!/usr/bin/env bash

set -euo pipefail

# Simple seeder for local Orbitex Admin API using the code-mounted endpoints
# Backend:   http://localhost:3333
# Auth:      Bearer token from admin dashboard login (localStorage admin_token)

API_BASE_URL="${API_BASE_URL:-http://localhost:3333}"
ADMIN_TOKEN="${ADMIN_TOKEN:-}"

if [[ -z "${ADMIN_TOKEN}" ]]; then
  echo "ERROR: ADMIN_TOKEN not set. Export ADMIN_TOKEN=<bearer token> from your admin login (localStorage admin_token)." >&2
  exit 1
fi

auth_header=( -H "Authorization: Bearer ${ADMIN_TOKEN}" -H "Content-Type: application/json" )

echo "Seeding Blockchains..."
curl -sS -X POST "${API_BASE_URL}/api/api_v2/admin/blockchains/new" \
  "${auth_header[@]}" \
  -d '{
    "key": "btc-mainnet",
    "name": "Bitcoin Mainnet",
    "client": "bitcoin",
    "height": 100,
    "explorer_transaction": "https://www.blockchain.com/btc/tx/#{txid}",
    "explorer_address": "https://www.blockchain.com/btc/address/#{address}",
    "status": "active",
    "min_confirmations": 1
  }' | jq -r '.id // .errors? // .error? // .message?'

echo "Seeding Currencies..."
# USD (fiat)
curl -sS -X POST "${API_BASE_URL}/api/api_v2/admin/currencies/new" \
  "${auth_header[@]}" \
  -d '{
    "code":"usd",
    "name":"US Dollar",
    "type":"fiat",
    "precision": 2,
    "visible": true,
    "deposit_enabled": true,
    "withdrawal_enabled": true
  }' | jq -r '.code // .errors? // .error? // .message?'

# BTC (coin)
curl -sS -X POST "${API_BASE_URL}/api/api_v2/admin/currencies/new" \
  "${auth_header[@]}" \
  -d '{
    "code":"btc",
    "name":"Bitcoin",
    "type":"coin",
    "precision": 8,
    "base_factor": 100000000,
    "visible": true,
    "deposit_enabled": true,
    "withdrawal_enabled": true,
    "blockchain_key": "btc-mainnet"
  }' | jq -r '.code // .errors? // .error? // .message?'

echo "Seeding Markets..."
curl -sS -X POST "${API_BASE_URL}/api/api_v2/admin/markets/new" \
  "${auth_header[@]}" \
  -d '{
    "base_currency": "btc",
    "quote_currency": "usd",
    "min_price": 10,
    "min_amount": 0.0001,
    "amount_precision": 8,
    "price_precision": 2,
    "state": "enabled"
  }' | jq -r '.id // .errors? // .error? // .message?'

echo "Seeding Wallets..."
# Deposit wallet
curl -sS -X POST "${API_BASE_URL}/api/api_v2/admin/wallets/new" \
  "${auth_header[@]}" \
  -d '{
    "blockchain_key": "btc-mainnet",
    "name": "BTC Deposit Wallet",
    "kind": "deposit",
    "gateway": "bitcoin",
    "currencies": ["btc"],
    "status": "active"
  }' | jq -r '.id // .errors? // .error? // .message?'

# Hot wallet
curl -sS -X POST "${API_BASE_URL}/api/api_v2/admin/wallets/new" \
  "${auth_header[@]}" \
  -d '{
    "blockchain_key": "btc-mainnet",
    "name": "BTC Hot Wallet",
    "kind": "hot",
    "gateway": "bitcoin",
    "currencies": ["btc"],
    "status": "active"
  }' | jq -r '.id // .errors? // .error? // .message?'

echo "Done. Verify in admin dashboard (Currencies, Markets, Blockchains, Wallets)."


