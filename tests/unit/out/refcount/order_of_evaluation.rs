extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
pub fn f_0(mut i: i32) -> i32 {
    printf!(b"f%d ", i);
    return i;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Destructible, TriviallyDestructible, MoveAssignable)]
#[byte_size(4)]
pub struct A {
    #[offset(0)]
    pub v: i32,
}
impl A {
    pub fn constructor_1(this: Ptr<Self>, mut i: i32) {
        field!(this, v).write({ f_0(i) });
    }
    pub fn m(this: LvalueRef<Self>, mut i: i32, mut j: i32) -> LvalueRef<A> {
        let this = this.as_pointer();
        {
            f_0(j)
        };
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_shl(this: LvalueRef<Self>, mut _a0: i32) -> i32 {
        let this = this.as_pointer();
        return 0;
    }
    pub fn operator_add_assign(this: LvalueRef<Self>, mut _a0: i32) -> LvalueRef<A> {
        let this = this.as_pointer();
        return LvalueRef::bind((this).clone());
    }
}
impl CopyAssignable for A {
    fn copy_assign(this: LvalueRef<Self>, _a0: LvalueRef<Const<A>>) -> LvalueRef<A> {
        let this = this.as_pointer();
        let _a0 = _a0.const_cast();
        return LvalueRef::bind((this).clone());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(4)]
pub struct B {
    #[offset(0)]
    pub v: i32,
}
impl B {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_2(this: Ptr<Self>, mut i: i32) {
        field!(this, v).write({ f_0(i) });
    }
}
impl Default for B {
    fn default() -> Self {
        { B { v: 0 } }
    }
}
pub fn operator_shr_1(_a0: LvalueRef<A>, mut _a1: i32) -> i32 {
    let _a0 = _a0.as_pointer();
    return 0;
}
thread_local!(
    pub static a_2: Value<A> = Rc::new(RefCell::new({
        let __v: Value<A> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        A::constructor_1(__v.as_pointer(), 0);
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    }));
);
thread_local!(
    pub static b_3: Value<B> = Rc::new(RefCell::new(<B>::default()));
);
thread_local!(
    pub static si_4: Value<i32> = Rc::new(RefCell::new(0_i32));
);
pub fn afn_5(mut i: i32) -> Ptr<A> {
    {
        f_0(i)
    };
    return a_2.with(|v| v.as_pointer());
}
pub fn aref_6(mut i: i32) -> LvalueRef<A> {
    {
        f_0(i)
    };
    return LvalueRef::bind(a_2.with(|v| v.as_pointer()));
}
pub fn bval_7(mut i: i32) -> B {
    return {
        let __v: Value<B> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        B::constructor_2(__v.as_pointer(), i);
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    };
}
pub fn bref_8(mut i: i32) -> LvalueRef<B> {
    {
        f_0(i)
    };
    return LvalueRef::bind(b_3.with(|v| v.as_pointer()));
}
pub fn ip_9(mut i: i32) -> Ptr<i32> {
    {
        f_0(i)
    };
    return si_4.with(|v| v.as_pointer());
}
pub fn iref_10(mut i: i32) -> LvalueRef<i32> {
    {
        f_0(i)
    };
    return LvalueRef::bind(si_4.with(|v| v.as_pointer()));
}
pub fn pm_11(
    mut i: i32,
) -> MemberFunctionPointer<FnPtr<fn(LvalueRef<A>, i32, i32) -> LvalueRef<A>>> {
    {
        f_0(i)
    };
    return MemberFunctionPointer::new(FnPtr::<fn(LvalueRef<A>, i32, i32) -> LvalueRef<A>>::new(
        A::m,
    ));
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(4)]
pub struct P {
    #[offset(0)]
    pub x: i32,
}
impl P {
    pub fn operator_inc(this: LvalueRef<Self>) -> LvalueRef<P> {
        let this = this.as_pointer();
        field!(this, x).with_mut(|__v| {
            __v.prefix_inc();
        });
        return LvalueRef::bind((this).clone());
    }
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for P {
    fn default() -> Self {
        { P { x: 0 } }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct Q {
    #[offset(0)]
    #[byte_size(4)]
    pub p: P,
    #[offset(4)]
    #[byte_size(4)]
    pub q: P,
}
impl Q {
    pub fn constructor_1(this: Ptr<Self>, mut a: P, mut b: P) {
        field!(this, p).write(a);
        field!(this, q).write(b);
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct R {
    #[offset(0)]
    pub p: i32,
    #[offset(4)]
    pub q: i32,
}
impl R {
    pub fn constructor_1(this: Ptr<Self>, mut a: i32, mut b: i32) {
        field!(this, p).write(a);
        field!(this, q).write(b);
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(4)]
pub struct D {
    #[offset(0)]
    pub d: i32,
}
impl D {
    pub fn foo(this: LvalueRef<Self>, mut x: i32, mut y: Ptr<D>) {
        let this = this.as_pointer();
        printf!(b"%d\n", (((y).clone() - (this).clone()) as i64) as i32);
        field!(this, d).write(x);
    }
}
thread_local!(
    pub static d_12: Value<Box<[D]>> =
        Rc::new(RefCell::new(Box::<[_]>::from([D { d: 1 }, D { d: 2 }])));
);
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let ar: Value<Box<[i32]>> =
        Rc::new(RefCell::new((0..4).map(|_| 0_i32).collect::<Box<[i32]>>()));
    let i: Value<i32> = Rc::new(RefCell::new(0_i32));
    let r: Value<R> = <Value<R> as ZeroInitialization>::zero_init();
    let mut j: Ptr<i32> = <Ptr<i32>>::default();
    let s: Value<R> = <Value<R> as ZeroInitialization>::zero_init();
    let t: Value<R> = <Value<R> as ZeroInitialization>::zero_init();
    let p: Value<P> = <Value<P>>::default();
    let q: Value<Q> = <Value<Q> as ZeroInitialization>::zero_init();
    let dp: Value<Ptr<D>> = Rc::new(RefCell::new(Ptr::<D>::null()));
    let x: Value<Box<[i32]>> = Rc::new(RefCell::new((0..4).map(|_| 0_i32).collect::<Box<[i32]>>()));
    let bb: Value<i32> = Rc::new(RefCell::new(0_i32));
    let xp: Value<Ptr<i32>> = Rc::new(RefCell::new(Ptr::<i32>::null()));
    let z: Value<i32> = Rc::new(RefCell::new(0_i32));
    let l: Value<i32> = Rc::new(RefCell::new(0_i32));
    let k: Value<i32> = Rc::new(RefCell::new(0_i32));
    goto_block!({
        '__entry: {
            {
                temporary!(__tmp_0: Value<A > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                {
                    A::m(
                        LvalueRef::bind(
                            ({
                                A::m(
                                    LvalueRef::bind(temporary!(
                                        __tmp_0,
                                        A::constructor_1(__tmp_0.as_pointer(), 1)
                                    )),
                                    { f_0(2) },
                                    3,
                                )
                            })
                            .as_pointer(),
                        ),
                        { f_0(4) },
                        5,
                    )
                }
            };
            {
                let mut __bytes = (Ptr::<i8>::from_string_literal(b"")).to_c_u8_bytes();
                __bytes.push(b'\n');
                match libcc2rs::c_stdout().write_stream(&__bytes) == __bytes.len() {
                    true => __bytes.len() as i32,
                    false => -1,
                }
            };
            {
                A::m(LvalueRef::bind(({ aref_6(6) }).as_pointer()), { f_0(7) }, 8)
            };
            {
                let mut __bytes = (Ptr::<i8>::from_string_literal(b"")).to_c_u8_bytes();
                __bytes.push(b'\n');
                match libcc2rs::c_stdout().write_stream(&__bytes) == __bytes.len() {
                    true => __bytes.len() as i32,
                    false => -1,
                }
            };
            {
                let _arg0: Ptr<A> = ({ aref_6(9) }).as_pointer();
                let __callee = { pm_11(10) };
                __callee.call(LvalueRef::bind(_arg0), { f_0(11) }, 12)
            };
            {
                let mut __bytes = (Ptr::<i8>::from_string_literal(b"")).to_c_u8_bytes();
                __bytes.push(b'\n');
                match libcc2rs::c_stdout().write_stream(&__bytes) == __bytes.len() {
                    true => __bytes.len() as i32,
                    false => -1,
                }
            };
            {
                A::m(LvalueRef::bind({ afn_5(12) }), { f_0(13) }, 14)
            };
            {
                let mut __bytes = (Ptr::<i8>::from_string_literal(b"")).to_c_u8_bytes();
                __bytes.push(b'\n');
                match libcc2rs::c_stdout().write_stream(&__bytes) == __bytes.len() {
                    true => __bytes.len() as i32,
                    false => -1,
                }
            };
            {
                let _arg0: Ptr<A> = { afn_5(15) };
                let __callee = { pm_11(16) };
                __callee.call(LvalueRef::bind(_arg0), { f_0(17) }, 18)
            };
            {
                let mut __bytes = (Ptr::<i8>::from_string_literal(b"")).to_c_u8_bytes();
                __bytes.push(b'\n');
                match libcc2rs::c_stdout().write_stream(&__bytes) == __bytes.len() {
                    true => __bytes.len() as i32,
                    false => -1,
                }
            };
            {
                temporary!(__tmp_1: Value<A > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                {
                    temporary!(__tmp_1, A::constructor_1(__tmp_1.as_pointer(), 18));
                    assign!(*({ aref_6(19,) }).as_pointer() = __tmp_1)
                }
            };
            {
                let mut __bytes = (Ptr::<i8>::from_string_literal(b"")).to_c_u8_bytes();
                __bytes.push(b'\n');
                match libcc2rs::c_stdout().write_stream(&__bytes) == __bytes.len() {
                    true => __bytes.len() as i32,
                    false => -1,
                }
            };
            let __rhs = { f_0(20) };
            ({ iref_10(21) }).as_pointer().write(__rhs);
            {
                let mut __bytes = (Ptr::<i8>::from_string_literal(b"")).to_c_u8_bytes();
                __bytes.push(b'\n');
                match libcc2rs::c_stdout().write_stream(&__bytes) == __bytes.len() {
                    true => __bytes.len() as i32,
                    false => -1,
                }
            };
            {
                let _arg0: i32 = { f_0(22) };
                A::operator_add_assign(LvalueRef::bind(({ aref_6(23) }).as_pointer()), _arg0)
            };
            {
                let mut __bytes = (Ptr::<i8>::from_string_literal(b"")).to_c_u8_bytes();
                __bytes.push(b'\n');
                match libcc2rs::c_stdout().write_stream(&__bytes) == __bytes.len() {
                    true => __bytes.len() as i32,
                    false => -1,
                }
            };
            let __rhs = { bval_7(24) };
            ({ bref_8(25) }).as_pointer().write(__rhs);
            {
                let mut __bytes = (Ptr::<i8>::from_string_literal(b"")).to_c_u8_bytes();
                __bytes.push(b'\n');
                match libcc2rs::c_stdout().write_stream(&__bytes) == __bytes.len() {
                    true => __bytes.len() as i32,
                    false => -1,
                }
            };
            let __rhs = { bval_7(26) };
            ({
                {
                    f_0(27)
                };
                b_3.with(|v| v.as_pointer())
            })
            .write(__rhs);
            {
                let mut __bytes = (Ptr::<i8>::from_string_literal(b"")).to_c_u8_bytes();
                __bytes.push(b'\n');
                match libcc2rs::c_stdout().write_stream(&__bytes) == __bytes.len() {
                    true => __bytes.len() as i32,
                    false => -1,
                }
            };
            *ar.borrow_mut() = Box::<[_]>::from([0_i32; 4]);
            *i.borrow_mut() = 0;
            let __rhs = *i.borrow();
            (*ar.borrow_mut())[((*i.borrow_mut()).postfix_inc()) as usize] = __rhs;
            printf!(b"%d\n", (*ar.borrow())[(0) as usize]);
            {
                A::m(
                    LvalueRef::bind(({ afn_5(20) }).offset((({ f_0(21) }) - 21) as isize)),
                    { f_0(22) },
                    23,
                )
            };
            {
                let mut __bytes = (Ptr::<i8>::from_string_literal(b"")).to_c_u8_bytes();
                __bytes.push(b'\n');
                match libcc2rs::c_stdout().write_stream(&__bytes) == __bytes.len() {
                    true => __bytes.len() as i32,
                    false => -1,
                }
            };
            elem!({ ip_9(24,) }, ({ f_0(25,) }) - 25).write(0);
            {
                let mut __bytes = (Ptr::<i8>::from_string_literal(b"")).to_c_u8_bytes();
                __bytes.push(b'\n');
                match libcc2rs::c_stdout().write_stream(&__bytes) == __bytes.len() {
                    true => __bytes.len() as i32,
                    false => -1,
                }
            };
            {
                A::m(
                    LvalueRef::bind({
                        let __offset = (({ f_0(20) }) - 20) as isize;
                        ({ afn_5(21) }).offset(__offset)
                    }),
                    { f_0(22) },
                    23,
                )
            };
            {
                let mut __bytes = (Ptr::<i8>::from_string_literal(b"")).to_c_u8_bytes();
                __bytes.push(b'\n');
                match libcc2rs::c_stdout().write_stream(&__bytes) == __bytes.len() {
                    true => __bytes.len() as i32,
                    false => -1,
                }
            };
            ({
                let __offset = (({ f_0(24) }) - 24) as isize;
                ({ ip_9(25) }).offset(__offset)
            })
            .write(0);
            {
                let mut __bytes = (Ptr::<i8>::from_string_literal(b"")).to_c_u8_bytes();
                __bytes.push(b'\n');
                match libcc2rs::c_stdout().write_stream(&__bytes) == __bytes.len() {
                    true => __bytes.len() as i32,
                    false => -1,
                }
            };
            printf!(
                b"%d\n",
                ({
                    let __offset = (({ f_0(1) }) - 1) as isize;
                    ({ ip_9(2) }).offset(__offset)
                })
                .read()
            );
            A::operator_shl(LvalueRef::bind(({ aref_6(24) }).as_pointer()), { f_0(25) });
            (({ iref_10(26) }).as_pointer().read()) << ({ f_0(27) });
            operator_shr_1(LvalueRef::bind(({ aref_6(26) }).as_pointer()), { f_0(27) });
            (({ iref_10(28) }).as_pointer().read()) >> ({ f_0(29) });
            {
                let mut __bytes = (Ptr::<i8>::from_string_literal(b"")).to_c_u8_bytes();
                __bytes.push(b'\n');
                match libcc2rs::c_stdout().write_stream(&__bytes) == __bytes.len() {
                    true => __bytes.len() as i32,
                    false => -1,
                }
            };
            (*i.borrow_mut()) = 0;
            *r.borrow_mut() = {
                let __v: Value<R> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                R::constructor_1(__v.as_pointer(), { *(*i.borrow_mut()).prefix_inc() }, {
                    *(*i.borrow_mut()).prefix_inc()
                });
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            };
            printf!(b"%d %d\n", { (*r.borrow()).p }, { (*r.borrow()).q });
            j = i.as_pointer();
            *s.borrow_mut() = {
                let __v: Value<R> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                R::constructor_1(
                    __v.as_pointer(),
                    j.with_mut(|__v| __v.prefix_inc().clone()),
                    j.with_mut(|__v| __v.prefix_inc().clone()),
                );
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            };
            printf!(b"%d %d\n", { (*s.borrow()).p }, { (*s.borrow()).q });
            (*i.borrow_mut()) = 0;
            *t.borrow_mut() = {
                let __v: Value<R> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                R::constructor_1(__v.as_pointer(), { *(*i.borrow_mut()).prefix_inc() }, {
                    *(*i.borrow_mut()).prefix_inc()
                });
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            };
            printf!(b"%d %d\n", { (*t.borrow()).p }, { (*t.borrow()).q });
            *p.borrow_mut() = <P>::default();
            *q.borrow_mut() = {
                let __v: Value<Q> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                Q::constructor_1(
                    __v.as_pointer(),
                    {
                        *({ P::operator_inc(LvalueRef::bind(p.as_pointer())) })
                            .as_pointer()
                            .upgrade()
                            .deref()
                    },
                    {
                        *({ P::operator_inc(LvalueRef::bind(p.as_pointer())) })
                            .as_pointer()
                            .upgrade()
                            .deref()
                    },
                );
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            };
            printf!(b"%d %d\n", { (*q.borrow()).p.x }, { (*q.borrow()).q.x });
            *dp.borrow_mut() = d_12.with(|v| v.decay()).offset(0);
            {
                D::foo(LvalueRef::bind({ (*dp.borrow()).clone() }), 3, {
                    (*(*dp.borrow_mut()).prefix_inc()).clone()
                })
            };
            printf!(
                b"%d %d\n",
                {
                    ({
                        let __idx0 = (0) as usize;
                        d_12.with(|rc| rc.borrow()[__idx0])
                    })
                    .d
                },
                {
                    ({
                        let __idx0 = (1) as usize;
                        d_12.with(|rc| rc.borrow()[__idx0])
                    })
                    .d
                }
            );
            *x.borrow_mut() = Box::<[_]>::from([1, 2, 3, 4]);
            *bb.borrow_mut() = 1;
            *xp.borrow_mut() = x.decay();
            *z.borrow_mut() = elem!(
                {
                    (*bb.borrow_mut()) = 4;
                    (*xp.borrow()).clone()
                },
                {
                    {
                        (*bb.borrow_mut()) *= 2;
                        3_i32
                    }
                }
            )
            .read();
            printf!(b"%d %d\n", *bb.borrow(), *z.borrow());
            (*bb.borrow_mut()) = 1;
            (*z.borrow_mut()) = {
                ({
                    let __offset = ({
                        (*bb.borrow_mut()) = 3;
                        2_i32
                    }) as isize;
                    {
                        (*bb.borrow_mut()) *= 2;
                        (*xp.borrow()).clone()
                    }
                    .offset(__offset)
                })
                .read()
            };
            printf!(b"%d %d\n", *bb.borrow(), *z.borrow());
            *l.borrow_mut() = 0;
            *k.borrow_mut() = 0;
        }
        'outer: {
            if (*k.borrow()) != 0 {
                return 0;
            }
            {
                goto_block!({
                    '__entry: {}
                    'outer_2594: {
                        if (*(*l.borrow_mut()).prefix_inc()) < 3 {
                            goto!('outer_2594);
                        }
                    }
                });
            };
            printf!(b"%d\n", *l.borrow());
            (*k.borrow_mut()) = 1;
            goto!('outer);
        }
    });
    0
}
pub fn __cpp2rust_init_globals() {
    let _ = a_2.with(|_| ());
    let _ = b_3.with(|_| ());
    let _ = si_4.with(|_| ());
    let _ = d_12.with(|_| ());
}
