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
#[byte_size(4)]
pub struct T {
    #[offset(0)]
    pub a: i32,
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyDefaultConstructible, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(8)]
pub struct N {
    #[offset(0)]
    #[byte_size(8)]
    pub p: Ptr<i32>,
}
impl Destructible for N {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        field!(this, p).cloned().with_mut(|__v| __v.postfix_inc());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(16)]
pub struct Vec_T_ {
    #[offset(0)]
    #[byte_size(8)]
    pub a: Ptr<T>,
    #[offset(8)]
    pub n: i32,
}
impl Vec_T_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn push(this: LvalueRef<Self>, x: LvalueRef<Const<T>>) -> Ptr<T> {
        let this = this.as_pointer();
        let x = x.const_cast();
        return {
            let __p = ((field!(this, a)
                .cloned()
                .offset((field!(this, n).with_mut(|__v| __v.postfix_inc())) as isize))
            .to_any())
            .reinterpret_cast::<T>();
            (__p.clone()).write(x.read());
            __p
        };
    }
    pub fn fini(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        let mut p: Ptr<T> = field!(this, a)
            .cloned()
            .offset((field!(this, n).read()) as isize)
            .offset(-((1) as isize));
        {
            let mut i: i32 = field!(this, n).read();
            'loop_: while i != 0 {
                'for_body: {
                    _ = p.postfix_dec();
                }
                i.postfix_dec();
            }
        }
        field!(this, n).write(0);
        libcc2rs::c_free((field!(this, a).cloned()).to_any());
    }
    pub fn pop(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        if field!(this, n).read() != 0 {
            field!(this, n).with_mut(|__v| __v.postfix_dec());
        }
    }
    pub fn tail(this: LvalueRef<Self>) -> LvalueRef<T> {
        let this = this.as_pointer();
        return LvalueRef::bind(
            field!(this, a)
                .cloned()
                .offset((field!(this, n).read() - 1) as isize),
        );
    }
}
impl Destructible for Vec_T_ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            Vec_T_::fini(LvalueRef::bind(this.clone()))
        };
    }
}
impl Default for Vec_T_ {
    fn default() -> Self {
        {
            Vec_T_ {
                a: libcc2rs::c_malloc((8_usize).wrapping_mul(4usize as usize))
                    .reinterpret_cast::<T>(),
                n: 0,
            }
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(16)]
pub struct Vec_N_ {
    #[offset(0)]
    #[byte_size(8)]
    pub a: Ptr<N>,
    #[offset(8)]
    pub n: i32,
}
impl Vec_N_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn push(this: LvalueRef<Self>, x: LvalueRef<Const<N>>) -> Ptr<N> {
        let this = this.as_pointer();
        let x = x.const_cast();
        return {
            let __p = ((field!(this, a)
                .cloned()
                .offset((field!(this, n).with_mut(|__v| __v.postfix_inc())) as isize))
            .to_any())
            .reinterpret_cast::<N>();
            (__p.clone()).write((*x.upgrade().deref()).clone());
            __p
        };
    }
    pub fn fini(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        let mut p: Ptr<N> = field!(this, a)
            .cloned()
            .offset((field!(this, n).read()) as isize)
            .offset(-((1) as isize));
        {
            let mut i: i32 = field!(this, n).read();
            'loop_: while i != 0 {
                'for_body: {
                    {
                        <N as Destructible>::destroy(LvalueRef::bind(p.postfix_dec()))
                    };
                }
                i.postfix_dec();
            }
        }
        field!(this, n).write(0);
        libcc2rs::c_free((field!(this, a).cloned()).to_any());
    }
    pub fn pop(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        if field!(this, n).read() != 0 {
            field!(this, n).with_mut(|__v| __v.postfix_dec());
            {
                <N as Destructible>::destroy(LvalueRef::bind(
                    field!(this, a)
                        .cloned()
                        .offset((field!(this, n).read()) as isize),
                ))
            };
        }
    }
}
impl Destructible for Vec_N_ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            Vec_N_::fini(LvalueRef::bind(this.clone()))
        };
    }
}
impl Default for Vec_N_ {
    fn default() -> Self {
        {
            Vec_N_ {
                a: libcc2rs::c_malloc((8_usize).wrapping_mul(8usize as usize))
                    .reinterpret_cast::<N>(),
                n: 0,
            }
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(16)]
pub struct Vec_int_ {
    #[offset(0)]
    #[byte_size(8)]
    pub a: Ptr<i32>,
    #[offset(8)]
    pub n: i32,
}
impl Vec_int_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn push(this: LvalueRef<Self>, x: LvalueRef<Const<i32>>) -> Ptr<i32> {
        let this = this.as_pointer();
        let x = x.const_cast();
        return {
            let __p = ((field!(this, a)
                .cloned()
                .offset((field!(this, n).with_mut(|__v| __v.postfix_inc())) as isize))
            .to_any())
            .reinterpret_cast::<i32>();
            (__p.clone()).write(x.read());
            __p
        };
    }
    pub fn fini(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        let mut p: Ptr<i32> = field!(this, a)
            .cloned()
            .offset((field!(this, n).read()) as isize)
            .offset(-((1) as isize));
        {
            let mut i: i32 = field!(this, n).read();
            'loop_: while i != 0 {
                'for_body: {
                    _ = p.postfix_dec();
                }
                i.postfix_dec();
            }
        }
        field!(this, n).write(0);
        libcc2rs::c_free((field!(this, a).cloned()).to_any());
    }
    pub fn pop(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        if field!(this, n).read() != 0 {
            field!(this, n).with_mut(|__v| __v.postfix_dec());
        }
    }
}
impl Destructible for Vec_int_ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            Vec_int_::fini(LvalueRef::bind(this.clone()))
        };
    }
}
impl Default for Vec_int_ {
    fn default() -> Self {
        {
            Vec_int_ {
                a: libcc2rs::c_malloc(
                    (8_usize).wrapping_mul(::std::mem::size_of::<i32>() as usize),
                )
                .reinterpret_cast::<i32>(),
                n: 0,
            }
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(16)]
pub struct Vec_T_ptr_ {
    #[offset(0)]
    #[byte_size(8)]
    pub a: Ptr<Ptr<T>>,
    #[offset(8)]
    pub n: i32,
}
impl Vec_T_ptr_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn push(this: LvalueRef<Self>, x: LvalueRef<Const<Ptr<T>>>) -> Ptr<Ptr<T>> {
        let this = this.as_pointer();
        let x = x.const_cast();
        return {
            let __p = ((field!(this, a)
                .cloned()
                .offset((field!(this, n).with_mut(|__v| __v.postfix_inc())) as isize))
            .to_any())
            .reinterpret_cast::<Ptr<T>>();
            (__p.clone()).write(x.read());
            __p
        };
    }
    pub fn fini(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        let mut p: Ptr<Ptr<T>> = field!(this, a)
            .cloned()
            .offset((field!(this, n).read()) as isize)
            .offset(-((1) as isize));
        {
            let mut i: i32 = field!(this, n).read();
            'loop_: while i != 0 {
                'for_body: {
                    _ = p.postfix_dec();
                }
                i.postfix_dec();
            }
        }
        field!(this, n).write(0);
        libcc2rs::c_free((field!(this, a).cloned()).to_any());
    }
    pub fn tail(this: LvalueRef<Self>) -> LvalueRef<Ptr<T>> {
        let this = this.as_pointer();
        return LvalueRef::bind(
            field!(this, a)
                .cloned()
                .offset((field!(this, n).read() - 1) as isize),
        );
    }
}
impl Destructible for Vec_T_ptr_ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            Vec_T_ptr_::fini(LvalueRef::bind(this.clone()))
        };
    }
}
impl Default for Vec_T_ptr_ {
    fn default() -> Self {
        {
            Vec_T_ptr_ {
                a: libcc2rs::c_malloc((8_usize).wrapping_mul(8usize as usize))
                    .reinterpret_cast::<Ptr<T>>(),
                n: 0,
            }
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(4)]
pub struct M_unsigned_int_ {
    #[offset(0)]
    pub v: u32,
}
impl M_unsigned_int_ {
    pub fn has_1(this: LvalueRef<Self>, mut k: i32, mut vp: Ptr<Ptr<u32>>) -> bool {
        let this = this.as_pointer();
        if k != 0 {
            if !(vp).is_null() {
                vp.write(field_ptr!(this, v));
            }
            return true;
        }
        return false;
    }
    pub fn any(this: LvalueRef<Self>, mut vp: Ptr<Ptr<u32>>) -> bool {
        let this = this.as_pointer();
        if !(vp).is_null() {
            vp.write(field_ptr!(this, v));
        }
        return true;
    }
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for M_unsigned_int_ {
    fn default() -> Self {
        { M_unsigned_int_ { v: 0_u32 } }
    }
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let c: Value<i32> = Rc::new(RefCell::new(0));
    {
        let v: Value<Vec_T_> = Rc::new(RefCell::new(<Vec_T_>::default()));
        let _dtor_v = DestroyGuard::new(&v);
        {
            temporary!(__tmp_0: Value<T > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                temporary!(__tmp_0 = Rc::new(RefCell::new(T { a: 1 })));
                Vec_T_::push(
                    LvalueRef::bind(v.as_pointer()),
                    LvalueRef::bind(__tmp_0.as_pointer()),
                )
            }
        };
        {
            temporary!(__tmp_1: Value<T > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                temporary!(__tmp_1 = Rc::new(RefCell::new(T { a: 2 })));
                Vec_T_::push(
                    LvalueRef::bind(v.as_pointer()),
                    LvalueRef::bind(__tmp_1.as_pointer()),
                )
            }
        };
        {
            Vec_T_::pop(LvalueRef::bind(v.as_pointer()))
        };
        printf!(
            b"%d\n",
            field!(
                ({ Vec_T_::tail(LvalueRef::bind(v.as_pointer()),) }).as_pointer(),
                a
            )
            .read()
        );
        let w: Value<Vec_N_> = Rc::new(RefCell::new(<Vec_N_>::default()));
        let _dtor_w = DestroyGuard::new(&w);
        {
            temporary!(__tmp_2: Value<N > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                temporary!(
                    __tmp_2 = Rc::new(RefCell::new(N {
                        p: (c.as_pointer()),
                    }))
                );
                Vec_N_::push(
                    LvalueRef::bind(w.as_pointer()),
                    LvalueRef::bind(__tmp_2.as_pointer()),
                )
            }
        };
        {
            temporary!(__tmp_3: Value<N > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                temporary!(
                    __tmp_3 = Rc::new(RefCell::new(N {
                        p: (c.as_pointer()),
                    }))
                );
                Vec_N_::push(
                    LvalueRef::bind(w.as_pointer()),
                    LvalueRef::bind(__tmp_3.as_pointer()),
                )
            }
        };
        printf!(b"%d\n", *c.borrow());
        {
            Vec_N_::pop(LvalueRef::bind(w.as_pointer()))
        };
        printf!(b"%d\n", *c.borrow());
        let i: Value<Vec_int_> = Rc::new(RefCell::new(<Vec_int_>::default()));
        let _dtor_i = DestroyGuard::new(&i);
        {
            temporary!(__tmp_4: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                temporary!(__tmp_4 = Rc::new(RefCell::new(3)));
                Vec_int_::push(
                    LvalueRef::bind(i.as_pointer()),
                    LvalueRef::bind(__tmp_4.as_pointer()),
                )
            }
        };
        {
            Vec_int_::pop(LvalueRef::bind(i.as_pointer()))
        };
        let q: Value<Vec_T_ptr_> = Rc::new(RefCell::new(<Vec_T_ptr_>::default()));
        let _dtor_q = DestroyGuard::new(&q);
        let t: Value<T> = Rc::new(RefCell::new(T { a: 4 }));
        {
            temporary!(__tmp_5: Value<Ptr< T > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                temporary!(__tmp_5 = Rc::new(RefCell::new(t.as_pointer())));
                Vec_T_ptr_::push(
                    LvalueRef::bind(q.as_pointer()),
                    LvalueRef::bind(__tmp_5.as_pointer()),
                )
            }
        };
        let key: Ptr<Ptr<T>> = ({ Vec_T_ptr_::tail(LvalueRef::bind(q.as_pointer())) }).as_pointer();
        let mut k2: Ptr<Ptr<T>> = (key).clone();
        let mut k3: Ptr<Ptr<T>> =
            ({ Vec_T_ptr_::tail(LvalueRef::bind(q.as_pointer())) }).as_pointer();
        printf!(
            b"%d %d\n",
            field!(k2.read(), a).read(),
            field!(k3.read(), a).read()
        );
    }
    printf!(b"%d\n", *c.borrow());
    let m: Value<M_unsigned_int_> = Rc::new(RefCell::new(<M_unsigned_int_>::default()));
    let u: Value<Ptr<u32>> = Rc::new(RefCell::new(Ptr::<u32>::null()));
    let u2: Value<Ptr<u32>> = Rc::new(RefCell::new(Ptr::<u32>::null()));
    {
        M_unsigned_int_::any(LvalueRef::bind(m.as_pointer()), u.as_pointer())
    };
    printf!(b"%u\n", (*u.borrow()).read());
    {
        M_unsigned_int_::has_1(LvalueRef::bind(m.as_pointer()), 1, u2.as_pointer())
    };
    (*u2.borrow()).write(5_u32);
    printf!(b"%u\n", (*u.borrow()).read());
    0
}
pub fn __cpp2rust_init_globals() {}
