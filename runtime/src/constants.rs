//! A set of constant values used in the Lunes Nightly runtime.

/// Money matters.
pub mod currency {
	use node_primitives::Balance;

	/// 1 LUNES = 100_000_000 plancks (8 decimals).
	pub const UNIT: Balance = 100_000_000;
	pub const MILLIUNIT: Balance = 1_000_000;
	pub const MICROUNIT: Balance = 100_000;
	pub const NANOUNIT: Balance = 1_000;

	pub const MIN_VALIDATOR_BOND: Balance = 50_000 * UNIT;
	pub const MIN_NOMINATOR_BOND: Balance = 100 * UNIT;

	pub const TOTAL_INITIAL_ISSUANCE_LUNES: Balance = 200_000_000 * UNIT;
	pub const TOTAL_INITIAL_ISSUANCE_LUNES_TEST: Balance = 10_000_000_000 * UNIT;
	pub const INITIAL_COLLATOR_STAKING: Balance = 50_000 * UNIT;
	pub const TOKEN_DECIMALS: u32 = 8;
	pub const TOKEN: u128 = 10u128.pow(TOKEN_DECIMALS);
	pub const CONTRACT_DEPOSIT_PER_BYTE: Balance = 4 * (TOKEN / 10_000_000);

	pub const fn deposit(items: u32, bytes: u32) -> Balance {
		(items as Balance)
			.saturating_mul(15)
			.saturating_mul(UNIT)
			.saturating_add((bytes as Balance).saturating_mul(6).saturating_mul(UNIT))
	}
}

/// Time constants for Aura + GRANDPA consensus (6-second block time).
pub mod time {
	use node_primitives::{BlockNumber, Moment};

	/// Target block time in milliseconds. DO NOT change in a forkless upgrade.
	pub const MILLISECS_PER_BLOCK: Moment = 6000;
	pub const SECS_PER_BLOCK: Moment = MILLISECS_PER_BLOCK / 1000;

	/// Slot duration matches `MILLISECS_PER_BLOCK` for Aura consensus.
	/// DO NOT change in a forkless upgrade.
	pub const SLOT_DURATION: Moment = MILLISECS_PER_BLOCK;

	/// Epoch duration expressed in blocks (10 minutes).
	pub const EPOCH_DURATION_IN_BLOCKS: BlockNumber = 10 * MINUTES;

	/// Epoch duration in slots using pure integer arithmetic (no `f64`).
	/// Since `MILLISECS_PER_BLOCK == SLOT_DURATION`, slot count equals block count.
	pub const EPOCH_DURATION_IN_SLOTS: u64 =
		(EPOCH_DURATION_IN_BLOCKS as u64).saturating_mul(MILLISECS_PER_BLOCK) / SLOT_DURATION;

	/// Time units defined in number of blocks.
	pub const MINUTES: BlockNumber = 60 / (SECS_PER_BLOCK as BlockNumber);
	pub const HOURS: BlockNumber = MINUTES * 60;
	pub const DAYS: BlockNumber = HOURS * 24;
}
