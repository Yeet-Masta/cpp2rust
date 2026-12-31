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
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(32)]
pub struct itimerspec {
    #[offset(0)]
    #[byte_size(16)]
    pub it_interval: libcc2rs::Timespec,
    #[offset(16)]
    #[byte_size(16)]
    pub it_value: libcc2rs::Timespec,
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(VaArg, FnPtrArg, Trivial, ByteRepr, Clone, ZeroInitialization)]
#[byte_size(8)]
pub struct sigval {
    #[offset(0)]
    #[byte_size(8)]
    #[array_len(8)]
    __bytes: Box<[u8]>,
}
impl sigval {
    pub fn sival_int(this: Ptr<Self>) -> Ptr<i32> {
        this.reinterpret_cast()
    }
    pub fn sival_ptr(this: Ptr<Self>) -> Ptr<AnyPtr> {
        this.reinterpret_cast()
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(8)]
pub struct P {
    #[offset(0)]
    pub a: i32,
    #[offset(4)]
    pub b: i32,
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(64)]
pub struct Q {
    #[offset(0)]
    #[byte_size(32)]
    pub s: Vec<i8>,
    #[offset(32)]
    pub n: usize,
    #[offset(40)]
    #[byte_size(8)]
    pub p: P,
    #[offset(48)]
    #[byte_size(12)]
    #[array_len(3)]
    pub arr: Box<[i32]>,
}
impl Q {
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<Q>) {
        let _a0 = _a0.as_pointer();
        field!(this, s).write(field!(_a0, s).with_mut(|__v: &mut Vec<i8>| __v.take_chars()));
        field!(this, n).write({ (*_a0.upgrade().deref()).n });
        field!(this, p).write({ (*_a0.upgrade().deref()).p });
        field!(this, arr).write(Box::<[_]>::from(std::array::from_fn::<_, 3, _>(
            |__i: usize| (*_a0.upgrade().deref()).arr[(__i) as usize],
        )));
    }
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, s).write(vec![0]);
        field!(this, n).write(0_usize);
        field!(this, p).write(<P>::default());
        field!(this, arr).write((0..3).map(|_| 0_i32).collect::<Box<[i32]>>());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(16)]
pub struct N {
    #[offset(0)]
    #[byte_size(8)]
    pub self_: Ptr<N>,
    #[offset(8)]
    pub v: i32,
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(64)]
pub struct R_std_basic_string_char__ {
    #[offset(0)]
    #[byte_size(32)]
    pub min: Vec<i8>,
    #[offset(32)]
    #[byte_size(32)]
    pub max: Vec<i8>,
}
impl R_std_basic_string_char__ {
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<R_std_basic_string_char__>) {
        let _a0 = _a0.as_pointer();
        field!(this, min).write(field!(_a0, min).with_mut(|__v: &mut Vec<i8>| __v.take_chars()));
        field!(this, max).write(field!(_a0, max).with_mut(|__v: &mut Vec<i8>| __v.take_chars()));
    }
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, min).write(vec![0]);
        field!(this, max).write(vec![0]);
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(8)]
pub struct R_int_ {
    #[offset(0)]
    pub min: i32,
    #[offset(4)]
    pub max: i32,
}
pub fn test_si1_0() {
    let p: Value<P> = <Value<P> as ZeroInitialization>::zero_init();
    {
        (field_ptr!(p.as_pointer(), a)).write({ 3 });
        (field_ptr!(p.as_pointer(), b)).write({ ({ (*p.borrow()).a } + 1) });
    };
    printf!(b"%d %d\n", { (*p.borrow()).a }, { (*p.borrow()).b });
    let q: Value<Q> = <Value<Q> as ZeroInitialization>::zero_init();
    {
        (field_ptr!(q.as_pointer(), s)).write({
            {
                let mut __bytes = (Ptr::<i8>::from_string_literal(b"hello")).to_c_bytes();
                __bytes.push(0);
                __bytes
            }
        });
        (field_ptr!(q.as_pointer(), n)).write({ (((*q.borrow()).s).len() - 1) });
        {
            (field_ptr!((field_ptr!(q.as_pointer(), p)), a)).write({ 1 });
            (field_ptr!((field_ptr!(q.as_pointer(), p)), b)).write({ ({ (*q.borrow()).p.a } + 1) });
        };
        {
            ((field_ptr!(q.as_pointer(), arr)).decay().offset(0)).write({ 4 });
            ((field_ptr!(q.as_pointer(), arr)).decay().offset(1))
                .write({ ((array_elem!(q.as_pointer(), arr, 0).read()) + 1) });
            ((field_ptr!(q.as_pointer(), arr)).decay().offset(2))
                .write({ ((array_elem!(q.as_pointer(), arr, 1).read()) * 2) });
        };
    };
    let _dtor_q = DestroyGuard::new(&q);
    printf!(
        b"%s %zu %d %d %d %d\n",
        (field_ref!(q.as_pointer(), s).decay()),
        { (*q.borrow()).n },
        { (*q.borrow()).p.a },
        { (*q.borrow()).p.b },
        (array_elem!(q.as_pointer(), arr, 1).read()),
        (array_elem!(q.as_pointer(), arr, 2).read())
    );
    let a: Value<Box<[i32]>> = Rc::new(RefCell::new((0..4).map(|_| 0_i32).collect::<Box<[i32]>>()));
    {
        (a.as_pointer().decay().offset(0)).write({ 1 });
        (a.as_pointer().decay().offset(1)).write({ ((*a.borrow())[(0) as usize] + 1) });
        (a.as_pointer().decay().offset(2))
            .write({ ((*a.borrow())[(1) as usize] + (*a.borrow())[(0) as usize]) });
        for __tmp_0 in 3..4 {
            (a.as_pointer().decay().offset(__tmp_0)).write({ 0_i32 });
        }
    };
    printf!(
        b"%d %d %d %d\n",
        (*a.borrow())[(0) as usize],
        (*a.borrow())[(1) as usize],
        (*a.borrow())[(2) as usize],
        (*a.borrow())[(3) as usize]
    );
    let n: Value<N> = <Value<N>>::default();
    *n.borrow_mut() = N {
        self_: (n.as_pointer()),
        v: 5,
    };
    printf!(b"%d\n", { (*n.borrow()).self_.clone() }.with(|__s| __s.v));
    let r: Value<R_std_basic_string_char__> =
        <Value<R_std_basic_string_char__> as ZeroInitialization>::zero_init();
    {
        (field_ptr!(r.as_pointer(), min)).write({
            {
                let mut __bytes = (Ptr::<i8>::from_string_literal(b"x")).to_c_bytes();
                __bytes.push(0);
                __bytes
            }
        });
        (field_ptr!(r.as_pointer(), max)).write({ ((*r.borrow()).min).clone() });
    };
    let _dtor_r = DestroyGuard::new(&r);
    {
        let __s = (Ptr::<i8>::from_string_literal(b"y")).to_c_bytes();
        ((*r.borrow_mut()).max).append_chars(&__s);
    };
    printf!(
        b"%s %s\n",
        (field_ref!(r.as_pointer(), min).decay()),
        (field_ref!(r.as_pointer(), max).decay())
    );
    let mut z: i32 = 3;
    let k: Value<R_int_> = <Value<R_int_> as ZeroInitialization>::zero_init();
    {
        (field_ptr!(k.as_pointer(), min)).write({ z });
        (field_ptr!(k.as_pointer(), max)).write({ { (*k.borrow()).min } });
    };
    printf!(b"%d\n", { (*k.borrow()).max });
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    ({ test_si1_0() });
    return 0;
}
libcc2rs::foreign_struct!(sigval);
libcc2rs::foreign_struct!(itimerspec);
pub fn __cpp2rust_init_globals() {}
