//! Exact deployed RouteV2 subset for validating settlement.
//! IDL at slot 465587513. This revision appends the AMM to each swap event.
//! Never parse unknown step payloads as empty or accept a prefix as a complete route.
use borsh::BorshDeserialize;
use solana_pubkey::Pubkey;

pub const ROUTE_V2: [u8; 8] = [187, 100, 250, 204, 49, 196, 175, 20];
pub const SHARED_ACCOUNTS_ROUTE_V2: [u8; 8] = [209, 152, 83, 147, 124, 254, 216, 233];
const SWAPS: [u8; 16] = [
    228, 69, 165, 46, 81, 203, 154, 29, 152, 47, 78, 235, 192, 96, 110, 106,
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Venue {
    DlmmV2,
    PumpSwapSellV4,
    RaydiumClmm,
    DammV2,
}
pub struct Step {
    pub venue: Venue,
    pub bps: u16,
    pub input: u8,
    pub output: u8,
}
pub struct Route {
    pub input: u64,
    pub quoted_out: u64,
    pub slippage_bps: u16,
    pub platform_fee_bps: u16,
    pub positive_slippage_bps: u16,
    pub steps: Vec<Step>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Invalid {
    Header,
    Count,
    Variant(u8),
    Truncated,
    Slices,
    Cashback,
    Trailing,
}
impl Route {
    pub fn decode(data: &[u8]) -> Result<Self, Invalid> {
        let mut body = data.strip_prefix(&ROUTE_V2).ok_or(Invalid::Header)?;
        let (input, quoted_out, slippage_bps, platform_fee_bps, positive_slippage_bps, count) =
            <(u64, u64, u16, u16, u16, u32)>::deserialize(&mut body)
                .map_err(|_| Invalid::Header)?;
        let count = count as usize;
        if count == 0 || count > body.len() / 5 {
            return Err(Invalid::Count);
        }
        let mut steps = Vec::with_capacity(count);
        for _ in 0..count {
            let venue = match u8::deserialize(&mut body).map_err(|_| Invalid::Truncated)? {
                75 => {
                    if u32::deserialize(&mut body).map_err(|_| Invalid::Truncated)? != 0 {
                        return Err(Invalid::Slices);
                    }
                    Venue::DlmmV2
                }
                194 => {
                    if u8::deserialize(&mut body).map_err(|_| Invalid::Truncated)? != 0 {
                        return Err(Invalid::Cashback);
                    }
                    Venue::PumpSwapSellV4
                }
                40 => Venue::RaydiumClmm,
                108 => Venue::DammV2,
                v => return Err(Invalid::Variant(v)),
            };
            let (bps, input, output) =
                <(u16, u8, u8)>::deserialize(&mut body).map_err(|_| Invalid::Truncated)?;
            steps.push(Step {
                venue,
                bps,
                input,
                output,
            });
        }
        if !body.is_empty() {
            return Err(Invalid::Trailing);
        }
        Ok(Route {
            input,
            quoted_out,
            slippage_bps,
            platform_fee_bps,
            positive_slippage_bps,
            steps,
        })
    }
}
#[derive(BorshDeserialize)]
pub struct HopOutput {
    pub input_mint: Pubkey,
    pub input: u64,
    pub output_mint: Pubkey,
    pub output: u64,
    pub amm: Pubkey,
}
pub fn swaps(data: &[u8], count: usize) -> Option<Vec<HopOutput>> {
    let body = data.strip_prefix(&SWAPS)?;
    if count == 0
        || body.len() != count.checked_mul(112)?.checked_add(4)?
        || body[..4] != u32::try_from(count).ok()?.to_le_bytes()
    {
        return None;
    }
    Vec::<HopOutput>::try_from_slice(body).ok()
}
pub struct Accounts {
    pub user: Pubkey,
    pub source: Pubkey,
    pub destination: Pubkey,
    pub input_mint: Pubkey,
    pub output_mint: Pubkey,
    pub input_program: Pubkey,
    pub output_program: Pubkey,
    pub optional_destination: Pubkey,
    pub authority: Pubkey,
    pub program: Pubkey,
}
impl Accounts {
    pub fn parse(keys: &[Pubkey]) -> Option<Self> {
        let &[user, source, destination, input_mint, output_mint, input_program, output_program, optional_destination, authority, program, ..] =
            keys
        else {
            return None;
        };
        Some(Self {
            user,
            source,
            destination,
            input_mint,
            output_mint,
            input_program,
            output_program,
            optional_destination,
            authority,
            program,
        })
    }
}

pub struct Shared<T> {
    pub router: T,
    pub signer: T,
    pub src: T,
    pub router_in: T,
    pub router_out: T,
    pub dest: T,
    pub input: T,
    pub output: T,
    pub input_program: T,
    pub output_program: T,
}
impl<T: Copy> Shared<T> {
    pub fn parse(keys: &[T]) -> Option<Self> {
        let &[router, signer, src, router_in, router_out, dest, input, output, input_program, output_program, ..] =
            keys
        else {
            return None;
        };
        Some(Self {
            router,
            signer,
            src,
            router_in,
            router_out,
            dest,
            input,
            output,
            input_program,
            output_program,
        })
    }
}
