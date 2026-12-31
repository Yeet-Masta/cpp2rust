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
pub fn mk_0(v: LvalueRef<Const<Vec<i8>>>) -> Ptr<Vec<i8>> {
    let v = v.const_cast();
    return Ptr::alloc((*v.upgrade().deref()).clone());
}
pub fn mk_1(v: LvalueRef<Const<CxxVector<i32>>>) -> Ptr<CxxVector<i32>> {
    let v = v.const_cast();
    return {
        let __p = Ptr::alloc(<CxxVector<i32> as ZeroInitialization>::zero_init());
        CxxVector::construct((__p.clone()), (((v).clone()).bind_lvalue_const(),));
        __p
    };
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let s: Value<Vec<i8>> = Rc::new(RefCell::new({
        let mut __bytes = (Ptr::<i8>::from_string_literal(b"ab")).to_c_bytes();
        __bytes.push(0);
        __bytes
    }));
    let _dtor_s = DestroyGuard::new(&s);
    let mut p: Ptr<Vec<i8>> = ({ mk_0(LvalueRef::bind(s.as_pointer())) });
    {
        let __s = (Ptr::<i8>::from_string_literal(b"c")).to_c_bytes();
        p.with_mut(|__v: &mut Vec<i8>| __v.append_chars(&__s));
    };
    object!(v, (CxxVector<i32>), |v| CxxVector::construct(
        (v.clone()),
        (((Rc::new(RefCell::new(CxxInitializerList::new(
            ((Rc::new(RefCell::new(Box::<[_]>::from([1, 2,])))).decay()),
            2
        ))))
        .as_pointer())
        .bind_parameter_object(),)
    ));
    let mut q: Ptr<CxxVector<i32>> = ({ mk_1(LvalueRef::bind(v.as_pointer())) });
    CxxVector::push_back(((q).clone()).bind_lvalue(), (3));
    let mut r: Ptr<Vec<i8>> = Ptr::alloc((*s.borrow()).clone());
    let mut e: Ptr<Vec<i8>> = Ptr::alloc(vec![0]);
    {
        let __s = (Ptr::<i8>::from_string_literal(b"z")).to_c_bytes();
        e.with_mut(|__v: &mut Vec<i8>| __v.append_chars(&__s));
    };
    printf!(
        b"%s %s %zu %s %s\n",
        (s.decay()),
        (p.decay()),
        (*q.upgrade().deref()).size(),
        (r.decay()),
        (e.decay())
    );
    {
        let __p = p;
        if !__p.is_null() {
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        }
    };
    {
        let __p = q;
        if !__p.is_null() {
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        }
    };
    {
        let __p = r;
        if !__p.is_null() {
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        }
    };
    {
        let __p = e;
        if !__p.is_null() {
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        }
    };
    0
}
libcc2rs::foreign_struct!(sigval);
libcc2rs::foreign_struct!(itimerspec);
pub fn __cpp2rust_init_globals() {}
