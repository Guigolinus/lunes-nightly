# Matriz de Poda e Congelamento de Índices SCALE (`construct_runtime!`)

Baseline: `lunes-nightly` `spec_version: 107` (commit `97440ba0fffab33f12e6a37697564cf82ebbd809`).
Alvo: `spec_version: 108` (`polkadot-sdk = "2609.3.0"`, upgrade forkless).

> **Regra de Ouro:** Na `v107`, todos os 34 pallets usavam índices **implícitos** (`0..33`). Na `v108`, **todos os pallets sobreviventes declaram índice explícito `= N`** idêntico ao da `v107`. Índices removidos (`31`, `32`) permanecem vagos/aposentados — nunca são reutilizados nem deslocados.

## Inventário Completo (`0..33`) + Crate Órfão

| Índice SCALE (`v107`) | Nome no Runtime | Pallet Crate | Classificação | Ação em `v108` | Acoplamentos / Observações |
|---|---|---|---|---|---|
| `0` | `System` | `frame_system` | `KEEP_CORE` | Manter `= 0` | Núcleo FRAME |
| `1` | `Timestamp` | `pallet_timestamp` | `KEEP_CORE` | Manter `= 1` | `OnTimestampSet = Aura`; `UnixTime` para Staking e Contracts |
| `2` | `Aura` | `pallet_aura` | `KEEP_CORE` | Manter `= 2` | Consenso real de produção de blocos (6s); `SessionKeys` |
| `3` | `Grandpa` | `pallet_grandpa` | `KEEP_CORE` | Manter `= 3` | Finalidade; equivocation reporting reativado em `v108` |
| `4` | `Balances` | `pallet_balances` | `KEEP_CORE` | Manter `= 4` | Moeda nativa `LUNES` (8 decimais) |
| `5` | `TransactionPayment` | `pallet_transaction_payment` | `KEEP_CORE` | Manter `= 5` | Taxas; bug `1/100=0` em `WeightToFeeLunes` corrigido |
| `6` | `Sudo` | `pallet_sudo` | `KEEP_CORE` | Manter `= 6` | Mantido por decisão estratégica de governança |
| `7` | `Authorship` | `pallet_authorship` | `KEEP_CORE` | Manter `= 7` | Recompensa de autor de bloco (`DealWithFees`) |
| `8` | `Utility` | `pallet_utility` | `KEEP_CORE` | Manter `= 8` | Batching; agora inspecionado recursivamente por `RestrictAssetMint` |
| `9` | `Offences` | `pallet_offences` | `KEEP_CORE` | Manter `= 9` | Recebe equivocações de `Grandpa` e envia para `Staking` |
| `10` | `ElectionProviderMultiPhase` | `pallet_election_provider_multi_phase` | `KEEP_CORE` | Manter `= 10` | Eleições NPoS de validadores |
| `11` | `Historical` | `pallet_session::historical` | `KEEP_CORE` | Manter `= 11` | `KeyOwnerProof` para `Grandpa` e `Offences` |
| `12` | `Staking` | `pallet_staking` | `KEEP_CORE` | Manter `= 12` | NPoS `LUNES` |
| `13` | `Session` | `pallet_session` | `KEEP_CORE` | Manter `= 13` | Rotação de chaves `Aura` + `Grandpa` |
| `14` | `VoterList` | `pallet_bags_list::<Instance1>` | `KEEP_CORE` | Manter `= 14` | Lista de bags para `Staking` |
| `15` | `Democracy` | `pallet_democracy` | `QUARANTINE_FILTER_FIRST` | Manter `= 15` (filtrado) | Bloquear novas propostas; permitir `unlock`, `remove_vote`, `remove_other_vote` |
| `16` | `Council` | `pallet_collective::<Instance1>` | `QUARANTINE_FILTER_FIRST` | Manter `= 16` (filtrado) | Bloquear `propose`/`execute`; permitir `close` para destravar depósitos |
| `17` | `TechnicalCommittee` | `pallet_collective::<Instance2>` | `QUARANTINE_FILTER_FIRST` | Manter `= 17` (filtrado) | Bloquear `propose`/`execute`; permitir `close` |
| `18` | `AllianceMotion` | `pallet_collective::<Instance3>` | `QUARANTINE_FILTER_FIRST` | Manter `= 18` (filtrado) | Sem `pallet_alliance` associado; bloquear `propose`/`execute`, permitir `close` |
| `19` | `Treasury` | `pallet_treasury` | `KEEP_CORE` | Manter `= 19` | Destino de `Slashed` (`Democracy`, `Identity`) |
| `20` | `Bounties` | `pallet_bounties` | `QUARANTINE_FILTER_FIRST` | Manter `= 20` (filtrado) | Acoplado a `Treasury::SpendFunds`; bloquear novas criações, permitir `close`/`claim`/`unassign` |
| `21` | `ChildBounties` | `pallet_child_bounties` | `QUARANTINE_FILTER_FIRST` | Manter `= 21` (filtrado) | Acoplado a `Bounties::ChildBountyManager`; bloquear novas criações, permitir `claim`/`close` |
| `22` | `Scheduler` | `pallet_scheduler` | `KEEP_CORE` | Manter `= 22` | Requerido por `Democracy` |
| `23` | `Preimage` | `pallet_preimage` | `KEEP_CORE` | Manter `= 23` | Requerido por `Scheduler` e `Democracy` |
| `24` | `Contracts` | `pallet_contracts` | `KEEP_CORE` | Manter `= 24` | Mantido (WASM `ink!` / Lunex DEX); **não** trocar por `pallet-revive` |
| `25` | `RandomnessCollectiveFlip` | `pallet_insecure_randomness_collective_flip` | `KEEP_CORE` | Manter `= 25` | Fornece `type Randomness` exigido por `pallet_contracts` |
| `26` | `Assets` | `pallet_assets` | `KEEP_CORE` | Manter `= 26` | Tokens fungíveis (inclui `USDT_ASSET_ID = 2`) |
| `27` | `Nfts` | `pallet_nfts` | `KEEP_CORE` | Manter `= 27` | Coleções e itens NFT |
| `28` | `Recovery` | `pallet_recovery` | `QUARANTINE_FILTER_FIRST` | Manter `= 28` (filtrado) | Bloquear `create_recovery`/`initiate_recovery`; permitir `remove_recovery`/`close_recovery`/`claim_recovery` |
| `29` | `Identity` | `pallet_identity` | `KEEP_CORE` | Manter `= 29` | Identidade on-chain |
| `30` | `Indices` | `pallet_indices` | `KEEP_CORE` | Manter `= 30` | Índices curtos de contas |
| `31` | `Nicks` | `pallet_nicks` | `PRUNE_IMMEDIATE` | **Aposentar índice `31`** | Removido upstream no `polkadot-sdk 2609.3.0`; sem uso produtivo; migração de limpeza incluída |
| `32` | `ScoredPool` | `pallet_scored_pool` | `PRUNE_IMMEDIATE` | **Aposentar índice `32`** | Removido upstream no `polkadot-sdk 2609.3.0`; origens inseguras (`EnsureSigned`) e `//to do` |
| `33` | `Swap` | `pallet_atomic_swap` | `QUARANTINE_FILTER_FIRST` | Manter `= 33` (filtrado) | Bloquear `create_swap`; permitir `claim_swap`/`cancel_swap` |
| N/A | `pallet-common` (`pallets/common`) | `pallet-common` (local) | `PRUNE_IMMEDIATE` | **Removido do workspace** | Crate template (`do_something`/`cause_error`), não incluído no `construct_runtime!` |

## Plano de Remoção em 2 Fases para Pallets em Quarentena
Antes de aposentar qualquer pallet em `QUARANTINE_FILTER_FIRST` numa futura `v109+`:
1. Confirmar via RPC somente-leitura na mainnet que não existem entradas em `pallet_balances::Locks`, `Reserves` ou `frame_system::Account.consumers` vinculadas ao prefixo do pallet.
2. Confirmar contagem de chaves no storage do pallet (se alta, limpar via `on_idle` ou migração multi-bloco antes de remover).
3. Na `v109`, remover do `construct_runtime!` deixando comentário `// Retired index N: <Nome>` e preservando todos os índices restantes.
