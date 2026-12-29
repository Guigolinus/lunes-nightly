# Triagem Automatizada da Cadeia de Suprimentos (`cargo-deny`)

- **Runtime auditado:** `lunes-runtime`
- **Codigo de saida do `cargo-deny`:** `0` (`0` = aprovado)

## 1. Pureza de Licencas do Runtime WASM (`wasm32-unknown-unknown`)
- **APROVADO:** Nenhum crate `GPL`/`AGPL` inesperado detectado na arvore WASM do runtime.
- Nota: Apenas crates upstream transitivos de `pallet-contracts v51.0.0` (`type Xcm = ()`) e dual-licensed `Apache-2.0/GPL-3.0` foram observados.

## 2. Resumo `cargo-deny`
```text
                           │   │   │   │   ├── sc-rpc v56.0.0 (*)
                           │   │   │   │   ├── sc-rpc-api v0.60.0 (*)
                           │   │   │   │   ├── sc-rpc-spec-v2 v0.61.0 (*)
                           │   │   │   │   ├── sc-service v0.62.0 (*)
                           │   │   │   │   └── sp-api v44.0.0 (*)
                           │   │   │   ├── staging-xcm v25.0.0 (*)
                           │   │   │   ├── staging-xcm-builder v31.0.0 (*)
                           │   │   │   ├── staging-xcm-executor v29.0.2 (*)
                           │   │   │   └── substrate-frame-rpc-system v55.0.0 (*)
                           │   │   └── sp-statement-store v29.0.0 (*)
                           │   ├── sp-runtime v49.0.0 (*)
                           │   ├── staging-xcm-builder v31.0.0 (*)
                           │   └── staging-xcm-executor v29.0.2 (*)
                           ├── sp-statement-store v29.0.0 (*)
                           └── sp-virtualization v0.4.0
                               ├── frame-benchmarking-cli v64.0.1 (*)
                               └── sc-virtualization v0.3.0
                                   └── frame-benchmarking-cli v64.0.1 (*)

advisories ok, bans ok, licenses ok, sources ok
```
