#![cfg_attr(not(feature = "std"), no_std)]

#[cfg(feature = "std")]
include!(concat!(env!("OUT_DIR"), "/wasm_binary.rs"));

pub mod apis;
#[cfg(feature = "runtime-benchmarks")]
mod benchmarks;
pub mod configs;

extern crate alloc;
use alloc::vec::Vec;

use sp_runtime::{
    generic, impl_opaque_keys,
    traits::{BlakeTwo256, IdentifyAccount, Verify},
    MultiAddress, MultiSignature,
};
use frame_support::{
    parameter_types,
    traits::{ConstU8, Currency, OnUnbalanced},
    PalletId,
};



use sp_runtime::traits::AccountIdConversion;

#[cfg(feature = "std")]
use sp_version::NativeVersion;
use sp_version::RuntimeVersion;


pub use frame_system::Call as SystemCall;
pub use pallet_balances::Call as BalancesCall;
pub use pallet_timestamp::Call as TimestampCall;
#[cfg(any(feature = "std", test))]
pub use sp_runtime::BuildStorage;

pub mod genesis_config_presets;

/// Opaque types. These are used by the CLI to instantiate machinery that don't need to know
/// the specifics of the runtime.
pub mod opaque {
	use super::*;
	use sp_runtime::{
		generic,
		traits::{BlakeTwo256, Hash as HashT},
	};

	pub use sp_runtime::OpaqueExtrinsic as UncheckedExtrinsic;

	/// Opaque block header type.
	pub type Header = generic::Header<BlockNumber, BlakeTwo256>;
	/// Opaque block type.
	pub type Block = generic::Block<Header, UncheckedExtrinsic>;
	/// Opaque block identifier type.
	pub type BlockId = generic::BlockId<Block>;
	/// Opaque block hash type.
	pub type Hash = <BlakeTwo256 as HashT>::Output;
}

impl_opaque_keys! {
	pub struct SessionKeys {
		pub aura: Aura,
		pub grandpa: Grandpa,
	}
}

// Runtime versioning
#[sp_version::runtime_version]
pub const VERSION: RuntimeVersion = RuntimeVersion {
	spec_name: alloc::borrow::Cow::Borrowed("solochain-template-runtime"),
	impl_name: alloc::borrow::Cow::Borrowed("solochain-template-runtime"),
	authoring_version: 1,
	spec_version: 100,
	impl_version: 1,
	apis: apis::RUNTIME_API_VERSIONS,
	transaction_version: 1,
	system_version: 1,
};

mod block_times {
	/// Block time in milliseconds.
	/// Set to 3000 = 3 second average block time.
	pub const MILLI_SECS_PER_BLOCK: u64 = 3000;

	/// Aura slot duration – usually same as block time.
	pub const SLOT_DURATION: u64 = MILLI_SECS_PER_BLOCK;
}
pub use block_times::*;


// Time is measured by number of blocks.
pub const MINUTES: BlockNumber = 60_000 / (MILLI_SECS_PER_BLOCK as BlockNumber);
pub const HOURS: BlockNumber = MINUTES * 60;
pub const DAYS: BlockNumber = HOURS * 24;

pub const BLOCK_HASH_COUNT: BlockNumber = 2400;

// Unit = the base number of indivisible units for balances
pub const UNIT: Balance = 1_000_000_000_000;
pub const MILLI_UNIT: Balance = 1_000_000_000;
pub const MICRO_UNIT: Balance = 1_000_000;

/// Existential deposit.
pub const EXISTENTIAL_DEPOSIT: Balance = MILLI_UNIT;

#[cfg(feature = "std")]
pub fn native_version() -> NativeVersion {
	NativeVersion { runtime_version: VERSION, can_author_with: Default::default() }
}

/// Alias to 512-bit hash when used in the context of a transaction signature on the chain.
pub type Signature = MultiSignature;

/// Some way of identifying an account on the chain.
pub type AccountId = <<Signature as Verify>::Signer as IdentifyAccount>::AccountId;

/// Balance of an account.
pub type Balance = u128;

/// Index of a transaction in the chain.
pub type Nonce = u32;

/// A hash of some data used by the chain.
pub type Hash = sp_core::H256;

/// An index to a block.
pub type BlockNumber = u32;

/// The address format for describing accounts.
pub type Address = MultiAddress<AccountId, ()>;

/// Block header type as expected by this runtime.
pub type Header = generic::Header<BlockNumber, BlakeTwo256>;

/// Block type as expected by this runtime.
pub type Block = generic::Block<Header, UncheckedExtrinsic>;

/// A Block signed with a Justification
pub type SignedBlock = generic::SignedBlock<Block>;

/// BlockId type as expected by this runtime.
pub type BlockId = generic::BlockId<Block>;

/// The `TransactionExtension` to the basic transaction logic.
pub type TxExtension = (
	frame_system::CheckNonZeroSender<Runtime>,
	frame_system::CheckSpecVersion<Runtime>,
	frame_system::CheckTxVersion<Runtime>,
	frame_system::CheckGenesis<Runtime>,
	frame_system::CheckEra<Runtime>,
	frame_system::CheckNonce<Runtime>,
	frame_system::CheckWeight<Runtime>,
	pallet_transaction_payment::ChargeTransactionPayment<Runtime>,
	frame_metadata_hash_extension::CheckMetadataHash<Runtime>,
	frame_system::WeightReclaim<Runtime>,
);

/// Unchecked extrinsic type as expected by this runtime.
pub type UncheckedExtrinsic =
	generic::UncheckedExtrinsic<Address, RuntimeCall, Signature, TxExtension>;

/// The payload being signed in transactions.
pub type SignedPayload = generic::SignedPayload<RuntimeCall, TxExtension>;

/// All migrations of the runtime, aside from the ones declared in the pallets.
#[allow(unused_parens)]
type Migrations = ();

/// Executive: handles dispatch to the various modules.
pub type Executive = frame_executive::Executive<
	Runtime,
	Block,
	frame_system::ChainContext<Runtime>,
	Runtime,
	AllPalletsWithSystem,
	Migrations,
>;
// === 50 / 25 / 25 FEE ECONOMICS ============================================

/// Negative imbalance type produced when fees are withdrawn.
pub type NegativeImbalance =
    <Balances as Currency<AccountId>>::NegativeImbalance;

/// PalletIds used as seeds to derive fee pot accounts.
parameter_types! {
    pub const MinerPotPalletId: PalletId = PalletId(*b"opr/minr");
    pub const StakingPotPalletId: PalletId = PalletId(*b"opr/stak");
}

/// Account where the miners' 50% fee share accumulates.
pub struct MinerPotAccount;
impl MinerPotAccount {
    pub fn account() -> AccountId {
        MinerPotPalletId::get().into_account_truncating()
    }
}

// Implement `Get<AccountId>` so it can be used as a `#[pallet::constant]` in pallet_pot.
impl sp_core::Get<AccountId> for MinerPotAccount {
    fn get() -> AccountId {
        Self::account()
    }
}

/// Account where the stakers' 25% fee share accumulates.
pub struct StakingPotAccount;
impl StakingPotAccount {
    pub fn account() -> AccountId {
        StakingPotPalletId::get().into_account_truncating()
    }
}

impl sp_core::Get<AccountId> for StakingPotAccount {
    fn get() -> AccountId {
        Self::account()
    }
}

/// Handles how transaction fees are distributed:
/// - 50% -> miner pot account
/// - 25% -> burned
/// - 25% -> staking pot account
pub struct DealWithFees;

impl OnUnbalanced<NegativeImbalance> for DealWithFees {
    fn on_unbalanced(amount: NegativeImbalance) {
        // Bring the imbalance trait into scope so we can call `ration`.
        use frame_support::traits::tokens::imbalance::Imbalance as _;

        // Split total imbalance: 50% miner pot, 50% for burn + staking.
        let (to_miner, rest) = amount.ration(50, 50);
        // Split remaining 50% equally: 25% burn, 25% staking.
        let (to_burn, to_staking) = rest.ration(1, 1);

        // 1) Send 50% to the miner pot account.
        let miner_account = MinerPotAccount::account();
        Balances::resolve_creating(&miner_account, to_miner);

        // 2) Burn: dropping the imbalance reduces total issuance.
        drop(to_burn);

        // 3) Send 25% to the staking pot account.
        let staking_account = StakingPotAccount::account();
        Balances::resolve_creating(&staking_account, to_staking);
    }
}

// ===========================================================================


// Create the runtime by composing the FRAME pallets that were previously configured.
#[frame_support::runtime]
mod runtime {
	#[runtime::runtime]
	#[runtime::derive(
		RuntimeCall,
		RuntimeEvent,
		RuntimeError,
		RuntimeOrigin,
		RuntimeFreezeReason,
		RuntimeHoldReason,
		RuntimeSlashReason,
		RuntimeLockId,
		RuntimeTask,
		RuntimeViewFunction
	)]
	pub struct Runtime;

	#[runtime::pallet_index(0)]
	pub type System = frame_system;

	#[runtime::pallet_index(1)]
	pub type Timestamp = pallet_timestamp;

	#[runtime::pallet_index(2)]
	pub type Aura = pallet_aura;

	#[runtime::pallet_index(3)]
	pub type Grandpa = pallet_grandpa;

	#[runtime::pallet_index(4)]
	pub type Balances = pallet_balances;

	#[runtime::pallet_index(5)]
	pub type TransactionPayment = pallet_transaction_payment;

	#[runtime::pallet_index(6)]
	pub type Sudo = pallet_sudo;

	// Include the custom logic from the pallet-template in the runtime.
	#[runtime::pallet_index(7)]
	pub type Template = pallet_template;

	#[runtime::pallet_index(8)]
	pub type Pot = pallet_pot;

}

// === Pot Pallet Config Implementation ===
impl pallet_pot::Config for Runtime {
    type RuntimeEvent = RuntimeEvent;
    type Currency = Balances;
    type MinerPotAccount = crate::MinerPotAccount;
    type StakingPotAccount = crate::StakingPotAccount;
}
