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

#![allow(clippy::print_stdout, clippy::dbg_macro)]
// MYTRAIT
#![cfg_attr(stabby_unsafe_wakers = "true", allow(deprecated))]

pub use crate as stabby;
use stabby::boxed::Box;

#[stabby::stabby(checked)]
pub trait MyTrait {
    type Output;
    extern "C" fn do_stuff<'a>(&'a self, with: &'a Self::Output) -> &'a u8;
    extern "C" fn gen_stuff(&mut self) -> Self::Output;
    extern "C" fn filter_stuff<'a>(&self, source: &'a u8) -> &'a u8;
}

// IMPL

impl MyTrait for u8 {
    type Output = u8;
    extern "C" fn do_stuff<'a>(&'a self, _: &'a Self::Output) -> &'a u8 {
        self
    }
    extern "C" fn gen_stuff(&mut self) -> Self::Output {
        *self
    }
    extern "C" fn filter_stuff<'a>(&self, source: &'a u8) -> &'a u8 {
        source
    }
}
impl MyTrait for u16 {
    type Output = u8;
    extern "C" fn do_stuff<'a>(&'a self, _: &'a Self::Output) -> &'a u8 {
        &0
    }
    extern "C" fn gen_stuff(&mut self) -> Self::Output {
        *self as u8
    }
    extern "C" fn filter_stuff<'a>(&self, source: &'a u8) -> &'a u8 {
        source
    }
}

// MYTRAIT2
#[stabby::stabby(checked)]
pub trait MyTrait2 {
    extern "C" fn do_stuff2(&self) -> u8;
}

// IMPL

impl MyTrait2 for u8 {
    extern "C" fn do_stuff2(&self) -> u8 {
        *self
    }
}
impl MyTrait2 for u16 {
    extern "C" fn do_stuff2(&self) -> u8 {
        (*self) as u8
    }
}

#[stabby::stabby(checked)]
pub trait MyTrait3<Hi: core::ops::Deref> {
    type A;
    type B;
    extern "C" fn do_stuff3<'a>(&'a self, a: &'a Self::A, b: Self::B) -> Self::B;
    extern "C" fn gen_stuff3(&mut self, with: Hi) -> Self::A;
    extern "C" fn test(&mut self);
    extern "C" fn test2(&mut self);
    unsafe extern "C" fn unsafe_test(&mut self);
}

impl MyTrait3<Box<()>> for u8 {
    type A = u8;
    type B = u8;
    extern "C" fn do_stuff3<'a>(&'a self, _a: &'a Self::A, _b: Self::B) -> Self::B {
        *self
    }
    extern "C" fn gen_stuff3(&mut self, _with: Box<()>) -> Self::A {
        *self
    }
    extern "C" fn test(&mut self) {}
    extern "C" fn test2(&mut self) {}
    unsafe extern "C" fn unsafe_test(&mut self) {}
}
impl MyTrait3<Box<()>> for u16 {
    type A = u8;
    type B = u8;
    extern "C" fn do_stuff3<'a>(&'a self, _a: &'a Self::A, _b: Self::B) -> Self::B {
        (*self) as u8
    }
    extern "C" fn gen_stuff3(&mut self, _with: Box<()>) -> Self::A {
        (*self) as u8
    }
    extern "C" fn test(&mut self) {}
    extern "C" fn test2(&mut self) {}
    unsafe extern "C" fn unsafe_test(&mut self) {}
}

#[stabby::stabby(checked)]
pub trait MyTraitWithLt<'a> {
    extern "C" fn return_lt(&self) -> &'a u8;
    extern "C" fn take_and_return_lt(&self, with: &'a u8) -> &'a u8;
    extern "C" fn named_and_trait_lt<'b>(&self, a: &'a u8, b: &'b u8);
}

#[stabby::stabby(checked)]
pub trait MyTraitWithTwoLt<'a, 'b, G: 'static>
where
    'a: 'b,
    G: core::fmt::Debug,
{
    extern "C" fn return_lt(&self) -> &'a u8;
    extern "C" fn take_and_return_lt(&self, with: &'a u8) -> &'b G;
    extern "C" fn named_and_trait_lt(&self, a: &'a u8, b: &'b u8);
}

#[stabby::stabby(checked)]
pub trait AsyncRead {
    extern "C" fn read<'a>(
        &'a mut self,
        buffer: stabby::slice::SliceMut<'a, u8>,
    ) -> stabby::future::DynFuture<'a, usize>;
}
impl AsyncRead for stabby::slice::Slice<'_, u8> {
    extern "C" fn read<'a>(
        &'a mut self,
        mut buffer: stabby::slice::SliceMut<'a, u8>,
    ) -> stabby::future::DynFuture<'a, usize> {
        Box::new(async move {
            let len = self.len().min(buffer.len());
            let (l, r) = self.split_at(len);
            let r = unsafe { core::mem::transmute::<&[u8], &[u8]>(r) };
            // SAFETY: `len` was trimmed to `buffer`'s size
            unsafe { buffer.get_unchecked_mut(..len).copy_from_slice(l) };
            *self = r.into();
            len
        })
        .into()
    }
}

#[test]
fn dyn_traits() {
    let boxed = Box::new(6u8);
    let dyned = <stabby::dynptr!(
        Box<dyn MyTrait2 + stabby::Any + MyTrait3<Box<()>, A = u8, B = u8> + Send>
    )>::from(boxed);
    let dyned: stabby::dynptr!(Box<dyn MyTrait2 + stabby::Any + Send>) = dyned.into_super();
    assert_eq!(dyned.stable_downcast_ref::<u8, _>(), Some(&6));
    assert!(dyned.stable_downcast_ref::<u16, _>().is_none());

    let boxed = Box::new(6u8);
    let mut dyned = <stabby::dynptr!(
        Box<dyn Send + MyTrait2 + MyTrait3<Box<()>, A = u8, B = u8> + Sync + MyTrait<Output = u8>>
    )>::from(boxed);
    assert_eq!(dyned.do_stuff(&0), &6);
    assert_eq!(dyned.gen_stuff(), 6);
    let value = 33u8;
    assert_eq!(&value as *const _, dyned.filter_stuff(&value) as *const _);
    assert_eq!(dyned.gen_stuff3(Box::new(())), 6);
    // assert_eq!(unsafe { dyned.downcast_ref::<u8>() }, Some(&6));
    // assert!(unsafe { dyned.downcast_ref::<u16>() }.is_none());

    fn trait_assertions<T: Send + Sync + stabby::abi::IStable>(_t: T) {}
    trait_assertions(dyned);
}

#[test]
fn dyn_ref_traits() {
    let value = 6u8;
    let dyn_ref = <stabby::dynptr!(&'_ dyn MyTrait2)>::from(&value);
    assert_eq!(dyn_ref.do_stuff2(), 6);
}

#[test]
fn arc_traits() {
    use stabby::sync::Arc;
    let boxed = Arc::new(6u8);
    let dyned =
        <stabby::dynptr!(Arc<dyn Send + MyTrait2 + Sync + MyTrait<Output = u8>>)>::from(boxed);
    assert_eq!(dyned.do_stuff(&0), &6);
    // assert_eq!(unsafe { dyned.downcast_ref::<u8>() }, Some(&6));
    // assert!(unsafe { dyned.downcast_ref::<u16>() }.is_none());
    fn trait_assertions<T: Send + Sync + stabby::abi::IStable>(_t: T) {}
    trait_assertions(dyned);
    let boxed = Arc::new(6u8);
    let dyned =
        <stabby::dynptr!(Arc<dyn MyTrait2 + stabby::Any + MyTrait<Output = u8> + Send>)>::from(
            boxed,
        );
    let dyned: stabby::dynptr!(Arc<dyn MyTrait2 + stabby::Any + Send>) = dyned.into_super();
    assert_eq!(dyned.stable_downcast_ref::<u8, _>(), Some(&6));
    assert!(dyned.stable_downcast_ref::<u16, _>().is_none());
}

#[cfg(not(miri))]
#[test]
fn async_trait() {
    use core::time::Duration;
    use stabby::future::DynFuture;
    const END: usize = 1;
    let (tx, rx) = smol::channel::bounded(5);
    let read_task = async move {
        let mut expected = 0;
        println!("Awaiting recv {expected}");
        while let Ok(r) = rx.recv().await {
            assert_eq!(dbg!(r), expected);
            expected += 1;
            println!("Awaiting recv {expected}");
        }
        assert_eq!(expected, END)
    };
    let write_task = async move {
        for w in 0..END {
            println!("Awaiting tx.send {w}");
            tx.send(w).await.unwrap();
            println!("Awaiting timer");
            smol::Timer::after(Duration::from_millis(30)).await;
        }
    };
    fn check(read: DynFuture<'static, ()>, write: DynFuture<'static, ()>) {
        let rtask = smol::spawn(read);
        let wtask = smol::spawn(write);
        smol::block_on(smol::future::zip(rtask, wtask));
    }
    check(Box::new(read_task).into(), Box::new(write_task).into())
}

// `dynref_static!` reads `IConstConstructor::VTABLE`, which needs 1.78 or nightly.
#[rustversion::since(1.78)]
#[test]
fn dynref_static_macro() {
    type Vt = stabby::vtable!(MyTrait2 + Send + Sync);
    type Ref = stabby::DynRef<'static, Vt>;
    #[derive(Clone, Copy)]
    struct Zst;
    impl MyTrait2 for Zst {
        extern "C" fn do_stuff2(&self) -> u8 {
            9
        }
    }
    static D: Ref = stabby::dynref_static!(Zst as Vt);
    assert_eq!(D.do_stuff2(), 9);
}

// `from_static_with_vtable` is a `const fn`: a `DynRef` can be built in a
// `const` item, not just a `static` one.
#[rustversion::since(1.78)]
#[test]
fn dynref_from_static_with_vtable_is_const() {
    type Vt = stabby::vtable!(MyTrait2);
    #[derive(Clone, Copy)]
    struct Zst;
    impl MyTrait2 for Zst {
        extern "C" fn do_stuff2(&self) -> u8 {
            9
        }
    }
    // `const`, not `static`: a constant may reference another constant (which gets
    // promoted), while referencing a `static` from a `const` item needs
    // `const_refs_to_static`, which only landed in Rust 1.83.
    const POINTEE: Zst = Zst;
    const VTABLE: Vt = <Vt as stabby::abi::vtable::IConstConstructor<'static, Zst>>::VTABLE;
    // SAFETY: `VTABLE` is valid as a vtable for `POINTEE`, per construction via `IConstConstructor`.
    const D: stabby::DynRef<'static, Vt> =
        unsafe { stabby::DynRef::from_static_with_vtable(&POINTEE, &VTABLE) };
    assert_eq!(D.do_stuff2(), 9);
}

// `DynRef::from_static` takes the vtable from `IConstConstructor` itself, so it's safe; it only
// exists on nightly, where the trait can expose a reference constant. On stable the same thing
// is spelled `dynref_static!`.
#[rustversion::nightly]
#[test]
fn dynref_from_static_is_const() {
    type Vt = stabby::vtable!(MyTrait2 + Send + Sync);
    #[derive(Clone, Copy)]
    struct Zst;
    impl MyTrait2 for Zst {
        extern "C" fn do_stuff2(&self) -> u8 {
            9
        }
    }
    // The `static` requires `DynRef: Sync`, hence the `+ Send + Sync` vtable flavour.
    static S: stabby::DynRef<'static, Vt> = stabby::DynRef::from_static(&Zst);
    const C: stabby::DynRef<'static, Vt> = stabby::DynRef::from_static(&Zst);
    assert_eq!(S.do_stuff2(), 9);
    assert_eq!(C.do_stuff2(), 9);
}

// The nested `assert_*` helpers are type-level witnesses; making them `const`
// only moves 1.72's `missing_const_for_fn` suggestion up to this `#[test]` fn,
// which can't be const.
#[allow(clippy::missing_const_for_fn)]
#[test]
fn stableif_raw_ptr_vtable_is_sync() {
    #[stabby::stabby(checked)]
    trait RawPtrTrait {
        extern "C" fn take(&self, p: *mut u8) -> *mut u8;
    }
    type Vt = stabby::vtable!(RawPtrTrait + Send + Sync);
    fn assert_sync<T: Sync>() {}
    fn assert_send<T: Send>() {}
    assert_sync::<Vt>();
    assert_send::<Vt>();
    // `Cond` is only a type-level witness: neither `*mut ()` (neither Send nor
    // Sync) nor `Cell<()>` (not Sync) may leak into the wrapper's auto traits.
    fn assert_send_sync<T: Send + Sync>() {}
    assert_send_sync::<stabby::abi::StableIf<u8, *mut ()>>();
    assert_send_sync::<stabby::abi::StableIf<u8, core::cell::Cell<()>>>();
}

// The same vtable, const-constructed into a `static`.
#[rustversion::since(1.78)]
#[test]
fn stableif_raw_ptr_vtable_in_static_dynref() {
    #[stabby::stabby(checked)]
    trait RawPtrStaticTrait {
        extern "C" fn take(&self, p: *mut u8) -> *mut u8;
    }
    type Vt = stabby::vtable!(RawPtrStaticTrait + Send + Sync);
    struct Z;
    impl RawPtrStaticTrait for Z {
        extern "C" fn take(&self, p: *mut u8) -> *mut u8 {
            p
        }
    }
    static D: stabby::DynRef<'static, Vt> = stabby::dynref_static!(Z as Vt);
    let _ = D.take(core::ptr::null_mut());
}
