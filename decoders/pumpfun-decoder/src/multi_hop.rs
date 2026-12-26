//! Ordered CPI account roles. Do not infer the number of hops from events.
pub const SELECTOR: [u8; 8] = [225, 154, 117, 22, 215, 86, 246, 103];
/// Selector-only scan. Keep short candidates visible until the input is checked.
pub fn is_call(data: &[u8]) -> bool {
    data.starts_with(&SELECTOR)
}

/// The native buyback self-CPI has no event body. An emitted event is a
/// separate instruction and must never count as a buyback.
pub struct NativeBuyback {
    pub authority: u8,
    pub curve: u8,
    pub recipient: u8,
}
impl NativeBuyback {
    pub fn decode(data: &[u8], accounts: &[u8]) -> Option<Self> {
        if data != crate::EVENT_CPI {
            return None;
        }
        let &[authority, curve, recipient] = accounts else {
            return None;
        };
        Some(Self {
            authority,
            curve,
            recipient,
        })
    }
}

pub struct Header<T> {
    pub global: T,
    pub fee_config: T,
    pub amm_config: T,
    pub user: T,
    pub input_authority: T,
    pub source: T,
    pub destination: T,
    pub buyback: T,
    pub token: T,
    pub token_2022: T,
    pub system: T,
    pub event_authority: T,
    pub program: T,
}
impl<T: Copy> Header<T> {
    pub fn ordered(&self) -> [T; 13] {
        [
            self.global,
            self.fee_config,
            self.amm_config,
            self.user,
            self.input_authority,
            self.source,
            self.destination,
            self.buyback,
            self.token,
            self.token_2022,
            self.system,
            self.event_authority,
            self.program,
        ]
    }
}
pub struct Call<'a, T = u8> {
    pub user: T,
    pub header: Header<T>,
    pub legs: &'a [[T; 5]],
}
impl<'a, T: Copy> Call<'a, T> {
    pub fn parse(accounts: &'a [T]) -> Option<Self> {
        let &[global, fee_config, amm_config, user, input_authority, source, destination, buyback, token, token_2022, system, event_authority, program, ref remaining @ ..] =
            accounts
        else {
            return None;
        };
        let (legs, tail) = remaining.as_chunks::<5>();
        if legs.is_empty() || !tail.is_empty() {
            return None;
        }
        Some(Self {
            user,
            header: Header {
                global,
                fee_config,
                amm_config,
                user,
                input_authority,
                source,
                destination,
                buyback,
                token,
                token_2022,
                system,
                event_authority,
                program,
            },
            legs,
        })
    }
}

pub fn matches_legs(
    accounts: &[u8],
    keys: &[solana_pubkey::Pubkey],
    user: solana_pubkey::Pubkey,
    expected: impl ExactSizeIterator<Item = [solana_pubkey::Pubkey; 5]>,
) -> bool {
    let Some(row) = Call::parse(accounts) else {
        return false;
    };
    keys.get(row.user as usize) == Some(&user)
        && row.legs.len() == expected.len()
        && row.legs.iter().zip(expected).all(|(row, want)| {
            row.iter()
                .zip(want)
                .all(|(&i, p)| keys.get(i as usize) == Some(&p))
        })
}

/// The common header only proves input. Do not treat this as evidence
/// of a particular route shape or claim ownership of the trailing bytes.
pub fn input_prefix(data: &[u8]) -> Option<u64> {
    let body = data.strip_prefix(&SELECTOR)?;
    Some(u64::from_le_bytes(body.get(..8)?.try_into().ok()?))
}

/// Exact tags in the split-buy CPI. Bound the vector by the receipt
/// before reading it. This variant has no extensions.
pub struct TaggedInput<'a> {
    pub input: u64,
    pub directions: &'a [u8],
}
impl<'a> TaggedInput<'a> {
    pub fn decode(data: &'a [u8]) -> Option<Self> {
        let input = input_prefix(data)?;
        let (size, directions) = data.get(16..)?.split_at_checked(4)?;
        if directions.is_empty()
            || size != u32::try_from(directions.len()).ok()?.to_le_bytes()
            || directions.iter().any(|d| *d > 2)
        {
            return None;
        }
        Some(Self { input, directions })
    }
}
