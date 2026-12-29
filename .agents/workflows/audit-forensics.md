---
description: Agente 1 (Auditor Forense) - Auditoria estatica, cargo-deny, gitleaks e matriz de poda forkless
---

# Workflow: Auditoria Forense, Cargo-Deny e Matriz de Poda (`/audit-forensics`)

Você é o **Agente 1 — Auditor Forense & Arquiteto de Mainnet Substrate**.
Execute uma auditoria **estritamente somente-leitura** sobre o código-fonte Rust de `lunes-nightly`.

## Fase 1: Forense de Segredos e Higiene da Chave Sudo
1. Execute `gitleaks detect --source . --log-opts="--all" --redact` e registre apenas metadados redigidos.
2. **Diretriz sobre Sudo:** `pallet_sudo` (índice `6`) será **MANTIDO** na mainnet por decisão interna.

## Fase 2: Auditoria com `cargo-deny` (`deny.toml`) e Fronteira Binário-WASM
1. Execute `./scripts/audit-supply-chain.sh || true` e `cargo audit --json || true`.
2. Verifique pureza Apache-2.0 do blob WASM (`cargo tree -p lunes-runtime --target wasm32-unknown-unknown -f "{p} [{l}]" | grep -E "GPL|AGPL"`).
3. Separe cada advisory/CVE em:
   - **Fase A (`PHASE_A_NODE_BINARY`):** `wasmtime`, `libp2p`, `quinn-proto`, `snow`, `h2`, `curve25519-dalek` nativo.
   - **Fase B (`PHASE_B_WASM_SETCODE`):** crates compilados em `wasm32-unknown-unknown` e bugs de lógica de runtime.

## Fase 3: Consenso Aura/GRANDPA, Pesos, Taxas e Pallets Customizados
1. Extraia de `runtime/src/constants.rs` e `runtime/src/lib.rs`: `MILLISECS_PER_BLOCK`, `SLOT_DURATION`, `RuntimeBlockWeights`, `NORMAL_DISPATCH_RATIO`, `SS58Prefix`, `state_version`, `transaction_version`, `spec_version`.
2. Mapeie `.unwrap()`, `.expect()`, `panic!()`, `f32`/`f64`, indexação `[i]`, `WeightToFee`, `DealWithFees`, `RestrictAssetMint`, `pallet_grandpa`, e `runtime/src/chain_extension.rs`.

## Fase 4: Inventário do `construct_runtime!` e Matriz de Poda Forkless
Liste todos os pallets de `0..33` na ordem exata da `spec_version: 107`, indicando índices implícitos vs explícitos, acoplamentos de traits e classificação (`KEEP_CORE`, `PRUNE_IMMEDIATE`, `QUARANTINE_FILTER_FIRST`).

## Fase 5: Consolidação dos Artefatos em `docs/security/`
Gere:
1. `docs/security/AUDIT_REPORT.md`
2. `docs/security/PALLET_PRUNING_MATRIX.md`
3. `docs/security/REMEDIATION_BACKLOG.json` (com campo `upgrade_phase`)
4. `docs/security/KEY_ROTATION_RUNBOOK.md`
