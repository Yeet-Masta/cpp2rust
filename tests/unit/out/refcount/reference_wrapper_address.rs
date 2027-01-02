extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
thread_local!(
    pub static in_place_index_0: Value<std_in_place_index_t_0_> =
        Rc::new(RefCell::new(<std_in_place_index_t_0_>::default()));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(4)]
pub struct X {
    #[offset(0)]
    pub n: i32,
}
pub fn construct_1(object: LvalueRef<Ptr<X>>, args: LvalueRef<X>) {
    let object = object.as_pointer();
    let args = args.as_pointer();
    {
        let __p = (((object).clone()).to_any()).reinterpret_cast::<Ptr<X>>();
        (__p.clone()).write(((args).clone()).bind_lvalue().as_pointer());
        __p
    };
}
pub fn construct_2(object: LvalueRef<Ptr<X>>, args: RvalueRef<Ptr<X>>) {
    let object = object.as_pointer();
    let args = args.as_pointer();
    {
        let __p = (((object).clone()).to_any()).reinterpret_cast::<Ptr<X>>();
        (__p.clone()).write(args.read());
        __p
    };
}
pub fn show_3(o: LvalueRef<Ptr<X>>) {
    let o = o.as_pointer();
    let mut p: Ptr<Ptr<X>> = (o).clone();
    let mut q: Ptr<Ptr<X>> = (o).clone();
    {
        {
            libcc2rs::cout()
                .with_mut(|__v: &mut Stream| __v.put({ (p).clone() } == { (q).clone() }));
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put('\n' as i8));
        }
    };
}
pub fn show_4(o: LvalueRef<Ptr<X>>) {
    let o = o.as_pointer();
    let mut p: Ptr<Ptr<X>> = (o).clone();
    let mut q: Ptr<Ptr<X>> = (o).clone();
    {
        {
            libcc2rs::cout()
                .with_mut(|__v: &mut Stream| __v.put({ (p).clone() } == { (q).clone() }));
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put('\n' as i8));
        }
    };
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let x: Value<X> = Rc::new(RefCell::new(X { n: 4 }));
    let y: Value<X> = Rc::new(RefCell::new(X { n: 5 }));
    let w: Value<Ptr<X>> = Rc::new(RefCell::new((x.as_pointer()).bind_lvalue().as_pointer()));
    {
        show_3(LvalueRef::bind(w.as_pointer()))
    };
    {
        construct_1(
            LvalueRef::bind(w.as_pointer()),
            LvalueRef::bind(y.as_pointer()),
        )
    };
    {
        {
            let mut __tmp_0 = { field!({ (*w.borrow()).clone() }, n).read() };
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_0));
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put('\n' as i8));
        }
    };
    let px: Value<Ptr<X>> = Rc::new(RefCell::new(x.as_pointer()));
    {
        show_4(LvalueRef::bind(px.as_pointer()))
    };
    {
        temporary!(__tmp_1: Value<Ptr< X > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(__tmp_1 = Rc::new(RefCell::new(y.as_pointer())));
            construct_2(
                LvalueRef::bind(px.as_pointer()),
                RvalueRef::bind(__tmp_1.as_pointer()),
            )
        }
    };
    {
        {
            let mut __tmp_2 = { field!(*px.borrow(), n).read() };
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_2));
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put('\n' as i8));
        }
    };
    let mut pw: Ptr<Ptr<X>> = w.as_pointer();
    {
        match (
            {
                let mut __tmp_4 = { field!({ (*pw.upgrade().deref()).clone() }, n).read() };
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_4));
                libcc2rs::cout()
            },
            { field!({ (*pw.upgrade().deref()).clone() }, n).read() },
        ) {
            (__tmp_3, mut __tmp_5) => {
                __tmp_3.with_mut(|__v: &mut Stream| __v.put(__tmp_5));
            }
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put('\n' as i8));
        }
    };
    0
}
#[derive(
    Clone,
    Copy,
    Default,
    ByteRepr,
    VaArg,
    FnPtrArg,
    ZeroInitialization,
    Destructible,
    TriviallyDestructible,
)]
#[byte_size(1)]
pub struct std_in_place_index_t_0_;
pub fn __cpp2rust_init_globals() {
    let _ = in_place_index_0.with(|_| ());
}
