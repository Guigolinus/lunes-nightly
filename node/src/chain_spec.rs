use lunes_runtime::{
	constants::currency::{
		INITIAL_COLLATOR_STAKING, MIN_NOMINATOR_BOND, MIN_VALIDATOR_BOND,
		TOTAL_INITIAL_ISSUANCE_LUNES, TOTAL_INITIAL_ISSUANCE_LUNES_TEST, UNIT,
	},
	AccountId, SessionKeys, Signature, StakerStatus, WASM_BINARY,
};
use sc_service::{ChainType, Properties};
use sc_telemetry::TelemetryEndpoints;
use serde_json::json;
use sp_consensus_aura::sr25519::AuthorityId as AuraId;
use sp_consensus_grandpa::AuthorityId as GrandpaId;
use sp_core::{crypto::UncheckedInto, sr25519, Pair, Public};
use sp_runtime::{
	traits::{IdentifyAccount, Verify},
	Perbill,
};

const STAGING_TELEMETRY_URL: &str = "wss://telemetry.polkadot.io/submit/";

/// Local/dev account endowment: `MIN_VALIDATOR_BOND` (`50_000 LUNES`) plus `100_000 LUNES`
/// headroom so `pallet-staking` genesis bonding never fails the existential-deposit check.
const LOCAL_ENDOWMENT: u128 = INITIAL_COLLATOR_STAKING.saturating_add(100_000 * UNIT);

/// Specialized `ChainSpec`. This is a specialization of the general Substrate ChainSpec type.
pub type ChainSpec = sc_service::GenericChainSpec;

/// Generate a crypto pair from seed (ONLY for development / local_testnet).
pub fn get_from_seed<TPublic: Public>(seed: &str) -> <TPublic::Pair as Pair>::Public {
	TPublic::Pair::from_string(&format!("//{}", seed), None)
		.expect("static dev seed values are valid; qed")
		.public()
}

type AccountPublic = <Signature as Verify>::Signer;

fn session_keys(aura: AuraId, grandpa: GrandpaId) -> SessionKeys {
	SessionKeys { aura, grandpa }
}

/// Generate an account ID from seed (ONLY for development / local_testnet).
pub fn get_account_id_from_seed<TPublic: Public>(seed: &str) -> AccountId
where
	AccountPublic: From<<TPublic::Pair as Pair>::Public>,
{
	AccountPublic::from(get_from_seed::<TPublic>(seed)).into_account()
}

/// Generate authority keys from seed (ONLY for development / local_testnet).
pub fn authority_keys_from_seed(s: &str) -> (AccountId, AuraId, GrandpaId) {
	(
		get_account_id_from_seed::<sr25519::Public>(s),
		get_from_seed::<AuraId>(s),
		get_from_seed::<GrandpaId>(s),
	)
}

fn lunes_properties() -> Properties {
	let mut properties = Properties::new();
	properties.insert("tokenSymbol".into(), "LUNES".into());
	properties.insert("tokenDecimals".into(), 8.into());
	properties.insert("ss58Format".into(), 57.into());
	properties
}

fn mainnet_genesis_json(
	initial_authorities: Vec<(AccountId, AuraId, GrandpaId)>,
	root_key: AccountId,
	mut endowed_accounts: Vec<(AccountId, u128)>,
	is_testnet: bool,
) -> serde_json::Value {
	let mut genesis_issuance =
		if is_testnet { TOTAL_INITIAL_ISSUANCE_LUNES_TEST } else { TOTAL_INITIAL_ISSUANCE_LUNES };

	for (_, balance) in &endowed_accounts {
		genesis_issuance = genesis_issuance.saturating_sub(*balance);
	}

	let stakers: Vec<_> = initial_authorities
		.iter()
		.map(|x| (x.0.clone(), x.0.clone(), MIN_VALIDATOR_BOND, StakerStatus::<AccountId>::Validator))
		.collect();

	endowed_accounts.push((root_key.clone(), genesis_issuance));

	let technical_members: Vec<_> = endowed_accounts.iter().map(|(a, _)| a.clone()).collect();
	let session_keys_list: Vec<_> = initial_authorities
		.iter()
		.map(|x| (x.0.clone(), x.0.clone(), session_keys(x.1.clone(), x.2.clone())))
		.collect();
	let invulnerables: Vec<_> = initial_authorities.iter().map(|x| x.0.clone()).collect();

	json!({
		"balances": {
			"balances": endowed_accounts,
		},
		"session": {
			"keys": session_keys_list,
		},
		"staking": {
			"validatorCount": initial_authorities.len() as u32,
			"minimumValidatorCount": initial_authorities.len() as u32,
			"invulnerables": invulnerables,
			"slashRewardFraction": Perbill::from_percent(10),
			"minValidatorBond": MIN_VALIDATOR_BOND,
			"minNominatorBond": MIN_NOMINATOR_BOND,
			"stakers": stakers,
		},
		"technicalCommittee": {
			"members": technical_members,
		},
		"sudo": {
			"key": Some(root_key),
		},
	})
}

pub fn development_config() -> Result<ChainSpec, String> {
	let wasm_binary = WASM_BINARY.ok_or_else(|| "Development wasm not available".to_string())?;
	let balances = vec![
		(get_account_id_from_seed::<sr25519::Public>("Bob"), LOCAL_ENDOWMENT),
		(get_account_id_from_seed::<sr25519::Public>("Charlie"), LOCAL_ENDOWMENT),
		(get_account_id_from_seed::<sr25519::Public>("Dave"), LOCAL_ENDOWMENT),
		(get_account_id_from_seed::<sr25519::Public>("Eve"), LOCAL_ENDOWMENT),
		(get_account_id_from_seed::<sr25519::Public>("Ferdie"), LOCAL_ENDOWMENT),
		(get_account_id_from_seed::<sr25519::Public>("Alice//stash"), LOCAL_ENDOWMENT),
		(get_account_id_from_seed::<sr25519::Public>("Bob//stash"), LOCAL_ENDOWMENT),
	];

	Ok(ChainSpec::builder(wasm_binary, None)
		.with_name("Development")
		.with_id("dev")
		.with_chain_type(ChainType::Development)
		.with_protocol_id("lunes-development")
		.with_properties(lunes_properties())
		.with_genesis_config_patch(mainnet_genesis_json(
			vec![authority_keys_from_seed("Alice")],
			get_account_id_from_seed::<sr25519::Public>("Alice"),
			balances,
			true,
		))
		.build())
}

pub fn local_testnet_config() -> Result<ChainSpec, String> {
	let wasm_binary = WASM_BINARY.ok_or_else(|| "Development wasm not available".to_string())?;
	let balances = vec![
		(get_account_id_from_seed::<sr25519::Public>("Bob"), LOCAL_ENDOWMENT),
		(get_account_id_from_seed::<sr25519::Public>("Charlie"), LOCAL_ENDOWMENT),
		(get_account_id_from_seed::<sr25519::Public>("Dave"), LOCAL_ENDOWMENT),
		(get_account_id_from_seed::<sr25519::Public>("Eve"), LOCAL_ENDOWMENT),
		(get_account_id_from_seed::<sr25519::Public>("Ferdie"), LOCAL_ENDOWMENT),
		(get_account_id_from_seed::<sr25519::Public>("Alice//stash"), LOCAL_ENDOWMENT),
		(get_account_id_from_seed::<sr25519::Public>("Bob//stash"), LOCAL_ENDOWMENT),
	];

	Ok(ChainSpec::builder(wasm_binary, None)
		.with_name("Local Testnet")
		.with_id("local_testnet")
		.with_chain_type(ChainType::Local)
		.with_properties(lunes_properties())
		.with_genesis_config_patch(mainnet_genesis_json(
			vec![
				authority_keys_from_seed("Alice"),
				authority_keys_from_seed("Bob"),
				authority_keys_from_seed("Charlie"),
				authority_keys_from_seed("Dave"),
			],
			get_account_id_from_seed::<sr25519::Public>("Alice"),
			balances,
			true,
		))
		.build())
}

pub fn staging_network_config() -> Result<ChainSpec, String> {
	let wasm_binary = WASM_BINARY.ok_or_else(|| "WASM binary not available".to_string())?;
	let initial_authorities: Vec<(AccountId, AuraId, GrandpaId)> = vec![
		(
			hex_literal::hex!("663061efaa2334649267572ad07bf9004e0343bccba8569fdab0bddf570a5249").into(),
			hex_literal::hex!("fa6df89070c009cb37e2baef97b1fb6c34e46618983bad35b307d16b89f57a57").unchecked_into(),
			hex_literal::hex!("f25c62b6981a74e4be39f79e3d7a164614ea8ee7323d32530fdd80f1c5be10e4").unchecked_into(),
		),
		(
			hex_literal::hex!("6aac7cb8ad6554a15672cb6be4e7fce3d98bb0c12acf4c88e68a71bcf3fdbc30").into(),
			hex_literal::hex!("94f51898dda2d6492edad1149b81d6f7ee71eeec661dfc7852a74a6d75480b7c").unchecked_into(),
			hex_literal::hex!("1d465b3e1a8cbd4eead242c27483708f2c6ed185c07ba27f6ad5560d7dfad341").unchecked_into(),
		),
		(
			hex_literal::hex!("6c2caa79eda8d94521bf988d7b8ac8a7e0182490f342ec62bfb5b5c17745be0b").into(),
			hex_literal::hex!("a2d18494091952ffb86f0820e53f2c192d2cbf87cdb774aeb60fac90ab393664").unchecked_into(),
			hex_literal::hex!("b81226445c97abb8db94a3d46ac0c82ec9ecd216f864c9abd4a1427862d16e0d").unchecked_into(),
		),
		(
			hex_literal::hex!("60d4d2d5638cfd111a3159ca4e9aa9efb5b841f5f06442bafcc242200c3ed544").into(),
			hex_literal::hex!("269901cb7f727e506d402b858622a08b0dd9203144abfb8364af21e523d95d4c").unchecked_into(),
			hex_literal::hex!("a20c5fa77833dc4d607b3416da5eaec272afc52117d3fcd600c4012822c8b670").unchecked_into(),
		),
	];

	// Public account ID only: 5CfptqCCc5Y5xnqVSz8FQNKHXnmBPfRotrPJL1FbXH6MLNxg
	let root_key: AccountId =
		hex_literal::hex!("1ac9475ee6d6446eaa9657cd6b1bbef5c94b041b308dfcd59bad0f97ef86b849").into();

	let endowed_accounts = vec![
		(initial_authorities[0].0.clone(), INITIAL_COLLATOR_STAKING),
		(initial_authorities[1].0.clone(), INITIAL_COLLATOR_STAKING),
		(initial_authorities[2].0.clone(), INITIAL_COLLATOR_STAKING),
		(initial_authorities[3].0.clone(), INITIAL_COLLATOR_STAKING),
	];

	Ok(ChainSpec::builder(wasm_binary, None)
		.with_name("Lunes Nightly")
		.with_id("lunes_nightly")
		.with_chain_type(ChainType::Live)
		.with_protocol_id("lunes-nightly")
		.with_telemetry_endpoints(
			TelemetryEndpoints::new(vec![(STAGING_TELEMETRY_URL.to_string(), 0)])
				.map_err(|e| format!("Invalid telemetry URL: {}", e))?,
		)
		.with_properties(lunes_properties())
		.with_genesis_config_patch(mainnet_genesis_json(
			initial_authorities,
			root_key,
			endowed_accounts,
			false,
		))
		.build())
}

pub fn staging_testnet_network_config() -> Result<ChainSpec, String> {
	let wasm_binary = WASM_BINARY.ok_or_else(|| "WASM binary not available".to_string())?;
	let initial_authorities: Vec<(AccountId, AuraId, GrandpaId)> = vec![
		(
			hex_literal::hex!("663061efaa2334649267572ad07bf9004e0343bccba8569fdab0bddf570a5249").into(),
			hex_literal::hex!("fa6df89070c009cb37e2baef97b1fb6c34e46618983bad35b307d16b89f57a57").unchecked_into(),
			hex_literal::hex!("f25c62b6981a74e4be39f79e3d7a164614ea8ee7323d32530fdd80f1c5be10e4").unchecked_into(),
		),
		(
			hex_literal::hex!("6aac7cb8ad6554a15672cb6be4e7fce3d98bb0c12acf4c88e68a71bcf3fdbc30").into(),
			hex_literal::hex!("94f51898dda2d6492edad1149b81d6f7ee71eeec661dfc7852a74a6d75480b7c").unchecked_into(),
			hex_literal::hex!("1d465b3e1a8cbd4eead242c27483708f2c6ed185c07ba27f6ad5560d7dfad341").unchecked_into(),
		),
	];

	// Public account ID only: 5CfptqCCc5Y5xnqVSz8FQNKHXnmBPfRotrPJL1FbXH6MLNxg
	let root_key: AccountId =
		hex_literal::hex!("1ac9475ee6d6446eaa9657cd6b1bbef5c94b041b308dfcd59bad0f97ef86b849").into();

	let endowed_accounts = vec![
		(initial_authorities[0].0.clone(), INITIAL_COLLATOR_STAKING),
		(initial_authorities[1].0.clone(), INITIAL_COLLATOR_STAKING),
	];

	Ok(ChainSpec::builder(wasm_binary, None)
		.with_name("Lunes Nightly Testnet")
		.with_id("testnet_node")
		.with_chain_type(ChainType::Live)
		.with_protocol_id("lunes-testnet")
		.with_telemetry_endpoints(
			TelemetryEndpoints::new(vec![(STAGING_TELEMETRY_URL.to_string(), 0)])
				.map_err(|e| format!("Invalid telemetry URL: {}", e))?,
		)
		.with_properties(lunes_properties())
		.with_genesis_config_patch(mainnet_genesis_json(
			initial_authorities,
			root_key,
			endowed_accounts,
			true,
		))
		.build())
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn local_testnet_genesis_has_four_validators_with_bonding_headroom() {
		let balances = vec![
			(get_account_id_from_seed::<sr25519::Public>("Bob"), LOCAL_ENDOWMENT),
			(get_account_id_from_seed::<sr25519::Public>("Charlie"), LOCAL_ENDOWMENT),
			(get_account_id_from_seed::<sr25519::Public>("Dave"), LOCAL_ENDOWMENT),
			(get_account_id_from_seed::<sr25519::Public>("Eve"), LOCAL_ENDOWMENT),
			(get_account_id_from_seed::<sr25519::Public>("Ferdie"), LOCAL_ENDOWMENT),
			(get_account_id_from_seed::<sr25519::Public>("Alice//stash"), LOCAL_ENDOWMENT),
			(get_account_id_from_seed::<sr25519::Public>("Bob//stash"), LOCAL_ENDOWMENT),
		];
		let authorities = vec![
			authority_keys_from_seed("Alice"),
			authority_keys_from_seed("Bob"),
			authority_keys_from_seed("Charlie"),
			authority_keys_from_seed("Dave"),
		];
		let root_key = get_account_id_from_seed::<sr25519::Public>("Alice");

		let patch = mainnet_genesis_json(authorities, root_key, balances, true);
		let staking = &patch["staking"];
		assert_eq!(staking["validatorCount"].as_u64(), Some(4));
		assert_eq!(staking["minimumValidatorCount"].as_u64(), Some(4));

		let stakers = staking["stakers"].as_array().expect("stakers array");
		assert_eq!(stakers.len(), 4);
		let session_keys = patch["session"]["keys"].as_array().expect("session keys array");
		assert_eq!(session_keys.len(), 4);

		let endowed: Vec<(AccountId, u128)> =
			serde_json::from_value(patch["balances"]["balances"].clone())
				.expect("valid endowed balances");
		let total: u128 = endowed.iter().map(|(_, bal)| *bal).sum();
		assert_eq!(total, TOTAL_INITIAL_ISSUANCE_LUNES_TEST);

		let staker_ids: Vec<AccountId> = stakers
			.iter()
			.map(|entry| serde_json::from_value(entry[0].clone()).expect("valid staker account"))
			.collect();
		for staker in staker_ids {
			let balance = endowed
				.iter()
				.find(|(account, _)| account == &staker)
				.map(|(_, bal)| *bal)
				.expect("staker must be endowed");
			assert!(
				balance > MIN_VALIDATOR_BOND,
				"staker {staker:?} balance {balance} must exceed MIN_VALIDATOR_BOND {MIN_VALIDATOR_BOND}"
			);
		}
	}
}

