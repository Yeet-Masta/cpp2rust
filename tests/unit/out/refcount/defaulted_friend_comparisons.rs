extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
pub fn operator_cmp_0(
    _a0: LvalueRef<Const<Box_int_>>,
    _a1: LvalueRef<Const<Box_int_>>,
) -> libcc2rs::StrongOrdering {
    let _a0 = _a0.const_cast();
    let _a1 = _a1.const_cast();
    {
        let cmp: Value<libcc2rs::StrongOrdering> =
            Rc::new(RefCell::new(libcc2rs::StrongOrdering::from(
                std::cmp::Ord::cmp(&(field!(_a0, v).read()), &(field!(_a1, v).read())),
            )));
        if !(libcc2rs::is_eq({ *cmp.borrow() })) {
            return *cmp.borrow();
        }
    }
    {
        let cmp: Value<libcc2rs::StrongOrdering> =
            Rc::new(RefCell::new(libcc2rs::StrongOrdering::from(
                std::cmp::Ord::cmp(&(field!(_a0, k).read()), &(field!(_a1, k).read())),
            )));
        if !(libcc2rs::is_eq({ *cmp.borrow() })) {
            return *cmp.borrow();
        }
    }
    return *libcc2rs::strong_ordering_equal().upgrade().deref();
}
pub fn operator_eq_1(_a0: LvalueRef<Const<Box_int_>>, _a1: LvalueRef<Const<Box_int_>>) -> bool {
    let _a0 = _a0.const_cast();
    let _a1 = _a1.const_cast();
    return ({ field!(_a0, v).read() } == { field!(_a1, v).read() })
        && ({ field!(_a0, k).read() } == { field!(_a1, k).read() });
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct Box_int_ {
    #[offset(0)]
    pub v: i32,
    #[offset(4)]
    pub k: i32,
}
impl Box_int_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for Box_int_ {
    fn default() -> Self {
        { Box_int_ { v: 0_i32, k: 0 } }
    }
}
pub fn operator_cmp_3(
    _a0: LvalueRef<Const<Box_std_basic_string_char__std_char_traits_char___std_allocator_char___>>,
    _a1: LvalueRef<Const<Box_std_basic_string_char__std_char_traits_char___std_allocator_char___>>,
) -> libcc2rs::StrongOrdering {
    let _a0 = _a0.const_cast();
    let _a1 = _a1.const_cast();
    {
        let cmp: Value<libcc2rs::StrongOrdering> = Rc::new(RefCell::new(StrongOrdering::from(
            ((*_a0.upgrade().deref()).v).compare_chars(((*_a1.upgrade().deref()).v).chars()),
        )));
        if !(libcc2rs::is_eq({ *cmp.borrow() })) {
            return *cmp.borrow();
        }
    }
    {
        let cmp: Value<libcc2rs::StrongOrdering> =
            Rc::new(RefCell::new(libcc2rs::StrongOrdering::from(
                std::cmp::Ord::cmp(&(field!(_a0, k).read()), &(field!(_a1, k).read())),
            )));
        if !(libcc2rs::is_eq({ *cmp.borrow() })) {
            return *cmp.borrow();
        }
    }
    return *libcc2rs::strong_ordering_equal().upgrade().deref();
}
pub fn operator_eq_4(
    _a0: LvalueRef<Const<Box_std_basic_string_char__std_char_traits_char___std_allocator_char___>>,
    _a1: LvalueRef<Const<Box_std_basic_string_char__std_char_traits_char___std_allocator_char___>>,
) -> bool {
    let _a0 = _a0.const_cast();
    let _a1 = _a1.const_cast();
    return ((&(*_a0.upgrade().deref()).v) == (&(*_a1.upgrade().deref()).v))
        && ({ field!(_a0, k).read() } == { field!(_a1, k).read() });
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Clone, CppRecord, VaArg, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(40)]
pub struct Box_std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    #[offset(0)]
    #[byte_size(32)]
    pub v: Vec<i8>,
    #[offset(32)]
    pub k: i32,
}
impl Box_std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    pub fn constructor_3(
        this: Ptr<Self>,
        _a0: RvalueRef<Box_std_basic_string_char__std_char_traits_char___std_allocator_char___>,
    ) {
        let _a0 = _a0.as_pointer();
        field!(this, v).write(field!(_a0, v).with_mut(|__v: &mut Vec<i8>| __v.take_chars()));
        field!(this, k).write({ (*_a0.upgrade().deref()).k });
    }
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, v).write(vec![0]);
        field!(this, k).write(0);
    }
}
pub fn operator_cmp_5(
    _a0: LvalueRef<Const<F>>,
    _a1: LvalueRef<Const<F>>,
) -> libcc2rs::PartialOrdering {
    let _a0 = _a0.const_cast();
    let _a1 = _a1.const_cast();
    {
        let cmp: Value<libcc2rs::PartialOrdering> = Rc::new(RefCell::new(
            libcc2rs::PartialOrdering::from(std::cmp::PartialOrd::partial_cmp(
                &(field!(_a0, d).read()),
                &(field!(_a1, d).read()),
            )),
        ));
        if !(libcc2rs::is_eq({ *cmp.borrow() })) {
            return *cmp.borrow();
        }
    }
    return libcc2rs::PartialOrdering::from({
        *libcc2rs::strong_ordering_equal().upgrade().deref()
    });
}
pub fn operator_eq_6(_a0: LvalueRef<Const<F>>, _a1: LvalueRef<Const<F>>) -> bool {
    let _a0 = _a0.const_cast();
    let _a1 = _a1.const_cast();
    return { field!(_a0, d).read() } == { field!(_a1, d).read() };
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(8)]
pub struct F {
    #[offset(0)]
    pub d: f64,
}
pub fn operator_eq_7(_a0: LvalueRef<Const<E>>, _a1: LvalueRef<Const<E>>) -> bool {
    let _a0 = _a0.const_cast();
    let _a1 = _a1.const_cast();
    return (&(*_a0.upgrade().deref()).s) == (&(*_a1.upgrade().deref()).s);
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(32)]
pub struct E {
    #[offset(0)]
    #[byte_size(32)]
    pub s: Vec<i8>,
}
impl E {
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<E>) {
        let _a0 = _a0.as_pointer();
        field!(this, s).write(field!(_a0, s).with_mut(|__v: &mut Vec<i8>| __v.take_chars()));
    }
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, s).write(vec![0]);
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(12)]
pub struct M {
    #[offset(0)]
    pub i: i32,
    #[offset(4)]
    #[byte_size(8)]
    pub b: Box_int_,
}
impl M {
    pub fn operator_cmp(
        this: LvalueRef<Const<Self>>,
        _a0: LvalueRef<Const<M>>,
    ) -> libcc2rs::StrongOrdering {
        let this = this.const_cast();
        let _a0 = _a0.const_cast();
        {
            let cmp: Value<libcc2rs::StrongOrdering> =
                Rc::new(RefCell::new(libcc2rs::StrongOrdering::from(
                    std::cmp::Ord::cmp(&(field!(this, i).read()), &(field!(_a0, i).read())),
                )));
            if !(libcc2rs::is_eq({ *cmp.borrow() })) {
                return *cmp.borrow();
            }
        }
        {
            let cmp: Value<libcc2rs::StrongOrdering> = Rc::new(RefCell::new({
                operator_cmp_0(
                    LvalueRef::bind(field_ptr!(this, b)),
                    LvalueRef::bind(field_ptr!(_a0, b)),
                )
            }));
            if !(libcc2rs::is_eq({ *cmp.borrow() })) {
                return *cmp.borrow();
            }
        }
        return *libcc2rs::strong_ordering_equal().upgrade().deref();
    }
    pub fn operator_eq(this: LvalueRef<Const<Self>>, _a0: LvalueRef<Const<M>>) -> bool {
        let this = this.const_cast();
        let _a0 = _a0.const_cast();
        return ({ field!(this, i).read() } == { field!(_a0, i).read() })
            && ({
                operator_eq_1(
                    LvalueRef::bind(field_ptr!(this, b)),
                    LvalueRef::bind(field_ptr!(_a0, b)),
                )
            });
    }
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for M {
    fn default() -> Self {
        {
            M {
                i: 0_i32,
                b: <Box_int_>::default(),
            }
        }
    }
}
pub fn operator_cmp_8(mut _a0: V, mut _a1: V) -> libcc2rs::StrongOrdering {
    {
        let cmp: Value<libcc2rs::StrongOrdering> = Rc::new(RefCell::new(
            libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(&(_a0.x), &(_a1.x))),
        ));
        if !(libcc2rs::is_eq({ *cmp.borrow() })) {
            return *cmp.borrow();
        }
    }
    return *libcc2rs::strong_ordering_equal().upgrade().deref();
}
pub fn operator_eq_9(mut _a0: V, mut _a1: V) -> bool {
    return _a0.x == _a1.x;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(4)]
pub struct V {
    #[offset(0)]
    pub x: i32,
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let a: Value<Box_int_> = Rc::new(RefCell::new(Box_int_ { v: 1, k: 0 }));
    let b: Value<Box_int_> = Rc::new(RefCell::new(Box_int_ { v: 2, k: 0 }));
    let s: Value<Box_std_basic_string_char__std_char_traits_char___std_allocator_char___> =
        Rc::new(RefCell::new(
            Box_std_basic_string_char__std_char_traits_char___std_allocator_char___ {
                v: {
                    let mut __bytes = (Ptr::<i8>::from_string_literal(b"x")).to_c_bytes();
                    __bytes.push(0);
                    __bytes
                },
                k: 0,
            },
        ));
    let _dtor_s = DestroyGuard::new(&s);
    let t: Value<Box_std_basic_string_char__std_char_traits_char___std_allocator_char___> =
        Rc::new(RefCell::new(
            Box_std_basic_string_char__std_char_traits_char___std_allocator_char___ {
                v: {
                    let mut __bytes = (Ptr::<i8>::from_string_literal(b"y")).to_c_bytes();
                    __bytes.push(0);
                    __bytes
                },
                k: 0,
            },
        ));
    let _dtor_t = DestroyGuard::new(&t);
    printf!(
        b"%d %d %d %d\n",
        ({
            operator_eq_1(
                LvalueRef::bind(a.as_pointer()),
                LvalueRef::bind(b.as_pointer()),
            )
        }) as i32,
        libcc2rs::is_lt({
            operator_cmp_0(
                LvalueRef::bind(a.as_pointer()),
                LvalueRef::bind(b.as_pointer()),
            )
        }) as i32,
        ({
            operator_eq_4(
                LvalueRef::bind(s.as_pointer()),
                LvalueRef::bind(t.as_pointer()),
            )
        }) as i32,
        !({
            operator_eq_4(
                LvalueRef::bind(s.as_pointer()),
                LvalueRef::bind(t.as_pointer()),
            )
        }) as i32
    );
    {
        temporary!(__tmp_0: Value<F > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_1: Value<F > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_2: Value<F > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_3: Value<F > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        printf!(
            b"%d %d\n",
            ({
                temporary!(__tmp_0 = Rc::new(RefCell::new(F { d: 1_f64 })));
                temporary!(__tmp_1 = Rc::new(RefCell::new(F { d: 1_f64 })));
                operator_eq_6(
                    LvalueRef::bind(__tmp_0.as_pointer()),
                    LvalueRef::bind(__tmp_1.as_pointer()),
                )
            }) as i32,
            libcc2rs::is_lt({
                temporary!(__tmp_2 = Rc::new(RefCell::new(F { d: 1_f64 })));
                temporary!(__tmp_3 = Rc::new(RefCell::new(F { d: 2_f64 })));
                operator_cmp_5(
                    LvalueRef::bind(__tmp_2.as_pointer()),
                    LvalueRef::bind(__tmp_3.as_pointer()),
                )
            }) as i32
        )
    };
    {
        temporary!(__tmp_4: Value<E > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_5: Value<E > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_6: Value<E > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_7: Value<E > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        printf!(
            b"%d %d\n",
            ({
                temporary!(
                    __tmp_4 = Rc::new(RefCell::new(E {
                        s: {
                            let mut __bytes = (Ptr::<i8>::from_string_literal(b"a")).to_c_bytes();
                            __bytes.push(0);
                            __bytes
                        },
                    }))
                );
                temporary!(
                    __tmp_5 = Rc::new(RefCell::new(E {
                        s: {
                            let mut __bytes = (Ptr::<i8>::from_string_literal(b"a")).to_c_bytes();
                            __bytes.push(0);
                            __bytes
                        },
                    }))
                );
                operator_eq_7(
                    LvalueRef::bind(__tmp_4.as_pointer()),
                    LvalueRef::bind(__tmp_5.as_pointer()),
                )
            }) as i32,
            !({
                temporary!(
                    __tmp_6 = Rc::new(RefCell::new(E {
                        s: {
                            let mut __bytes = (Ptr::<i8>::from_string_literal(b"a")).to_c_bytes();
                            __bytes.push(0);
                            __bytes
                        },
                    }))
                );
                temporary!(
                    __tmp_7 = Rc::new(RefCell::new(E {
                        s: {
                            let mut __bytes = (Ptr::<i8>::from_string_literal(b"b")).to_c_bytes();
                            __bytes.push(0);
                            __bytes
                        },
                    }))
                );
                operator_eq_7(
                    LvalueRef::bind(__tmp_6.as_pointer()),
                    LvalueRef::bind(__tmp_7.as_pointer()),
                )
            }) as i32
        )
    };
    {
        temporary!(__tmp_8: Value<M > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_9: Value<M > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_10: Value<M > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_11: Value<M > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        printf!(
            b"%d %d %d\n",
            ({
                temporary!(
                    __tmp_9 = Rc::new(RefCell::new(M {
                        i: 1,
                        b: Box_int_ { v: 2, k: 0 },
                    }))
                );
                M::operator_eq(
                    LvalueRef::bind(temporary!(
                        __tmp_8 = Rc::new(RefCell::new(M {
                            i: 1,
                            b: Box_int_ { v: 2, k: 0 },
                        }))
                    )),
                    LvalueRef::bind(__tmp_9.as_pointer()),
                )
            }) as i32,
            libcc2rs::is_lt({
                temporary!(
                    __tmp_11 = Rc::new(RefCell::new(M {
                        i: 1,
                        b: Box_int_ { v: 3, k: 0 },
                    }))
                );
                M::operator_cmp(
                    LvalueRef::bind(temporary!(
                        __tmp_10 = Rc::new(RefCell::new(M {
                            i: 1,
                            b: Box_int_ { v: 2, k: 0 },
                        }))
                    )),
                    LvalueRef::bind(__tmp_11.as_pointer()),
                )
            }) as i32,
            ({ operator_eq_9(V { x: 1 }, V { x: 2 },) }) as i32
        )
    };
    0
}
pub fn __cpp2rust_init_globals() {}
