#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub static mut not_equal_calls_0: libcc2rs::LazyStatic<i32> =
    libcc2rs::LazyStatic::new(|| unsafe { 0 });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct p1_3_not_equal_Meters {
    pub value: i32,
}
impl p1_3_not_equal_Meters {
    pub unsafe fn operator_eq(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<p1_3_not_equal_Meters>>,
    ) -> bool {
        let this = (this.as_ptr() as *const p1_3_not_equal_Meters);
        let other = (other.as_ptr() as *const p1_3_not_equal_Meters);
        return (((*this).value) == ((*other).value));
    }
    pub unsafe fn operator_ne(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<p1_3_not_equal_Meters>>,
    ) -> bool {
        let this = (this.as_ptr() as *const p1_3_not_equal_Meters);
        let other = (other.as_ptr() as *const p1_3_not_equal_Meters);
        (*libcc2rs::LazyStatic::get(&raw mut not_equal_calls_0)).prefix_inc();
        return (((*this).value) != ((*other).value));
    }
}
pub unsafe fn test_1() {
    let mut three: p1_3_not_equal_Meters = p1_3_not_equal_Meters { value: 3 };
    let mut also_three: p1_3_not_equal_Meters = p1_3_not_equal_Meters { value: 3 };
    let mut four: p1_3_not_equal_Meters = p1_3_not_equal_Meters { value: 4 };
    assert!(
        (p1_3_not_equal_Meters::operator_eq(
            LvalueRef::bind(&raw const three),
            LvalueRef::bind(&also_three),
        ))
    );
    assert!(
        (!(p1_3_not_equal_Meters::operator_ne(
            LvalueRef::bind(&raw const three),
            LvalueRef::bind(&also_three),
        )))
    );
    assert!(
        (p1_3_not_equal_Meters::operator_ne(
            LvalueRef::bind(&raw const three),
            LvalueRef::bind(&four),
        ))
    );
    assert!(((*libcc2rs::LazyStatic::get(&raw mut not_equal_calls_0)) == (2)));
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct p1_2_reversed_operands_Meters {
    pub value: i32,
}
impl p1_2_reversed_operands_Meters {
    pub unsafe fn operator_eq(this: LvalueRef<Const<Self>>, other: LvalueRef<Const<i32>>) -> bool {
        let this = (this.as_ptr() as *const p1_2_reversed_operands_Meters);
        let other = (other.as_ptr() as *const i32);
        return (((*this).value) == (*other));
    }
}
pub unsafe fn test_2() {
    let mut three: p1_2_reversed_operands_Meters = p1_2_reversed_operands_Meters { value: 3 };
    {
        temporary!(__tmp_0: i32 = ZeroInitialization::zero_init());
        assert!(
            ({
                temporary!(__tmp_0 = 3);
                p1_2_reversed_operands_Meters::operator_eq(
                    LvalueRef::bind(&raw const three),
                    LvalueRef::bind(&mut __tmp_0),
                )
            })
        )
    };
    {
        temporary!(__tmp_1: i32 = ZeroInitialization::zero_init());
        assert!(
            ({
                temporary!(__tmp_1 = 3);
                p1_2_reversed_operands_Meters::operator_eq(
                    LvalueRef::bind(&raw const three),
                    LvalueRef::bind(&mut __tmp_1),
                )
            })
        )
    };
    {
        temporary!(__tmp_2: i32 = ZeroInitialization::zero_init());
        assert!(
            (!({
                temporary!(__tmp_2 = 4);
                p1_2_reversed_operands_Meters::operator_eq(
                    LvalueRef::bind(&raw const three),
                    LvalueRef::bind(&mut __tmp_2),
                )
            }))
        )
    };
    {
        temporary!(__tmp_3: i32 = ZeroInitialization::zero_init());
        assert!(
            (!({
                temporary!(__tmp_3 = 4);
                p1_2_reversed_operands_Meters::operator_eq(
                    LvalueRef::bind(&raw const three),
                    LvalueRef::bind(&mut __tmp_3),
                )
            }))
        )
    };
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct p1_different_types_Meters {
    pub value: i32,
}
impl p1_different_types_Meters {
    pub unsafe fn operator_eq(this: LvalueRef<Const<Self>>, other: LvalueRef<Const<i32>>) -> bool {
        let this = (this.as_ptr() as *const p1_different_types_Meters);
        let other = (other.as_ptr() as *const i32);
        return (((*this).value) == (*other));
    }
}
pub unsafe fn test_3() {
    object!(lengths, (CxxVector<p1_different_types_Meters>), |lengths| {
        Constructor::construct(
            (lengths),
            ((&mut (CxxInitializerList::new(
                (&mut ([
                    p1_different_types_Meters { value: 1 },
                    p1_different_types_Meters { value: 2 },
                    p1_different_types_Meters { value: 3 },
                ]) as *const p1_different_types_Meters),
                3,
            )))
                .bind_parameter_object(),),
        )
    });
    object!(
        found,
        (RandomAccessIterator<p1_different_types_Meters>),
        |found| {
            temporary!(__tmp_4: RandomAccessIterator<p1_different_types_Meters> = ZeroInitialization::zero_init());
            temporary!(__tmp_5: RandomAccessIterator<p1_different_types_Meters> = ZeroInitialization::zero_init());
            temporary!(__tmp_6: i32 = ZeroInitialization::zero_init());
            ({
                temporary!(__tmp_4 = (lengths).begin());
                temporary!(__tmp_5 = (lengths).end());
                temporary!(__tmp_6 = 2);
                find_4(
                    found,
                    ParameterObject::bind(&mut __tmp_4),
                    ParameterObject::bind(&mut __tmp_5),
                    LvalueRef::bind(&mut __tmp_6),
                )
            })
        }
    );
    assert!(
        (NotEqualComparable::is_not_equal(
            (&mut found).bind_lvalue_const(),
            (&mut ((lengths).end())).bind_lvalue_const()
        ))
    );
    assert!(
        (((*Indirection::indirection((&mut found).bind_lvalue_const()).as_ptr()).value) == (2))
    );
    {
        temporary!(__tmp_8: RandomAccessIterator<p1_different_types_Meters> = ZeroInitialization::zero_init());
        temporary!(__tmp_9: RandomAccessIterator<p1_different_types_Meters> = ZeroInitialization::zero_init());
        temporary!(__tmp_10: i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_7: RandomAccessIterator<p1_different_types_Meters> = ZeroInitialization::zero_init());
        assert!(
            (Cpp17EqualityComparable::is_equal(
                (temporary!(
                    __tmp_7,
                    ({
                        temporary!(__tmp_8 = (lengths).begin());
                        temporary!(__tmp_9 = (lengths).end());
                        temporary!(__tmp_10 = 7);
                        find_4(
                            &raw mut __tmp_7,
                            ParameterObject::bind(&mut __tmp_8),
                            ParameterObject::bind(&mut __tmp_9),
                            LvalueRef::bind(&mut __tmp_10),
                        )
                    })
                ))
                .bind_lvalue_const(),
                (&mut ((lengths).end())).bind_lvalue_const()
            ))
        )
    };
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct p1_not_equal_only_Code {
    pub value: i32,
}
impl p1_not_equal_only_Code {
    pub unsafe fn operator_ne(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<p1_not_equal_only_Code>>,
    ) -> bool {
        let this = (this.as_ptr() as *const p1_not_equal_only_Code);
        let other = (other.as_ptr() as *const p1_not_equal_only_Code);
        return (((*this).value) != ((*other).value));
    }
}
const _: () = assert!(!(false), "!std::equality_comparable<Code>");
pub unsafe fn test_5() {
    let mut a: p1_not_equal_only_Code = p1_not_equal_only_Code { value: 1 };
    let mut b: p1_not_equal_only_Code = p1_not_equal_only_Code { value: 2 };
    assert!(
        (p1_not_equal_only_Code::operator_ne(LvalueRef::bind(&raw const a), LvalueRef::bind(&b),))
    );
    assert!(
        (!({
            let _other: *const p1_not_equal_only_Code = &a;
            p1_not_equal_only_Code::operator_ne(
                LvalueRef::bind(&raw const a),
                LvalueRef::bind(_other),
            )
        }))
    );
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    test_1();
    test_2();
    test_3();
    test_5();
    return 0;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct itimerspec {
    pub it_interval: ::libc::timespec,
    pub it_value: ::libc::timespec,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub union sigval {
    pub sival_int: i32,
    pub sival_ptr: *mut ::libc::c_void,
}
pub unsafe fn find_4(
    __return: *mut RandomAccessIterator<p1_different_types_Meters>,
    first: ParameterObject<RandomAccessIterator<p1_different_types_Meters>>,
    last: ParameterObject<RandomAccessIterator<p1_different_types_Meters>>,
    value: LvalueRef<Const<i32>>,
) {
    let first = (first.as_ptr() as *mut RandomAccessIterator<p1_different_types_Meters>);
    let last = (last.as_ptr() as *mut RandomAccessIterator<p1_different_types_Meters>);
    let value = (value.as_ptr() as *const i32);
    'loop_: while (NotEqualComparable::is_not_equal(
        (first).bind_lvalue_const(),
        (last).bind_lvalue_const(),
    )) && (!(p1_different_types_Meters::operator_eq(
        LvalueRef::bind(
            &raw const (*((Indirection::indirection((first).bind_lvalue_const())).as_ptr()
                as *mut p1_different_types_Meters)),
        ),
        LvalueRef::bind(value),
    ))) {
        PrefixIncrement::prefix_increment((first).bind_lvalue()).as_ptr();
    }
    Constructor::construct((__return), ((first).bind_rvalue(),));
    return;
}
impl Constructor<(LvalueRef<Const<Self>>,)> for p1_different_types_Meters {
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *const Self);
        __return.write((*args));
    }
}
impl Constructor<(RvalueRef<Self>,)> for p1_different_types_Meters {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut Self);
        __return.write((*args));
    }
}
pub unsafe fn __cpp2rust_init_globals() {
    libcc2rs::LazyStatic::get(&raw mut not_equal_calls_0);
}
