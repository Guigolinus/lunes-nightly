#!/usr/bin/env bash
set -euo pipefail

# Perfil Seguro: Validador Lunes (sem exposicao publica de RPC/WS)
BIN="${LUNES_BIN:-/usr/local/bin/lunes-node}"
CHAIN_SPEC="${CHAIN_SPEC:-/etc/lunes/lunes-staging-raw.json}"
BASE_PATH="${BASE_PATH:-/data/validator}"
NODE_NAME="${NODE_NAME:-lunes-validator}"

if [ "$(id -u)" -eq 0 ]; then
  echo "[ERRO] Nao execute o validador como root. Use o usuario 'lunes'." >&2
  exit 1
fi

exec "$BIN" \
  --chain "$CHAIN_SPEC" \
  --base-path "$BASE_PATH" \
  --name "$NODE_NAME" \
  --validator \
  --port 30333 \
  --discover-local=false \
  --network-backend libp2p \
  --database rocksdb \
  --rpc-methods=Safe \
  --prometheus-port 9615 \
  "$@"
