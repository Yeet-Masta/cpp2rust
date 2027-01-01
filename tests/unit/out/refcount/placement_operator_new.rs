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
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct Tag_ {}
pub fn operator_new_0(mut _a0: usize, _a1: LvalueRef<Const<Tag_>>, mut p: AnyPtr) -> AnyPtr {
    let _a1 = _a1.const_cast();
    return p;
}
pub fn operator_delete_1(mut _a0: AnyPtr, _a1: LvalueRef<Const<Tag_>>, mut _a2: AnyPtr) {
    let _a1 = _a1.const_cast();
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(1040)]
pub struct Arena {
    #[offset(0)]
    #[byte_size(1024)]
    #[array_len(1024)]
    pub data: Box<[i8]>,
    #[offset(1024)]
    pub used: usize,
}
impl Arena {
    pub fn take(this: LvalueRef<Self>, mut n: usize) -> AnyPtr {
        let this = this.as_pointer();
        let mut p: AnyPtr =
            (array_field_ptr!(this, data).offset((field!(this, used).read()) as isize)).to_any();
        field!(this, used).write({
            (field!(this, used).read()).wrapping_add(
                (((n).wrapping_add(15_usize)).wrapping_div(16_usize)).wrapping_mul(16_usize),
            )
        });
        return p;
    }
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for Arena {
    fn default() -> Self {
        {
            Arena {
                data: (0..1024).map(|_| 0_i8).collect::<Box<[i8]>>(),
                used: 0_usize,
            }
        }
    }
}
pub fn operator_new_2(mut n: usize, a: LvalueRef<Arena>) -> AnyPtr {
    let a = a.as_pointer();
    printf!(b"arena %zu\n", n);
    return { Arena::take(LvalueRef::bind((a).clone()), n) };
}
pub fn operator_new_arr_3(mut n: usize, a: LvalueRef<Arena>) -> AnyPtr {
    let a = a.as_pointer();
    printf!(b"arena[] %zu\n", n);
    return { Arena::take(LvalueRef::bind((a).clone()), n) };
}
pub fn operator_delete_4(mut _a0: AnyPtr, _a1: LvalueRef<Arena>) {
    let _a1 = _a1.as_pointer();
}
pub fn operator_delete_arr_5(mut _a0: AnyPtr, _a1: LvalueRef<Arena>) {
    let _a1 = _a1.as_pointer();
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(8)]
pub struct Counted {
    #[offset(0)]
    pub x: i32,
    #[offset(4)]
    pub y: i32,
}
impl Counted {
    pub fn constructor_1(this: Ptr<Self>, mut v: i32) {
        field!(this, x).write(v);
        field!(this, y).write(v * 2);
    }
    pub fn operator_new(mut n: usize) -> AnyPtr {
        (*live_6.with(Value::clone).borrow_mut()).prefix_inc();
        printf!(b"new %zu\n", n);
        return libcc2rs::c_malloc(n);
    }
    pub fn operator_delete(mut p: AnyPtr) {
        (*live_6.with(Value::clone).borrow_mut()).prefix_dec();
        printf!(b"delete\n");
        libcc2rs::c_free((p).clone());
    }
}
impl Destructible for Counted {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        printf!(b"~%d\n", field!(this, x).read());
    }
}
thread_local!(
    pub static live_6: Value<i32> = Rc::new(RefCell::new(0));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, Memberwise)]
#[memberwise(move_assign, copy_assign)]
#[byte_size(16)]
pub struct Derived {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: Counted,
    #[offset(8)]
    pub d: f64,
}
impl Derived {
    pub fn constructor_1(this: Ptr<Self>) {
        Counted::constructor_1(field_ptr!(this, __base), 7);
        field!(this, d).write(1.5_f64);
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(16)]
pub struct Node {
    #[offset(0)]
    pub v: i32,
    #[offset(8)]
    #[byte_size(8)]
    pub next: Ptr<Node>,
}
pub fn make_7() -> Ptr<Node> {
    let mut p: Ptr<Node> = libcc2rs::c_malloc(16usize).reinterpret_cast::<Node>();
    {
        temporary!(__tmp_0: Value<Tag_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __m = {
                temporary!(__tmp_0 = Rc::new(RefCell::new(<Tag_>::default())));
                operator_new_0(
                    (16_usize) as usize,
                    LvalueRef::bind(__tmp_0.as_pointer()),
                    (p).to_any(),
                )
            };
            let __p = __m.offset(0).reinterpret_cast::<Node>();
            (__p.clone()).write(<Node>::default());
            __p
        }
    };
    return p;
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let mut n: Ptr<Node> = { make_7() };
    field!(n, v).write(3);
    printf!(
        b"%d %d\n",
        field!(n, v).read(),
        ((field!(n, next).cloned()).is_null()) as i32
    );
    libcc2rs::c_free((n).to_any());
    let a: Value<Arena> = Rc::new(RefCell::new(<Arena>::default()));
    let mut m: Ptr<Node> = {
        let __m = { operator_new_2((16_usize) as usize, LvalueRef::bind(a.as_pointer())) };
        let __p = __m.offset(0).reinterpret_cast::<Node>();
        (__p.clone()).write(Node {
            v: 4,
            next: Ptr::<Node>::null(),
        });
        __p
    };
    let mut k: Ptr<Node> = {
        let __m = { operator_new_2((16_usize) as usize, LvalueRef::bind(a.as_pointer())) };
        let __p = __m.offset(0).reinterpret_cast::<Node>();
        (__p.clone()).write(Node {
            v: 5,
            next: (m).clone(),
        });
        __p
    };
    printf!(
        b"%d %d %zu\n",
        field!(k, v).read(),
        field!(field!(k, next).cloned(), v).read(),
        { (*a.borrow()).used }
    );
    let mut q: Ptr<i32> = {
        let __n = (4_usize) as usize;
        let __m = { operator_new_arr_3((__n * 4) as usize, LvalueRef::bind(a.as_pointer())) };
        let __first = __m.offset(0).reinterpret_cast::<i32>();
        {
            let __p = __first.clone().offset(0 as isize);
            (__p.clone()).write(1);
        }
        {
            let __p = __first.clone().offset(1 as isize);
            (__p.clone()).write(2);
        }
        {
            let __p = __first.clone().offset(2 as isize);
            (__p.clone()).write(3);
        }
        {
            let __p = __first.clone().offset(3 as isize);
            (__p.clone()).write(4);
        }
        for __i in 4..__n {
            let __p = __first.clone().offset(__i as isize);
            (__p.clone()).write(0_i32);
        }
        __m.offset(0).reinterpret_cast::<i32>()
    };
    printf!(b"%d %zu\n", elem!(q, 3).read(), { (*a.borrow()).used });
    let mut c: Ptr<Counted> = {
        let __m = { Counted::operator_new((8_usize) as usize) };
        let __p = __m.offset(0).reinterpret_cast::<Counted>();
        Counted::constructor_1(__p.clone(), 9);
        __p
    };
    printf!(
        b"%d %d\n",
        field!(c, y).read(),
        live_6.with(|rc| *rc.borrow())
    );
    {
        let __p = (c).clone();
        if !__p.is_null() {
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.offset(0)));
            {
                Counted::operator_delete(__p.to_any())
            };
        }
    };
    printf!(b"%d\n", live_6.with(|rc| *rc.borrow()));
    let mut d: Ptr<Derived> = {
        let __m = { Counted::operator_new((16_usize) as usize) };
        let __p = __m.offset(0).reinterpret_cast::<Derived>();
        Derived::constructor_1(__p.clone());
        __p
    };
    printf!(b"%g\n", field!(d, d).read());
    {
        let __p = (d).clone();
        if !__p.is_null() {
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.offset(0)));
            {
                Counted::operator_delete(__p.to_any())
            };
        }
    };
    let mut g: Ptr<Counted> = {
        let __p = Ptr::alloc(<Counted as ZeroInitialization>::zero_init());
        Counted::constructor_1(__p.clone(), 1);
        __p
    };
    {
        let __p = (g).clone();
        if !__p.is_null() {
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        }
    };
    let mut z: Ptr<i32> = Ptr::alloc(3);
    printf!(b"%d\n", z.read());
    z.delete();
    0
}
pub fn __cpp2rust_init_globals() {
    let _ = live_6.with(|_| ());
}
