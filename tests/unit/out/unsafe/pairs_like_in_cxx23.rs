#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct A {
    pub n: i32,
}
impl A {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default for A {
    fn default() -> Self {
        unsafe { A { n: 1 } }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Destructible, TriviallyDestructible)]
pub struct B {
    pub v: i32,
}
impl B {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(this: *mut Self, a: RvalueRef<Const<A>>) {
        let a = a.as_ptr() as *const A;
        (&raw mut (*this).v).write(((*a).n) + (10));
    }
    pub unsafe fn operator_assign_3(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<Const<A>>,
    ) -> LvalueRef<Const<B>> {
        let this = this.as_ptr() as *const B;
        let a = a.as_ptr() as *const A;
        (*(&raw const (*this).v).cast_mut()) = (*a).n;
        return LvalueRef::bind(&(*this));
    }
    pub unsafe fn operator_assign_4(
        this: LvalueRef<Const<Self>>,
        a: RvalueRef<A>,
    ) -> LvalueRef<Const<B>> {
        let this = this.as_ptr() as *const B;
        let a = a.as_ptr() as *mut A;
        (*(&raw const (*this).v).cast_mut()) = ((*a).n) + (1);
        return LvalueRef::bind(&(*this));
    }
    pub unsafe fn copy_assign(
        this: LvalueRef<Const<Self>>,
        o: LvalueRef<Const<B>>,
    ) -> LvalueRef<Const<B>> {
        let this = this.as_ptr() as *const B;
        let o = o.as_ptr() as *const B;
        (*(&raw const (*this).v).cast_mut()) = ((*o).v) + (100);
        return LvalueRef::bind(&(*this));
    }
}
impl CopyAssignable for B {
    unsafe fn copy_assign(this: LvalueRef<Self>, src: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        B::copy_assign(
            LvalueRef::bind(this.as_ptr() as *const B),
            LvalueRef::bind(src.as_ptr() as *const B),
        );
        this
    }
}
impl MoveAssignable for B {
    unsafe fn move_assign(this: LvalueRef<Self>, src: RvalueRef<Self>) -> LvalueRef<Self> {
        B::copy_assign(
            LvalueRef::bind(this.as_ptr() as *const B),
            LvalueRef::bind(src.as_ptr() as *mut B),
        );
        this
    }
}
impl Default for B {
    fn default() -> Self {
        unsafe { B { v: 0 } }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Row {
    pub key: i32,
    pub value: i32,
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let a: (A, A) = (A { n: 5 }, A { n: 6 });
    let b: (B, B) = (<B>::default_constructed(), <B>::default_constructed());
    pair_operator_Equal_0(LvalueRef::bind(&b), LvalueRef::bind(&a));
    libc::printf(c"%d %d\n".as_ptr() as *const libc::c_char, (b).0.v, (b).1.v);
    {
        temporary!(__tmp_0: (A, A) = ZeroInitialization::zero_init());
        {
            temporary!(__tmp_0 = (A { n: 7 }, A { n: 8 }));
            pair_operator_Equal_1(LvalueRef::bind(&b), RvalueRef::bind(&mut __tmp_0))
        }
    };
    libc::printf(c"%d %d\n".as_ptr() as *const libc::c_char, (b).0.v, (b).1.v);
    let mut c: (B, B) = (<B>::default_constructed(), <B>::default_constructed());
    pair_operator_Equal_2(LvalueRef::bind(&b), LvalueRef::bind(&c));
    libc::printf(c"%d %d\n".as_ptr() as *const libc::c_char, (b).0.v, (b).1.v);
    object!(d, (B, i32), |d| pair_construct_3(
        d,
        RvalueRef::bind(&(*(Box::leak(Box::new((A { n: 3 }, 4))) as *const (A, i32)))),
    ));
    libc::printf(c"%d %d\n".as_ptr() as *const libc::c_char, (d).0.v, (d).1);
    object!(rows, CxxVector<Row>, |rows| Constructor::construct(
        rows,
        ((&mut (CxxInitializerList::new(
            &mut ([Row { key: 1, value: 2 }, Row { key: 3, value: 4 },]) as *const Row,
            2
        )))
            .bind_parameter_object(),)
    ));
    {
        temporary!(__tmp_2: [ (LvalueRef<i32 >, LvalueRef<i32 >) ; 1] = ZeroInitialization::zero_init());
        temporary!(__tmp_1: CxxVector<(LvalueRef<i32 >, LvalueRef<i32 >)> = ZeroInitialization::zero_init());
        let __range1: *mut CxxVector<(LvalueRef<i32>, LvalueRef<i32>)> = temporary!(
            __tmp_1,
            Constructor::construct(
                &raw mut __tmp_1,
                ((&mut (CxxInitializerList::new(
                    temporary!(
                        __tmp_2 = [(
                            (&mut (*(rows).element(0_usize)).key).bind_lvalue(),
                            (&mut (*(rows).element(1_usize)).key).bind_lvalue()
                        ),]
                    ) as *const (LvalueRef<i32>, LvalueRef<i32>),
                    1
                )))
                    .bind_parameter_object(),)
            )
        );
        let mut __begin1: RandomAccessIterator<(LvalueRef<i32>, LvalueRef<i32>)> =
            (*__range1).begin();
        let mut __end1: RandomAccessIterator<(LvalueRef<i32>, LvalueRef<i32>)> = (*__range1).end();
        'loop_: for _ in Iterator::new(
            (&mut __begin1).bind_lvalue(),
            (&mut __end1).bind_lvalue_const(),
        ) {
            object!(r, (LvalueRef<i32>, LvalueRef<i32>), |r| pair_construct_4(
                r,
                LvalueRef::bind(
                    &mut (*((Indirection::indirection((&mut __begin1).bind_lvalue_const())).as_ptr()
                        as *mut (LvalueRef<i32>, LvalueRef<i32>)))
                ),
            ));
            let k: *const (LvalueRef<i32>, LvalueRef<i32>) = &r;
            {
                temporary!(__tmp_3: (i32, i32) = ZeroInitialization::zero_init());
                {
                    let _self_: *const (LvalueRef<i32>, LvalueRef<i32>) = k;
                    temporary!(
                        __tmp_3 = (
                            *((*k).1.as_ptr() as *mut i32),
                            *((*k).0.as_ptr() as *mut i32)
                        )
                    );
                    pair_operator_Equal_5(LvalueRef::bind(_self_), RvalueRef::bind(&mut __tmp_3))
                }
            };
        }
    }
    libc::printf(
        c"%d %d\n".as_ptr() as *const libc::c_char,
        (*(rows).element(0_usize)).key,
        (*(rows).element(1_usize)).key,
    );
    0
}
pub unsafe fn pair_construct_4(
    __return: *mut (LvalueRef<i32>, LvalueRef<i32>),
    other: LvalueRef<(LvalueRef<i32>, LvalueRef<i32>)>,
) {
    let other = other.as_ptr() as *mut (LvalueRef<i32>, LvalueRef<i32>);
    {
        (&raw mut (*__return).0).write(LvalueRef::bind((*other).0.as_ptr() as *mut i32));
        (&raw mut (*__return).1).write(LvalueRef::bind((*other).1.as_ptr() as *mut i32));
    };
    return;
}
pub unsafe fn pair_construct_3(__return: *mut (B, i32), other: RvalueRef<Const<(A, i32)>>) {
    let other = other.as_ptr() as *const (A, i32);
    {
        B::constructor_2(&raw mut (*__return).0, RvalueRef::bind(&(*other).0));
        (&raw mut (*__return).1).write((*other).1);
    };
    return;
}
pub unsafe fn pair_operator_Equal_0(
    self_: LvalueRef<Const<(B, B)>>,
    other: LvalueRef<Const<(A, A)>>,
) -> LvalueRef<Const<(B, B)>> {
    let self_ = self_.as_ptr() as *const (B, B);
    let other = other.as_ptr() as *const (A, A);
    B::operator_assign_3(
        LvalueRef::bind(&raw const (*self_).0),
        LvalueRef::bind(&(*other).0),
    );
    B::operator_assign_3(
        LvalueRef::bind(&raw const (*self_).1),
        LvalueRef::bind(&(*other).1),
    );
    return LvalueRef::bind(self_);
}
pub unsafe fn pair_operator_Equal_2(
    self_: LvalueRef<Const<(B, B)>>,
    other: LvalueRef<Const<(B, B)>>,
) -> LvalueRef<Const<(B, B)>> {
    let self_ = self_.as_ptr() as *const (B, B);
    let other = other.as_ptr() as *const (B, B);
    {
        let _o: *const B = &(*other).0;
        B::copy_assign(LvalueRef::bind(&raw const (*self_).0), LvalueRef::bind(_o))
    };
    {
        let _o: *const B = &(*other).1;
        B::copy_assign(LvalueRef::bind(&raw const (*self_).1), LvalueRef::bind(_o))
    };
    return LvalueRef::bind(self_);
}
pub unsafe fn pair_operator_Equal_1(
    self_: LvalueRef<Const<(B, B)>>,
    other: RvalueRef<(A, A)>,
) -> LvalueRef<Const<(B, B)>> {
    let self_ = self_.as_ptr() as *const (B, B);
    let other = other.as_ptr() as *mut (A, A);
    B::operator_assign_4(
        LvalueRef::bind(&raw const (*self_).0),
        RvalueRef::bind(&mut (*other).0),
    );
    B::operator_assign_4(
        LvalueRef::bind(&raw const (*self_).1),
        RvalueRef::bind(&mut (*other).1),
    );
    return LvalueRef::bind(self_);
}
pub unsafe fn pair_operator_Equal_5(
    self_: LvalueRef<Const<(LvalueRef<i32>, LvalueRef<i32>)>>,
    other: RvalueRef<(i32, i32)>,
) -> LvalueRef<Const<(LvalueRef<i32>, LvalueRef<i32>)>> {
    let self_ = self_.as_ptr() as *const (LvalueRef<i32>, LvalueRef<i32>);
    let other = other.as_ptr() as *mut (i32, i32);
    (*((*self_).0.as_ptr() as *mut i32)) = (*other).0;
    (*((*self_).1.as_ptr() as *mut i32)) = (*other).1;
    return LvalueRef::bind(self_);
}
impl Constructor<()> for B {
    unsafe fn construct(__return: *mut Self, __args: ()) {
        let () = __args;
        __return.write(<Self>::default());
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for Row {
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *const Self;
        __return.write(*args);
    }
}
impl Constructor<(RvalueRef<Self>,)> for Row {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *mut Self;
        __return.write(*args);
    }
}
pub unsafe fn __cpp2rust_init_globals() {}
