extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
impl std_chrono_duration_long__std_ratio_86400__1__ {
    pub fn constructor_3_1(this: Ptr<Self>, count: LvalueRef<Const<i32>>) {
        let count = count.const_cast();
        field!(this, count_).write(((count.read()) as i64));
    }
}
impl std_chrono_duration_long__std_ratio_86400__1__ {
    pub fn constructor_3_2(this: Ptr<Self>, count: LvalueRef<Const<i64>>) {
        let count = count.const_cast();
        field!(this, count_).write(((count.read()) as i64));
    }
}
impl std_chrono_duration_long__std_ratio_86400__1__ {
    pub fn constructor_3_3(this: Ptr<Self>, count: LvalueRef<Const<u32>>) {
        let count = count.const_cast();
        field!(this, count_).write(((count.read()) as i64));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(8)]
pub struct std_chrono_duration_long__std_ratio_86400__1__ {
    #[offset(0)]
    count_: i64,
}
impl std_chrono_duration_long__std_ratio_86400__1__ {
    pub fn count(this: LvalueRef<Const<Self>>) -> i64 {
        let this = this.const_cast();
        return this.with(|__s| __s.count_);
    }
}
impl std_chrono_duration_long__std_ratio_86400__1__ {}
impl std_chrono_duration_long__std_ratio_86400__1__ {}
impl std_chrono_duration_long__std_ratio_86400__1__ {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_chrono_day {
    #[offset(0)]
    value_: u8,
}
impl std_chrono_day {
    pub fn constructor_2(this: Ptr<Self>, mut value: u32) {
        field!(this, value_).write((value as u8));
    }
    pub fn to_u32(this: LvalueRef<Const<Self>>) -> u32 {
        let this = this.const_cast();
        return (this.with(|__s| __s.value_) as u32);
    }
    pub fn ok(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return ((this.with(|__s| __s.value_) as i32) >= 1)
            && ((this.with(|__s| __s.value_) as i32) <= 31);
    }
    pub fn operator_inc(this: LvalueRef<Self>) -> LvalueRef<std_chrono_day> {
        let this = this.as_pointer();
        return LvalueRef::bind({
            temporary!(__tmp_1: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_0: Value<std_chrono_duration_long__std_ratio_86400__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(
                    __tmp_0,
                    std_chrono_duration_long__std_ratio_86400__1__::constructor_3_1(
                        __tmp_0.as_pointer(),
                        LvalueRef::bind(temporary!(__tmp_1 = Rc::new(RefCell::new(1))))
                    )
                );
                std_chrono_day::operator_add_assign(
                    LvalueRef::bind((this).clone()),
                    LvalueRef::bind(__tmp_0.as_pointer()),
                )
            })
            .as_pointer()
        });
    }
    pub fn operator_dec(this: LvalueRef<Self>) -> LvalueRef<std_chrono_day> {
        let this = this.as_pointer();
        return LvalueRef::bind({
            temporary!(__tmp_3: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_2: Value<std_chrono_duration_long__std_ratio_86400__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(
                    __tmp_2,
                    std_chrono_duration_long__std_ratio_86400__1__::constructor_3_1(
                        __tmp_2.as_pointer(),
                        LvalueRef::bind(temporary!(__tmp_3 = Rc::new(RefCell::new(1))))
                    )
                );
                std_chrono_day::operator_sub_assign(
                    LvalueRef::bind((this).clone()),
                    LvalueRef::bind(__tmp_2.as_pointer()),
                )
            })
            .as_pointer()
        });
    }
    pub fn operator_add_assign(
        this: LvalueRef<Self>,
        n: LvalueRef<Const<std_chrono_duration_long__std_ratio_86400__1__>>,
    ) -> LvalueRef<std_chrono_day> {
        let this = this.as_pointer();
        let n = n.const_cast();
        let __rhs = ({
            std_chrono_day::__add(
                (this.with(|__s| __s.value_) as u32),
                ({
                    std_chrono_duration_long__std_ratio_86400__1__::count(LvalueRef::bind(
                        (n).clone(),
                    ))
                }),
            )
        });
        field!(this, value_).write(__rhs);
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_sub_assign(
        this: LvalueRef<Self>,
        n: LvalueRef<Const<std_chrono_duration_long__std_ratio_86400__1__>>,
    ) -> LvalueRef<std_chrono_day> {
        let this = this.as_pointer();
        let n = n.const_cast();
        let __rhs = ({
            std_chrono_day::__add(
                (this.with(|__s| __s.value_) as u32),
                -({
                    std_chrono_duration_long__std_ratio_86400__1__::count(LvalueRef::bind(
                        (n).clone(),
                    ))
                }),
            )
        });
        field!(this, value_).write(__rhs);
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_eq(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<std_chrono_day>>,
    ) -> bool {
        let this = this.const_cast();
        let other = other.const_cast();
        return ({ (this.with(|__s| __s.value_) as i32) } == {
            (other.with(|__s| __s.value_) as i32)
        });
    }
    pub fn operator_cmp(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<std_chrono_day>>,
    ) -> libcc2rs::StrongOrdering {
        let this = this.const_cast();
        let other = other.const_cast();
        return libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(
            &(this.with(|__s| __s.value_) as i32),
            &(other.with(|__s| __s.value_) as i32),
        ));
    }
    fn __add(mut value: u32, mut n: i64) -> u8 {
        return (((value as i64) + n) as u8);
    }
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let mut n: u32 = 17_u32;
    object!(d, std_chrono_day::constructor_2(n));
    assert!((({ std_chrono_day::to_u32(LvalueRef::bind(d.as_pointer()),) }) == 17_u32));
    let mut name: Ptr<i8> = Ptr::<i8>::from_string_literal(b"dir/file.txt");
    let p: Value<Vec<i8>> = Rc::new(RefCell::new({
        let mut __v = Vec::new();
        (name).with_c_str(|__s| __v.extend_from_slice(__s));
        __v.push(0);
        __v
    }));
    let _dtor_p = DestroyGuard::new(&p);
    let s: Value<Vec<i8>> = Rc::new(RefCell::new((*p.borrow()).clone()));
    let _dtor_s = DestroyGuard::new(&s);
    assert!(({ (((*s.borrow()).len() - 1) == 12_usize) }));
    assert!(
        ({
            (Ptr::<i8>::from_string_literal(b"dir/file.txt"))
                .with_c_str(|__s| (*s.borrow())[..(*s.borrow()).len().saturating_sub(1)] == *__s)
        })
    );
    return 0;
}
pub fn __cpp2rust_init_globals() {}
