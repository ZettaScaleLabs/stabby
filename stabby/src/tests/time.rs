//
// Copyright (c) 2023 ZettaScale Technology
//
// This program and the accompanying materials are made available under the
// terms of the Eclipse Public License 2.0 which is available at
// http://www.eclipse.org/legal/epl-2.0, or the Apache License, Version 2.0
// which is available at https://www.apache.org/licenses/LICENSE-2.0.
//
// SPDX-License-Identifier: EPL-2.0 OR Apache-2.0
//
// Contributors:
//   Pierre Avital, <pierre.avital@me.com>
//

// `AtomicDuration` and `AtomicInstant` are gated on `target_has_atomic = "64"`, which CI's
// `check-no-64bit-atomics` job exercises. `Instant` and `SystemTime` are not: they're plain
// `Duration`s, and `std` support doesn't imply 64-bit atomics.

#[cfg(feature = "std")]
#[test]
fn instants_are_std_gated_not_atomic_gated() {
    use crate::time::{Instant, SystemTime};

    // On a `std` target without 64-bit atomics these two must still be reachable, and usable.
    assert!(SystemTime::now() > SystemTime::UNIX_EPOCH);
    assert!(Instant::now() > Instant::zero());
}

#[cfg(all(feature = "std", target_has_atomic = "64"))]
#[test]
fn atomic_instant_round_trips() {
    use crate::time::{AtomicInstant, Instant};
    use core::sync::atomic::Ordering;

    let atomic = AtomicInstant::now();
    let before = atomic.load(Ordering::Relaxed);
    let previous = atomic.update(Ordering::Relaxed);
    assert!(previous >= before);
    assert!(atomic.load(Ordering::Relaxed) >= previous);

    atomic.store(Instant::zero(), Ordering::Relaxed);
    assert!(atomic.load(Ordering::Relaxed) == Instant::zero());
    assert!(AtomicInstant::epoch().load(Ordering::Relaxed) == Instant::zero());
}

#[cfg(target_has_atomic = "64")]
#[test]
fn atomic_duration_round_trips() {
    use crate::time::{AtomicDuration, Duration, Sign};
    use core::sync::atomic::Ordering;

    let d = Duration::from_micros(1_234_567);
    let atomic = AtomicDuration::new(d, Sign::Negative);
    assert!(atomic.load(Ordering::Relaxed) == (d, Sign::Negative));

    let e = Duration::from_micros(7);
    atomic.store(e, Sign::Positive, Ordering::Relaxed);
    assert!(atomic.load(Ordering::Relaxed) == (e, Sign::Positive));

    assert!(atomic.swap(d, Sign::Negative, Ordering::Relaxed) == (e, Sign::Positive));
    assert!(atomic.load(Ordering::Relaxed) == (d, Sign::Negative));
}

#[cfg(target_has_atomic = "64")]
#[test]
fn atomic_duration_max_round_trips() {
    use crate::time::{AtomicDuration, Sign};
    use core::sync::atomic::Ordering;

    // `MAX` is the largest value the 1μs-plus-sign encoding can hold; it must
    // survive a store/load cycle rather than saturating or wrapping.
    assert!(AtomicDuration::MAX.as_secs() > 0);
    let atomic = AtomicDuration::new(AtomicDuration::MAX, Sign::Positive);
    assert!(atomic.load(Ordering::Relaxed) == (AtomicDuration::MAX, Sign::Positive));
}

#[test]
fn sign_is_not_atomic_gated() {
    use crate::time::Sign;

    // `Sign` is a plain enum, so it must stay in the public API on targets
    // without 64-bit atomics instead of disappearing along with `AtomicDuration`.
    assert!(Sign::default() == Sign::Positive);
    assert!(Sign::Positive != Sign::Negative);
}
