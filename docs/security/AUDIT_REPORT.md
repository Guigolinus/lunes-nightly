# Relatório de Auditoria Forense e Segurança — `lunes-nightly` (Baseline `v107`)

- **Commit auditado:** `97440ba0fffab33f12e6a37697564cf82ebbd809` (`lunes-platform/lunes-nightly`, `master`)
- **Runtime baseline:** `spec_name: lunes-nightly`, `spec_version: 107`, `transaction_version: 2`, `state_version: 1`
- **Toolchain baseline:** `nightly-2023-01-01` + `paritytech/substrate.git` (`branch = "polkadot-v0.9.40"`)

## 1. Divergências Críticas entre Premissas Externas e o Código Real

| Aspecto | Suposição Inicial (PDF) | Realidade Confirmada no Código `97440ba` |
|---|---|---|
| Motor de consenso | BABE + `pallet_im_online` | **Aura + GRANDPA** (`pallet_aura`, `pallet_grandpa`), sem `pallet_im_online` |
| Tempo de bloco | `1000 ms` (1s) | **`MILLISECS_PER_BLOCK = 6000` (6s)**, `SLOT_DURATION = 6000` (`runtime/src/constants.rs:47-52`) |
| Orçamento de bloco | 2s em slot de 1s | 2s em slot de 6s (1/3 do slot); `NORMAL_DISPATCH_RATIO = 75%` (`runtime/src/lib.rs:145-155`) |
| Prefixo SS58 | `57` | `42` em `runtime/src/lib.rs:158` vs `57` em `node/src/chain_spec.rs:140` |
| Segredo histórico (`8dd0d8c`) | Commit `validator seed!` | Não presente no histórico clonado (`97440ba`); Gitleaks encontrou 2 alertas de endereço **público** `sudo.key` |
| Target `polkadot-sdk` | `2609.0.0` / `2612.0.0` | **`2609.3.0`** (mantém `pallet-contracts ^51.0.0` e resolve `wasmtime >= 36.0.25`; `2612.0.0` **removeu** `pallet-contracts`) |

## 2. Matriz de Vulnerabilidades Confirmadas (`LUN-01` .. `LUN-12`)

| ID | Severidade | Arquivo:Linha | Fase de Upgrade | Resumo |
|---|---|---|---|---|
| `LUN-01` | Alta | `runtime/src/lib.rs:145-155` | `PHASE_B_WASM_SETCODE` | `NORMAL_DISPATCH_RATIO = 75%` sem `AVERAGE_ON_INITIALIZE_RATIO = 5%` explícito; reduzir para `70%` / `5%` preservando `MILLISECS_PER_BLOCK = 6000`. |
| `LUN-02` | Média | `lunes-staging.json:59`, `testnet/lunes-testnet-staging.json:75` | `BOTH` | 2 alertas `gitleaks` no histórico (`b68bfadc`): falsos positivos do endereço público `sudo.key` (`5Cfptq...`). Confirmado 0 chaves privadas/mnemônicos em 103 commits. |
| `LUN-03` | Crítica | `Cargo.lock`, `runtime/Cargo.toml`, `node/Cargo.toml` | `BOTH` | **79 CVEs, 20 avisos `unsound` e 19 `unmaintained`** (`cargo-audit`): `wasmtime 6.0.2` (RCE/escape/LICM/Spectre `RUSTSEC-2026-0634/0637/0638/0639`), `snow 0.9.0`, `libp2p-quic 0.7.0-alpha`, `quinn-proto 0.9.3`, `h2 0.3.19`, `curve25519-dalek`, `ed25519-dalek 1.0.1`, `zstd-safe 5.0.2`. |
| `LUN-04` | Crítica | `runtime/src/chain_extension.rs:155-350` | `PHASE_B_WASM_SETCODE` | **`Psp22Extension` sem cobrança de peso (`env.charge_weight`)** — qualquer contrato pode executar leituras/escritas em loop causando DoS; `FuncId::Mint` retorna `Ok(())` silenciosamente; `pallet-contracts` v0.9.40 sem `seal_sr25519_verify`. |
| `LUN-05` | Crítica | `runtime/src/lib.rs:274` | `PHASE_B_WASM_SETCODE` | **`WeightToFeeLunes` com taxa zero**: `coeff_integer: 1 / 100` avalia para `0` por divisão inteira. |
| `LUN-06` | Crítica | `runtime/src/lib.rs:966-1020` | `PHASE_B_WASM_SETCODE` | **Bypass de `RestrictAssetMint`**: inspeciona apenas `RuntimeCall::Assets(Call::mint)` no topo; trivialmente contornado via `Utility::batch`, `batch_all`, `force_batch`, `as_derivative`. |
| `LUN-07` | Alta | `runtime/src/lib.rs:302-332` | `PHASE_B_WASM_SETCODE` | **`DealWithFees` frágil**: chama `Balances::burn(split_burn.1.peek())` enquanto também descarta `NegativeImbalance` `split_burn.1`. |
| `LUN-08` | Alta | `runtime/src/lib.rs:236-239, 1394-1413` | `PHASE_B_WASM_SETCODE` | **Equivocation reporting do GRANDPA desabilitado**: `MaxSetIdSessionEntries = 0`, `KeyOwnerProof = Void`, `EquivocationReportSystem = ()`, `GrandpaApi` retorna `None`. |
| `LUN-09` | Alta | `runtime/src/lib.rs:1179-1190` | `PHASE_B_WASM_SETCODE` | **`pallet_scored_pool` com origens inseguras**: `KickOrigin = EnsureSigned`, `ScoreOrigin = EnsureSigned` e comentários `//to do`. |
| `LUN-10` | Média-Alta | `runtime/src/lib.rs:158, 366, 425`, `runtime/src/constants.rs:61-63` | `PHASE_B_WASM_SETCODE` | Divergência `SS58Prefix = 42` vs `57`; `.expect()` em `MinerMaxWeight` e `OffchainRandomBalancing`; aritmética `f64` em `EPOCH_DURATION_IN_SLOTS`. |
| `LUN-11` | Alta | `runtime/src/lib.rs:1194-1238`, `pallets/common/` | `PHASE_B_WASM_SETCODE` | Índices SCALE implícitos em 34 pallets (`0..33`); pallets desnecessários (`Nicks`, `ScoredPool`, `pallets/common`) e 8 pallets legados candidatos à quarentena via `BaseCallFilter`. |
| `LUN-12` | Alta | `Dockerfile`, `docker-compose.yml`, `scripts/lunes_validator.service`, `artefacts/lunes-node` | `PHASE_A_NODE_BINARY` | `Dockerfile` executa `RUN rm -r /usr/src/app` e copia binário estático de 81 MB; validador roda como `User=root` expondo portas RPC/WS `9933`/`9944`. |

## 3. Separação de Correção em 2 Fases (Mainnet Forkless)
- **Fase A (`PHASE_A_NODE_BINARY` — Rolling Update de `lunes-node`):** Corrige CVEs de `wasmtime`, `libp2p`, `quinn-proto`, `snow`, `h2`, `curve25519-dalek`, `zstd-safe`, substitui `NativeElseWasmExecutor` por `WasmExecutor<sp_io::SubstrateHostFunctions>`, e endurece `Dockerfile`/serviços/RPC.
- **Fase B (`PHASE_B_WASM_SETCODE` — Upgrade Forkless `v107 -> v108` via Sudo):** Corrige `WeightToFeeLunes`, `Psp22Extension`, `RestrictAssetMint`, `DealWithFees`, `pallet_grandpa`, `SS58Prefix = 57`, congela índices SCALE (`0..33`), aposenta `31`/`32`, ativa `QuarantinedCallFilter`, habilita `seal_sr25519_verify` no `pallet-contracts`, e adiciona `GenesisBuilder` + `Metadata` V14/V15/V16.

## 4. Resumo Quantitativo do Baseline (`cargo-audit` / `gitleaks`)
- `gitleaks`: **103 commits** (76,60 MB) varridos → **2 alertas** (falsos positivos de endereço público `sudo.key`, **0 segredos privados**).
- `cargo-audit`: **79 vulnerabilidades**, **20 avisos `unsound`**, **19 avisos `unmaintained`**.
- Artefatos brutos: `docs/security/gitleaks-baseline.json`, `docs/security/cargo-audit-baseline-v107.json`, `docs/security/cargo-deny-baseline-v107.txt`.
