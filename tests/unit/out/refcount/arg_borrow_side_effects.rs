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
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(4)]
pub struct C {
    #[offset(0)]
    pub v: i32,
}
impl C {
    pub fn bump(this: LvalueRef<Self>) -> i32 {
        let this = this.as_pointer();
        return field!(this, v).with_mut(|__v| __v.prefix_inc().clone());
    }
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for C {
    fn default() -> Self {
        { C { v: 1 } }
    }
}
pub fn inc_0(r: LvalueRef<i32>) -> i32 {
    let r = r.as_pointer();
    return r.with_mut(|__v| __v.prefix_inc().clone());
}
pub fn sum_1(mut a: i32, mut b: i32) -> i32 {
    return (a + b);
}
pub fn twice_2(mut p: Ptr<i32>) -> i32 {
    {
        p.with_mut(|__v| *__v = *__v * 2)
    };
    return (p.read());
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let x: Value<i32> = Rc::new(RefCell::new(1));
    let mut a: i32 = ({
        sum_1(
            { (*x.borrow()) },
            ({ inc_0(LvalueRef::bind(x.as_pointer())) }),
        )
    });
    printf!(b"%d\n", a);
    printf!(
        b"%d %d\n",
        { (*x.borrow()) },
        ({ inc_0(LvalueRef::bind(x.as_pointer()),) })
    );
    let c: Value<C> = Rc::new(RefCell::new(<C>::default()));
    printf!(
        b"%d %d\n",
        { (*c.borrow()).v },
        ({ C::bump(LvalueRef::bind(c.as_pointer()),) })
    );
    let mut s: i32 = ({
        sum_1(
            { (*c.borrow()).v },
            ({ C::bump(LvalueRef::bind(c.as_pointer())) }),
        )
    });
    printf!(b"%d\n", s);
    let arr: Value<Box<[i32]>> = Rc::new(RefCell::new(Box::<[_]>::from([1, 2])));
    printf!(
        b"%d %d\n",
        { (*arr.borrow())[(0) as usize] },
        ({ twice_2((arr.decay().offset(0)),) })
    );
    let f: Value<FnPtr<fn() -> i32>> = Rc::new(RefCell::new(lambda!(
        {
            let x: Ptr<i32> = x.as_pointer();
        },
        || -> i32 {
            return x.with_mut(|__v| __v.prefix_inc().clone());
        }
    )));
    printf!(b"%d %d\n", { (*x.borrow()) }, ({ (*f.borrow()).call() }));
    let t: Value<Vec<i8>> = Rc::new(RefCell::new({
        let mut __bytes = (Ptr::<i8>::from_string_literal(b"ab")).to_c_bytes();
        __bytes.push(0);
        __bytes
    }));
    let _dtor_t = DestroyGuard::new(&t);
    printf!(
        b"%zu %zu\n",
        { ((*t.borrow()).len() - 1) },
        ((*{
            let __s = (Ptr::<i8>::from_string_literal(b"c")).to_c_bytes();
            (*t.borrow_mut()).append_chars(&__s);
            t.as_pointer()
        }
        .upgrade()
        .deref())
        .len()
            - 1)
    );
    0
}
libcc2rs::foreign_struct!(sigval);
libcc2rs::foreign_struct!(itimerspec);
pub fn __cpp2rust_init_globals() {}
