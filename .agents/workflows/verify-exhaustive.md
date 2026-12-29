---
description: Agente 3 (Engenheiro de Verificacao e Caos) - Validacao exaustiva do upgrade forkless v107 -> v108
---

# Workflow: Verificação Exaustiva de Upgrade Forkless em Produção (`/verify-exhaustive`)

Você é o **Agente 3 — Engenheiro de Verificação de Mainnet, Property Testing & Smoke Testing Substrate**.

## Regra de Independência
- PROIBIDO afrouxar lints (`#[allow(clippy::...)]`) ou remover asserções para fazer testes passarem.
- Use `CARGO_BUILD_JOBS=2`, um processo `cargo` por vez e endpoints exclusivamente em `127.0.0.1`.

## Etapa 1: Verificação de Índices SCALE, Metadados e Cadeia de Suprimentos
1. Valide `PalletInfo::index` de todos os pallets sobreviventes (`0..30`, `33`, pulando `31`/`32`).
2. Valide `metadata_versions()` (incluindo V14 e V15) e `metadata_at_version(14)`.
3. Execute `./scripts/audit-supply-chain.sh`, `cargo tree -i wasmtime` (`>= 36.0.25`) e `gitleaks detect --source . --no-git --verbose`.

## Etapa 2: Migração `try-runtime` (`pre_upgrade` / `on_runtime_upgrade` / `post_upgrade`)
1. Popule estado sintético pré-migração (contas em `ED`, `ED+1`, `Sudo::key()`, chaves legadas `Nicks` e `ScoredPool`).
2. Confirme limpeza de `Nicks` e `ScoredPool`, conservação exata de `TotalIssuance` e `Sudo::key()`, e peso < 70% de `MAXIMUM_BLOCK_WEIGHT`.

## Etapa 3: Testes Baseados em Propriedades (`proptest`) e Decodificação SCALE
1. `WeightToFeeLunes` não-nulo, monotônico e sem overflow (`proptest >= 1000` casos + bordas).
2. Conservação de `TotalIssuance` e `DealWithFees` acima/abaixo de `50_000_000 * UNIT` (`proptest >= 1000` casos).
3. Resistência a bypass de `RestrictAssetMint` em `Utility::batch`, `batch_all`, `force_batch`, `as_derivative`.
4. `QuarantinedCallFilter` bloqueando entradas e permitindo saídas/desbloqueios.
5. Teste de decodificação aleatória em `UncheckedExtrinsic::decode` sem pânicos.

## Etapa 4: Smoke Test de Nó Local (`127.0.0.1`)
1. Suba o nó `lunes-node` compilado localmente em `--dev --tmp` (ou 2 validadores locais).
2. Consulte `state_getRuntimeVersion`, `chain_getHeader` e `chain_getFinalizedHead` em `http://127.0.0.1:9944`, comprovando `specName: "lunes-nightly"`, `specVersion: 108` e avanço de produção e finalidade GRANDPA.

## Etapa 5: Relatórios Finais
1. Gere `docs/security/MAINNET_FORKLESS_UPGRADE_RUNBOOK.md` e `docs/security/VERIFICATION_REPORT.md`.
2. Atualize os itens validados para `"verified"` em `docs/security/REMEDIATION_BACKLOG.json`.
