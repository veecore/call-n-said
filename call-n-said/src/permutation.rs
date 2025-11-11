use arrayvec::ArrayVec;

use crate::Digit;

/// Public API: permutations of length R from N unique digits.
/// Yields `[Digit; R]` without heap allocations (per item uses stack via ArrayVec).
pub fn permute_digit<const N: usize, const R: usize>(set: &[Digit; N]) -> Permutations<'_, N, R>
where
    Digit: Copy,
{
    assert!(R <= N, "R must be <= N");
    Permutations::new(set)
}

#[allow(dead_code)]
pub fn permute<const N: usize, const R: usize, T: Copy>(set: &[T; N]) -> Permutations<'_, N, R, T> {
    assert!(R <= N, "R must be <= N");
    Permutations::new(set)
}

/// Iterator that enumerates all length-R permutations from `set` (size N).
#[derive(Copy, Clone)]
pub struct Permutations<'a, const N: usize, const R: usize, T: Copy = Digit> {
    set: &'a [T; N],
    // Chosen indices for positions 0..R-1
    idx_stack: [usize; R],
    // Marks which source indices are used
    used: [bool; N],
    // Current depth == how many positions are fixed (0..=R)
    depth: usize,
    // Have we emitted the first permutation yet?
    init: bool,
}

impl<'a, T: Copy, const N: usize, const R: usize> Permutations<'a, N, R, T> {
    fn new(set: &'a [T; N]) -> Self {
        Self {
            set,
            idx_stack: [0; R],
            used: [false; N],
            depth: 0,
            init: false,
        }
    }

    #[inline]
    fn build_item(&self) -> [T; R] {
        // Build `[T; R]` on the stack.
        let mut buf: ArrayVec<T, R> = ArrayVec::new();
        let mut i = 0;
        while i < R {
            buf.push(self.set[self.idx_stack[i]]);
            i += 1;
        }
        buf.into_inner().ok().expect("length is exactly R")
    }

    #[inline]
    fn find_unused_from(&self, start: usize) -> Option<usize> {
        let mut i = start;
        while i < N {
            if !self.used[i] {
                return Some(i);
            }
            i += 1;
        }
        None
    }
}

impl<'a, T: Copy, const N: usize, const R: usize> Iterator for Permutations<'a, N, R, T> {
    type Item = [T; R];

    fn next(&mut self) -> Option<Self::Item> {
        // Initialize to the first permutation: indices 0..R-1
        if !self.init {
            self.init = true;
            let mut k = 0;
            while k < R {
                self.idx_stack[k] = k;
                self.used[k] = true;
                k += 1;
            }
            self.depth = R;
            return Some(self.build_item());
        }

        // Backtracking step: try to advance the last position, then rebuild tail greedily.
        while self.depth > 0 {
            let lvl = self.depth - 1;
            let cur = self.idx_stack[lvl];

            // Free the current choice at this level.
            self.used[cur] = false;

            // Try the next available index at this level.
            if let Some(next_idx) = self.find_unused_from(cur + 1) {
                self.idx_stack[lvl] = next_idx;
                self.used[next_idx] = true;

                // Refill deeper levels with the smallest available indices.
                let mut k = lvl + 1;
                while k < R {
                    let idx = self
                        .find_unused_from(0)
                        .expect("must have enough unused indices");
                    self.idx_stack[k] = idx;
                    self.used[idx] = true;
                    k += 1;
                }
                self.depth = R;
                return Some(self.build_item());
            } else {
                // No option here; backtrack one level up.
                self.depth -= 1;
                // (the freed `cur` remains unused for higher levels)
            }
        }

        // Exhausted.
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn len_is_npr() {
        let set = [1u8, 2, 3];
        let v: Vec<[u8; 2]> = permute::<3, 2, u8>(&set).collect();
        assert_eq!(v.len(), 6); // 3P2 = 6
        assert!(v.contains(&[1, 2]));
        assert!(v.contains(&[2, 1]));
        assert!(v.contains(&[2, 3]));
    }

    #[test]
    fn r_eq_n() {
        let set = [1u8, 2, 3];
        let v: Vec<[u8; 3]> = permute::<3, 3, u8>(&set).collect();
        assert_eq!(v.len(), 6); // 3! = 6
    }
}
