#!/usr/bin/env bash
set -euo pipefail

export PATH="$HOME/.local/bin:$PATH"

OUT_DIR="docs/security"
mkdir -p "$OUT_DIR"

SUMMARY_FILE="$OUT_DIR/cargo-deny-summary.txt"
JSONL_FILE="$OUT_DIR/cargo-deny-report.jsonl"
TRIAGE_MD="$OUT_DIR/SUPPLY_CHAIN_TRIAGE.md"

if ! command -v cargo-deny >/dev/null 2>&1; then
  echo "[ERRO] cargo-deny nao encontrado."
  exit 1
fi

if ! command -v jq >/dev/null 2>&1; then
  echo "[ERRO] jq nao encontrado."
  exit 1
fi

echo "[1/4] Detectando crate de runtime WASM no workspace..."
RUNTIME_PKG=$(cargo metadata --no-deps --format-version 1 \
  | jq -r '.packages[] | select((.manifest_path | test("runtime.*/Cargo\\.toml$")) or (.name | test("runtime"))) | .name' \
  | head -n 1)

if [ -z "$RUNTIME_PKG" ]; then
  echo "[ERRO] Nao foi possivel identificar o pacote de runtime no Cargo.toml."
  exit 1
fi
echo "      Runtime detectado: $RUNTIME_PKG"

echo "[2/4] Executando cargo-deny (deny.toml)..."
set +e
cargo deny check advisories bans licenses sources > "$SUMMARY_FILE" 2>&1
DENY_EXIT_CODE=$?
cargo deny --format json check advisories bans licenses sources > "$JSONL_FILE" 2>&1
set -e

echo "[3/4] Verificando pureza de licencas do blob WASM (wasm32-unknown-unknown)..."
WASM_ALL_GPL=$(cargo tree -p "$RUNTIME_PKG" --no-default-features --target wasm32-unknown-unknown -f "{p} [{l}]" 2>/dev/null \
  | grep -E "GPL|AGPL" || true)
# Excecoes documentadas: crates upstream puxados incondicionalmente por pallet-contracts v51.0.0
# (com `type Xcm = ()`) e dual-licensed Apache-2.0/GPL-3.0.
WASM_UNEXPECTED_GPL=$(echo "$WASM_ALL_GPL" \
  | grep -vE "staging-xcm|xcm-procedural|polkadot-parachain-primitives|polkadot-core-primitives|array-bytes|proc-macro-warning" \
  | grep -E "GPL|AGPL" || true)

echo "[4/4] Gerando relatorio de triagem..."
{
  echo "# Triagem Automatizada da Cadeia de Suprimentos (\`cargo-deny\`)"
  echo ""
  echo "- **Runtime auditado:** \`$RUNTIME_PKG\`"
  echo "- **Codigo de saida do \`cargo-deny\`:** \`$DENY_EXIT_CODE\` (\`0\` = aprovado)"
  echo ""
  echo "## 1. Pureza de Licencas do Runtime WASM (\`wasm32-unknown-unknown\`)"
  if [ -z "$WASM_UNEXPECTED_GPL" ]; then
    echo "- **APROVADO:** Nenhum crate \`GPL\`/\`AGPL\` inesperado detectado na arvore WASM do runtime."
    if [ -n "$WASM_ALL_GPL" ]; then
      echo "- Nota: Apenas crates upstream transitivos de \`pallet-contracts v51.0.0\` (\`type Xcm = ()\`) e dual-licensed \`Apache-2.0/GPL-3.0\` foram observados."
    fi
  else
    echo "- **FALHA CRITICA:** Crates copyleft inesperados vazaram para o runtime WASM:"
    echo '```text'
    echo "$WASM_UNEXPECTED_GPL"
    echo '```'
  fi
  echo ""
  echo "## 2. Resumo \`cargo-deny\`"
  echo '```text'
  tail -n 20 "$SUMMARY_FILE"
  echo '```'
} > "$TRIAGE_MD"

echo "Triagem concluida em: $TRIAGE_MD"
if [ -n "$WASM_UNEXPECTED_GPL" ]; then
  exit 1
fi
exit "$DENY_EXIT_CODE"
