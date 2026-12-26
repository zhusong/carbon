//! Pump AMM multi-hop, public layout at 639b87fb.
use solana_pubkey::Pubkey;
pub const SELECTOR: [u8; 8] = [43, 100, 73, 19, 233, 246, 111, 148];
#[derive(Clone, Copy, Debug)]
pub struct Hop {
    pub base: Pubkey,
    pub quote: Pubkey,
    pub pool: Pubkey,
    pub base_vault: Pubkey,
    pub quote_vault: Pubkey,
}
pub struct Route {
    pub input: u64,
    pub minimum_output: u64,
    pub hops: Vec<Hop>,
    pub user: Pubkey,
    pub source: Pubkey,
    pub destination: Pubkey,
    pub global_config: Pubkey,
    pub fee_config: Pubkey,
    pub volume: Pubkey,
    pub buyback: Pubkey,
    pub token: Pubkey,
    pub token_2022: Pubkey,
    pub system: Pubkey,
    pub event_authority: Pubkey,
    pub program: Pubkey,
    pub curve_program: Pubkey,
    pub curve_global: Pubkey,
    pub curve_fee: Pubkey,
    pub curve_event_authority: Pubkey,
}
impl Route {
    pub fn decode(data: &[u8], accounts: &[Pubkey]) -> Option<Self> {
        let (input, minimum_output) =
            borsh::from_slice::<(u64, u64)>(data.strip_prefix(&SELECTOR)?).ok()?;
        let &[user, source, destination, global_config, fee_config, volume, buyback, token, token_2022, system, event_authority, program, curve_program, curve_global, curve_fee, curve_event_authority, ref remaining @ ..] =
            accounts
        else {
            return None;
        };
        let (legs, tail) = remaining.as_chunks::<5>();
        if legs.is_empty() || !tail.is_empty() {
            return None;
        }
        let hops = legs
            .iter()
            .map(|&[base, quote, pool, base_vault, quote_vault]| Hop {
                base,
                quote,
                pool,
                base_vault,
                quote_vault,
            })
            .collect();
        Some(Self {
            input,
            minimum_output,
            hops,
            user,
            source,
            destination,
            global_config,
            fee_config,
            volume,
            buyback,
            token,
            token_2022,
            system,
            event_authority,
            program,
            curve_program,
            curve_global,
            curve_fee,
            curve_event_authority,
        })
    }
}
