# Runbook de Upgrade Forkless na Mainnet Lunes (`v107` → `v108`)

> **Premissas invioláveis:** Consenso real **Aura + GRANDPA**, `MILLISECS_PER_BLOCK = 6000` (`6s`), `SLOT_DURATION = 6000`, `SS58Prefix = 57`, `8` casas decimais (`1 LUNES = 100_000_000` plancks), **`pallet-sudo` (índice `6`) mantido**, **`pallet-contracts` WASM (índice `24`) mantido**.

## Visão Geral em 2 Fases (Sem Downtime / Forkless)

A migração de `polkadot-v0.9.40` (`nightly-2023-01-01`) para **`polkadot-sdk 2609.3.0`** (`Rust stable 1.100.0`) corrige CVEs nativas (`wasmtime 36.0.25`, `snow 0.9.7`, `libp2p-quic 0.11.1`, `quinn-proto 0.11.19`, `h2`, `curve25519-dalek 4.1.4`, `ed25519-dalek 2.2.0`, remoção de `sp-sized-chunks`) **e** falhas críticas do runtime WASM. Portanto, a implantação ocorre obrigatoriamente em **duas fases**:

---

## Fase A — Rolling Update do Binário Nativo `lunes-node`

**Objetivo:** Atualizar todos os nós RPC e validadores para o novo `lunes-node` (que usa `WasmExecutor<sp_io::SubstrateHostFunctions>` e `wasmtime v36.0.25`) mantendo a rede online no WASM `v107` atual.

### Pré-requisitos
1. Reproduzir e verificar o hash SHA-256 do binário `lunes-node` compilado em `Rust stable` (via `Dockerfile` multi-stage).
2. Confirmar que o diretório de dados continua usando **RocksDB** (`--database rocksdb` — **não** trocar para `paritydb`).
3. Confirmar `--network-backend libp2p` durante toda a janela de convivência com nós antigos `0.9.40`.
4. Confirmar `--discover-local=false` e ausência de exposição RPC pública nos validadores (`scripts/run-validator.sh`).

### Ordem de Execução (1 nó por vez)
1. **Canário RPC (não-validador):**
   - Parar serviço, fazer backup frio do diretório RocksDB (`/data/rpc/chains/.../db/full`), atualizar binário, iniciar com `scripts/run-rpc-node.sh`.
   - Validar sincronização, `chain_getFinalizedHead` e consultas `state_getMetadata` (V14) por ≥ 30 minutos.
2. **Demais RPCs / indexadores / sentries:**
   - Repetir rolling update mantendo ≥ 1 RPC online o tempo todo.
3. **Validadores (um por vez, mantendo > 2/3 online para o GRANDPA):**
   - Backup frio de RocksDB, atualizar binário, iniciar com `scripts/run-validator.sh`.
   - Aguardar o nó produzir pelo menos 1 bloco Aura e participar da finalidade GRANDPA antes de avançar para o próximo validador.

### Rollback da Fase A
Se um nó falhar ao executar o WASM `v107`, interromper o rolling update imediatamente, restaurar o binário anterior + snapshot frio RocksDB daquele nó e investigar antes de prosseguir.

---

## Fase B — Upgrade Forkless do Runtime WASM (`v107` → `v108`) via Sudo

**Pré-condição obrigatória:** **100%** dos validadores ativos e RPCs críticos já devem estar rodando o novo binário `lunes-node` da Fase A.

### O que muda no Runtime `v108`
- `spec_version`: `107` → **`108`** (`transaction_version: 2`, `system_version: 1`, `SS58Prefix: 57`).
- **Consenso e pesos (`LUN-01`):** Mantém `MILLISECS_PER_BLOCK = 6000` e `SLOT_DURATION = 6000`; `NORMAL_DISPATCH_RATIO = 70%`, `AVERAGE_ON_INITIALIZE_RATIO = 5%`, `MAXIMUM_BLOCK_WEIGHT = 2s`.
- **Taxas (`LUN-05`, `LUN-07`):** Corrige `WeightToFeeLunes` (`1/100 = 0` → `Perbill::from_percent(1)`) e `DealWithFees` (burn único de `Credit`).
- **Contratos (`LUN-04`):** `Psp22Extension` agora cobra peso (`env.charge_weight`) antes de leituras/escritas e rejeita `FuncId::Mint` com erro explícito; `pallet-contracts v51.0.0` habilita `seal0::sr25519_verify` nativo.
- **Segurança (`LUN-06`, `LUN-08`, `LUN-10`):** `RestrictAssetMint` recursivo (profundidade máxima 8) bloqueando bypass via `Utility::batch*`, `as_derivative`, `with_weight`, `Scheduler`; equivocation reporting GRANDPA reativado (`MaxSetIdSessionEntries`, `KeyOwnerProof`, `GrandpaApi`); zero `.unwrap()`/`.expect()`/`f64` em produção.
- **Índices SCALE e poda (`LUN-09`, `LUN-11`):** Índices `0..30` e `33` congelados explicitamente; `31` (`Nicks`) e `32` (`ScoredPool`) aposentados com limpeza via `RemovePallet`; `QuarantinedCallFilter` ativo em `BaseCallFilter` (permite saídas/desbloqueios).
- **APIs modernas:** `sp_genesis_builder::GenesisBuilder` e `sp_api::Metadata` multi-versão (`V14`, `V15`, etc.).

### Nota sobre `pallet-contracts` (Migrações `v09..v16`)
O `pallet-contracts v51.0.0` traz migrações multi-bloco (`v09` até `v16`). Antes do `setCode` em mainnet, execute o `try-runtime` sobre um snapshot exportado do estado real da mainnet para confirmar o `StorageVersion` atual de `Contracts` on-chain e, caso seja anterior a `v16`, encadeie a tupla `pallet_contracts::migration::vXX::Migration<Runtime>` correspondente em `type Migrations = (...)` para que o `pallet-contracts` migre automaticamente de forma segura dentro dos blocos seguintes.

### Despacho via `pallet-sudo` (com `pallet-multisig` recomendado)
1. **Janela de menor tráfego**, monitorando `best_block - finalized_block`.
2. Se `system.authorizeUpgrade` estiver disponível na `v107`:
   - Enviar `sudo.sudo(system.authorizeUpgrade(blake2_256(wasm)))` (32 bytes).
   - Enviar `system.applyAuthorizedUpgrade(lunes_runtime.compact.compressed.wasm)`.
3. Caso contrário (`v107` clássica):
   - Garantir `--rpc-max-request-size=15` (15 MiB) no RPC de submissão (localhost/túnel SSH).
   - Enviar `sudo.sudoUncheckedWeight(system.setCode(lunes_runtime.compact.compressed.wasm), Weight::zero())`.

### Verificações Pós-Upgrade
- `state_getRuntimeVersion` retorna `specVersion: 108` e `specName: "lunes-nightly"`.
- Evento `System::CodeUpdated` emitido e finalizado pelo GRANDPA.
- `best_block - finalized_block <= 3` blocos após estabilização.
- `Balances`, `Staking`, `Assets`, `Nfts`, `Contracts` (contratos existentes da Lunex DEX + novos usando `seal_sr25519_verify`) e consultas `state_getMetadata` V14 operando normalmente.
- Chaves sob prefixos `Nicks` e `ScoredPool` removidas e `TotalIssuance` preservado exatamente.
