extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
#[derive(TypeTraits, CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(8)]
pub struct A {
    #[offset(0)]
    #[byte_size(8)]
    #[array_len(2)]
    pub a: Box<[i32]>,
}
impl A {
    pub fn constructor_1(this: Ptr<Self>, mut x: i32) {
        field!(this, a).write(Box::<[_]>::from([x, x + 1]));
        printf!(b"+A ");
    }
    pub fn begin(this: LvalueRef<Self>) -> Ptr<i32> {
        let this = this.as_pointer();
        return array_field_ptr!(this, a);
    }
    pub fn end(this: LvalueRef<Self>) -> Ptr<i32> {
        let this = this.as_pointer();
        return array_field_ptr!(this, a).offset((2) as isize);
    }
}
impl Destructible for A {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        printf!(b"-A ");
    }
}
#[derive(TypeTraits, CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(1)]
pub struct B {}
impl B {
    pub fn constructor_1(this: Ptr<Self>) {
        printf!(b"+B ");
    }
}
impl Destructible for B {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        printf!(b"-B ");
    }
}
#[derive(TypeTraits, CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(1)]
pub struct D {}
impl D {
    pub fn constructor_1(this: Ptr<Self>) {
        printf!(b"+D ");
    }
}
impl Destructible for D {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        printf!(b"-D ");
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(1)]
pub struct C {
    #[offset(0)]
    pub b: bool,
}
impl C {
    pub fn foo(this: LvalueRef<Self>, __return: Ptr<A>, _a0: LvalueRef<Const<B>>) {
        let this = this.as_pointer();
        let _a0 = _a0.const_cast();
        A::constructor_1(__return.clone(), 1);
        return;
    }
    pub fn bar(this: LvalueRef<Self>, __return: Ptr<A>, _a0: LvalueRef<Const<B>>) {
        let this = this.as_pointer();
        let _a0 = _a0.const_cast();
        A::constructor_1(__return.clone(), 4);
        return;
    }
    pub fn baz(this: LvalueRef<Self>) -> bool {
        let this = this.as_pointer();
        return field!(this, b).read();
    }
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for C {
    fn default() -> Self {
        { C { b: false } }
    }
}
thread_local!(
    pub static c_0: Value<C> = Rc::new(RefCell::new(<C>::default()));
);
pub fn qux_1(_a0: LvalueRef<Const<D>>) -> Ptr<C> {
    let _a0 = _a0.const_cast();
    return c_0.with(|v| v.as_pointer());
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let mut d: MemberFunctionPointer<FnPtr<fn(LvalueRef<C>, Ptr<A>, LvalueRef<Const<B>>)>> = if {
        temporary!(__tmp_0: Value<D > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            C::baz(LvalueRef::bind({
                temporary!(__tmp_0, D::constructor_1(__tmp_0.as_pointer()));
                qux_1(LvalueRef::bind(__tmp_0.as_pointer()))
            }))
        }
    } {
        MemberFunctionPointer::new(FnPtr::<fn(LvalueRef<C>, Ptr<A>, LvalueRef<Const<B>>)>::new(
            C::bar,
        ))
    } else {
        MemberFunctionPointer::new(FnPtr::<fn(LvalueRef<C>, Ptr<A>, LvalueRef<Const<B>>)>::new(
            C::foo,
        ))
    };
    printf!(b"\n");
    {
        temporary!(__tmp_1: Value<A > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        let __range1: Ptr<A> = {
            temporary!(__tmp_2: Value<D > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_3: Value<B > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_1, {
                let _arg0: Ptr<C> = {
                    temporary!(__tmp_2, D::constructor_1(__tmp_2.as_pointer()));
                    qux_1(LvalueRef::bind(__tmp_2.as_pointer()))
                };
                let __callee = (d).clone();
                temporary!(__tmp_3, B::constructor_1(__tmp_3.as_pointer()));
                __callee.call(
                    LvalueRef::bind(_arg0),
                    __tmp_1.as_pointer(),
                    LvalueRef::bind(__tmp_3.as_pointer()),
                )
            })
        };
        let __begin1: Value<Ptr<i32>> = Rc::new(RefCell::new({
            A::begin(LvalueRef::bind((__range1).clone()))
        }));
        let __end1: Value<Ptr<i32>> = Rc::new(RefCell::new({
            A::end(LvalueRef::bind((__range1).clone()))
        }));
        'loop_: for _ in Iterator::new(
            (__begin1.as_pointer()).bind_lvalue(),
            (__end1.as_pointer()).bind_lvalue_const(),
        ) {
            let r: Ptr<i32> = (*__begin1.borrow()).clone();
            printf!(b"%d ", r.read());
        }
    }
    printf!(b"\n");
    {
        temporary!(__tmp_4: Value<A > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        let __range1: Ptr<A> = {
            temporary!(__tmp_5: Value<D > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_6: Value<B > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_4, {
                let __object = {
                    temporary!(__tmp_5, D::constructor_1(__tmp_5.as_pointer()));
                    qux_1(LvalueRef::bind(__tmp_5.as_pointer()))
                };
                temporary!(__tmp_6, B::constructor_1(__tmp_6.as_pointer()));
                C::foo(
                    LvalueRef::bind(__object),
                    __tmp_4.as_pointer(),
                    LvalueRef::bind(__tmp_6.as_pointer()),
                )
            })
        };
        let __begin1: Value<Ptr<i32>> = Rc::new(RefCell::new({
            A::begin(LvalueRef::bind((__range1).clone()))
        }));
        let __end1: Value<Ptr<i32>> = Rc::new(RefCell::new({
            A::end(LvalueRef::bind((__range1).clone()))
        }));
        'loop_: for _ in Iterator::new(
            (__begin1.as_pointer()).bind_lvalue(),
            (__end1.as_pointer()).bind_lvalue_const(),
        ) {
            let r: Ptr<i32> = (*__begin1.borrow()).clone();
            printf!(b"%d ", r.read());
        }
    }
    printf!(b"\n");
    {
        temporary!(__tmp_8: Value<D > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_9: Value<B > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_7: Value<A > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(__tmp_7, {
                let _arg0: Ptr<C> = {
                    temporary!(__tmp_8, D::constructor_1(__tmp_8.as_pointer()));
                    qux_1(LvalueRef::bind(__tmp_8.as_pointer()))
                };
                let __callee = (d).clone();
                temporary!(__tmp_9, B::constructor_1(__tmp_9.as_pointer()));
                __callee.call(
                    LvalueRef::bind(_arg0),
                    __tmp_7.as_pointer(),
                    LvalueRef::bind(__tmp_9.as_pointer()),
                )
            });
        }
    };
    printf!(b"\n");
    {
        temporary!(__tmp_10: Value<A > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        let x: Ptr<A> = {
            temporary!(__tmp_11: Value<D > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_12: Value<B > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_10, {
                let _arg0: Ptr<C> = {
                    temporary!(__tmp_11, D::constructor_1(__tmp_11.as_pointer()));
                    qux_1(LvalueRef::bind(__tmp_11.as_pointer()))
                };
                let __callee = (d).clone();
                temporary!(__tmp_12, B::constructor_1(__tmp_12.as_pointer()));
                __callee.call(
                    LvalueRef::bind(_arg0),
                    __tmp_10.as_pointer(),
                    LvalueRef::bind(__tmp_12.as_pointer()),
                )
            })
        };
        printf!(b"%d\n", array_elem!(x, a, 0).read());
    }
    printf!(b"\n");
    let mut fp: FnPtr<fn(Ptr<A>, LvalueRef<Const<D>>, LvalueRef<Const<B>>)> =
        FnPtr::<fn(Ptr<A>, LvalueRef<Const<D>>, LvalueRef<Const<B>>)>::new(
            |__return: Ptr<A>, _a0: LvalueRef<Const<D>>, _a1: LvalueRef<Const<B>>| {
                let _a0 = _a0.const_cast();
                let _a1 = _a1.const_cast();
                A::constructor_1(__return.clone(), 7);
                return;
            },
        );
    {
        temporary!(__tmp_13: Value<A > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        let __range1: Ptr<A> = {
            temporary!(__tmp_14: Value<D > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_15: Value<B > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_13, {
                let __callee = (fp).clone();
                temporary!(__tmp_14, D::constructor_1(__tmp_14.as_pointer()));
                temporary!(__tmp_15, B::constructor_1(__tmp_15.as_pointer()));
                __callee.call(
                    __tmp_13.as_pointer(),
                    LvalueRef::bind(__tmp_14.as_pointer()),
                    LvalueRef::bind(__tmp_15.as_pointer()),
                )
            })
        };
        let __begin1: Value<Ptr<i32>> = Rc::new(RefCell::new({
            A::begin(LvalueRef::bind((__range1).clone()))
        }));
        let __end1: Value<Ptr<i32>> = Rc::new(RefCell::new({
            A::end(LvalueRef::bind((__range1).clone()))
        }));
        'loop_: for _ in Iterator::new(
            (__begin1.as_pointer()).bind_lvalue(),
            (__end1.as_pointer()).bind_lvalue_const(),
        ) {
            let mut r: i32 = (*__begin1.borrow()).read();
            printf!(b"%d ", r);
        }
    }
    printf!(b"\n");
    0
}
pub fn __cpp2rust_init_globals() {
    let _ = c_0.with(|_| ());
}
