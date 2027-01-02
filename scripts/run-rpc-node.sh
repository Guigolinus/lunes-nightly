#!/usr/bin/env bash
set -euo pipefail

# Perfil Seguro: No RPC Publico Lunes (sem chaves de autoridade no keystore)
BIN="${LUNES_BIN:-/usr/local/bin/lunes-node}"
CHAIN_SPEC="${CHAIN_SPEC:-/etc/lunes/lunes-staging-raw.json}"
BASE_PATH="${BASE_PATH:-/data/rpc}"
NODE_NAME="${NODE_NAME:-lunes-rpc}"
RPC_CORS="${RPC_CORS:-https://lunes.io,https://wallet.lunes.io}"
RPC_MAX_CONNECTIONS="${RPC_MAX_CONNECTIONS:-100}"

if [ "$(id -u)" -eq 0 ]; then
  echo "[ERRO] Nao execute o no RPC como root. Use o usuario 'lunes'." >&2
  exit 1
fi

exec "$BIN" \
  --chain "$CHAIN_SPEC" \
  --base-path "$BASE_PATH" \
  --name "$NODE_NAME" \
  --port 30333 \
  --no-mdns \
  --network-backend libp2p \
  --database rocksdb \
  --rpc-port 9944 \
  --rpc-methods=Safe \
  --rpc-cors "$RPC_CORS" \
  --rpc-max-connections "$RPC_MAX_CONNECTIONS" \
  --rpc-max-request-size 15 \
  --rpc-max-response-size 15 \
  --prometheus-port 9615 \
  "$@"
