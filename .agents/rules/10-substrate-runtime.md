---
trigger: glob
globs:
  - "runtime/**/*.rs"
  - "pallets/**/*.rs"
description: Regras forkless para runtime/pallets: indices SCALE explicitos, poda segura, no_std, pesos reais e seguranca de chain extensions
---

# Regras de Runtime e Pallets — Upgrade Forkless em Mainnet

## 1. Preservação de ABI SCALE e Remoção Segura de Pallets
- Em `construct_runtime!`, TODO pallet sobrevivente DEVE declarar índice explícito (`= N`) idêntico ao índice posicional da `spec_version: 107`.
- Ao remover um pallet sem utilidade (`Nicks = 31`, `ScoredPool = 32`):
  - NUNCA renumere os pallets restantes nem reutilize o índice aposentado (`// Retired index N: ...`).
  - Adicione migração `RemovePallet` (ou limpeza equivalente) com hooks `pre_upgrade`/`post_upgrade` em `try-runtime`.
- Pallets com potencial de estado/fundos históricos (`Democracy`, `Council`, `TechnicalCommittee`, `AllianceMotion`, `Bounties`, `ChildBounties`, `Recovery`, `Swap`) entram primeiro em quarentena via `BaseCallFilter`, preservando chamadas de saída/desbloqueio/cancelamento.

## 2. Consenso Aura / GRANDPA e Orçamento de Bloco
- `MILLISECS_PER_BLOCK` (`6000`) e `SLOT_DURATION` (`6000`) NÃO podem ser alterados em upgrade forkless.
- `MAXIMUM_BLOCK_WEIGHT` deve permanecer `<= 2s` de `WEIGHT_REF_TIME_PER_SECOND` (1/3 do slot de 6s).
- `NORMAL_DISPATCH_RATIO` deve ser limitado a `Perbill::from_percent(70)` e `AVERAGE_ON_INITIALIZE_RATIO` a `Perbill::from_percent(5)`, reservando banda para extrínsecas `Operational`/`Mandatory`.
- `pallet_grandpa` DEVE ter `MaxSetIdSessionEntries`, `KeyOwnerProof` e `EquivocationReportSystem` habilitados com `GrandpaApi` funcional.

## 3. Determinismo WASM (`no_std`), Aritmética, Taxas e Chain Extensions
- PROIBIDO em produção (fora de `#[cfg(test)]` e `#[cfg(feature = "runtime-benchmarks")]`): `.unwrap()`, `.expect()`, `panic!()`, `unreachable!()`, `todo!()`, `f32`/`f64`, `HashMap`.
- Toda aritmética de saldos, taxas, pesos e contadores deve usar `checked_*` ou `saturating_*`.
- `WeightToFee` NUNCA pode usar divisão inteira que resulte em `0` (ex.: `1 / 100`).
- `DealWithFees` deve conservar exatamente `TotalIssuance` (queimando a fração de burn uma única vez).
- `RestrictAssetMint` deve inspecionar recursivamente (com limite de profundidade) wrappers como `Utility::batch*`, `as_derivative`, `with_weight`.
- Toda função em `ChainExtension` DEVE executar `env.charge_weight(...)` antes de ler/gravar storage.
