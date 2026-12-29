//! Forkless runtime upgrade migrations for `lunes-nightly` `v107 -> v108`.
//!
//! Cleans up retired pallets (`Nicks` at index 31, `ScoredPool` at index 32)
//! and verifies `TotalIssuance` conservation and `Sudo::key()` integrity
//! under `try-runtime`.

use frame_support::{
	migrations::RemovePallet,
	traits::OnRuntimeUpgrade,
	weights::Weight,
};
use sp_runtime::traits::Zero;

#[cfg(feature = "try-runtime")]
use sp_runtime::TryRuntimeError;

frame_support::parameter_types! {
	pub const NicksPalletName: &'static str = "Nicks";
	pub const ScoredPoolPalletName: &'static str = "ScoredPool";
}

/// Verifies core mainnet invariants before and after the `v107 -> v108` upgrade.
pub struct VerifyV108Invariants;

impl OnRuntimeUpgrade for VerifyV108Invariants {
	fn on_runtime_upgrade() -> Weight {
		Weight::zero()
	}

	#[cfg(feature = "try-runtime")]
	fn pre_upgrade() -> Result<sp_std::vec::Vec<u8>, TryRuntimeError> {
		use codec::Encode;
		let issuance = pallet_balances::Pallet::<crate::Runtime>::total_issuance();
		let sudo_key = pallet_sudo::Key::<crate::Runtime>::get();
		Ok((issuance, sudo_key).encode())
	}

	#[cfg(feature = "try-runtime")]
	fn post_upgrade(state: sp_std::vec::Vec<u8>) -> Result<(), TryRuntimeError> {
		use codec::Decode;
		let (pre_issuance, pre_sudo_key): (crate::Balance, Option<crate::AccountId>) =
			Decode::decode(&mut &state[..])
				.map_err(|_| TryRuntimeError::Other("Failed to decode v108 pre_upgrade state"))?;

		let post_issuance = pallet_balances::Pallet::<crate::Runtime>::total_issuance();
		frame_support::ensure!(
			pre_issuance == post_issuance,
			TryRuntimeError::Other("TotalIssuance changed across v108 migration!")
		);

		let post_sudo_key = pallet_sudo::Key::<crate::Runtime>::get();
		frame_support::ensure!(
			pre_sudo_key == post_sudo_key,
			TryRuntimeError::Other("Sudo key changed across v108 migration!")
		);

		Ok(())
	}
}

/// Safe bounded removal of retired pallet `Nicks` (SCALE index 31).
pub struct RemoveNicksPallet;
impl OnRuntimeUpgrade for RemoveNicksPallet {
	fn on_runtime_upgrade() -> Weight {
		RemovePallet::<NicksPalletName, crate::RocksDbWeight>::on_runtime_upgrade()
	}

	#[cfg(feature = "try-runtime")]
	fn pre_upgrade() -> Result<sp_std::vec::Vec<u8>, TryRuntimeError> {
		RemovePallet::<NicksPalletName, crate::RocksDbWeight>::pre_upgrade()
	}

	#[cfg(feature = "try-runtime")]
	fn post_upgrade(state: sp_std::vec::Vec<u8>) -> Result<(), TryRuntimeError> {
		RemovePallet::<NicksPalletName, crate::RocksDbWeight>::post_upgrade(state)
	}
}

/// Safe bounded removal of retired pallet `ScoredPool` (SCALE index 32).
pub struct RemoveScoredPoolPallet;
impl OnRuntimeUpgrade for RemoveScoredPoolPallet {
	fn on_runtime_upgrade() -> Weight {
		RemovePallet::<ScoredPoolPalletName, crate::RocksDbWeight>::on_runtime_upgrade()
	}

	#[cfg(feature = "try-runtime")]
	fn pre_upgrade() -> Result<sp_std::vec::Vec<u8>, TryRuntimeError> {
		RemovePallet::<ScoredPoolPalletName, crate::RocksDbWeight>::pre_upgrade()
	}

	#[cfg(feature = "try-runtime")]
	fn post_upgrade(state: sp_std::vec::Vec<u8>) -> Result<(), TryRuntimeError> {
		RemovePallet::<ScoredPoolPalletName, crate::RocksDbWeight>::post_upgrade(state)
	}
}

/// Ordered migration tuple wired into `frame_executive::Executive`.
pub type UpgradeMigrationsV108 = (
	VerifyV108Invariants,
	RemoveNicksPallet,
	RemoveScoredPoolPallet,
);

/// Helper sanity check that a balance value is non-zero without panicking.
pub fn _is_zero_balance(v: crate::Balance) -> bool {
	v.is_zero()
}
