# Contrato de Engenharia e Segurança — lunes-nightly (MAINNET ATIVA / FORKLESS)

## 1. Premissas Invioláveis de Produção
- A rede Lunes possui **MAINNET ATIVA** (`spec_name: lunes-nightly`, baseline auditada: `spec_version: 107`, `transaction_version: 2`, `state_version: 1`, `ss58Format: 57`, `8` casas decimais: `1 LUNES = 100_000_000` plancks).
- O consenso **real** do código-fonte `97440ba` é **Aura + GRANDPA** (`pallet_aura` + `pallet_grandpa`), com **`MILLISECS_PER_BLOCK = 6000`** (`6s`) e `SLOT_DURATION = 6000` (NÃO BABE, NÃO `1000ms`, SEM `pallet_im_online`).
- TODA evolução de runtime deve ser projetada para **Upgrade Forkless (`system.setCode` / `authorizeUpgrade`)** em 2 fases quando houver mudança de binário nativo (`lunes-node`).
- **MANTER `pallet-sudo` (índice `6`):** NÃO remova `pallet_sudo` do `construct_runtime!`. Ele é mantido em produção por decisão interna; o foco é blindagem operacional (rotação se comprometido / encapsulamento opcional via `pallet-multisig`).
- **MANTER `pallet-contracts` (WASM, índice `24`):** NÃO substitua por `pallet-revive` nesta migração para não quebrar contratos `ink!` v4/v5 (Lunex DEX) implantados na mainnet.

## 2. Segurança de Runtime, Índices SCALE e Poda de Pallets
- PROIBIDO alterar `MILLISECS_PER_BLOCK` (`6000`) ou `SLOT_DURATION` (`6000`) em upgrades forkless.
- PROIBIDO remover qualquer pallet de `construct_runtime!` sem antes:
  1. Fixar índices numéricos explícitos (`= 0`, `= 1`, ...) em TODOS os pallets sobreviventes conforme o layout da `spec_version: 107`, deixando índices removidos aposentados/vagos.
  2. Comprovar ausência de `Locks`, `Reserves`, `Consumers` e volume excessivo de chaves — ou usar quarentena via `BaseCallFilter` permitindo chamadas de saída/desbloqueio.
- PROIBIDO usar `.unwrap()`, `.expect()`, `panic!()`, `todo!()`, `unimplemented!()`, `f32`/`f64` ou indexação direta `slice[i]` em código de produção do runtime/pallets (`#![cfg_attr(not(feature = "std"), no_std)]`).
- Toda aritmética de saldos, taxas, pesos, stakes e contadores DEVE usar `checked_*` / `saturating_*`.
- Toda `ChainExtension` do `pallet-contracts` DEVE cobrar peso (`env.charge_weight(...)`) antes de leituras/escritas de storage.
- PROIBIDO introduzir no WASM crates copyleft (`GPL`/`AGPL`) ou chamadas a *host functions* inexistentes no binário `lunes-node` alvo.

## 3. Controle de Recursos e Portões de Qualidade
- Use `CARGO_BUILD_JOBS=2` (máximo `3` com memória disponível) e execute apenas **um** processo `cargo` por vez para evitar exaustão de RAM.
- Nunca aponte testes de carga, fuzzers ou scripts automatizados para endpoints públicos da mainnet; use exclusivamente `127.0.0.1`.
- Portões obrigatórios antes de merge:
  1. `gitleaks detect --source . --no-git --verbose`
  2. `./scripts/audit-supply-chain.sh` (`cargo deny check advisories bans licenses sources` + pureza Apache-2.0 do WASM)
  3. `cargo clippy -p lunes-runtime --lib -- -D warnings -D clippy::unwrap_used -D clippy::expect_used -D clippy::float_arithmetic`
  4. `cargo check --workspace --all-targets`
  5. `cargo check --features try-runtime`
  6. `cargo check --features runtime-benchmarks`
  7. `cargo test --workspace`
