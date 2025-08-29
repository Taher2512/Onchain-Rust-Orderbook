use borsh::{BorshDeserialize, BorshSerialize};
use solana_program::{
    account_info::{
        next_account_info,
        AccountInfo
    },
    entrypoint,
    entrypoint::{
        ProgramResult
    },
    msg,
    program_error::ProgramError,
    program_pack::{Pack, Sealed},
    pubkey::Pubkey,
    rent::Rent,
    sysvar::Sysvar,
};

entrypoint!(process_instruction);

#[derive(BorshSerialize, BorshDeserialize, Debug)]
pub struct Market {
    pub is_initialized: bool,
    pub base_mint: Pubkey,
    pub quote_mint: Pubkey,
    pub base_vault: Pubkey,
    pub quote_vault: Pubkey,
    pub authority: Pubkey,
    pub tick_size: u64,
    pub min_order_size: u64,
}

impl Sealed for Market {}

impl Pack for Market {
    const LEN: usize = 1 + 32 + 32 + 32 + 32 + 32 + 8 + 8;

    fn pack_into_slice(&self, dst: &mut [u8]) {
        let mut data = Vec::new();
        self.serialize(&mut data).unwrap();
        dst[..data.len()].copy_from_slice(&data);
    }

    fn unpack_from_slice(src: &[u8]) -> Result<Self, ProgramError> {
        Self::try_from_slice(src).map_err(|_| ProgramError::InvalidAccountData)
    }
}

#[derive(BorshSerialize, BorshDeserialize, Debug)]
pub enum OrderbookInstruction {
    InitializeMarket {
        tick_size: u64,
        min_order_size: u64,
    },
}

pub fn process_instruction(
    program_id: &Pubkey,
    accounts: &[AccountInfo],
    instruction_data: &[u8],
) -> ProgramResult {
    let instruction = OrderbookInstruction::try_from_slice(instruction_data)
        .map_err(|_| ProgramError::InvalidInstructionData)?;

    match instruction {
        OrderbookInstruction::InitializeMarket { tick_size, min_order_size } => {
            msg!("Initializing market with tick size: {} and min order size: {}", tick_size, min_order_size);
            process_initialize_market(program_id, accounts, tick_size, min_order_size)
        }
    };

    Ok(())
}

pub fn process_initialize_market(
    program_id: &Pubkey,
    accounts: &[AccountInfo],
    tick_size: u64,
    min_order_size: u64,
) -> ProgramResult {
    let account_iter = &mut accounts.iter();

    let market_account = next_account_info(account_iter)?;
    let base_mint_account = next_account_info(account_iter)?;
    let quote_mint_account = next_account_info(account_iter)?;
    let base_vault = next_account_info(account_iter)?;
    let quote_vault = next_account_info(account_iter)?;
    let authority = next_account_info(account_iter)?;
    let rent_account = next_account_info(account_iter)?;

    if market_account.owner != program_id {
        return Err(ProgramError::IncorrectProgramId);
    }

    if !authority.is_signer {
        return Err(ProgramError::MissingRequiredSignature);
    }

    let mut market_data = Market::unpack_from_slice(&market_account.data.borrow())?;
    if market_data.is_initialized {
        return Err(ProgramError::AccountAlreadyInitialized);
    }

    let rent = Rent::from_account_info(rent_account)?;
    if !rent.is_exempt(market_account.lamports(), market_account.data_len()) {
        return Err(ProgramError::AccountNotRentExempt);
    }

    if tick_size == 0 {
        msg!("Tick size must be greater than zero");
        return Err(ProgramError::InvalidArgument);
    }

    if min_order_size == 0 {
        msg!("Minimum order size must be greater than zero");
        return Err(ProgramError::InvalidArgument);
    }

    market_data.is_initialized = true;
    market_data.base_mint = *base_mint_account.key;
    market_data.quote_mint = *quote_mint_account.key;
    market_data.base_vault = *base_vault.key;
    market_data.quote_vault = *quote_vault.key;
    market_data.authority = *authority.key;
    market_data.tick_size = tick_size;
    market_data.min_order_size = min_order_size;

    market_data.pack_into_slice(&mut market_account.data.borrow_mut());

    msg!("Market initialized successfully");
    msg!("Base mint: {}", base_mint_account.key);
    msg!("Quote mint: {}", quote_mint_account.key);
    msg!("Base vault: {}", base_vault.key);
    msg!("Quote vault: {}", quote_vault.key);
    msg!("Authority: {}", authority.key);
    msg!("Tick size: {}", tick_size);
    msg!("Min order size: {}", min_order_size);

    Ok(())
}