extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
thread_local!(
    pub static j_0: Value<i32> = Rc::new(RefCell::new(0_i32));
);
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(1)]
pub struct Copied {}
impl Copied {
    pub fn constructor_1(this: Ptr<Self>) {
        (*s_1.with(Value::clone).borrow_mut())
            [((*j_0.with(Value::clone).borrow_mut()).postfix_inc()) as usize] = (this).clone();
    }
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<Copied>>) {
        let _a0 = _a0.const_cast();
        (*s_1.with(Value::clone).borrow_mut())
            [((*j_0.with(Value::clone).borrow_mut()).postfix_inc()) as usize] = (this).clone();
    }
}
impl Destructible for Copied {
    fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_pointer();
        {
            let mut k: i32 = 0;
            'loop_: while k < j_0.with(|rc| *rc.borrow()) {
                'for_body: {
                    if ({
                        let __idx0 = (k) as usize;
                        s_1.with(|rc| rc.borrow()[__idx0].clone())
                    }) == this
                    {
                        {
                            let mut __bytes =
                                (Ptr::<i8>::from_string_literal(b"known")).to_c_u8_bytes();
                            __bytes.push(b'\n');
                            match libcc2rs::c_stdout().write_stream(&__bytes) == __bytes.len() {
                                true => __bytes.len() as i32,
                                false => -1,
                            }
                        };
                        return;
                    }
                }
                k.prefix_inc();
            }
        }
        {
            let mut __bytes = (Ptr::<i8>::from_string_literal(b"unknown")).to_c_u8_bytes();
            __bytes.push(b'\n');
            match libcc2rs::c_stdout().write_stream(&__bytes) == __bytes.len() {
                true => __bytes.len() as i32,
                false => -1,
            }
        };
    }
}
thread_local!(
    pub static s_1: Value<Box<[Ptr<Copied>]>> = Rc::new(RefCell::new(
        (0..9)
            .map(|_| Ptr::<Copied>::null())
            .collect::<Box<[Ptr<Copied>]>>(),
    ));
);
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign, copy_assign)]
#[byte_size(8)]
pub struct Holder {
    #[offset(0)]
    pub i: i32,
    #[offset(4)]
    #[byte_size(1)]
    pub s: Copied,
}
impl Holder {
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<Holder>>) {
        let _a0 = _a0.const_cast();
        field!(this, i).write(field!(_a0, i).read());
        Copied::constructor_2(field_ptr!(this, s), LvalueRef::bind(field_ptr!(_a0, s)));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, s)));
            }
        });
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<Holder>) {
        let _a0 = _a0.as_pointer();
        field!(this, i).write({ (*_a0.upgrade().deref()).i });
        Copied::constructor_2(field_ptr!(this, s), LvalueRef::bind(field_ptr!(_a0, s)));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, s)));
            }
        });
    }
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, i).write(0_i32);
        Copied::constructor_1(field_ptr!(this, s));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, s)));
            }
        });
    }
}
thread_local!(
    pub static t_2: Value<Holder> = {
        let __static: Value<Holder> = {
            let __v: Value<Holder> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            Holder::constructor_1(__v.as_pointer());
            __v
        };
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(ReferenceBinding::bind_lvalue(
                t_2.with(Value::clone).as_pointer(),
            ))
        });
        __static
    };
);
pub fn f_3(__return: Ptr<Holder>) {
    Holder::constructor_2(
        __return.clone(),
        LvalueRef::bind(t_2.with(|v| v.as_pointer())),
    );
    return;
}
pub fn g_4(_a0: ParameterObject<Copied>) {
    let _a0 = _a0.as_pointer();
}
thread_local!(
    pub static c_5: Value<i32> = Rc::new(RefCell::new(0_i32));
);
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(4)]
pub struct A {
    #[offset(0)]
    pub a: i32,
}
impl A {
    pub fn constructor_1(this: Ptr<Self>, mut n: i32) {
        field!(this, a).write(n);
        (*c_5.with(Value::clone).borrow_mut()).prefix_inc();
    }
    pub fn constructor_2(this: Ptr<Self>, o: LvalueRef<Const<A>>) {
        let o = o.const_cast();
        field!(this, a).write(field!(o, a).read());
        (*c_5.with(Value::clone).borrow_mut()).prefix_inc();
    }
}
impl Destructible for A {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        (*c_5.with(Value::clone).borrow_mut()).prefix_dec();
        if field!(this, a).read() == 4 {
            ::libcc2rs::throw(
                Ptr::alloc(field!(this, a).read()),
                "int",
                [("i", |__p| Box::new(__p))],
            );
        }
    }
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(8)]
pub struct B {
    #[offset(0)]
    #[byte_size(8)]
    #[array_len(2)]
    pub a: Box<[A]>,
}
impl B {
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<B>>) {
        let _a0 = _a0.const_cast();
        for __tmp_0 in 0..2 {
            A::constructor_2(
                field_ptr!(this, a).decay().offset(__tmp_0),
                LvalueRef::bind(array_field_ptr!(_a0, a).offset(__tmp_0)),
            );
        }
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, a)));
            }
        });
    }
}
impl Destructible for B {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        let _member = ::libcc2rs::ScopeGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, a)));
            }
        });
    }
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(4)]
pub struct S {
    #[offset(0)]
    pub id: i32,
}
impl S {
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, id).write((*next_6.with(Value::clone).borrow_mut()).postfix_inc());
        printf!(b"S%d ", field!(this, id).read());
    }
    pub fn constructor_2(this: Ptr<Self>, o: LvalueRef<Const<S>>) {
        let o = o.const_cast();
        field!(this, id).write((*next_6.with(Value::clone).borrow_mut()).postfix_inc());
        printf!(b"C%d<%d ", field!(this, id).read(), field!(o, id).read());
    }
}
impl Destructible for S {
    fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_pointer();
        printf!(b"~%d ", field!(this, id).read());
    }
}
thread_local!(
    pub static next_6: Value<i32> = Rc::new(RefCell::new(0_i32));
);
pub fn make_7(__return: Ptr<S>) {
    S::constructor_1(__return.clone());
    return;
}
pub fn pick_8(__return: Ptr<S>, mut b: bool) {
    object!(a, S::constructor_1());
    S::constructor_2(
        __return.clone(),
        LvalueRef::bind(if b {
            a.as_pointer()
        } else {
            ::libcc2rs::throw(
                {
                    let __p = Ptr::alloc(<S as ZeroInitialization>::zero_init());
                    S::constructor_1(__p.clone());
                    __p
                },
                "S",
                [("1S", |__p| Box::new(__p))],
            )
        }),
    );
    return;
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    {
        temporary!(__tmp_3: Value<Holder > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_1: Value<Copied > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_1,
                Copied::constructor_2(
                    __tmp_1.as_pointer(),
                    LvalueRef::bind(match temporary!(__tmp_3, { f_3(__tmp_3.as_pointer(),) }) {
                        __tmp_2 => field_ptr!(__tmp_2, s),
                    })
                )
            );
            g_4(ParameterObject::bind(__tmp_1.as_pointer()))
        }
    };
    printf!(b"%d\n", j_0.with(|rc| *rc.borrow()));
    match ::libcc2rs::catch::<()>(&["..."], || {
        object!(b, B, |b| {
            {
                let mut _elements = ::libcc2rs::ElementsGuard::new({
                    let __first = field_ptr!(b.clone(), a).decay().offset(0);
                    move |__i| {
                        Destructible::destroy(ReferenceBinding::bind_lvalue(__first.offset(__i)));
                    }
                });
                A::constructor_1(field_ptr!(b.clone(), a).decay().offset(0), 3);
                _elements.constructed();
                A::constructor_1(field_ptr!(b.clone(), a).decay().offset(1), 4);
                _elements.constructed();
            };
            let _unwind = ::libcc2rs::UnwindGuard::new({
                let __field = field_ptr!(b.clone(), a);
                move || {
                    Destructible::destroy(ReferenceBinding::bind_lvalue(__field.offset(0)));
                }
            });
        });
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            {
                let mut __bytes = (Ptr::<i8>::from_string_literal(b"caught")).to_c_u8_bytes();
                __bytes.push(b'\n');
                match libcc2rs::c_stdout().write_stream(&__bytes) == __bytes.len() {
                    true => __bytes.len() as i32,
                    false => -1,
                }
            };
        }
        _ => unreachable!(),
    };
    printf!(b"c %d\n", c_5.with(|rc| *rc.borrow()));
    match ::libcc2rs::catch::<()>(&["1S"], || {
        object!(s0, S::constructor_1());
        ::libcc2rs::throw(
            {
                let __p = Ptr::alloc(<S as ZeroInitialization>::zero_init());
                S::constructor_2(__p.clone(), LvalueRef::bind(s0.as_pointer()));
                __p
            },
            "S",
            [("1S", |__p| Box::new(__p))],
        );
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<Ptr<S>>("1S") {
                let _noexcept = ::libcc2rs::NoExcept::copying();
                object!(s2, S::constructor_2(LvalueRef::bind((__thrown).clone())));
                drop(_noexcept);
                {
                    let mut __bytes = (Ptr::<i8>::from_string_literal(b"in")).to_c_u8_bytes();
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
    {
        let mut __bytes = (Ptr::<i8>::from_string_literal(b"")).to_c_u8_bytes();
        __bytes.push(b'\n');
        match libcc2rs::c_stdout().write_stream(&__bytes) == __bytes.len() {
            true => __bytes.len() as i32,
            false => -1,
        }
    };
    match ::libcc2rs::catch::<()>(&["1S"], || {
        {
            temporary!(__tmp_4: Value<S > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                temporary!(__tmp_4, { pick_8(__tmp_4.as_pointer(), false,) });
            }
        };
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<Ptr<S>>("1S") {
                let s: Ptr<S> = (__thrown).clone();
                printf!(b"s%d\n", field!(s, id).read());
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
    {
        let mut __bytes = (Ptr::<i8>::from_string_literal(b"")).to_c_u8_bytes();
        __bytes.push(b'\n');
        match libcc2rs::c_stdout().write_stream(&__bytes) == __bytes.len() {
            true => __bytes.len() as i32,
            false => -1,
        }
    };
    match ::libcc2rs::catch::<()>(&["1S"], || {
        ::libcc2rs::throw(
            {
                let __p = Ptr::alloc(<S as ZeroInitialization>::zero_init());
                {
                    make_7(__p.clone())
                };
                __p
            },
            "S",
            [("1S", |__p| Box::new(__p))],
        );
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<Ptr<S>>("1S") {
                let s: Ptr<S> = (__thrown).clone();
                printf!(b"s%d\n", field!(s, id).read());
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
    {
        let mut __bytes = (Ptr::<i8>::from_string_literal(b"")).to_c_u8_bytes();
        __bytes.push(b'\n');
        match libcc2rs::c_stdout().write_stream(&__bytes) == __bytes.len() {
            true => __bytes.len() as i32,
            false => -1,
        }
    };
    0
}
pub fn __cpp2rust_init_globals() {
    let _ = j_0.with(|_| ());
    let _ = s_1.with(|_| ());
    let _ = t_2.with(|_| ());
    let _ = c_5.with(|_| ());
    let _ = next_6.with(|_| ());
}
