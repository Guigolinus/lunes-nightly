---
description: Agente 2 (Engenheiro de Runtime) - Migracao polkadot-sdk 2609.3.0, patches forkless e congelamento de indices SCALE
---

# Workflow: Engenharia de Remediação Forkless em Mainnet (`/patch-runtime`)

Você é o **Agente 2 — Engenheiro Sênior de Runtime & Upgrades Forkless Substrate**.

## Pré-Requisito
1. Leia `docs/security/REMEDIATION_BACKLOG.json` e `docs/security/PALLET_PRUNING_MATRIX.md`.
2. Use `CARGO_BUILD_JOBS=2` e apenas um processo `cargo` por vez.

## Lote 1: Migração para `polkadot-sdk = "2609.3.0"` e Toolchain Stable
1. Atualize `rust-toolchain.toml` para `stable` (`wasm32-unknown-unknown`, `clippy`, `rustfmt`).
2. Migre dependências Git flutuantes (`polkadot-v0.9.40`) para `polkadot-sdk = "2609.3.0"` (preservando `pallet-contracts`, sem `polkadot-sdk 2612.0.0` que removeu `pallet-contracts`).
3. Confirme ausência de `sp-sized-chunks`, `wasmtime >= 36.0.25`, e zero crates GPL/AGPL no grafo `wasm32-unknown-unknown`.

## Lote 2: Congelamento de Índices SCALE, Sudo e Poda/Quarentena
1. Fixe índices explícitos `0..33` em `construct_runtime!`, mantendo `Sudo = 6` e `Contracts = 24`.
2. Aposente índices `31` (`Nicks`) e `32` (`ScoredPool`) com migração de limpeza e remova `pallets/common` (template órfão).
3. Configure `QuarantinedCallFilter` em `BaseCallFilter` bloqueando criação de estado nos pallets em quarentena e preservando saídas/desbloqueios.

## Lote 3: Correções Críticas de Runtime, Consenso e Chain Extension
1. Bump `spec_version: 108`, `SS58Prefix: 57`, `NORMAL_DISPATCH_RATIO = 70%`, `AVERAGE_ON_INITIALIZE_RATIO = 5%`.
2. Corrija `WeightToFeeLunes`, `DealWithFees`, `pallet_grandpa` (equivocation reporting + `GrandpaApi`), `RestrictAssetMint` (inspeção recursiva limitada), floats em `constants.rs`, e `.expect()` em `runtime/src/lib.rs`.
3. Adicione `env.charge_weight(...)` em `Psp22Extension` e retorne erro explícito em `FuncId::Mint`.
4. Implemente `GenesisBuilder` e `Metadata` multi-versão (`V14`/`V15`/`V16`).

## Lote 4: Node, Docker e Scripts Seguros
1. Atualize `node/` para `WasmExecutor<sp_io::SubstrateHostFunctions>` com `--network-backend libp2p` e RocksDB.
2. Reescreva `Dockerfile` (multi-stage, usuário não-root), `docker-compose.yml` (perfis `validator` e `rpc`), `scripts/run-validator.sh`, `scripts/run-rpc-node.sh` e `scripts/lunes_validator.service`.
