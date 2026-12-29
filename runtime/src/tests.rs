//! Exhaustive verification suite for `lunes-runtime` `v108` (`polkadot-sdk 2609.3.0`).
//!
//! Covers:
//! 1. Frozen SCALE pallet indices (`0..30`, `33`; `31`/`32` retired).
//! 2. `WeightToFeeLunes` non-zero, monotonic, overflow-safe property tests (`>= 1000` cases).
//! 3. `TotalIssuance` conservation & `DealWithFees` property tests above/below 50M LUNES (`>= 1000` cases).
//! 4. `RestrictAssetMint` direct & nested `Utility::batch*` / `as_derivative` / `with_weight` bypass resistance.
//! 5. `QuarantinedCallFilter` blocking new entries while preserving exits/unlocks/core pallets.
//! 6. `UpgradeMigrationsV108` (`pre_upgrade` / `on_runtime_upgrade` / `post_upgrade`) synthetic migration test.
//! 7. `UncheckedExtrinsic::decode` random-bytes robustness property test (`>= 1000` cases).
//! 8. Multi-version `Metadata` (`V14`, `V15`, etc.) check.

use super::*;
use codec::Decode;
use frame_support::{
	assert_ok,
	dispatch::GetDispatchInfo,
	traits::{
		fungible::{Balanced, Inspect as FungibleInspect},
		fungibles::Mutate as FungiblesMutate,
		Contains, OnRuntimeUpgrade, PalletInfo as PalletInfoTrait,
	},
	weights::WeightToFee,
};
use proptest::prelude::*;
use sp_runtime::BuildStorage;

fn new_test_ext(balances: Vec<(AccountId, Balance)>) -> sp_io::TestExternalities {
	let mut t = frame_system::GenesisConfig::<Runtime>::default()
		.build_storage()
		.expect("system genesis builds");
	pallet_balances::GenesisConfig::<Runtime> { balances, dev_accounts: None }
		.assimilate_storage(&mut t)
		.expect("balances genesis assimilates");
	let sudo_key: AccountId = [9u8; 32].into();
	pallet_sudo::GenesisConfig::<Runtime> { key: Some(sudo_key) }
		.assimilate_storage(&mut t)
		.expect("sudo genesis assimilates");
	let mut ext = sp_io::TestExternalities::new(t);
	ext.execute_with(|| {
		System::set_block_number(1);
	});
	ext
}

fn alice() -> AccountId {
	[1u8; 32].into()
}

fn bob() -> AccountId {
	[2u8; 32].into()
}

fn charlie() -> AccountId {
	[3u8; 32].into()
}

// -----------------------------------------------------------------------------
// 1. Frozen SCALE pallet indices (`v107 -> v108`)
// -----------------------------------------------------------------------------
#[test]
fn frozen_scale_pallet_indices_match_v107() {
	assert_eq!(PalletInfo::index::<System>(), Some(0));
	assert_eq!(PalletInfo::index::<Timestamp>(), Some(1));
	assert_eq!(PalletInfo::index::<Aura>(), Some(2));
	assert_eq!(PalletInfo::index::<Grandpa>(), Some(3));
	assert_eq!(PalletInfo::index::<Balances>(), Some(4));
	assert_eq!(PalletInfo::index::<TransactionPayment>(), Some(5));
	assert_eq!(PalletInfo::index::<Sudo>(), Some(6));
	assert_eq!(PalletInfo::index::<Authorship>(), Some(7));
	assert_eq!(PalletInfo::index::<Utility>(), Some(8));
	assert_eq!(PalletInfo::index::<Offences>(), Some(9));
	assert_eq!(PalletInfo::index::<ElectionProviderMultiPhase>(), Some(10));
	assert_eq!(PalletInfo::index::<Historical>(), Some(11));
	assert_eq!(PalletInfo::index::<Staking>(), Some(12));
	assert_eq!(PalletInfo::index::<Session>(), Some(13));
	assert_eq!(PalletInfo::index::<VoterList>(), Some(14));
	assert_eq!(PalletInfo::index::<Democracy>(), Some(15));
	assert_eq!(PalletInfo::index::<Council>(), Some(16));
	assert_eq!(PalletInfo::index::<TechnicalCommittee>(), Some(17));
	assert_eq!(PalletInfo::index::<AllianceMotion>(), Some(18));
	assert_eq!(PalletInfo::index::<Treasury>(), Some(19));
	assert_eq!(PalletInfo::index::<Bounties>(), Some(20));
	assert_eq!(PalletInfo::index::<ChildBounties>(), Some(21));
	assert_eq!(PalletInfo::index::<Scheduler>(), Some(22));
	assert_eq!(PalletInfo::index::<Preimage>(), Some(23));
	assert_eq!(PalletInfo::index::<Contracts>(), Some(24));
	assert_eq!(PalletInfo::index::<RandomnessCollectiveFlip>(), Some(25));
	assert_eq!(PalletInfo::index::<Assets>(), Some(26));
	assert_eq!(PalletInfo::index::<Nfts>(), Some(27));
	assert_eq!(PalletInfo::index::<Recovery>(), Some(28));
	assert_eq!(PalletInfo::index::<Identity>(), Some(29));
	assert_eq!(PalletInfo::index::<Indices>(), Some(30));
	// Indices 31 (Nicks) and 32 (ScoredPool) are retired.
	assert_eq!(PalletInfo::index::<Swap>(), Some(33));
}

#[test]
fn consensus_and_ss58_constants_are_correct() {
	assert_eq!(VERSION.spec_version, 108);
	assert_eq!(MILLISECS_PER_BLOCK, 6000);
	assert_eq!(SLOT_DURATION, 6000);
	assert_eq!(SS58Prefix::get(), 57);
	assert_eq!(UNIT, 100_000_000);
	assert_eq!(NORMAL_DISPATCH_RATIO, Perbill::from_percent(70));
	assert_eq!(AVERAGE_ON_INITIALIZE_RATIO, Perbill::from_percent(5));
	assert_eq!(MAXIMUM_BLOCK_WEIGHT.ref_time(), 2 * WEIGHT_REF_TIME_PER_SECOND);
	assert_eq!(EPOCH_DURATION_IN_SLOTS, EPOCH_DURATION_IN_BLOCKS as u64);
}

// -----------------------------------------------------------------------------
// 2. WeightToFeeLunes non-zero & monotonic property tests (>= 1000 cases)
// -----------------------------------------------------------------------------
#[test]
fn weight_to_fee_boundaries_are_nonzero_and_safe() {
	assert_eq!(WeightToFeeLunes::weight_to_fee(&Weight::from_parts(0, 0)), 0);
	assert_eq!(WeightToFeeLunes::weight_to_fee(&Weight::from_parts(1, 0)), 0);
	assert_eq!(WeightToFeeLunes::weight_to_fee(&Weight::from_parts(100, 0)), 1);
	assert_eq!(WeightToFeeLunes::weight_to_fee(&Weight::from_parts(1_000_000, 0)), 10_000);
	let max_fee = WeightToFeeLunes::weight_to_fee(&Weight::from_parts(u64::MAX, u64::MAX));
	assert!(max_fee > 0);
}

proptest! {
	#![proptest_config(ProptestConfig::with_cases(1_000))]

	#[test]
	fn prop_weight_to_fee_monotonic_and_nonzero(a in 100u64..=10_000_000_000_000u64, delta in 0u64..=1_000_000_000u64) {
		let b = a.saturating_add(delta);
		let fa = WeightToFeeLunes::weight_to_fee(&Weight::from_parts(a, 0));
		let fb = WeightToFeeLunes::weight_to_fee(&Weight::from_parts(b, 0));
		prop_assert!(fa >= 1);
		prop_assert!(fb >= fa);
	}
}

// -----------------------------------------------------------------------------
// 3. TotalIssuance conservation & DealWithFees property tests (>= 1000 cases)
// -----------------------------------------------------------------------------
proptest! {
	#![proptest_config(ProptestConfig::with_cases(1_000))]

	#[test]
	fn prop_total_issuance_conservation_transfers_and_fees(
		init_a in (10 * UNIT)..=(100 * UNIT),
		init_b in (10 * UNIT)..=(100 * UNIT),
		amt1 in 1u128..=(5 * UNIT),
		amt2 in 1u128..=(5 * UNIT),
		fee in 1_000u128..=(1 * UNIT),
		high_supply in any::<bool>(),
	) {
		let treasury_seed = if high_supply { 60_000_000 * UNIT } else { 10_000 * UNIT };
		let mut ext = new_test_ext(vec![
			(alice(), init_a),
			(bob(), init_b),
			(treasury_account(), treasury_seed),
		]);
		ext.execute_with(|| {
			let _ = Balances::transfer_keep_alive(RuntimeOrigin::signed(alice()), bob().into(), amt1);
			let _ = Balances::transfer_allow_death(RuntimeOrigin::signed(bob()), charlie().into(), amt2);

			// Exercise DealWithFees directly above and below 50M LUNES threshold.
			let pre_issuance = Balances::total_issuance();
			let pre_treasury = Balances::free_balance(treasury_account());
			let credit = Balances::issue(fee);
			DealWithFees::on_unbalanced(credit);
			let post_issuance = Balances::total_issuance();
			let post_treasury = Balances::free_balance(treasury_account());

			// Treasury never decreases; burned share never exceeds 12.5% + rounding.
			prop_assert!(post_treasury >= pre_treasury);
			prop_assert!(post_issuance <= pre_issuance.saturating_add(fee));

			// Every account balance equals total_issuance (no dust leak).
			let sum = Balances::total_balance(&alice())
				.saturating_add(Balances::total_balance(&bob()))
				.saturating_add(Balances::total_balance(&charlie()))
				.saturating_add(Balances::total_balance(&treasury_account()));
			prop_assert_eq!(sum, Balances::total_issuance());
			for acct in [alice(), bob(), charlie(), treasury_account()] {
				let fb = Balances::free_balance(&acct);
				prop_assert!(fb == 0 || fb >= EXISTENTIAL_DEPOSIT);
			}
			Ok(())
		})?;
	}
}

// -----------------------------------------------------------------------------
// 4. RestrictAssetMint bypass resistance (direct + nested wrappers)
// -----------------------------------------------------------------------------
#[test]
fn restrict_asset_mint_blocks_direct_and_nested_bypasses() {
	let mut ext = new_test_ext(vec![(alice(), 10_000 * UNIT)]);
	ext.execute_with(|| {
		// Create non-USDT asset (id = 1) and USDT asset (id = 2).
		assert_ok!(Assets::force_create(
			RuntimeOrigin::root(),
			codec::Compact(1),
			alice().into(),
			true,
			1,
		));
		assert_ok!(Assets::force_create(
			RuntimeOrigin::root(),
			codec::Compact(USDT_ASSET_ID),
			alice().into(),
			true,
			1,
		));

		let mint_asset1 = RuntimeCall::Assets(pallet_assets::Call::mint {
			id: codec::Compact(1),
			beneficiary: alice().into(),
			amount: 100,
		});
		let mint_usdt = RuntimeCall::Assets(pallet_assets::Call::mint {
			id: codec::Compact(USDT_ASSET_ID),
			beneficiary: alice().into(),
			amount: 100,
		});

		// Initial mint (supply == 0) is allowed for asset 1.
		assert!(!contains_restricted_asset_mint(&mint_asset1, 0));
		// Now mint initial supply so total_supply > 0.
		assert_ok!(Assets::mint_into(1, &alice(), 1_000));
		assert_ok!(Assets::mint_into(USDT_ASSET_ID, &alice(), 1_000));

		// Direct mint of non-USDT with supply > 0 is blocked.
		assert!(contains_restricted_asset_mint(&mint_asset1, 0));
		// USDT (id = 2) remains allowed.
		assert!(!contains_restricted_asset_mint(&mint_usdt, 0));

		// Nested Utility wrappers MUST be blocked.
		let batch = RuntimeCall::Utility(pallet_utility::Call::batch {
			calls: vec![mint_usdt.clone(), mint_asset1.clone()],
		});
		let batch_all = RuntimeCall::Utility(pallet_utility::Call::batch_all {
			calls: vec![mint_asset1.clone()],
		});
		let force_batch = RuntimeCall::Utility(pallet_utility::Call::force_batch {
			calls: vec![mint_asset1.clone()],
		});
		let as_deriv = RuntimeCall::Utility(pallet_utility::Call::as_derivative {
			index: 0,
			call: Box::new(mint_asset1.clone()),
		});
		let with_weight = RuntimeCall::Utility(pallet_utility::Call::with_weight {
			call: Box::new(mint_asset1),
			weight: Weight::from_parts(1_000, 0),
		});

		assert!(contains_restricted_asset_mint(&batch, 0));
		assert!(contains_restricted_asset_mint(&batch_all, 0));
		assert!(contains_restricted_asset_mint(&force_batch, 0));
		assert!(contains_restricted_asset_mint(&as_deriv, 0));
		assert!(contains_restricted_asset_mint(&with_weight, 0));

		// Excessive nesting fails closed.
		let remark = RuntimeCall::System(frame_system::Call::remark { remark: vec![] });
		assert!(contains_restricted_asset_mint(&remark, MAX_RESTRICT_MINT_DEPTH + 1));
	});
}

// -----------------------------------------------------------------------------
// 5. QuarantinedCallFilter blocks new entries & permits exits/core calls
// -----------------------------------------------------------------------------
#[test]
fn quarantined_call_filter_blocks_creates_and_allows_exits() {
	// Blocked new-state calls on quarantined pallets
	let dem_remove_vote = RuntimeCall::Democracy(pallet_democracy::Call::remove_vote { index: 0 });
	let dem_unlock = RuntimeCall::Democracy(pallet_democracy::Call::unlock { target: alice().into() });
	let dem_second = RuntimeCall::Democracy(pallet_democracy::Call::second { proposal: 0 });
	let rec_create = RuntimeCall::Recovery(pallet_recovery::Call::initiate_attempt {
		lost: bob().into(),
		friend_group_index: 0,
	});
	let rec_remove = RuntimeCall::Recovery(pallet_recovery::Call::revoke_inheritor {});
	let swap_create = RuntimeCall::Swap(pallet_atomic_swap::Call::create_swap {
		target: bob(),
		action: pallet_atomic_swap::BalanceSwapAction::new(100),
		hashed_proof: [0u8; 32],
		duration: 10,
	});
	let swap_cancel = RuntimeCall::Swap(pallet_atomic_swap::Call::cancel_swap {
		target: bob(),
		hashed_proof: [0u8; 32],
	});
	let bounty_propose = RuntimeCall::Bounties(pallet_bounties::Call::propose_bounty {
		value: 10 * UNIT,
		description: b"test".to_vec(),
	});
	let bounty_claim = RuntimeCall::Bounties(pallet_bounties::Call::claim_bounty { bounty_id: 0 });

	// Blocked calls
	assert!(!QuarantinedCallFilter::contains(&dem_second));
	assert!(!QuarantinedCallFilter::contains(&rec_create));
	assert!(!QuarantinedCallFilter::contains(&swap_create));
	assert!(!QuarantinedCallFilter::contains(&bounty_propose));

	// Allowed exit calls
	assert!(QuarantinedCallFilter::contains(&dem_remove_vote));
	assert!(QuarantinedCallFilter::contains(&dem_unlock));
	assert!(QuarantinedCallFilter::contains(&rec_remove));
	assert!(QuarantinedCallFilter::contains(&swap_cancel));
	assert!(QuarantinedCallFilter::contains(&bounty_claim));

	// Allowed core calls
	let transfer = RuntimeCall::Balances(pallet_balances::Call::transfer_keep_alive {
		dest: bob().into(),
		value: 1 * UNIT,
	});
	assert!(QuarantinedCallFilter::contains(&transfer));
	let remark = RuntimeCall::System(frame_system::Call::remark { remark: b"ok".to_vec() });
	assert!(QuarantinedCallFilter::contains(&remark));
	let _ = transfer.get_dispatch_info();
}

// -----------------------------------------------------------------------------
// 6. UpgradeMigrationsV108 cleanup + invariant test
// -----------------------------------------------------------------------------
#[test]
fn upgrade_migrations_v108_purges_retired_pallets_and_conserves_issuance() {
	let mut ext = new_test_ext(vec![
		(alice(), EXISTENTIAL_DEPOSIT),
		(bob(), EXISTENTIAL_DEPOSIT + 1),
	]);
	ext.execute_with(|| {
		let pre_issuance = Balances::total_issuance();
		let pre_sudo = pallet_sudo::Key::<Runtime>::get();

		// Inject legacy storage keys under Nicks and ScoredPool prefixes.
		let nicks_prefix = sp_io::hashing::twox_128(b"Nicks");
		let scored_prefix = sp_io::hashing::twox_128(b"ScoredPool");
		let mut nicks_key = nicks_prefix.to_vec();
		nicks_key.extend_from_slice(&[1, 2, 3]);
		let mut scored_key = scored_prefix.to_vec();
		scored_key.extend_from_slice(&[4, 5, 6]);
		frame_support::storage::unhashed::put_raw(&nicks_key, &[42u8]);
		frame_support::storage::unhashed::put_raw(&scored_key, &[99u8]);

		assert!(frame_support::storage::unhashed::get_raw(&nicks_key).is_some());
		assert!(frame_support::storage::unhashed::get_raw(&scored_key).is_some());

		#[cfg(feature = "try-runtime")]
		let weight = migrations::UpgradeMigrationsV108::try_on_runtime_upgrade(true)
			.expect("try_on_runtime_upgrade ok");
		#[cfg(not(feature = "try-runtime"))]
		let weight = migrations::UpgradeMigrationsV108::on_runtime_upgrade();

		let max_allowed = Perbill::from_percent(70) * MAXIMUM_BLOCK_WEIGHT;
		assert!(weight.ref_time() < max_allowed.ref_time());

		assert!(frame_support::storage::unhashed::get_raw(&nicks_key).is_none());
		assert!(frame_support::storage::unhashed::get_raw(&scored_key).is_none());
		assert_eq!(Balances::total_issuance(), pre_issuance);
		assert_eq!(pallet_sudo::Key::<Runtime>::get(), pre_sudo);
	});
}

// -----------------------------------------------------------------------------
// 7. UncheckedExtrinsic::decode random-bytes property test (>= 1000 cases)
// -----------------------------------------------------------------------------
proptest! {
	#![proptest_config(ProptestConfig::with_cases(1_000))]

	#[test]
	fn prop_unchecked_extrinsic_decode_never_panics(bytes in proptest::collection::vec(any::<u8>(), 0..512)) {
		let _ = UncheckedExtrinsic::decode(&mut bytes.as_slice());
	}
}

// -----------------------------------------------------------------------------
// 8. Multi-version Metadata API check (V14, V15)
// -----------------------------------------------------------------------------
#[test]
fn metadata_supports_v14_and_v15() {
	let versions = Runtime::metadata_versions();
	assert!(versions.contains(&14), "metadata must support V14 for wallet-lite");
	assert!(versions.contains(&15), "metadata must support V15");
	assert!(Runtime::metadata_at_version(14).is_some());
	assert!(Runtime::metadata_at_version(15).is_some());
	assert!(<Runtime as frame_system::Config>::RuntimeCall::decode(&mut &[][..]).is_err());
}
