extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(4)]
pub struct S {
    #[offset(0)]
    pub i: i32,
}
impl S {
    pub fn constructor_1(this: Ptr<Self>, mut i: i32) {
        field!(this, i).write(i);
        printf!(b"S %d\n", i);
    }
    pub fn constructor_2(this: Ptr<Self>, s: LvalueRef<Const<S>>) {
        let s = s.const_cast();
        field!(this, i).write(field!(s, i).read());
        printf!(b"copy %d\n", field!(this, i).read());
    }
    pub fn to_bool(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return field!(this, i).read() != 0;
    }
}
impl Destructible for S {
    fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_pointer();
        printf!(b"~S %d\n", field!(this, i).read());
    }
}
pub fn pick_0(__return: Ptr<S>, mut a: i32, mut b: i32) {
    __return.write({
        temporary!(__tmp_1: Value<S > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __tmp_0 = temporary!(__tmp_1, S::constructor_1(__tmp_1.as_pointer(), a));
            if { S::to_bool(LvalueRef::bind((__tmp_0).clone())) } {
                {
                    let __v: Value<S> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    S::constructor_2(__v.as_pointer(), LvalueRef::bind((__tmp_0).clone()));
                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                }
            } else {
                {
                    let __v: Value<S> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    S::constructor_1(__v.as_pointer(), b);
                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                }
            }
        }
    });
    return;
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(4)]
pub struct Tracked {
    #[offset(0)]
    pub id: i32,
}
impl Tracked {
    pub fn constructor_1(this: Ptr<Self>, mut id: i32) {
        field!(this, id).write(id);
        printf!(b"T %d %d\n", id, libcc2rs::uncaught_exceptions());
    }
    pub fn constructor_2(this: Ptr<Self>, o: LvalueRef<Const<Tracked>>) {
        let o = o.const_cast();
        field!(this, id).write(field!(o, id).read() + 1);
        printf!(
            b"copy %d %d\n",
            field!(this, id).read(),
            libcc2rs::uncaught_exceptions()
        );
    }
}
impl Destructible for Tracked {
    fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_pointer();
        printf!(
            b"~T %d %d\n",
            field!(this, id).read(),
            libcc2rs::uncaught_exceptions()
        );
    }
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(1)]
pub struct Thrower {}
impl Thrower {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<Thrower>>) {
        let _a0 = _a0.const_cast();
        ::libcc2rs::throw(Ptr::alloc(1), "int", [("i", |__p| Box::new(__p))]);
    }
}
impl Default for Thrower {
    fn default() -> Self {
        { Thrower {} }
    }
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    {
        temporary!(__tmp_2: Value<S > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        printf!(
            b"%d\n",
            field!(
                temporary!(__tmp_2, { pick_0(__tmp_2.as_pointer(), 1, 2,) }),
                i
            )
            .read()
        )
    };
    {
        temporary!(__tmp_3: Value<S > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        printf!(
            b"%d\n",
            field!(
                temporary!(__tmp_3, { pick_0(__tmp_3.as_pointer(), 0, 2,) }),
                i
            )
            .read()
        )
    };
    match ::libcc2rs::catch::<()>(&["7Tracked"], || {
        object!(t, Tracked::constructor_1(1));
        ::libcc2rs::throw(
            {
                let __p = Ptr::alloc(<Tracked as ZeroInitialization>::zero_init());
                Tracked::constructor_2(__p.clone(), LvalueRef::bind(t.as_pointer()));
                __p
            },
            "Tracked",
            [("7Tracked", |__p| Box::new(__p))],
        );
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<Ptr<Tracked>>("7Tracked") {
                let _noexcept = ::libcc2rs::NoExcept::copying();
                object!(
                    t,
                    Tracked::constructor_2(LvalueRef::bind((__thrown).clone()))
                );
                drop(_noexcept);
                printf!(
                    b"caught %d %d\n",
                    { (*t.borrow()).id },
                    libcc2rs::uncaught_exceptions()
                );
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
    match ::libcc2rs::catch::<()>(&["7Tracked"], || {
        ::libcc2rs::throw(
            {
                let __p = Ptr::alloc(<Tracked as ZeroInitialization>::zero_init());
                Tracked::constructor_1(__p.clone(), 5);
                __p
            },
            "Tracked",
            [("7Tracked", |__p| Box::new(__p))],
        );
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<Ptr<Tracked>>("7Tracked") {
                let t: Ptr<Tracked> = (__thrown).clone();
                printf!(b"caught %d\n", field!(t, id).read());
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
    match ::libcc2rs::catch::<()>(&["i"], || {
        object!(t, Two_1, |t| {
            Tracked::constructor_1(field_ptr!(t.clone(), a), 30);
            let _unwind = ::libcc2rs::UnwindGuard::new({
                let __field = field_ptr!(t.clone(), a);
                move || {
                    Destructible::destroy(ReferenceBinding::bind_lvalue(__field.offset(0)));
                }
            });
            (field_ptr!(t.clone(), x)).write(<Thrower>::default());
            Tracked::constructor_1(field_ptr!(t.clone(), b), 40);
            let _unwind = ::libcc2rs::UnwindGuard::new({
                let __field = field_ptr!(t.clone(), b);
                move || {
                    Destructible::destroy(ReferenceBinding::bind_lvalue(__field.offset(0)));
                }
            });
        });
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<Ptr<i32>>("i") {
                {
                    let mut __bytes = (Ptr::<i8>::from_string_literal(b"member")).to_c_u8_bytes();
                    __bytes.push(b'\n');
                    match libcc2rs::c_stdout().write_stream(&__bytes) == __bytes.len() {
                        true => __bytes.len() as i32,
                        false => -1,
                    }
                };
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
    0
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign, copy_assign)]
#[byte_size(12)]
pub struct Two_1 {
    #[offset(0)]
    #[byte_size(4)]
    pub a: Tracked,
    #[offset(4)]
    #[byte_size(1)]
    pub x: Thrower,
    #[offset(8)]
    #[byte_size(4)]
    pub b: Tracked,
}
impl Two_1 {
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<Two_1>>) {
        let _a0 = _a0.const_cast();
        Tracked::constructor_2(field_ptr!(this, a), LvalueRef::bind(field_ptr!(_a0, a)));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, a)));
            }
        });
        Thrower::constructor_2(field_ptr!(this, x), LvalueRef::bind(field_ptr!(_a0, x)));
        Tracked::constructor_2(field_ptr!(this, b), LvalueRef::bind(field_ptr!(_a0, b)));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, b)));
            }
        });
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<Two_1>) {
        let _a0 = _a0.as_pointer();
        Tracked::constructor_2(field_ptr!(this, a), LvalueRef::bind(field_ptr!(_a0, a)));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, a)));
            }
        });
        Thrower::constructor_2(field_ptr!(this, x), LvalueRef::bind(field_ptr!(_a0, x)));
        Tracked::constructor_2(field_ptr!(this, b), LvalueRef::bind(field_ptr!(_a0, b)));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, b)));
            }
        });
    }
}
pub fn __cpp2rust_init_globals() {}
