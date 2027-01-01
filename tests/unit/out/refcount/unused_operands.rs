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
pub struct S {}
impl S {
    pub fn f() -> i32 {
        return 3;
    }
    pub fn foo(this: LvalueRef<Self>) -> Ptr<S> {
        let this = this.as_pointer();
        i_0.with(|rc| *rc.borrow_mut() = 0);
        return (this).clone();
    }
}
thread_local!(
    pub static i_0: Value<i32> = Rc::new(RefCell::new(1));
);
thread_local!(
    pub static c_1: Value<i32> = Rc::new(RefCell::new(0_i32));
);
pub fn g_2() -> S {
    (*c_1.with(Value::clone).borrow_mut()).prefix_inc();
    return <S>::default();
}
pub fn r_3() -> LvalueRef<S> {
    c_1.with(|rc| *rc.borrow_mut() += 10);
    return LvalueRef::bind(s_4.with(|v| v.as_pointer()));
}
thread_local!(
    static s_4: Value<S> = Rc::new(RefCell::new(<S>::default()));
);
thread_local!(
    pub static many_5: Value<Box<[S]>> = Rc::new(RefCell::new(
        (0..3).map(|_| <S>::default()).collect::<Box<[S]>>(),
    ));
);
pub fn nothing_6(mut p: Ptr<i32>) -> Ptr<i32> {
    return p;
}
thread_local!(
    pub static n_7: Value<AnyPtr> = Rc::new(RefCell::new(AnyPtr::default()));
);
pub fn fn_8() -> LvalueRef<Const<AnyPtr>> {
    c_1.with(|rc| *rc.borrow_mut() += 1000);
    return LvalueRef::bind(n_7.with(|v| v.as_pointer()));
}
thread_local!(
    pub static a_9: Value<Box<[i32]>> = Rc::new(RefCell::new(Box::<[_]>::from([1, 2, 3, 4])));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible)]
#[virtual_delete]
#[byte_size(8)]
pub struct A {
    #[offset(0)]
    #[byte_size(8)]
    pub __vptr: VPtr<A_VTable>,
}
pub struct A_VTable {
    pub __type: TypeInfo,
    pub __cast: fn(Ptr<A>, ::std::any::TypeId) -> Option<Box<dyn ::std::any::Any>>,
    pub __delete: fn(Ptr<A>),
    pub __destroy: fn(Ptr<A>),
    pub copy_assign: fn(LvalueRef<A>, LvalueRef<Const<A>>) -> LvalueRef<A>,
}
impl A {
    const __VTABLE_0: A_VTable = A_VTable {
        __type: TypeInfo::of::<A>(c"1A"),
        __cast: |__this, __type| {
            let __p = __this;
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            None
        },
        __delete: |__this| {
            let __p = __this;
            __p.delete();
        },
        __destroy: |__this| {
            let __p = __this;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        copy_assign: |__this, __a0| A::copy_assign(LvalueRef::bind(__this.as_pointer()), __a0),
    };
    pub fn copy_assign_virtual(this: LvalueRef<A>, __a0: LvalueRef<Const<A>>) -> LvalueRef<A> {
        let __f = this.as_pointer().with(|__s| __s.__vptr).get().copy_assign;
        __f(this, __a0)
    }
}
impl A {
    fn delete_virtual(__p: Ptr<A>) {
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl A {
    fn destroy_virtual(this: LvalueRef<A>) {
        let __p = this.as_pointer();
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl A {
    pub fn copy_assign(this: LvalueRef<Self>, _a0: LvalueRef<Const<A>>) -> LvalueRef<A> {
        let this = this.as_pointer();
        let _a0 = _a0.const_cast();
        {
            let mut __bytes = (Ptr::<i8>::from_string_literal(b"assign")).to_c_u8_bytes();
            __bytes.push(b'\n');
            match libcc2rs::c_stdout().write_stream(&__bytes) == __bytes.len() {
                true => __bytes.len() as i32,
                false => -1,
            }
        };
        return LvalueRef::bind((this).clone());
    }
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, __vptr).write(VPtr::new(&A::__VTABLE_0));
    }
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<A>>) {
        let _a0 = _a0.const_cast();
        field!(this, __vptr).write(VPtr::new(&A::__VTABLE_0));
    }
}
pub fn left_10() -> LvalueRef<A> {
    {
        let mut __bytes = (Ptr::<i8>::from_string_literal(b"left")).to_c_u8_bytes();
        __bytes.push(b'\n');
        match libcc2rs::c_stdout().write_stream(&__bytes) == __bytes.len() {
            true => __bytes.len() as i32,
            false => -1,
        }
    };
    let _ = x_11.with(|_| ());
    return LvalueRef::bind(x_11.with(|v| v.as_pointer()));
}
thread_local!(
    static x_11: Value<A> = {
        let __static: Value<A> = Rc::new(RefCell::new({
            let __v: Value<A> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            A::constructor_1(__v.as_pointer());
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }));
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(ReferenceBinding::bind_lvalue(
                x_11.with(Value::clone).as_pointer(),
            ))
        });
        __static
    };
);
pub fn right_12() -> LvalueRef<A> {
    {
        let mut __bytes = (Ptr::<i8>::from_string_literal(b"right")).to_c_u8_bytes();
        __bytes.push(b'\n');
        match libcc2rs::c_stdout().write_stream(&__bytes) == __bytes.len() {
            true => __bytes.len() as i32,
            false => -1,
        }
    };
    let _ = x_13.with(|_| ());
    return LvalueRef::bind(x_13.with(|v| v.as_pointer()));
}
thread_local!(
    static x_13: Value<A> = {
        let __static: Value<A> = Rc::new(RefCell::new({
            let __v: Value<A> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            A::constructor_1(__v.as_pointer());
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }));
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(ReferenceBinding::bind_lvalue(
                x_13.with(Value::clone).as_pointer(),
            ))
        });
        __static
    };
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(4)]
pub struct P {
    #[offset(0)]
    pub x: i32,
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(4)]
pub struct Q {
    #[offset(0)]
    #[byte_size(4)]
    pub __base: P,
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    printf!(b"%d\n", {
        {
            g_2()
        };
        { S::f() }
    });
    ({
        {
            g_2()
        };
        i_0.with(|v| v.as_pointer())
    })
    .write(42);
    printf!(
        b"%d %d\n",
        c_1.with(|rc| *rc.borrow()),
        i_0.with(|rc| *rc.borrow())
    );
    let mut s: Ptr<S> = Ptr::alloc(<S>::default());
    printf!(b"%d\n", {
        {
            S::foo(LvalueRef::bind((s).clone()))
        };
        i_0.with(|rc| *rc.borrow())
    });
    printf!(
        b"%d %d\n",
        {
            {
                r_3()
            };
            { S::f() }
        },
        {
            {
                r_3()
            };
            { S::f() }
        }
    );
    let mut i: i32 = 0;
    {
        (*many_5.with(Value::clone).borrow_mut())[(i.postfix_inc()) as usize];
        { S::f() }
    };
    printf!(b"%d %d\n", c_1.with(|rc| *rc.borrow()), i);
    printf!(
        b"%d\n",
        (({
            nothing_6({
                c_1.with(|rc| *rc.borrow_mut() += 100);
                Ptr::<i32>::null()
            })
        })
        .is_null()) as i32
    );
    let mut np: Ptr<i32> = {
        {
            fn_8()
        };
        Ptr::<i32>::null()
    };
    printf!(
        b"%d %d\n",
        c_1.with(|rc| *rc.borrow()),
        ((np).is_null()) as i32
    );
    let mut b: i32 = 1;
    let x: Value<Ptr<i32>> = Rc::new(RefCell::new(a_9.with(|v| v.decay())));
    let mut t: i32 = elem!(
        {
            b = 4;
            (*x.borrow()).clone()
        },
        {
            b *= 2;
            3_i32
        }
    )
    .read();
    printf!(b"%d %d\n", b, t);
    t = elem!(*x.borrow(), {
        b = 3;
        2_i32
    })
    .read();
    printf!(b"%d %d\n", b, t);
    {
        let _arg0: Ptr<A> = ({ right_12() }).as_pointer();
        A::copy_assign_virtual(
            LvalueRef::bind(({ left_10() }).as_pointer()),
            LvalueRef::bind(_arg0),
        )
    };
    let mut p: P = {
        temporary!(__tmp_0: Value<P > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __rhs = P { x: 7 };
            let __lhs = temporary!(__tmp_0 = Rc::new(RefCell::new(<P>::default())));
            __lhs.write(__rhs);
            __lhs.read()
        }
    };
    let q: Value<Q> = Rc::new(RefCell::new({
        temporary!(__tmp_1: Value<Q > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __rhs = Q { __base: P { x: 8 } };
            let __lhs = temporary!(__tmp_1 = Rc::new(RefCell::new(<Q>::default())));
            __lhs.write(__rhs);
            __lhs.read()
        }
    }));
    printf!(b"%d %d\n", p.x, { { (*q.borrow()).__base }.x });
    s.delete();
    return 0;
}
pub fn __cpp2rust_init_globals() {
    let _ = i_0.with(|_| ());
    let _ = c_1.with(|_| ());
    let _ = many_5.with(|_| ());
    let _ = n_7.with(|_| ());
    let _ = a_9.with(|_| ());
}
