//! Exact CPI bodies from the deployed proVF4 router.
use borsh::BorshDeserialize;
pub const ANCHOR_EVENT: [u8; 8] = [0xe4, 0x45, 0xa5, 0x2e, 0x51, 0xcb, 0x9a, 0x1d];
const SWAP_EVENT: [u8; 8] = [0x40, 0xc6, 0xcd, 0xe8, 0x26, 0x08, 0x71, 0xe2];
// This deployed program emits a different discriminator from the Carbon OKX decoder.
const ORDER_EVENT: [u8; 8] = [0x0c, 0x86, 0x26, 0x5d, 0xa7, 0x97, 0x2a, 0x45];

#[derive(BorshDeserialize)]
pub struct Swap {
    pub dex: u8,
    pub amount_in: u64,
    pub amount_out: u64,
}

#[derive(BorshDeserialize)]
pub struct Order {
    pub _order_id: u64,
    pub input: [u8; 32],
    pub output: [u8; 32],
    pub sender: [u8; 32],
    pub recipient: [u8; 32],
    pub principal: u64,
    pub debit: u64,
    pub received: u64,
    pub input_fee: bool,
    pub _commission_rate: u32,
    pub fee: u64,
    pub fee_account: [u8; 32],
    // Only the captured commission-only format is supported. Platform/trim
    // rate, amount and destination must all be empty to use this cost split.
    pub other_fees: [u8; 83],
}

pub const SWAP_TOC: [u8; 8] = [187, 201, 212, 51, 16, 155, 236, 60];
pub const SWAP_TOB: [u8; 8] = [170, 41, 85, 177, 132, 80, 31, 53];
fn payload<'a>(data: &'a [u8], tag: &[u8; 8]) -> Option<&'a [u8]> {
    data.strip_prefix(&ANCHOR_EVENT)?.strip_prefix(tag)
}
impl Swap {
    pub fn decode(data: &[u8]) -> Option<Self> {
        Self::try_from_slice(payload(data, &SWAP_EVENT)?).ok()
    }
    pub fn pump_multi_hop(data: &[u8]) -> Option<(u64, u64)> {
        let [0x96, 2 | 3, amounts @ ..] = payload(data, &SWAP_EVENT)? else {
            return None;
        };
        borsh::from_slice(amounts).ok()
    }
}
impl Order {
    pub fn decode(data: &[u8]) -> Option<Self> {
        Self::try_from_slice(payload(data, &ORDER_EVENT)?).ok()
    }
}
pub struct Accounts {
    pub signer: u8,
    pub src: u8,
    pub dest: u8,
    pub input: u8,
    pub output: u8,
    pub fee_acc: u8,
    pub fee_recipient: u8,
    pub router: u8,
    pub router_in: u8,
    pub router_out: u8,
    pub spl: u8,
    pub base_program: u8,
}
impl Accounts {
    pub fn parse(keys: &[u8]) -> Option<Self> {
        let &[signer, src, dest, input, output, fee_acc, fee_recipient, router, router_in, router_out, spl, base_program, ..] =
            keys
        else {
            return None;
        };
        Some(Self {
            signer,
            src,
            dest,
            input,
            output,
            fee_acc,
            fee_recipient,
            router,
            router_in,
            router_out,
            spl,
            base_program,
        })
    }
}

pub struct Sale<T> {
    pub signer: T,
    pub sold: T,
    pub payout: T,
    pub base: T,
    pub payout_mint: T,
    pub _fee: T,
    pub fee_recipient: T,
    pub router: T,
}
impl<T: Copy> Sale<T> {
    pub fn parse(keys: &[T]) -> Option<Self> {
        let &[signer, sold, payout, base, payout_mint, _fee, fee_recipient, router, ..] = keys
        else {
            return None;
        };
        Some(Self {
            signer,
            sold,
            payout,
            base,
            payout_mint,
            _fee,
            fee_recipient,
            router,
        })
    }
}
