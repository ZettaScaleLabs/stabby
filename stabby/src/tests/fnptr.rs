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

// A function pointer's report is a signature: it must name every type the pointer exchanges,
// otherwise `#[stabby::export]`/`#[stabby::import]` would accept mismatched symbols.
#[test]
fn fn_pointer_reports_distinguish_signatures() {
    use crate::IStable;

    const fn id<T: IStable>() -> u64 {
        T::ID
    }

    assert_eq!(
        id::<extern "C" fn(u8) -> u16>(),
        id::<extern "C" fn(u8) -> u16>()
    );

    // Return types are part of the signature.
    assert_ne!(
        id::<extern "C" fn(u8) -> u16>(),
        id::<extern "C" fn(u8) -> u32>()
    );
    // So are argument types...
    assert_ne!(
        id::<extern "C" fn(u8) -> u16>(),
        id::<extern "C" fn(u32, u64) -> u16>()
    );
    // ...and arities.
    assert_ne!(
        id::<extern "C" fn(u8) -> u16>(),
        id::<extern "C" fn(u8, u8) -> u16>()
    );
    // A signature that returns nothing isn't one that returns unit.
    assert_ne!(id::<extern "C" fn(u8) -> !>(), id::<extern "C" fn(u8)>(),);
    assert_ne!(id::<extern "C" fn() -> !>(), id::<extern "C" fn()>());
    assert_ne!(
        id::<extern "C" fn(u8) -> !>(),
        id::<extern "C" fn(u8) -> u16>()
    );
    // Safety does change the calling convention.
    assert_ne!(
        id::<extern "C" fn(u8) -> u16>(),
        id::<unsafe extern "C" fn(u8) -> u16>()
    );
}
