#!/usr/bin/env bash
set -euo pipefail

export PATH="$HOME/.local/bin:$PATH"

OUT_DIR="docs/security"
mkdir -p "$OUT_DIR"

SUMMARY_FILE="$OUT_DIR/cargo-deny-summary.txt"
JSONL_FILE="$OUT_DIR/cargo-deny-report.jsonl"
TRIAGE_MD="$OUT_DIR/SUPPLY_CHAIN_TRIAGE.md"

if ! command -v cargo-deny >/dev/null 2>&1; then
  echo "[ERRO] cargo-deny nao encontrado. Instale com: cargo install --locked cargo-deny"
  exit 1
fi

if ! command -v jq >/dev/null 2>&1; then
  echo "[ERRO] jq nao encontrado. Instale com: sudo apt-get install -y jq"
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

echo "[3/4] Verificando pureza Apache-2.0 do blob WASM (wasm32-unknown-unknown)..."
WASM_GPL_LEAKS=$(cargo tree -p "$RUNTIME_PKG" --no-default-features --target wasm32-unknown-unknown -f "{p} [{l}]" 2>/dev/null \
  | grep -E "GPL|AGPL" || true)

echo "[4/4] Classificando escopo de upgrade (Binario Nativo vs Runtime WASM)..."
{
  echo "# Triagem Automatizada da Cadeia de Suprimentos (\`cargo-deny\`)"
  echo ""
  echo "- **Runtime auditado:** \`$RUNTIME_PKG\`"
  echo "- **Codigo de saida do \`cargo-deny\`:** \`$DENY_EXIT_CODE\` (\`0\` = limpo; diferente de zero = pendencias)"
  echo ""
  echo "## 1. Pureza de Licencas do Runtime WASM (\`wasm32-unknown-unknown\`)"
  if [ -z "$WASM_GPL_LEAKS" ]; then
    echo "- **APROVADO:** Nenhum crate \`GPL\` ou \`AGPL\` detectado na arvore WASM do runtime."
  else
    echo "- **FALHA CRITICA:** Crates copyleft vazaram para o runtime WASM:"
    echo '```text'
    echo "$WASM_GPL_LEAKS"
    echo '```'
  fi
  echo ""
  echo "## 2. Matriz de Escopo das CVEs / Advisories Detectadas"
  echo ""
  echo "| ID Advisory | Crate | Versao | Alvo de Correcao na Mainnet |"
  echo "|---|---|---|---|"
} > "$TRIAGE_MD"

grep '"type":"diagnostic"' "$JSONL_FILE" \
  | jq -r 'select(.fields.code != null and (.fields.code | startswith("RUSTSEC-") or startswith("CVE-") or startswith("GHSA-"))) | [.fields.code, (.fields.labels[0].span // "" | split("@")[0]), (.fields.labels[0].span // "" | split("@")[1] // "")] | @tsv' \
  | sort -u \
  | while IFS=$'\t' read -r ADV_ID KRATE_NAME KRATE_VER; do
      if [ -n "$KRATE_NAME" ]; then
        IN_WASM=$(cargo tree -p "$RUNTIME_PKG" --no-default-features --target wasm32-unknown-unknown -i "$KRATE_NAME" 2>/dev/null || true)
        if [ -n "$IN_WASM" ]; then
          SCOPE="Fase A (Binario) + Fase B (WASM setCode)"
        else
          SCOPE="Fase A (Rolling Update do binario lunes-node)"
        fi
        echo "| \`$ADV_ID\` | \`$KRATE_NAME\` | \`$KRATE_VER\` | $SCOPE |" >> "$TRIAGE_MD"
      fi
    done || true

echo "Triagem concluida em: $TRIAGE_MD"
if [ -n "$WASM_GPL_LEAKS" ]; then
  exit 1
fi
exit "$DENY_EXIT_CODE"
