//! Deterministic hostile inputs for testing that parsers fail cleanly on
//! damaged data instead of panicking or hanging.
//!
//! Adapted from craft-libs `craft-testkit::hostile` (MIT OR Apache-2.0,
//! https://github.com/storytold/craft-libs). Each round applies one to four
//! deterministic edits (bit flip, byte replacement, extreme 1/2/4/8-byte
//! overwrite, deletion, truncation); [`hammer`] runs the unmodified seed, its
//! truncations (sampled for large binary seeds) and the mutations on a worker
//! thread with a per-case timeout.

use std::fmt::Write as _;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::mpsc;
use std::thread;
use std::time::Duration;

const EXTREMES: [u64; 8] = [0, 1, 0x7F, 0x80, 0xFF, 0xFFFF, 0x8000_0000, u64::MAX];
const MAX_ALL_TRUNCATIONS: usize = 256;
const CASE_TIMEOUT: Duration = Duration::from_secs(10);

/// xorshift64* generator behind [`mutations`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Rng(pub u64);

impl Rng {
    pub fn next_u64(&mut self) -> u64 {
        self.0 ^= self.0 >> 12;
        self.0 ^= self.0 << 25;
        self.0 ^= self.0 >> 27;
        self.0.wrapping_mul(0x2545_F491_4F6C_DD1D)
    }

    pub fn below(&mut self, n: usize) -> usize {
        (self.next_u64() % n.max(1) as u64) as usize
    }
}

/// One damaged copy of a seed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Mutation {
    pub bytes: Vec<u8>,
    /// Edits made, in order, e.g. `flip[3].5 del[7..9]`.
    pub label: String,
}

/// `rounds` damaged copies of `seed`, deterministic from the seed length and
/// round count. An empty seed yields no copies.
pub fn mutations(seed: &[u8], rounds: usize) -> Mutations<'_> {
    Mutations {
        seed,
        rng: Rng((0x5EED_F00D ^ seed.len() as u64) | 1),
        remaining: if seed.is_empty() { 0 } else { rounds },
    }
}

#[derive(Clone, Debug)]
pub struct Mutations<'a> {
    seed: &'a [u8],
    rng: Rng,
    remaining: usize,
}

impl Iterator for Mutations<'_> {
    type Item = Mutation;

    fn next(&mut self) -> Option<Mutation> {
        if self.remaining == 0 {
            return None;
        }
        self.remaining -= 1;
        let rng = &mut self.rng;
        let mut data = self.seed.to_vec();
        let mut label = String::new();
        for _ in 0..1 + rng.below(4) {
            if data.is_empty() {
                break;
            }
            if !label.is_empty() {
                label.push(' ');
            }
            let pos = rng.below(data.len());
            match rng.below(7) {
                0 => {
                    let bit = rng.below(8);
                    if let Some(byte) = data.get_mut(pos) {
                        *byte ^= 1 << bit;
                    }
                    let _ = write!(label, "flip[{pos}].{bit}");
                }
                1 => {
                    let value = rng.next_u64() as u8;
                    if let Some(byte) = data.get_mut(pos) {
                        *byte = value;
                    }
                    let _ = write!(label, "set[{pos}]={value:#x}");
                }
                2..=4 => {
                    let width = [1usize, 2, 4, 8][rng.below(4)];
                    let value = EXTREMES[rng.below(EXTREMES.len())];
                    let big_endian = rng.below(2) == 0;
                    let all = if big_endian {
                        value.to_be_bytes()
                    } else {
                        value.to_le_bytes()
                    };
                    let bytes = if big_endian {
                        &all[8 - width..]
                    } else {
                        &all[..width]
                    };
                    let end = (pos + width).min(data.len());
                    if let (Some(target), Some(source)) =
                        (data.get_mut(pos..end), bytes.get(..end - pos))
                    {
                        target.copy_from_slice(source);
                    }
                    let _ = write!(
                        label,
                        "put{width}{}[{pos}]={value:#x}",
                        if big_endian { "be" } else { "le" }
                    );
                }
                5 => {
                    let len = 1 + rng.below(16);
                    let end = (pos + len).min(data.len());
                    data.drain(pos..end);
                    let _ = write!(label, "del[{pos}..{end}]");
                }
                _ => {
                    data.truncate(pos);
                    let _ = write!(label, "trunc{pos}");
                }
            }
        }
        Some(Mutation { bytes: data, label })
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        (self.remaining, Some(self.remaining))
    }
}

impl ExactSizeIterator for Mutations<'_> {}

fn truncation_lengths(seed_len: usize) -> Vec<usize> {
    if seed_len == 0 {
        return Vec::new();
    }
    if seed_len <= MAX_ALL_TRUNCATIONS {
        return (0..seed_len).collect();
    }
    let mut lengths = vec![
        0,
        1,
        2,
        3,
        4,
        7,
        8,
        15,
        16,
        31,
        32,
        63,
        64,
        127,
        128,
        seed_len / 2,
        seed_len.saturating_sub(64),
        seed_len.saturating_sub(16),
        seed_len.saturating_sub(4),
        seed_len.saturating_sub(2),
        seed_len - 1,
    ];
    lengths.retain(|&length| length < seed_len);
    lengths.sort_unstable();
    lengths.dedup();
    lengths
}

/// Runs `parse` on the unmodified `seed`, its truncations and [`mutations`]
/// for `rounds`, failing the test with the input label and panic message if
/// `parse` panics, or with a timeout if a case does not finish within 10 s.
pub fn hammer<F>(label: &str, seed: &[u8], rounds: usize, parse: F)
where
    F: Fn(&[u8]) + Send + 'static,
{
    if let Err(message) = hammer_result(label, seed, rounds, parse) {
        panic!("{message}");
    }
}

fn hammer_result<F>(label: &str, seed: &[u8], rounds: usize, parse: F) -> Result<(), String>
where
    F: Fn(&[u8]) + Send + 'static,
{
    let (case_tx, case_rx) = mpsc::channel::<(String, Vec<u8>)>();
    let (done_tx, done_rx) = mpsc::channel::<Result<(), String>>();
    let worker = thread::spawn(move || {
        while let Ok((case_label, bytes)) = case_rx.recv() {
            match catch_unwind(AssertUnwindSafe(|| parse(&bytes))) {
                Ok(()) => {
                    if done_tx.send(Ok(())).is_err() {
                        return;
                    }
                }
                Err(payload) => {
                    let detail = payload
                        .downcast_ref::<&str>()
                        .map(|text| (*text).to_string())
                        .or_else(|| payload.downcast_ref::<String>().cloned())
                        .unwrap_or_else(|| "non-string panic payload".to_string());
                    let _ = done_tx.send(Err(format!(
                        "{case_label} ({} bytes): parser panicked: {detail}",
                        bytes.len()
                    )));
                    return;
                }
            }
        }
    });
    let run_case = |case_label: String, bytes: Vec<u8>| -> Result<(), String> {
        case_tx
            .send((case_label.clone(), bytes))
            .map_err(|_| format!("{label}: {case_label}: worker stopped early"))?;
        match done_rx.recv_timeout(CASE_TIMEOUT) {
            Ok(Ok(())) => Ok(()),
            Ok(Err(message)) => Err(format!("{label}: {message}")),
            Err(mpsc::RecvTimeoutError::Timeout) => Err(format!(
                "{label}: {case_label}: parser did not finish within {} s",
                CASE_TIMEOUT.as_secs()
            )),
            Err(mpsc::RecvTimeoutError::Disconnected) => {
                Err(format!("{label}: {case_label}: worker stopped"))
            }
        }
    };
    run_case("the unmodified seed".to_string(), seed.to_vec())?;
    for length in truncation_lengths(seed.len()) {
        run_case(format!("truncation to {length}"), seed[..length].to_vec())?;
    }
    for mutation in mutations(seed, rounds) {
        run_case(mutation.label, mutation.bytes)?;
    }
    drop(case_tx);
    let _ = worker.join();
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rng_and_mutations_are_deterministic() {
        let mut rng = Rng(1);
        assert_eq!(rng.next_u64(), 0x47E4_CE4B_896C_DD1D);
        let first: Vec<_> = mutations(&[0, 1, 2, 3], 8).collect();
        let second: Vec<_> = mutations(&[0, 1, 2, 3], 8).collect();
        assert_eq!(first, second);
        assert_eq!(first.len(), 8);
        assert!(mutations(&[], 10).next().is_none());
    }

    #[test]
    fn truncations_cover_small_seeds_and_sample_large_ones() {
        assert_eq!(truncation_lengths(4), vec![0, 1, 2, 3]);
        assert!(truncation_lengths(0).is_empty());
        let sampled = truncation_lengths(4096);
        assert!(sampled.len() < 32);
        assert!(sampled.contains(&0));
        assert!(sampled.contains(&2048));
        assert!(sampled.contains(&4095));
        assert!(sampled.windows(2).all(|pair| pair[0] < pair[1]));
    }

    #[test]
    fn hammer_passes_on_a_benign_parser_and_records_labels() {
        use std::sync::{Arc, Mutex};
        let seen = Arc::new(Mutex::new(Vec::new()));
        let seen_in = Arc::clone(&seen);
        hammer("benign", &[1, 2, 3], 2, move |data| {
            seen_in.lock().unwrap().push(data.len());
        });
        let seen = seen.lock().unwrap();
        // Unmodified seed + 3 truncations + 2 mutations.
        assert_eq!(seen.len(), 6);
    }
}
