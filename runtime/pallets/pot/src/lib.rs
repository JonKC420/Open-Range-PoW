#![cfg_attr(not(feature = "std"), no_std)]

pub use pallet::*;

#[frame_support::pallet]
pub mod pallet {
    use frame_support::{
        pallet_prelude::*,
        traits::{Currency, ExistenceRequirement},
    };
    use frame_system::{ensure_root, pallet_prelude::*};

    /// Balance type alias based on the runtime's Currency implementation.
    pub type BalanceOf<T> =
        <<T as Config>::Currency as Currency<<T as frame_system::Config>::AccountId>>::Balance;

    #[pallet::config]
    pub trait Config: frame_system::Config {
        /// The overarching event type.
        type RuntimeEvent: From<Event<Self>> + IsType<<Self as frame_system::Config>::RuntimeEvent>;

        /// Balances or any fungible currency.
        type Currency: Currency<Self::AccountId>;

        /// Miner pot account ID (50% of fees).
        #[pallet::constant]
        type MinerPotAccount: Get<Self::AccountId>;

        /// Staking pot account ID (25% of fees).
        #[pallet::constant]
        type StakingPotAccount: Get<Self::AccountId>;
    }

    #[pallet::pallet]
    pub struct Pallet<T>(_);

    // No storage needed – we just read live balances.

    #[pallet::call]
    impl<T: Config> Pallet<T> {
        /// Anyone can call this; emits an event with miner & staking pot balances.
        #[pallet::call_index(0)]
        #[pallet::weight(10_000)]
        pub fn read_pots(origin: OriginFor<T>) -> DispatchResult {
            // Any signed account can call this
            let _who = ensure_signed(origin)?;

            let miner = T::MinerPotAccount::get();
            let staking = T::StakingPotAccount::get();

            let miner_balance = T::Currency::free_balance(&miner);
            let staking_balance = T::Currency::free_balance(&staking);

            Self::deposit_event(Event::PotBalances {
                miner_balance,
                staking_balance,
            });

            Ok(())
        }

        /// Payout from the miner pot **to a target account**.
        ///
        /// Must be called by Root (so you use sudo.sudo(...) from the UI).
        #[pallet::call_index(1)]
        #[pallet::weight(10_000)]
        pub fn payout_miner_pot(
            origin: OriginFor<T>,
            to: T::AccountId,
            amount: BalanceOf<T>,
        ) -> DispatchResult {
            // Only ROOT (sudo) can call this.
            ensure_root(origin)?;

            let pot = T::MinerPotAccount::get();

            // Make sure the pot has enough balance.
            ensure!(
                T::Currency::free_balance(&pot) >= amount,
                Error::<T>::InsufficientPotBalance
            );

            // 🔥 IMPORTANT:
            // Transfer FROM pot -> TO recipient (this DECREASES pot, INCREASES user).
            T::Currency::transfer(
                &pot,
                &to,
                amount,
                ExistenceRequirement::AllowDeath,
            )?;

            Self::deposit_event(Event::MinerPotPayout { to, amount });

            Ok(())
        }

        /// Payout from the staking pot **to a target account**.
        ///
        /// Must be called by Root (so you use sudo.sudo(...) from the UI).
        #[pallet::call_index(2)]
        #[pallet::weight(10_000)]
        pub fn payout_staking_pot(
            origin: OriginFor<T>,
            to: T::AccountId,
            amount: BalanceOf<T>,
        ) -> DispatchResult {
            // Only ROOT (sudo) can call this.
            ensure_root(origin)?;

            let pot = T::StakingPotAccount::get();

            // Make sure the pot has enough balance.
            ensure!(
                T::Currency::free_balance(&pot) >= amount,
                Error::<T>::InsufficientPotBalance
            );

            // 🔥 Transfer FROM staking pot -> TO recipient.
            T::Currency::transfer(
                &pot,
                &to,
                amount,
                ExistenceRequirement::AllowDeath,
            )?;

            Self::deposit_event(Event::StakingPotPayout { to, amount });

            Ok(())
        }
    }

    #[pallet::event]
    #[pallet::generate_deposit(pub(super) fn deposit_event)]
    pub enum Event<T: Config> {
        /// Emitted when pot balances are read.
        PotBalances {
            miner_balance: BalanceOf<T>,
            staking_balance: BalanceOf<T>,
        },

        /// Emitted when the miner pot pays out.
        MinerPotPayout {
            to: T::AccountId,
            amount: BalanceOf<T>,
        },

        /// Emitted when the staking pot pays out.
        StakingPotPayout {
            to: T::AccountId,
            amount: BalanceOf<T>,
        },
    }

    #[pallet::error]
    pub enum Error<T> {
        /// Not enough balance in the requested pot.
        InsufficientPotBalance,
    }
}
