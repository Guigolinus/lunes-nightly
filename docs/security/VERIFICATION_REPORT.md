# Relatório de Verificação Exaustiva — `lunes-nightly` (`v107` → `v108`)

- **Branch:** `feat/polkadot-sdk-2609-security-remediation`
- **Base (upstream restaurado):** `97440ba0fffab33f12e6a37697564cf82ebbd809` (`lunes-platform/lunes-nightly`, `master`)
- **SDK alvo:** `polkadot-sdk 2609.3.0` (100% crates.io; Rust `stable 1.100.0`)
- **Runtime alvo:** `spec_name: lunes-nightly`, `spec_version: 108`, `transaction_version: 2`, `system_version: 1`, `state_version: 1`
- **Invariantes de mainnet preservadas:** Aura + GRANDPA (`MILLISECS_PER_BLOCK = 6000`, `SLOT_DURATION = 6000`), `ss58Format: 57`, `tokenDecimals: 8` (`LUNES`), `pallet-sudo` (índice `6`), `pallet-contracts` v51.0.0 WASM (índice `24`), índices SCALE congelados (`0..30` e `33`; `31`/`32` aposentados com migração de limpeza).

---

## 1. Resumo dos Portões de Verificação

| Portão | Comando | Resultado |
|---|---|---|
| Checagem do workspace | `CARGO_BUILD_JOBS=3 SKIP_WASM_BUILD=1 cargo check --workspace --all-targets` | **PASS** (0 erros, 0 avisos no workspace) |
| Clippy estrito no runtime | `CARGO_BUILD_JOBS=3 SKIP_WASM_BUILD=1 cargo clippy -p lunes-runtime --lib -- -D warnings -D clippy::unwrap_used -D clippy::expect_used -D clippy::float_arithmetic` | **PASS** (0 erros, 0 avisos) |
| Feature `try-runtime` | `CARGO_BUILD_JOBS=3 SKIP_WASM_BUILD=1 cargo check -p lunes-runtime --features try-runtime` | **PASS** |
| Feature `runtime-benchmarks` | `CARGO_BUILD_JOBS=3 SKIP_WASM_BUILD=1 cargo check -p lunes-runtime --features runtime-benchmarks` | **PASS** |
| Testes unitários + `proptest` do runtime | `CARGO_BUILD_JOBS=3 SKIP_WASM_BUILD=1 cargo test -p lunes-runtime --lib` | **PASS** (`14 passed; 0 failed`) |
| Teste de migração `try-runtime` | `CARGO_BUILD_JOBS=3 SKIP_WASM_BUILD=1 cargo test -p lunes-runtime --features try-runtime --lib upgrade_migrations_v108` | **PASS** (`1 passed; 0 failed`) |
| Testes completos do workspace | `CARGO_BUILD_JOBS=3 SKIP_WASM_BUILD=1 cargo test --workspace` | **PASS** (`lunes-runtime`: `14 passed; 0 failed` em `3.87s`; `lunes-node`: `0 passed; 0 failed`; `node-primitives`: `0 passed; 0 failed`; doc-tests: `0 passed; 0 failed`) |
| Cadeia de suprimentos + pureza WASM | `./scripts/audit-supply-chain.sh` | **PASS** (`exit 0`: `advisories ok, bans ok, licenses ok, sources ok`; 0 avisos `unmatched-source`; pureza de licenças WASM aprovada) |
| Varredura de segredos | `gitleaks detect --source . --no-git --verbose --redact` | **PASS** (`no leaks found`, `exit 0`) |
| Sintaxe dos scripts operacionais | `bash -n scripts/audit-supply-chain.sh scripts/run-validator.sh scripts/run-rpc-node.sh` | **PASS** (`exit 0`) |
| Build completo WASM + binário | `CARGO_BUILD_JOBS=3 cargo build -p lunes-node` | **PASS** (`lunes_runtime.wasm`: `10M`; `lunes-node`: `1.6G`, perfil debug) |
| Smoke test RPC local (`127.0.0.1:9944`) | `./target/debug/lunes-node --dev --tmp --rpc-port 9944 --network-backend libp2p --database rocksdb --wasmtime-instantiation-strategy pooling-copy-on-write` | **PASS** (`exit 0`; `specVersion: 108`, blocos Aura `#1..#3` em intervalos de 6s, finalização GRANDPA em `#1`) |

---

## 2. Detalhamento de Testes do Workspace (`cargo test --workspace`)

- `lunes-runtime` (`14 passed; 0 failed`):
  - `__construct_runtime_integrity_test::runtime_integrity_tests` (valida também `pallet-contracts` `CallStack = 5` com `MaxCodeLen = 123 KiB`)
  - `__pallet_staking_reward_curve_test_module::reward_curve_piece_count`
  - `__pallet_staking_reward_curve_test_module::reward_curve_precision`
  - `test_genesis_config_builds`
  - `tests::consensus_and_ss58_constants_are_correct`
  - `tests::frozen_scale_pallet_indices_match_v107`
  - `tests::metadata_supports_v14_and_v15`
  - `tests::prop_total_issuance_conservation_transfers_and_fees` (`proptest`)
  - `tests::prop_unchecked_extrinsic_decode_never_panics` (`proptest`)
  - `tests::prop_weight_to_fee_monotonic_and_nonzero` (`proptest`)
  - `tests::quarantined_call_filter_blocks_creates_and_allows_exits`
  - `tests::restrict_asset_mint_blocks_direct_and_nested_bypasses`
  - `tests::upgrade_migrations_v108_purges_retired_pallets_and_conserves_issuance`
  - `tests::weight_to_fee_boundaries_are_nonzero_and_safe`
- `lunes-node` (unit tests lib/bin e doc-tests): `0 passed; 0 failed`
- `node-primitives` (unit tests e doc-tests): `0 passed; 0 failed`
- `lunes-runtime` (doc-tests): `0 passed; 0 failed`

---

## 3. Evolução da Cadeia de Suprimentos (`cargo-audit` / `Cargo.lock`)

| Métrica | Baseline `v107` (`polkadot-v0.9.40`) | Pós-migração `v108` (`polkadot-sdk 2609.3.0`) | Delta |
|---|---:|---:|---:|
| Vulnerabilidades (`vulnerabilities.list`) | `79` | `25` | **`-54` (`-68.4%`)** |
| Avisos `unsound` | `20` | `13` | **`-7` (`-35.0%`)** |
| Avisos `unmaintained` | `19` | `13` | **`-6` (`-31.6%`)** |
| Crates `yanked` | `0` | `0` | `0` |

### Versões resolvidas dos crates críticos em `Cargo.lock`

| Crate | Versão resolvida |
|---|---|
| `wasmtime` | `36.0.25` |
| `quinn-proto` | `0.11.19` |
| `snow` | `0.9.7` |
| `libp2p-quic` | `0.11.1` |
| `h2` | `0.3.27`, `0.4.21` |
| `curve25519-dalek` | `4.1.4` |
| `ed25519-dalek` | `2.2.0` |
| `zstd-safe` | `6.0.6`, `7.4.2` |
| `pallet-contracts` | `51.0.0` |
| `sp-sized-chunks` | **AUSENTE** (bloqueado em `deny.toml`) |

---

## 4. Transparência de Exceções e Ignores em `deny.toml`

Nenhum dos crates críticos remediados da baseline (`wasmtime`, `snow`, `libp2p-quic`, `quinn-proto`, `h2`, `curve25519-dalek`, `ed25519-dalek`, `sp-sized-chunks`) está listado em `ignore`.

### 4.1 Advisories ignorados (`39` entradas justificadas)
- **Unmaintained transitivos upstream (`11`):** `RUSTSEC-2022-0061` (`parity-wasm`), `RUSTSEC-2024-0370` (`proc-macro-error`), `RUSTSEC-2024-0384` (`instant`), `RUSTSEC-2024-0436` (`paste`), `RUSTSEC-2024-0449` (`unsafe-libyaml` via `serde_yaml`), `RUSTSEC-2025-0057` (`fxhash`), `RUSTSEC-2025-0161` (`libsecp256k1`), `RUSTSEC-2026-0173` (`proc-macro-error2`), `RUSTSEC-2026-0215` (`smallstr`), `RUSTSEC-2026-0441` (`pin-utils`), `RUSTSEC-2026-0543` (`chrono`).
- **Não alcançáveis ou mitigados (`15`):**
  - `RUSTSEC-2025-0055` (`tracing-subscriber 0.3.19`, fixado por `sp-tracing`/`sc-tracing` no `2609.3.0`; nós operam de forma não interativa).
  - `RUSTSEC-2026-0002`, `RUSTSEC-2026-0253` (`lru` transitivo em `libp2p`/`tracing-log`; caminhos afetados não expostos).
  - `RUSTSEC-2026-0186` (`memmap2 0.5.10` apenas via `parity-db`; produção usa RocksDB).
  - `RUSTSEC-2026-0381` (`webpki-roots 0.25.4` via `libp2p-websocket`; validadores usam libp2p TCP/Noise).
  - `RUSTSEC-2026-0387` (`crypto-bigint 0.5.5` em dependência elíptica transitiva; não usado em assinaturas Aura/GRANDPA).
  - `RUSTSEC-2026-0395`, `RUSTSEC-2026-0397`, `RUSTSEC-2026-0399`, `RUSTSEC-2026-0400`, `RUSTSEC-2026-0401`, `RUSTSEC-2026-0402`, `RUSTSEC-2026-0403`, `RUSTSEC-2026-0404`, `RUSTSEC-2026-0406` (`zstd-safe 6.0.6` transitivo via `zstd 0.12.4`; APIs afetadas não utilizadas).
- **`hickory-proto` / `hickory-resolver 0.24.4` via `libp2p-mdns` (`13`, mitigado por `--discover-local=false`):** `RUSTSEC-2026-0119`, `RUSTSEC-2026-0487`, `RUSTSEC-2026-0489`, `RUSTSEC-2026-0490`, `RUSTSEC-2026-0491`, `RUSTSEC-2026-0505`, `RUSTSEC-2026-0511`, `RUSTSEC-2026-0512`, `RUSTSEC-2026-0514`, `RUSTSEC-2026-0530`, `RUSTSEC-2026-0531`, `RUSTSEC-2026-0550`, `RUSTSEC-2026-0551`.

### 4.2 Exceções restritas de licença `GPL-3.0-only` (`17` crates upstream Parity)
Puxados incondicionalmente por `pallet-contracts v51.0.0` (mesmo com `type Xcm = ()`) e `frame-benchmarking-cli v64.0.1`:
`staging-xcm`, `staging-xcm-builder`, `staging-xcm-executor`, `xcm-procedural`, `polkadot-core-primitives`, `polkadot-parachain-primitives`, `polkadot-primitives`, `polkadot-runtime-parachains`, `polkadot-runtime-metrics`, `polkadot-node-metrics`, `polkadot-node-network-protocol`, `polkadot-node-primitives`, `polkadot-node-subsystem-types`, `polkadot-overseer`, `polkadot-statement-table`, `tracing-gum`, `tracing-gum-proc-macro`.

### 4.3 Fontes e bloqueios nominais
- `allow-registry = ["https://github.com/rust-lang/crates.io-index"]`
- `allow-git = []` (0 dependências Git)
- Crates bloqueados (`[bans].deny`): `sp-sized-chunks`, `polkadot-cli`, `polkadot-service`, `polkadot-node-core-pvf`, `polkadot-node-core-pvf-execute-worker`, `polkadot-node-core-pvf-prepare-worker`, `polkadot-node-subsystem`, `cumulus-client-service`, `cumulus-client-collator`, `cumulus-client-network`.

---

## 5. Artefatos de Build e Smoke Test RPC Local (`127.0.0.1:9944`)

- **WASM runtime:** `target/debug/wbuild/lunes-runtime/lunes_runtime.wasm` (`10M`)
- **Binário node:** `target/debug/lunes-node` (`1.6G`, debug)
- **Inicialização:** `libp2p` + `RocksDb`, RPC pronto em `121s` (compilação JIT debug do WASM de `10M` no `wasmtime`), Prometheus em `127.0.0.1:9615`, JSON-RPC em `127.0.0.1:9944,[::1]:9944`.
- **`system_health`:** `{"peers":0,"isSyncing":false,"shouldHavePeers":false}`
- **`state_getRuntimeVersion`:** `specName: "lunes-nightly"`, `implName: "lunes-nightly"`, `authoringVersion: 1`, `specVersion: 108`, `implVersion: 1`, `transactionVersion: 2`, `systemVersion: 1`, `stateVersion: 1`
- **`system_properties`:** `{"ss58Format":57,"tokenDecimals":8,"tokenSymbol":"LUNES"}`
- **Produção Aura (`6s`):**
  - `#1` (`0x95457db8b66b792641822a3c26d90bb21c3faf0f00e03691d8ea78f7738440f1`) às `23:12:42`
  - `#2` (`0x8b48a91cc1a4e56bfe0ca440b26da82ede6b8d7c14e3436403cb05af460a3bab`) às `23:12:48`
  - `#3` (`0x65cdffd57093e326a673337a8a8731b3010d4a9316bd1fd68e0ebe0a4adbc9b9`) às `23:12:54`
- **Finalização GRANDPA:** `chain_getFinalizedHead` retornou `#1` (`0x95457db8b66b792641822a3c26d90bb21c3faf0f00e03691d8ea78f7738440f1`).

---

## 6. Rastreabilidade de Remediação e Próximos Passos Operacionais

- Todos os 12 itens (`LUN-01`..`LUN-12`) estão marcados como `"verified"` em [`REMEDIATION_BACKLOG.json`](REMEDIATION_BACKLOG.json).
- Artefatos brutos extensos de `cargo-deny` (`docs/security/cargo-deny-report.jsonl` e `docs/security/cargo-deny-summary.txt`) foram adicionados ao `.gitignore`; permanecem versionados `SUPPLY_CHAIN_TRIAGE.md`, `cargo-audit-baseline-v107.json`, `cargo-audit-2609.json` e `gitleaks-baseline.json`.
- A implantação em produção deve seguir o procedimento de 2 fases descrito em [`MAINNET_FORKLESS_UPGRADE_RUNBOOK.md`](MAINNET_FORKLESS_UPGRADE_RUNBOOK.md) (Fase A: rolling update do binário `lunes-node` compilado em `--release`; Fase B: upgrade forkless WASM `v107` → `v108` após ensaio com `try-runtime` em snapshot local da mainnet).
