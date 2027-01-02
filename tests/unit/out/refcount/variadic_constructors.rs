extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(4)]
pub struct Sum {
    #[offset(0)]
    pub total: i32,
}
impl Sum {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn construct_1(this: Ptr<Self>, n: i32, __args: Box<[VaArg]>) {
        let __args: Value<Box<[VaArg]>> = Rc::new(RefCell::new(__args.into()));
        let n: Value<i32> = Rc::new(RefCell::new(n));
        field!(this, total).write(0);
        let args: Value<Ptr<VaArg>> = Rc::new(RefCell::new(Ptr::<VaArg>::default()));
        (*args.borrow_mut()) = __args.decay();
        {
            let mut i: i32 = 0;
            'loop_: while i < (*n.borrow()) {
                'for_body: {
                    {
                        field!(this, total)
                            .with_mut(|__v| *__v = *__v + (*args.borrow_mut()).arg::<i32>())
                    };
                }
                i.prefix_inc();
            }
        };
    }
}
impl Default for Sum {
    fn default() -> Self {
        { Sum { total: 0 } }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct Base {
    #[offset(0)]
    #[byte_size(8)]
    pub name: Ptr<i8>,
    #[offset(8)]
    pub x: f64,
}
impl Base {
    pub fn construct(this: Ptr<Self>, name: Ptr<i8>, __args: Box<[VaArg]>) {
        let __args: Value<Box<[VaArg]>> = Rc::new(RefCell::new(__args.into()));
        let name: Value<Ptr<i8>> = Rc::new(RefCell::new(name));
        field!(this, name).write((*name.borrow()).clone());
        field!(this, x).write(0_f64);
        let args: Value<Ptr<VaArg>> = Rc::new(RefCell::new(Ptr::<VaArg>::default()));
        (*args.borrow_mut()) = __args.decay();
        field!(this, x).write((*args.borrow_mut()).arg::<f64>());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(24)]
pub struct Derived {
    #[offset(0)]
    #[byte_size(16)]
    pub __base: Base,
    #[offset(16)]
    pub k: i32,
}
impl Derived {
    pub fn constructor_1(this: Ptr<Self>, mut k: i32) {
        Base::construct(
            field_ptr!(this, __base),
            Ptr::<i8>::from_string_literal(b"derived"),
            Box::<[VaArg]>::from([(2.5_f64 * (k as f64)).into()]),
        );
        field!(this, k).write(k);
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(4)]
pub struct Any {
    #[offset(0)]
    pub v: i32,
}
impl Any {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for Any {
    fn default() -> Self {
        { Any { v: 7 } }
    }
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let mut a: Sum = <Sum>::default();
    object!(
        b,
        Sum::construct_1(
            3,
            Box::<[VaArg]>::from([(1).into(), (2).into(), (3).into(),])
        )
    );
    let mut c: Ptr<Sum> = {
        let __p = Ptr::alloc(<Sum as ZeroInitialization>::zero_init());
        Sum::construct_1(
            __p.clone(),
            2,
            Box::<[VaArg]>::from([(10).into(), (20).into()]),
        );
        __p
    };
    object!(d, Sum::construct_1(1, Box::<[VaArg]>::from([(5).into(),])));
    object!(e, Derived::constructor_1(2));
    let mut n: i32 = 1;
    let mut f: Any = <Any>::default();
    let mut g: Any = <Any>::default();
    let mut h: Any = {
        let _ = n.postfix_inc();
        <Any>::default()
    };
    printf!(b"%d ", n);
    let mut i: [Any; 2] = [<Any>::default(); 2];
    printf!(
        b"%d %d %d %d %s %.1f %d\n",
        a.total,
        { (*b.borrow()).total },
        field!(c, total).read(),
        { (*d.borrow()).total },
        { (*e.borrow()).__base.name.clone() },
        { (*e.borrow()).__base.x },
        { (*e.borrow()).k }
    );
    printf!(b"%d %d %d %d\n", f.v, g.v, h.v, i[(1) as usize].v);
    {
        temporary!(__tmp_0: Value<Sum > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        printf!(
            b"%d\n",
            field!(
                temporary!(
                    __tmp_0,
                    Sum::construct_1(
                        __tmp_0.as_pointer(),
                        2,
                        Box::<[VaArg]>::from([(4).into(), (5).into(),])
                    )
                ),
                total
            )
            .read()
        )
    };
    c.delete();
    0
}
pub fn __cpp2rust_init_globals() {}
