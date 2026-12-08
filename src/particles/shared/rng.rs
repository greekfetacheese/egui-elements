//! Tiny dependency-free PRNG used by the particle systems (module-private).

/// xorshift64* stream, seeded through splitmix64; any seed (incl. 0) is valid.
#[derive(Debug, Clone, Copy)]
pub(crate) struct ParticleRng {
   state: u64,
}

impl ParticleRng {
   pub(crate) fn new(seed: u64) -> Self {
      // splitmix64 finalizer to spread the seed; nudge away from the all-zero state
      let mut z = seed.wrapping_add(0x9E3779B97F4A7C15);
      z = (z ^ (z >> 30)).wrapping_mul(0xBF58476D1CE4E5B9);
      z = (z ^ (z >> 27)).wrapping_mul(0x94D049BB133111EB);
      z ^= z >> 31;
      Self {
         state: if z == 0 { 0x9E3779B97F4A7C15 } else { z },
      }
   }

   pub(crate) fn next_u64(&mut self) -> u64 {
      let mut x = self.state;
      x ^= x >> 12;
      x ^= x << 25;
      x ^= x >> 27;
      self.state = x;
      x.wrapping_mul(0x2545F4914F6CDD1D)
   }

   /// Uniform in [0.0, 1.0).
   pub(crate) fn f32(&mut self) -> f32 {
      ((self.next_u64() >> 40) as f32) / (1u64 << 24) as f32
   }

   /// Uniform in [min, max); returns `min` when `min >= max` (callers normally pre-normalize).
   pub(crate) fn range(&mut self, min: f32, max: f32) -> f32 {
      if min >= max {
         min
      } else {
         min + self.f32() * (max - min)
      }
   }
}
