---
trigger: always_on
description: Governanca global para mainnet ativa, upgrades forkless, retencao de Sudo/Contracts e controle de recursos no lunes-nightly
---

# Governança Global do Workspace — lunes-nightly (Mainnet Forkless)

## 1. Contexto Canônico da Rede em Produção
- `spec_name`: `lunes-nightly` (baseline auditada: `spec_version: 107`, `transaction_version: 2`, `state_version: 1`).
- Consenso real no código-fonte (`97440ba`): **Aura + GRANDPA**, `MILLISECS_PER_BLOCK = 6000`, `SLOT_DURATION = 6000`.
- `ss58Format`: `57` (corrigindo divergência `42` no `runtime/src/lib.rs`).
- Ativo nativo: `LUNES` (`8` casas decimais, `100_000_000` plancks).
- `pallet_sudo` (índice `6`): **MANTIDO EM PRODUÇÃO**. Agentes não devem propor sua exclusão.
- `pallet_contracts` (índice `24`): **MANTIDO EM PRODUÇÃO** (não substituir por `pallet-revive` nesta migração).

## 2. Disciplina de Upgrade Forkless em 2 Fases
- **Fase A (Rolling Update do Binário `lunes-node`):** Corrige CVEs nativas (`wasmtime`, `libp2p`, `quinn-proto`, `snow`, `h2`, `curve25519-dalek`) e atualiza `sc-executor` para `WasmExecutor<sp_io::SubstrateHostFunctions>`. Manter `--network-backend libp2p` e RocksDB durante a transição.
- **Fase B (Runtime Upgrade WASM `v107 -> v108` via Sudo):** Incrementa `spec_version` (`107 -> 108`), congela índices SCALE (`0..33`), aplica correções de taxas/filtros/equivoção/chain extension e executa migrações versionadas com `try-runtime`.

## 3. Segregação de Funções e Limites de Hardware
- `/audit-forensics` é somente-leitura sobre código Rust.
- `/patch-runtime` aplica correções referenciando IDs de `docs/security/REMEDIATION_BACKLOG.json`.
- `/verify-exhaustive` não pode afrouxar lints nem remover asserções para fazer testes passarem.
- Execute um processo `cargo` por vez com `CARGO_BUILD_JOBS=2`.
- Testes dinâmicos devem usar exclusivamente `127.0.0.1`.
