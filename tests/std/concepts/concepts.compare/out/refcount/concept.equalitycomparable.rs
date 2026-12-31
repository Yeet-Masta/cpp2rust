extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
libcc2rs::shared_static!(
    pub static not_equal_calls_0: Value<i32> = Rc::new(RefCell::new(0));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(4)]
pub struct p1_3_not_equal_Meters {
    #[offset(0)]
    pub value: i32,
}
impl p1_3_not_equal_Meters {
    pub fn operator_eq(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<p1_3_not_equal_Meters>>,
    ) -> bool {
        let this = this.const_cast();
        let other = other.const_cast();
        return ({ this.with(|__s| __s.value) } == { other.with(|__s| __s.value) });
    }
    pub fn operator_ne(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<p1_3_not_equal_Meters>>,
    ) -> bool {
        let this = this.const_cast();
        let other = other.const_cast();
        (*not_equal_calls_0.with(Value::clone).borrow_mut()).prefix_inc();
        return ({ this.with(|__s| __s.value) } != { other.with(|__s| __s.value) });
    }
}
pub fn test_1() {
    let three: Value<p1_3_not_equal_Meters> =
        Rc::new(RefCell::new(p1_3_not_equal_Meters { value: 3 }));
    let also_three: Value<p1_3_not_equal_Meters> =
        Rc::new(RefCell::new(p1_3_not_equal_Meters { value: 3 }));
    let four: Value<p1_3_not_equal_Meters> =
        Rc::new(RefCell::new(p1_3_not_equal_Meters { value: 4 }));
    assert!(
        ({
            p1_3_not_equal_Meters::operator_eq(
                LvalueRef::bind(three.as_pointer()),
                LvalueRef::bind(also_three.as_pointer()),
            )
        })
    );
    assert!(
        (!({
            p1_3_not_equal_Meters::operator_ne(
                LvalueRef::bind(three.as_pointer()),
                LvalueRef::bind(also_three.as_pointer()),
            )
        }))
    );
    assert!(
        ({
            p1_3_not_equal_Meters::operator_ne(
                LvalueRef::bind(three.as_pointer()),
                LvalueRef::bind(four.as_pointer()),
            )
        })
    );
    assert!((not_equal_calls_0.with(|rc| *rc.borrow()) == 2));
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(4)]
pub struct p1_2_reversed_operands_Meters {
    #[offset(0)]
    pub value: i32,
}
impl p1_2_reversed_operands_Meters {
    pub fn operator_eq(this: LvalueRef<Const<Self>>, other: LvalueRef<Const<i32>>) -> bool {
        let this = this.const_cast();
        let other = other.const_cast();
        return ({ this.with(|__s| __s.value) } == { (other.read()) });
    }
}
pub fn test_2() {
    let three: Value<p1_2_reversed_operands_Meters> =
        Rc::new(RefCell::new(p1_2_reversed_operands_Meters { value: 3 }));
    {
        temporary!(__tmp_0: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            ({
                temporary!(__tmp_0 = Rc::new(RefCell::new(3)));
                p1_2_reversed_operands_Meters::operator_eq(
                    LvalueRef::bind(three.as_pointer()),
                    LvalueRef::bind(__tmp_0.as_pointer()),
                )
            })
        )
    };
    {
        temporary!(__tmp_1: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            ({
                temporary!(__tmp_1 = Rc::new(RefCell::new(3)));
                p1_2_reversed_operands_Meters::operator_eq(
                    LvalueRef::bind(three.as_pointer()),
                    LvalueRef::bind(__tmp_1.as_pointer()),
                )
            })
        )
    };
    {
        temporary!(__tmp_2: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            (!({
                temporary!(__tmp_2 = Rc::new(RefCell::new(4)));
                p1_2_reversed_operands_Meters::operator_eq(
                    LvalueRef::bind(three.as_pointer()),
                    LvalueRef::bind(__tmp_2.as_pointer()),
                )
            }))
        )
    };
    {
        temporary!(__tmp_3: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            (!({
                temporary!(__tmp_3 = Rc::new(RefCell::new(4)));
                p1_2_reversed_operands_Meters::operator_eq(
                    LvalueRef::bind(three.as_pointer()),
                    LvalueRef::bind(__tmp_3.as_pointer()),
                )
            }))
        )
    };
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(4)]
pub struct p1_different_types_Meters {
    #[offset(0)]
    pub value: i32,
}
impl p1_different_types_Meters {
    pub fn operator_eq(this: LvalueRef<Const<Self>>, other: LvalueRef<Const<i32>>) -> bool {
        let this = this.const_cast();
        let other = other.const_cast();
        return ({ this.with(|__s| __s.value) } == { (other.read()) });
    }
}
pub fn test_3() {
    object!(
        mut lengths,
        (CxxVector<p1_different_types_Meters>),
        |lengths| CxxVector::construct(
            (lengths),
            (((Rc::new(RefCell::new(CxxInitializerList::new(
                ((Rc::new(RefCell::new(Box::<[_]>::from([
                    p1_different_types_Meters { value: 1 },
                    p1_different_types_Meters { value: 2 },
                    p1_different_types_Meters { value: 3 },
                ]))))
                .decay()),
                3
            ))))
            .as_pointer())
            .bind_parameter_object(),)
        )
    );
    object!(
        found,
        (RandomAccessIterator<p1_different_types_Meters>),
        |found| {
            temporary!(__tmp_4: Value<RandomAccessIterator<p1_different_types_Meters> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_5: Value<RandomAccessIterator<p1_different_types_Meters> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_6: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(__tmp_4 = Rc::new(RefCell::new((lengths).begin())));
                temporary!(__tmp_5 = Rc::new(RefCell::new((lengths).end())));
                temporary!(__tmp_6 = Rc::new(RefCell::new(2)));
                find_4(
                    found.clone(),
                    ParameterObject::bind(__tmp_4.as_pointer()),
                    ParameterObject::bind(__tmp_5.as_pointer()),
                    LvalueRef::bind(__tmp_6.as_pointer()),
                )
            })
        }
    );
    assert!(
        (NotEqualComparable::is_not_equal(
            (found.as_pointer()).bind_lvalue_const(),
            ((Rc::new(RefCell::new((lengths).end()))).as_pointer()).bind_lvalue_const()
        ))
    );
    assert!(
        (Indirection::indirection((found.as_pointer()).bind_lvalue_const())
            .as_pointer()
            .with(|__s| __s.value)
            == 2)
    );
    {
        temporary!(__tmp_8: Value<RandomAccessIterator<p1_different_types_Meters> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_9: Value<RandomAccessIterator<p1_different_types_Meters> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_10: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_7: Value<RandomAccessIterator<p1_different_types_Meters> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            (Cpp17EqualityComparable::is_equal(
                (temporary!(
                    __tmp_7,
                    ({
                        temporary!(__tmp_8 = Rc::new(RefCell::new((lengths).begin())));
                        temporary!(__tmp_9 = Rc::new(RefCell::new((lengths).end())));
                        temporary!(__tmp_10 = Rc::new(RefCell::new(7)));
                        find_4(
                            __tmp_7.as_pointer(),
                            ParameterObject::bind(__tmp_8.as_pointer()),
                            ParameterObject::bind(__tmp_9.as_pointer()),
                            LvalueRef::bind(__tmp_10.as_pointer()),
                        )
                    })
                ))
                .bind_lvalue_const(),
                ((Rc::new(RefCell::new((lengths).end()))).as_pointer()).bind_lvalue_const()
            ))
        )
    };
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(4)]
pub struct p1_not_equal_only_Code {
    #[offset(0)]
    pub value: i32,
}
impl p1_not_equal_only_Code {
    pub fn operator_ne(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<p1_not_equal_only_Code>>,
    ) -> bool {
        let this = this.const_cast();
        let other = other.const_cast();
        return ({ this.with(|__s| __s.value) } != { other.with(|__s| __s.value) });
    }
}
const _: () = assert!(!(false), "!std::equality_comparable<Code>");
pub fn test_5() {
    let a: Value<p1_not_equal_only_Code> =
        Rc::new(RefCell::new(p1_not_equal_only_Code { value: 1 }));
    let b: Value<p1_not_equal_only_Code> =
        Rc::new(RefCell::new(p1_not_equal_only_Code { value: 2 }));
    assert!(
        ({
            p1_not_equal_only_Code::operator_ne(
                LvalueRef::bind(a.as_pointer()),
                LvalueRef::bind(b.as_pointer()),
            )
        })
    );
    assert!(
        (!({
            p1_not_equal_only_Code::operator_ne(
                LvalueRef::bind(a.as_pointer()),
                LvalueRef::bind(a.as_pointer()),
            )
        }))
    );
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    ({ test_1() });
    ({ test_2() });
    ({ test_3() });
    ({ test_5() });
    return 0;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(32)]
pub struct itimerspec {
    #[offset(0)]
    #[byte_size(16)]
    pub it_interval: libcc2rs::Timespec,
    #[offset(16)]
    #[byte_size(16)]
    pub it_value: libcc2rs::Timespec,
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(VaArg, FnPtrArg, Trivial, ByteRepr, Clone, ZeroInitialization)]
#[byte_size(8)]
pub struct sigval {
    #[offset(0)]
    #[byte_size(8)]
    #[array_len(8)]
    __bytes: Box<[u8]>,
}
impl sigval {
    pub fn sival_int(this: Ptr<Self>) -> Ptr<i32> {
        this.reinterpret_cast()
    }
    pub fn sival_ptr(this: Ptr<Self>) -> Ptr<AnyPtr> {
        this.reinterpret_cast()
    }
}
pub fn find_4(
    __return: Ptr<RandomAccessIterator<p1_different_types_Meters>>,
    first: ParameterObject<RandomAccessIterator<p1_different_types_Meters>>,
    last: ParameterObject<RandomAccessIterator<p1_different_types_Meters>>,
    value: LvalueRef<Const<i32>>,
) {
    let first = first.as_pointer();
    let last = last.as_pointer();
    let value = value.const_cast();
    'loop_: while (NotEqualComparable::is_not_equal(
        ((first).clone()).bind_lvalue_const(),
        ((last).clone()).bind_lvalue_const(),
    )) && (!({
        p1_different_types_Meters::operator_eq(
            LvalueRef::bind(
                (Indirection::indirection(((first).clone()).bind_lvalue_const())).as_pointer(),
            ),
            LvalueRef::bind((value).clone()),
        )
    })) {
        PrefixIncrement::prefix_increment(((first).clone()).bind_lvalue()).as_pointer();
    }
    Constructor::construct((__return.clone()), (((first).clone()).bind_rvalue(),));
    return;
}
impl Constructor<(LvalueRef<Const<Self>>,)> for p1_different_types_Meters {
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        __return.write(args.read());
    }
}
impl Constructor<(RvalueRef<Self>,)> for p1_different_types_Meters {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
libcc2rs::foreign_struct!(sigval);
libcc2rs::foreign_struct!(itimerspec);
pub fn __cpp2rust_init_globals() {
    let _ = not_equal_calls_0.with(|_| ());
}
