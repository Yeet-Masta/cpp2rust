extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
thread_local!(
    pub static d_0: Value<i32> = Rc::new(RefCell::new(0_i32));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(4)]
pub struct A {
    #[offset(0)]
    pub i: i32,
}
impl A {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Destructible for A {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        (*d_0.with(Value::clone).borrow_mut()).prefix_inc();
    }
}
impl Default for A {
    fn default() -> Self {
        { A { i: 0_i32 } }
    }
}
pub fn f_1(__return: Ptr<A>) {
    __return.write(<A>::default());
    return;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, Memberwise)]
#[memberwise(move_assign, copy_assign)]
#[byte_size(4)]
pub struct B {
    #[offset(0)]
    #[byte_size(4)]
    pub a: A,
}
impl B {
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, a).write({
            temporary!(__tmp_0: Value<A > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_0, { f_1(__tmp_0.as_pointer(),) }).with(Clone::clone)
        });
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, a)));
            }
        });
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyDefaultConstructible, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(1)]
pub struct E {}
impl Destructible for E {
    fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_pointer();
        {
            let mut __bytes = (Ptr::<i8>::from_string_literal(b"~E")).to_c_u8_bytes();
            __bytes.push(b'\n');
            match libcc2rs::c_stdout().write_stream(&__bytes) == __bytes.len() {
                true => __bytes.len() as i32,
                false => -1,
            }
        };
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyDefaultConstructible, Destructible, Memberwise)]
#[memberwise(move_assign, copy_assign)]
#[byte_size(8)]
pub struct C1 {
    #[offset(0)]
    #[byte_size(1)]
    pub b: E,
    #[offset(4)]
    pub n: i32,
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyDefaultConstructible, Destructible, Memberwise)]
#[memberwise(move_assign, copy_assign)]
#[byte_size(12)]
pub struct C2 {
    #[offset(0)]
    pub i: i32,
    #[offset(4)]
    #[byte_size(1)]
    pub b: E,
    #[offset(8)]
    pub n: i32,
}
pub fn thrower_2() -> i32 {
    ::libcc2rs::throw(Ptr::alloc(24), "int", [("i", |__p| Box::new(__p))]);
    return 42;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, Memberwise)]
#[memberwise(move_assign, copy_assign)]
#[byte_size(1)]
pub struct D {
    #[offset(0)]
    #[byte_size(1)]
    pub __base: E,
}
impl D {
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, __base).write(<E>::default());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        ::libcc2rs::throw(Ptr::alloc(1), "int", [("i", |__p| Box::new(__p))]);
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, Memberwise)]
#[memberwise(move_assign, copy_assign)]
#[byte_size(1)]
pub struct F {
    #[offset(0)]
    #[byte_size(1)]
    pub e: E,
}
impl F {
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, e).write(<E>::default());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, e)));
            }
        });
        ::libcc2rs::throw(Ptr::alloc(2), "int", [("i", |__p| Box::new(__p))]);
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, Memberwise)]
#[memberwise(move_assign, copy_assign)]
#[byte_size(8)]
pub struct G {
    #[offset(0)]
    #[byte_size(1)]
    pub __base: E,
    #[offset(1)]
    #[byte_size(1)]
    pub e: E,
    #[offset(4)]
    pub n: i32,
}
impl G {
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, __base).write(<E>::default());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(this, e).write(<E>::default());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, e)));
            }
        });
        field!(this, n).write({ thrower_2() });
    }
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    {
        object!(b, B::constructor_1());
    }
    printf!(b"%d\n", d_0.with(|rc| *rc.borrow()));
    match ::libcc2rs::catch::<()>(&["..."], || {
        object!(c, C1, |c| {
            (field_ptr!(c.clone(), b)).write(<E>::default());
            let _unwind = ::libcc2rs::UnwindGuard::new({
                let __field = field_ptr!(c.clone(), b);
                move || {
                    Destructible::destroy(ReferenceBinding::bind_lvalue(__field.offset(0)));
                }
            });
            (field_ptr!(c.clone(), n)).write({ thrower_2() });
        });
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            {
                let mut __bytes = (Ptr::<i8>::from_string_literal(b"c1")).to_c_u8_bytes();
                __bytes.push(b'\n');
                match libcc2rs::c_stdout().write_stream(&__bytes) == __bytes.len() {
                    true => __bytes.len() as i32,
                    false => -1,
                }
            };
        }
        _ => unreachable!(),
    };
    match ::libcc2rs::catch::<()>(&["..."], || {
        object!(c, C2, |c| {
            (field_ptr!(c.clone(), i)).write(1);
            (field_ptr!(c.clone(), b)).write(<E>::default());
            let _unwind = ::libcc2rs::UnwindGuard::new({
                let __field = field_ptr!(c.clone(), b);
                move || {
                    Destructible::destroy(ReferenceBinding::bind_lvalue(__field.offset(0)));
                }
            });
            (field_ptr!(c.clone(), n)).write({ thrower_2() });
        });
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            {
                let mut __bytes = (Ptr::<i8>::from_string_literal(b"c2")).to_c_u8_bytes();
                __bytes.push(b'\n');
                match libcc2rs::c_stdout().write_stream(&__bytes) == __bytes.len() {
                    true => __bytes.len() as i32,
                    false => -1,
                }
            };
        }
        _ => unreachable!(),
    };
    match ::libcc2rs::catch::<()>(&["..."], || {
        object!(x, D::constructor_1());
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            {
                let mut __bytes = (Ptr::<i8>::from_string_literal(b"d")).to_c_u8_bytes();
                __bytes.push(b'\n');
                match libcc2rs::c_stdout().write_stream(&__bytes) == __bytes.len() {
                    true => __bytes.len() as i32,
                    false => -1,
                }
            };
        }
        _ => unreachable!(),
    };
    match ::libcc2rs::catch::<()>(&["..."], || {
        object!(x, F::constructor_1());
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            {
                let mut __bytes = (Ptr::<i8>::from_string_literal(b"f")).to_c_u8_bytes();
                __bytes.push(b'\n');
                match libcc2rs::c_stdout().write_stream(&__bytes) == __bytes.len() {
                    true => __bytes.len() as i32,
                    false => -1,
                }
            };
        }
        _ => unreachable!(),
    };
    match ::libcc2rs::catch::<()>(&["..."], || {
        object!(x, G::constructor_1());
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            {
                let mut __bytes = (Ptr::<i8>::from_string_literal(b"g")).to_c_u8_bytes();
                __bytes.push(b'\n');
                match libcc2rs::c_stdout().write_stream(&__bytes) == __bytes.len() {
                    true => __bytes.len() as i32,
                    false => -1,
                }
            };
        }
        _ => unreachable!(),
    };
    match ::libcc2rs::catch::<()>(&["..."], || {
        let mut x: Ptr<D> = {
            let __p = Ptr::alloc(<D as ZeroInitialization>::zero_init());
            D::constructor_1(__p.clone());
            __p
        };
        {
            let __p = (x).clone();
            if !__p.is_null() {
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
                __p.delete();
            }
        };
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            {
                let mut __bytes = (Ptr::<i8>::from_string_literal(b"new")).to_c_u8_bytes();
                __bytes.push(b'\n');
                match libcc2rs::c_stdout().write_stream(&__bytes) == __bytes.len() {
                    true => __bytes.len() as i32,
                    false => -1,
                }
            };
        }
        _ => unreachable!(),
    };
    match ::libcc2rs::catch::<()>(&["..."], || {
        let es: Value<Box<[E]>> = Rc::new(RefCell::new(
            (0..2).map(|_| ZeroInitialization::zero_init()).collect(),
        ));
        {
            let mut _elements = ::libcc2rs::ElementsGuard::new({
                let __first = es.as_pointer().decay().offset(0);
                move |__i| {
                    Destructible::destroy(ReferenceBinding::bind_lvalue(__first.offset(__i)));
                }
            });
            (es.as_pointer().decay().offset(0)).write(<E>::default());
            _elements.constructed();
            (es.as_pointer().decay().offset(1)).write({
                {
                    thrower_2()
                };
                <E>::default()
            });
            _elements.constructed();
        };
        let _dtor_es = DestroyGuard::new(&es);
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            {
                let mut __bytes = (Ptr::<i8>::from_string_literal(b"array")).to_c_u8_bytes();
                __bytes.push(b'\n');
                match libcc2rs::c_stdout().write_stream(&__bytes) == __bytes.len() {
                    true => __bytes.len() as i32,
                    false => -1,
                }
            };
        }
        _ => unreachable!(),
    };
    return 0;
}
pub fn __cpp2rust_init_globals() {
    let _ = d_0.with(|_| ());
}
