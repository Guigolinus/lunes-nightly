# Runbook de Rotação de Chaves e Blindagem do `pallet-sudo`

> **Política:** `pallet-sudo` (índice `6`) é **mantido** na mainnet `lunes-nightly` por decisão operacional. Nenhum valor privado deve ser salvo no repositório Git.

## 1. Verificação da Chave `sudo.key()` Atual
1. Consulte a chave pública `sudo.key()` on-chain via RPC somente-leitura em um nó confiável (`state_getStorage` ou Polkadot.js → Chain State → `sudo.key()`).
2. Compare o `AccountId` / endereço SS58 (formato `57`) com:
   - Qualquer endereço listado no relatório redigido `docs/security/gitleaks-baseline.json`.
   - O `root_key` histórico de `node/src/chain_spec.rs` (`5CfptqCCc5Y5xnqVSz8FQNKHXnmBPfRotrPJL1FbXH6MLNxg`).
3. Em caso de dúvida ou suspeita de reutilização de seed, rotacione imediatamente via `sudo.setKey(new_key)` antes de publicar upgrades.

## 2. Encapsulamento Opcional via `pallet-multisig` (Recomendado)
Sem alterar o código do `pallet-sudo`:
1. Crie 3 chaves frias (hardware wallet / air-gapped) da liderança técnica.
2. Calcule o endereço multisig determinístico `2-de-3` (SS58 prefixo `57`).
3. Transfira `sudo.setKey(multisig_address)`.
4. A partir daí, chamadas `sudo.sudoUncheckedWeight(system.setCode(...))` ou `sudo.sudo(system.authorizeUpgrade(...))` continuam funcionando como Sudo puro, mas exigem aprovação de 2 das 3 chaves frias.

## 3. Rotação de Chaves de Sessão dos Validadores (`Aura` + `GRANDPA`)
Execute em cada validador individualmente (preferencialmente via túnel SSH em `127.0.0.1`, **nunca** em porta RPC pública):

```bash
# 1. Gerar novas chaves de sessao no keystore local do validador
curl -sS -H "Content-Type: application/json" \
  -d '{"id":1,"jsonrpc":"2.0","method":"author_rotateKeys","params":[]}' \
  http://127.0.0.1:9944

# 2. Copiar o blob hex retornado em "result" (aura + grandpa concatenados).
# 3. Enviar transacao session.setKeys(keys, "0x") pela conta Controller/Stash do validador.
# 4. Aguardar 2 sessoes completas para ativacao das novas chaves Aura/GRANDPA.
```

## 4. Higiene de Keystore e Scripts
- Remova permissões de leitura/escrita de outros usuários no diretório de keystore (`chmod 700 /data/validator/chains/*/keystore`).
- Nunca execute validadores com `User=root` nem exponha `--rpc-port` / `--ws-port` externamente.
- Utilize exclusivamente `scripts/run-validator.sh` (sem RPC externo) e `scripts/run-rpc-node.sh` (`--rpc-methods=Safe`).
