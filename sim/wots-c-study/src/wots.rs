//! Exact WOTS+C (w = 32, l = 52) implementation matching kaspanet/rusty-kaspa PR #1201 (commit e5fdb3e5).

pub const WORD_SIZE: usize = 32;
pub const DIGIT_BITS: usize = 5;
pub const CHAINS: usize = 52; // (32 * 8).div_ceil(5)
pub const MAX_DIGIT: usize = 31; // (1 << 5) - 1
pub const TARGET_SUM: usize = CHAINS * MAX_DIGIT / 2; // 806
pub const COUNTER_SIZE: usize = 32;
pub const SIGNATURE_SIZE: usize = WORD_SIZE + CHAINS * WORD_SIZE + COUNTER_SIZE; // 1728

pub const CHAIN_KEY_CONTEXT: &str = "Kaspa WOTS+C BLAKE3 chain key v1";
pub const MESSAGE_KEY_CONTEXT: &str = "Kaspa WOTS+C BLAKE3 message key v1";
pub const COMPRESSION_KEY_CONTEXT: &str = "Kaspa WOTS+C BLAKE3 compression key v1";

pub type Word = [u8; WORD_SIZE];

pub struct WotsTables {
    pub chain_keys: Vec<Vec<[u8; 32]>>, // [chain][step]
    pub msg_key: [u8; 32],
    pub comp_key: [u8; 32],
    pub chains: usize,
    pub max_digit: usize,
}

impl WotsTables {
    pub fn new(digit_bits: usize) -> Self {
        let chains = (WORD_SIZE * 8).div_ceil(digit_bits);
        let max_digit = (1usize << digit_bits) - 1;
        let mut chain_keys = Vec::with_capacity(chains);
        for c in 0..chains {
            let mut steps = Vec::with_capacity(max_digit);
            for s in 0..max_digit {
                steps.push(blake3::derive_key(CHAIN_KEY_CONTEXT, &[c as u8, s as u8]));
            }
            chain_keys.push(steps);
        }
        let msg_key = blake3::derive_key(MESSAGE_KEY_CONTEXT, &[]);
        let comp_key = blake3::derive_key(COMPRESSION_KEY_CONTEXT, &[]);
        Self { chain_keys, msg_key, comp_key, chains, max_digit }
    }

    pub fn challenge_digest(&self, public_seed: &Word, msg_hash: &Word, counter: &Word) -> Word {
        *blake3::Hasher::new_keyed(&self.msg_key)
            .update(public_seed)
            .update(msg_hash)
            .update(counter)
            .finalize()
            .as_bytes()
    }

    pub fn advance_chain(&self, public_seed: &Word, mut word: Word, chain_idx: usize, start_step: usize, end_step: usize) -> Word {
        let mut buf = [0u8; 64];
        buf[..32].copy_from_slice(public_seed);
        for key in &self.chain_keys[chain_idx][start_step..end_step] {
            buf[32..].copy_from_slice(&word);
            word = *blake3::keyed_hash(key, &buf).as_bytes();
        }
        word
    }

    pub fn compress_public_key(&self, public_seed: &Word, endpoints: &[Word]) -> Word {
        let mut h = blake3::Hasher::new_keyed(&self.comp_key);
        h.update(public_seed);
        for ep in endpoints {
            h.update(ep);
        }
        *h.finalize().as_bytes()
    }
}

pub fn digest_digits<const BITS: usize>(digest: Word) -> Vec<usize> {
    let chains = (WORD_SIZE * 8).div_ceil(BITS);
    let max_digit = (1usize << BITS) - 1;
    (0..chains)
        .map(|index| {
            let bit_offset = index * BITS;
            let byte_index = bit_offset / 8;
            let window = u16::from_be_bytes([digest[byte_index], digest.get(byte_index + 1).copied().unwrap_or(0)]);
            usize::from(window >> (16 - BITS - bit_offset % 8)) & max_digit
        })
        .collect()
}

pub fn challenge_digits_w32(tables: &WotsTables, public_seed: &Word, msg_hash: &Word, counter: &Word) -> [usize; CHAINS] {
    let digest = tables.challenge_digest(public_seed, msg_hash, counter);
    let mut out = [0usize; CHAINS];
    for index in 0..CHAINS {
        let bit_offset = index * DIGIT_BITS;
        let byte_index = bit_offset / 8;
        let window = u16::from_be_bytes([digest[byte_index], digest.get(byte_index + 1).copied().unwrap_or(0)]);
        out[index] = usize::from(window >> (16 - DIGIT_BITS - bit_offset % 8)) & MAX_DIGIT;
    }
    out
}

pub struct WotsKey {
    pub starts: [Word; CHAINS],
    pub public_seed: Word,
    pub public_key: Word,
}

impl WotsKey {
    pub fn from_seed(tables: &WotsTables, seed: &Word) -> Self {
        let starts: [Word; CHAINS] = std::array::from_fn(|i| {
            *blake3::Hasher::new_keyed(seed)
                .update(b"WotsCStudyChainStart")
                .update(&[i as u8])
                .finalize()
                .as_bytes()
        });
        let public_seed = *blake3::keyed_hash(seed, b"WotsCStudyPublicSeed").as_bytes();
        let endpoints: [Word; CHAINS] = std::array::from_fn(|i| tables.advance_chain(&public_seed, starts[i], i, 0, MAX_DIGIT));
        let public_key = tables.compress_public_key(&public_seed, &endpoints);
        Self { starts, public_seed, public_key }
    }

    pub fn sign(&self, tables: &WotsTables, msg_hash: &Word) -> (Vec<u8>, [usize; CHAINS], u64) {
        let mut counter = [0u8; COUNTER_SIZE];
        let mut tries: u64 = 0;
        loop {
            tries += 1;
            let digits = challenge_digits_w32(tables, &self.public_seed, msg_hash, &counter);
            let sum: usize = digits.iter().sum();
            if sum == TARGET_SUM {
                let sig = self.build_sig_for_digits(tables, &digits, &counter);
                return (sig, digits, tries);
            }
            inc_be(&mut counter);
        }
    }

    pub fn sign_with_target_sum(&self, tables: &WotsTables, msg_hash: &Word, wanted_sum: usize) -> (Vec<u8>, [usize; CHAINS], u64) {
        let mut counter = [0u8; COUNTER_SIZE];
        let mut tries: u64 = 0;
        loop {
            tries += 1;
            let digits = challenge_digits_w32(tables, &self.public_seed, msg_hash, &counter);
            let sum: usize = digits.iter().sum();
            if sum == wanted_sum {
                let sig = self.build_sig_for_digits(tables, &digits, &counter);
                return (sig, digits, tries);
            }
            inc_be(&mut counter);
        }
    }

    fn build_sig_for_digits(&self, tables: &WotsTables, digits: &[usize; CHAINS], counter: &Word) -> Vec<u8> {
        let mut sig = Vec::with_capacity(SIGNATURE_SIZE);
        sig.extend_from_slice(&self.public_seed);
        for i in 0..CHAINS {
            let val = tables.advance_chain(&self.public_seed, self.starts[i], i, 0, digits[i]);
            sig.extend_from_slice(&val);
        }
        sig.extend_from_slice(counter);
        sig
    }
}

pub fn inc_be(counter: &mut [u8; COUNTER_SIZE]) {
    for b in counter.iter_mut().rev() {
        *b = b.wrapping_add(1);
        if *b != 0 {
            return;
        }
    }
}

pub fn verify_direct(tables: &WotsTables, msg_hash: &Word, pubkey: &Word, sig: &[u8]) -> bool {
    if sig.len() != SIGNATURE_SIZE {
        return false;
    }
    let public_seed: &Word = sig[..32].try_into().unwrap();
    let counter: &Word = sig[SIGNATURE_SIZE - 32..].try_into().unwrap();
    let digits = challenge_digits_w32(tables, public_seed, msg_hash, counter);
    if digits.iter().sum::<usize>() != TARGET_SUM {
        return false;
    }
    let mut endpoints = [[0u8; WORD_SIZE]; CHAINS];
    for i in 0..CHAINS {
        let chain_val: Word = sig[32 + i * 32..32 + (i + 1) * 32].try_into().unwrap();
        endpoints[i] = tables.advance_chain(public_seed, chain_val, i, digits[i], MAX_DIGIT);
    }
    tables.compress_public_key(public_seed, &endpoints) == *pubkey
}

pub fn verify_direct_width<const BITS: usize>(tables: &WotsTables, msg_hash: &Word, pubkey: &Word, sig: &[u8]) -> bool {
    let chains = tables.chains;
    let max_digit = tables.max_digit;
    let target_sum = chains * max_digit / 2;
    let expected_len = WORD_SIZE * (1 + chains) + COUNTER_SIZE;
    if sig.len() != expected_len {
        return false;
    }
    let public_seed: &Word = sig[..32].try_into().unwrap();
    let counter: &Word = sig[expected_len - 32..].try_into().unwrap();
    let digits = digest_digits::<BITS>(tables.challenge_digest(public_seed, msg_hash, counter));
    if digits.iter().sum::<usize>() != target_sum {
        return false;
    }
    let mut endpoints = vec![[0u8; WORD_SIZE]; chains];
    for i in 0..chains {
        let chain_val: Word = sig[32 + i * 32..32 + (i + 1) * 32].try_into().unwrap();
        endpoints[i] = tables.advance_chain(public_seed, chain_val, i, digits[i], max_digit);
    }
    tables.compress_public_key(public_seed, &endpoints) == *pubkey
}
