---
trigger: glob
globs:
  - "node/**/*.rs"
  - "scripts/**/*"
  - "docker/**/*"
  - "Dockerfile"
  - "docker-compose.yml"
  - ".github/**/*"
  - "**/Cargo.toml"
description: Higiene criptografica, separacao entre no Validador e RPC publico e auditoria de dependencias
---

# Regras de Infraestrutura de Nó, RPC e Segredos

## 1. Higiene Criptográfica e `chain_spec.rs`
- PROIBIDO inserir frases mnemônicas BIP39, sementes privadas hexadecimais ou chaves privadas de validadores/sudo em código, scripts, Dockerfiles ou specs.
- Sementes bem conhecidas (`//Alice`, `//Bob`) são permitidas EXCLUSIVAMENTE em `development_config` e `local_testnet_config`.
- Specs de produção/staging devem referenciar apenas `AccountId`/chaves públicas SS58 (formato `57`).

## 2. Segregação entre Validador e Nó RPC Público
- **Perfil Validador (`--validator`):** Usuário não-root (`lunes`), sem exposição externa de portas RPC (`9933`/`9944`), `--discover-local=false`, `--network-backend libp2p`, `--database rocksdb`.
- **Perfil RPC Público:** Sem chaves de autoridade no keystore, `--rpc-methods=Safe` obrigatório, `--rpc-cors` restrito, limites explícitos de `--rpc-max-connections`, `--rpc-max-request-size`, `--rpc-max-response-size`.

## 3. Gestão de Dependências e Licenças (`Cargo.toml` / `deny.toml`)
- Não usar `branch = "..."` flutuante para dependências Git; preferir `polkadot-sdk = "2609.3.0"` via crates.io.
- Runtime WASM (`wasm32-unknown-unknown`) deve conter ZERO crates `GPL`/`AGPL`.
- Não ativar features que tragam crates de Relay Chain/Cumulus (`polkadot-service`, `cumulus-client-*`).
