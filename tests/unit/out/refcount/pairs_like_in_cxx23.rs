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
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(4)]
pub struct A {
    #[offset(0)]
    pub n: i32,
}
impl A {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for A {
    fn default() -> Self {
        { A { n: 1 } }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, TriviallyDestructible)]
#[byte_size(4)]
pub struct B {
    #[offset(0)]
    pub v: i32,
}
impl B {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_2(this: Ptr<Self>, a: RvalueRef<Const<A>>) {
        let a = a.const_cast();
        field!(this, v).write(field!(a, n).read() + 10);
    }
    pub fn operator_assign_3(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<Const<A>>,
    ) -> LvalueRef<Const<B>> {
        let this = this.const_cast();
        let a = a.const_cast();
        field!(this, v).write(field!(a, n).read());
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_assign_4(this: LvalueRef<Const<Self>>, a: RvalueRef<A>) -> LvalueRef<Const<B>> {
        let this = this.const_cast();
        let a = a.as_pointer();
        field!(this, v).write(field!(a, n).read() + 1);
        return LvalueRef::bind((this).clone());
    }
    pub fn copy_assign(
        this: LvalueRef<Const<Self>>,
        o: LvalueRef<Const<B>>,
    ) -> LvalueRef<Const<B>> {
        let this = this.const_cast();
        let o = o.const_cast();
        field!(this, v).write(field!(o, v).read() + 100);
        return LvalueRef::bind((this).clone());
    }
}
impl CopyAssignable for B {
    fn copy_assign(this: LvalueRef<Self>, src: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        B::copy_assign(
            LvalueRef::bind(this.const_cast()),
            LvalueRef::bind(src.const_cast()),
        );
        this
    }
}
impl MoveAssignable for B {
    fn move_assign(this: LvalueRef<Self>, src: RvalueRef<Self>) -> LvalueRef<Self> {
        B::copy_assign(
            LvalueRef::bind(this.const_cast()),
            LvalueRef::bind(src.as_pointer()),
        );
        this
    }
}
impl Default for B {
    fn default() -> Self {
        { B { v: 0 } }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(8)]
pub struct Row {
    #[offset(0)]
    pub key: i32,
    #[offset(4)]
    pub value: i32,
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let a: Value<(Value<A>, Value<A>)> = Rc::new(RefCell::new((
        Rc::new(RefCell::new(A { n: 5 })),
        Rc::new(RefCell::new(A { n: 6 })),
    )));
    let b: Value<(Value<B>, Value<B>)> = Rc::new(RefCell::new((
        Rc::new(RefCell::new(<B>::default_constructed())),
        Rc::new(RefCell::new(<B>::default_constructed())),
    )));
    {
        pair_operator_Equal_0(
            LvalueRef::bind(b.as_pointer()),
            LvalueRef::bind(a.as_pointer()),
        )
    };
    printf!(b"%d %d\n", { (*(*b.borrow()).0.borrow()).v }, {
        (*(*b.borrow()).1.borrow()).v
    });
    {
        temporary!(__tmp_0: Value<(Value<A>, Value<A>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_0 = Rc::new(RefCell::new((
                    Rc::new(RefCell::new(A { n: 7 })),
                    Rc::new(RefCell::new(A { n: 8 }))
                )))
            );
            pair_operator_Equal_1(
                LvalueRef::bind(b.as_pointer()),
                RvalueRef::bind(__tmp_0.as_pointer()),
            )
        }
    };
    printf!(b"%d %d\n", { (*(*b.borrow()).0.borrow()).v }, {
        (*(*b.borrow()).1.borrow()).v
    });
    let c: Value<(Value<B>, Value<B>)> = Rc::new(RefCell::new((
        Rc::new(RefCell::new(<B>::default_constructed())),
        Rc::new(RefCell::new(<B>::default_constructed())),
    )));
    {
        pair_operator_Equal_2(
            LvalueRef::bind(b.as_pointer()),
            LvalueRef::bind(c.as_pointer()),
        )
    };
    printf!(b"%d %d\n", { (*(*b.borrow()).0.borrow()).v }, {
        (*(*b.borrow()).1.borrow()).v
    });
    object!(d, (Value<B>, Value<i32>), |d| ({
        pair_construct_3(
            d.clone(),
            RvalueRef::bind(Ptr::alloc((
                Rc::new(RefCell::new(A { n: 3 })),
                Rc::new(RefCell::new(4)),
            ))),
        )
    }));
    printf!(
        b"%d %d\n",
        { (*(*d.borrow()).0.borrow()).v },
        *(*d.borrow()).1.borrow()
    );
    object!(mut rows, CxxVector<Row>, |rows| CxxVector::construct(
        rows,
        (((Rc::new(RefCell::new(CxxInitializerList::new(
            (Rc::new(RefCell::new(Box::<[_]>::from([
                Row { key: 1, value: 2 },
                Row { key: 3, value: 4 },
            ]))))
            .decay(),
            2
        ))))
        .as_pointer())
        .bind_parameter_object(),)
    ));
    {
        temporary!(__tmp_2: Value<Box<[ (Value<LvalueRef<i32 >>, Value<LvalueRef<i32 >>) ]> > = Rc::new(RefCell::new((0..1).map(|_| ZeroInitialization::zero_init()).collect())));
        temporary!(__tmp_1: Value<CxxVector<(Value<LvalueRef<i32 >>, Value<LvalueRef<i32 >>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        let __range1: Ptr<CxxVector<(Value<LvalueRef<i32>>, Value<LvalueRef<i32>>)>> = temporary!(
            __tmp_1,
            CxxVector::construct(
                __tmp_1.as_pointer(),
                (((Rc::new(RefCell::new(CxxInitializerList::new(
                    temporary!(
                        __tmp_2 = Rc::new(RefCell::new(Box::<[_]>::from([(
                            Rc::new(RefCell::new(
                                (field_ptr!((rows).element(0_usize), key)).bind_lvalue()
                            )),
                            Rc::new(RefCell::new(
                                (field_ptr!((rows).element(1_usize), key)).bind_lvalue()
                            ))
                        ),])))
                    )
                    .decay(),
                    1
                ))))
                .as_pointer())
                .bind_parameter_object(),)
            )
        );
        let __begin1: Value<RandomAccessIterator<(Value<LvalueRef<i32>>, Value<LvalueRef<i32>>)>> =
            Rc::new(RefCell::new((*__range1.upgrade().deref()).begin()));
        let __end1: Value<RandomAccessIterator<(Value<LvalueRef<i32>>, Value<LvalueRef<i32>>)>> =
            Rc::new(RefCell::new((*__range1.upgrade().deref()).end()));
        'loop_: for _ in Iterator::new(
            (__begin1.as_pointer()).bind_lvalue(),
            (__end1.as_pointer()).bind_lvalue_const(),
        ) {
            object!(r, (Value<LvalueRef<i32>>, Value<LvalueRef<i32>>), |r| ({
                pair_construct_4(
                    r.clone(),
                    LvalueRef::bind(
                        (Indirection::indirection((__begin1.as_pointer()).bind_lvalue_const()))
                            .as_pointer(),
                    ),
                )
            }));
            let k: Ptr<(Value<LvalueRef<i32>>, Value<LvalueRef<i32>>)> = r.as_pointer();
            {
                temporary!(__tmp_3: Value<(Value<i32>, Value<i32>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                {
                    temporary!(
                        __tmp_3 = Rc::new(RefCell::new((
                            Rc::new(RefCell::new({
                                (*k.upgrade().deref()).1.borrow().as_pointer().read()
                            })),
                            Rc::new(RefCell::new({
                                (*k.upgrade().deref()).0.borrow().as_pointer().read()
                            }))
                        )))
                    );
                    pair_operator_Equal_5(
                        LvalueRef::bind((k).clone()),
                        RvalueRef::bind(__tmp_3.as_pointer()),
                    )
                }
            };
        }
    }
    printf!(
        b"%d %d\n",
        field!((rows).element(0_usize), key).read(),
        field!((rows).element(1_usize), key).read()
    );
    0
}
pub fn pair_construct_4(
    __return: Ptr<(Value<LvalueRef<i32>>, Value<LvalueRef<i32>>)>,
    other: LvalueRef<(Value<LvalueRef<i32>>, Value<LvalueRef<i32>>)>,
) {
    let other = other.as_pointer();
    {
        ((__return.clone()).with(|__p| __p.0.as_pointer())).write(LvalueRef::bind(
            ((*other.upgrade().deref()).0.borrow().as_pointer()).clone(),
        ));
        ((__return.clone()).with(|__p| __p.1.as_pointer())).write(LvalueRef::bind(
            ((*other.upgrade().deref()).1.borrow().as_pointer()).clone(),
        ));
    };
    return;
}
pub fn pair_construct_3(
    __return: Ptr<(Value<B>, Value<i32>)>,
    other: RvalueRef<Const<(Value<A>, Value<i32>)>>,
) {
    let other = other.const_cast();
    {
        B::constructor_2(
            (__return.clone()).with(|__p| __p.0.as_pointer()),
            RvalueRef::bind({ (*other.upgrade().deref()).0.as_pointer() }),
        );
        ((__return.clone()).with(|__p| __p.1.as_pointer()))
            .write(*(*other.upgrade().deref()).1.borrow());
    };
    return;
}
pub fn pair_operator_Equal_0(
    self_: LvalueRef<Const<(Value<B>, Value<B>)>>,
    other: LvalueRef<Const<(Value<A>, Value<A>)>>,
) -> LvalueRef<Const<(Value<B>, Value<B>)>> {
    let self_ = self_.const_cast();
    let other = other.const_cast();
    B::operator_assign_3(
        LvalueRef::bind({ (*self_.upgrade().deref()).0.as_pointer() }),
        LvalueRef::bind({ (*other.upgrade().deref()).0.as_pointer() }),
    );
    B::operator_assign_3(
        LvalueRef::bind({ (*self_.upgrade().deref()).1.as_pointer() }),
        LvalueRef::bind({ (*other.upgrade().deref()).1.as_pointer() }),
    );
    return LvalueRef::bind((self_).clone());
}
pub fn pair_operator_Equal_2(
    self_: LvalueRef<Const<(Value<B>, Value<B>)>>,
    other: LvalueRef<Const<(Value<B>, Value<B>)>>,
) -> LvalueRef<Const<(Value<B>, Value<B>)>> {
    let self_ = self_.const_cast();
    let other = other.const_cast();
    B::copy_assign(
        LvalueRef::bind({ (*self_.upgrade().deref()).0.as_pointer() }),
        LvalueRef::bind({ (*other.upgrade().deref()).0.as_pointer() }),
    );
    B::copy_assign(
        LvalueRef::bind({ (*self_.upgrade().deref()).1.as_pointer() }),
        LvalueRef::bind({ (*other.upgrade().deref()).1.as_pointer() }),
    );
    return LvalueRef::bind((self_).clone());
}
pub fn pair_operator_Equal_1(
    self_: LvalueRef<Const<(Value<B>, Value<B>)>>,
    other: RvalueRef<(Value<A>, Value<A>)>,
) -> LvalueRef<Const<(Value<B>, Value<B>)>> {
    let self_ = self_.const_cast();
    let other = other.as_pointer();
    B::operator_assign_4(
        LvalueRef::bind({ (*self_.upgrade().deref()).0.as_pointer() }),
        RvalueRef::bind({ (*other.upgrade().deref()).0.as_pointer() }),
    );
    B::operator_assign_4(
        LvalueRef::bind({ (*self_.upgrade().deref()).1.as_pointer() }),
        RvalueRef::bind({ (*other.upgrade().deref()).1.as_pointer() }),
    );
    return LvalueRef::bind((self_).clone());
}
pub fn pair_operator_Equal_5(
    self_: LvalueRef<Const<(Value<LvalueRef<i32>>, Value<LvalueRef<i32>>)>>,
    other: RvalueRef<(Value<i32>, Value<i32>)>,
) -> LvalueRef<Const<(Value<LvalueRef<i32>>, Value<LvalueRef<i32>>)>> {
    let self_ = self_.const_cast();
    let other = other.as_pointer();
    (*self_.upgrade().deref())
        .0
        .borrow()
        .as_pointer()
        .write({ *(*other.upgrade().deref()).0.borrow() });
    (*self_.upgrade().deref())
        .1
        .borrow()
        .as_pointer()
        .write({ *(*other.upgrade().deref()).1.borrow() });
    return LvalueRef::bind((self_).clone());
}
impl Constructor<()> for B {
    fn construct(__return: Ptr<Self>, __args: ()) {
        let () = __args;
        __return.write(<Self>::default());
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for Row {
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        __return.write(args.read());
    }
}
impl Constructor<(RvalueRef<Self>,)> for Row {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
pub fn __cpp2rust_init_globals() {}
