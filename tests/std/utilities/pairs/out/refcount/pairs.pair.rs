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
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_default_delete_int_ {}
impl std_default_delete_int_ {
    pub fn operator_call(this: LvalueRef<Const<Self>>, mut p: Ptr<i32>) {
        let this = this.const_cast();
        const _: () = assert!(true, "!is_void<T>::value");;
        const _: () = assert!((::std::mem::size_of::<i32>() > 0_usize), "sizeof(T) > 0");;
        p.delete();
    }
}
impl std___unique_ptr_data_int_ptr__std_default_delete_int___true_ {
    pub fn constructor_4_1(
        this: Ptr<Self>,
        mut p: Ptr<i32>,
        _a1: LvalueRef<std___unique_ptr_data_int_ptr__std_default_delete_int___true_>,
        _a2: TrueType,
    ) {
        let _a1 = _a1.as_pointer();
        let _a2: Value<TrueType> = Rc::new(RefCell::new(_a2));
        field!(this, pointer_).write((p).clone());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___unique_ptr_data_int_ptr__std_default_delete_int___true_ {
    #[offset(0)]
    #[byte_size(8)]
    pub pointer_: Ptr<i32>,
}
impl std___unique_ptr_data_int_ptr__std_default_delete_int___true_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_2(this: Ptr<Self>, mut p: Ptr<i32>) {
        field!(this, pointer_).write((p).clone());
    }
    pub fn __destroy(this: LvalueRef<Self>, mut p: Ptr<i32>) {
        let this = this.as_pointer();
        let deleter: Value<std_default_delete_int_> =
            Rc::new(RefCell::new(<std_default_delete_int_>::default()));
        std_default_delete_int_::operator_call(LvalueRef::bind(deleter.as_pointer()), (p).clone());
    }
    pub fn __reset(this: LvalueRef<Self>, mut p: Ptr<i32>) {
        let this = this.as_pointer();
        let mut old: Ptr<i32> = this.with(|__s| __s.pointer_.clone());
        field!(this, pointer_).write((p).clone());
        if !((old).is_null()) {
            ({
                std___unique_ptr_data_int_ptr__std_default_delete_int___true_::__destroy(
                    LvalueRef::bind(this.clone()),
                    (old).clone(),
                )
            });
        }
    }
    pub fn __assign_8_int_ptr_struct_std_default_delete_int__1(
        this: LvalueRef<Self>,
        mut p: Ptr<i32>,
        _a1: LvalueRef<std___unique_ptr_data_int_ptr__std_default_delete_int___true_>,
    ) {
        let this = this.as_pointer();
        let _a1 = _a1.as_pointer();
        ({
            std___unique_ptr_data_int_ptr__std_default_delete_int___true_::__reset(
                LvalueRef::bind(this.clone()),
                (p).clone(),
            )
        });
    }
}
impl Default for std___unique_ptr_data_int_ptr__std_default_delete_int___true_ {
    fn default() -> Self {
        {
            std___unique_ptr_data_int_ptr__std_default_delete_int___true_ {
                pointer_: Ptr::<i32>::null(),
            }
        }
    }
}
impl std_unique_ptr_int__std_default_delete_int__ {
    pub fn constructor_1_1(this: Ptr<Self>) {
        field!(this, data_)
            .write(<std___unique_ptr_data_int_ptr__std_default_delete_int___true_>::default());
    }
}
impl std_unique_ptr_int__std_default_delete_int__ {
    pub fn constructor_3_2(this: Ptr<Self>, mut p: Ptr<i32>) {
        std___unique_ptr_data_int_ptr__std_default_delete_int___true_::constructor_2(
            field_ptr!(this, data_),
            (p).clone(),
        );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_three_way_comparable]
#[derive(CppRecord)]
#[byte_size(8)]
pub struct std_unique_ptr_int__std_default_delete_int__ {
    #[offset(0)]
    #[byte_size(8)]
    data_: std___unique_ptr_data_int_ptr__std_default_delete_int___true_,
}
impl std_unique_ptr_int__std_default_delete_int__ {
    pub fn constructor_6(
        this: Ptr<Self>,
        other: RvalueRef<std_unique_ptr_int__std_default_delete_int__>,
    ) {
        let other = other.as_pointer();
        std___unique_ptr_data_int_ptr__std_default_delete_int___true_::constructor_4_1(
            field_ptr!(this, data_),
            ({
                std_unique_ptr_int__std_default_delete_int__::release(LvalueRef::bind(
                    (other).clone(),
                ))
            }),
            LvalueRef::bind(field_ptr!(other, data_)),
            TrueType,
        );
    }
    pub fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<i32> {
        let this = this.const_cast();
        return LvalueRef::bind(this.with(|__s| __s.data_.pointer_.clone()));
    }
    pub fn get(this: LvalueRef<Const<Self>>) -> Ptr<i32> {
        let this = this.const_cast();
        return this.with(|__s| __s.data_.pointer_.clone());
    }
    pub fn to_bool(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return !((this.with(|__s| __s.data_.pointer_.clone())).is_null());
    }
    pub fn release(this: LvalueRef<Self>) -> Ptr<i32> {
        let this = this.as_pointer();
        let mut p: Ptr<i32> = this.with(|__s| __s.data_.pointer_.clone());
        field!(field!(this, data_), pointer_).write(Ptr::<i32>::null());
        return (p).clone();
    }
}
impl Destructible for std_unique_ptr_int__std_default_delete_int__ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        if !((this.with(|__s| __s.data_.pointer_.clone())).is_null()) {
            ({
                std___unique_ptr_data_int_ptr__std_default_delete_int___true_::__destroy(
                    LvalueRef::bind(field_ptr!(this, data_)),
                    this.with(|__s| __s.data_.pointer_.clone()),
                )
            });
        }
        field!(field!(this, data_), pointer_).write(Ptr::<i32>::null());
    }
}
impl MoveAssignable for std_unique_ptr_int__std_default_delete_int__ {
    fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<std_unique_ptr_int__std_default_delete_int__>,
    ) -> LvalueRef<std_unique_ptr_int__std_default_delete_int__> {
        let this = this.as_pointer();
        let other = other.as_pointer();
        ({
            std___unique_ptr_data_int_ptr__std_default_delete_int___true_::__assign_8_int_ptr_struct_std_default_delete_int__1 ( LvalueRef::bind(field_ptr!(this , data_) ) , ( { std_unique_ptr_int__std_default_delete_int__::release ( LvalueRef::bind((other ).clone()) , ) } ) , LvalueRef ::bind ( field_ptr!(other , data_) ) , )
        });
        return LvalueRef::bind((this).clone());
    }
}
pub fn operator_eq_0(
    p: LvalueRef<Const<std_unique_ptr_int__std_default_delete_int__>>,
    mut _a1: AnyPtr,
) -> bool {
    let p = p.const_cast();
    return !({
        std_unique_ptr_int__std_default_delete_int__::to_bool(LvalueRef::bind((p).clone()))
    });
}
pub fn test_1() {
    object!(
        source,
        (
            (
                Value<std_unique_ptr_int__std_default_delete_int__>,
                Value<i32>
            )
        ),
        |source| {
            temporary!(__tmp_0: Value<std_unique_ptr_int__std_default_delete_int__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_1: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(
                    __tmp_0,
                    std_unique_ptr_int__std_default_delete_int__::constructor_3_2(
                        __tmp_0.as_pointer(),
                        Ptr::alloc(1)
                    )
                );
                temporary!(__tmp_1 = Rc::new(RefCell::new(2)));
                pair_construct_2(
                    source.clone(),
                    RvalueRef::bind(__tmp_0.as_pointer()),
                    RvalueRef::bind(__tmp_1.as_pointer()),
                )
            })
        }
    );
    object!(
        target,
        (
            (
                Value<std_unique_ptr_int__std_default_delete_int__>,
                Value<i32>
            )
        ),
        |target| Constructor::construct((target.clone()), ((source.as_pointer()).bind_rvalue(),))
    );
    assert!(
        ((({
            std_unique_ptr_int__std_default_delete_int__::operator_deref(LvalueRef::bind({
                (*target.borrow()).0.as_pointer()
            }))
        })
        .as_pointer()
        .read())
            == 1)
    );
    assert!(({ ((*(*target.borrow()).1.borrow()) == 2) }));
    assert!(
        ({
            operator_eq_0(
                LvalueRef::bind({ (*source.borrow()).0.as_pointer() }),
                Ptr::<()>::null().to_any(),
            )
        })
    );
    assert!(({ ((*(*source.borrow()).1.borrow()) == 2) }));
}
pub fn test_3() {
    object!(
        owner,
        std_unique_ptr_int__std_default_delete_int__::constructor_3_2(Ptr::alloc(3))
    );
    object!(
        moved,
        (
            (
                Value<std_unique_ptr_int__std_default_delete_int__>,
                Value<i32>
            )
        ),
        |moved| {
            temporary!(__tmp_2: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(__tmp_2 = Rc::new(RefCell::new(1)));
                pair_construct_2(
                    moved.clone(),
                    RvalueRef::bind(owner.as_pointer()),
                    RvalueRef::bind(__tmp_2.as_pointer()),
                )
            })
        }
    );
    assert!(
        (({
            std_unique_ptr_int__std_default_delete_int__::get(LvalueRef::bind(owner.as_pointer()))
        })
        .is_null())
    );
    assert!(
        ((({
            std_unique_ptr_int__std_default_delete_int__::operator_deref(LvalueRef::bind({
                (*moved.borrow()).0.as_pointer()
            }))
        })
        .as_pointer()
        .read())
            == 3)
    );
    assert!(({ ((*(*moved.borrow()).1.borrow()) == 1) }));
    let text: Value<Vec<i8>> = Rc::new(RefCell::new({
        let mut __bytes = (Ptr::<i8>::from_string_literal(b"abc")).to_c_bytes();
        __bytes.push(0);
        __bytes
    }));
    let _dtor_text = DestroyGuard::new(&text);
    let moved_text: Value<(Value<Vec<i8>>, Value<i32>)> = Rc::new(RefCell::new((
        Rc::new(RefCell::new(({ (*text.borrow_mut()).take_chars() }))),
        Rc::new(RefCell::new((2))),
    )));
    let _dtor_moved_text = DestroyGuard::new(&moved_text);
    assert!(
        ({
            (Ptr::<i8>::from_string_literal(b"abc")).with_c_str(|__s| {
                (*(*moved_text.borrow()).0.borrow())
                    [..(*(*moved_text.borrow()).0.borrow()).len().saturating_sub(1)]
                    == *__s
            })
        })
    );
    object!(mut values, (CxxVector<i32>), |values| CxxVector::construct(
        (values),
        ((2_usize), (7))
    ));
    let copied: Value<(Value<CxxVector<i32>>, Value<i32>)> = Rc::new(RefCell::new((
        Rc::new(RefCell::new(((values).clone()))),
        Rc::new(RefCell::new((3))),
    )));
    let _dtor_copied = DestroyGuard::new(&copied);
    assert!(((values).size() == 2_usize));
    assert!(
        ({
            ((*(*copied.borrow()).0.borrow()).size() == 2_usize)
                && ((({ (*(*copied.borrow()).0.borrow()).element((1_usize)) }).read()) == 7)
        })
    );
    let referent: Value<i32> = Rc::new(RefCell::new(5));
    let bound: Value<(Value<LvalueRef<Const<i32>>>, Value<i8>)> = Rc::new(RefCell::new((
        Rc::new(RefCell::new((referent.as_pointer()).bind_lvalue_const())),
        Rc::new(RefCell::new(('c' as i8))),
    )));
    (*referent.borrow_mut()) = 6;
    assert!(({ (((*bound.borrow()).0.borrow().const_cast().read()) == 6) }));
    assert!(
        ({
            ({ ((*bound.borrow()).0.borrow().const_cast()).clone() } == { (referent.as_pointer()) })
        })
    );
    assert!(({ (((*(*bound.borrow()).1.borrow()) as i32) == (('c' as i8) as i32)) }));
}
pub fn test_4() {
    object!(
        source,
        (
            (
                Value<i32>,
                Value<std_unique_ptr_int__std_default_delete_int__>
            )
        ),
        |source| {
            temporary!(__tmp_3: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_4: Value<std_unique_ptr_int__std_default_delete_int__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(__tmp_3 = Rc::new(RefCell::new(0)));
                temporary!(
                    __tmp_4,
                    std_unique_ptr_int__std_default_delete_int__::constructor_3_2(
                        __tmp_4.as_pointer(),
                        Ptr::alloc(81)
                    )
                );
                pair_construct_5(
                    source.clone(),
                    RvalueRef::bind(__tmp_3.as_pointer()),
                    RvalueRef::bind(__tmp_4.as_pointer()),
                )
            })
        }
    );
    let mut original: Ptr<i32> = ({
        std_unique_ptr_int__std_default_delete_int__::get(LvalueRef::bind({
            (*source.borrow()).1.as_pointer()
        }))
    });
    object!(
        converted,
        (
            (
                Value<i64>,
                Value<std_unique_ptr_int__std_default_delete_int__>
            )
        ),
        |converted| Constructor::construct(
            (converted.clone()),
            ((source.as_pointer()).bind_rvalue(),)
        )
    );
    assert!(({ ((*(*converted.borrow()).0.borrow()) == 0_i64) }));
    assert!(
        ({
            ({
                std_unique_ptr_int__std_default_delete_int__::get(LvalueRef::bind({
                    (*converted.borrow()).1.as_pointer()
                }))
            })
        } == { (original).clone() })
    );
    assert!(
        ((({
            std_unique_ptr_int__std_default_delete_int__::operator_deref(LvalueRef::bind({
                (*converted.borrow()).1.as_pointer()
            }))
        })
        .as_pointer()
        .read())
            == 81)
    );
    assert!(
        (({
            std_unique_ptr_int__std_default_delete_int__::get(LvalueRef::bind({
                (*source.borrow()).1.as_pointer()
            }))
        })
        .is_null())
    );
}
pub fn test_6() {
    object!(
        source,
        (
            (
                Value<i32>,
                Value<std_unique_ptr_int__std_default_delete_int__>
            )
        ),
        |source| {
            temporary!(__tmp_5: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_6: Value<std_unique_ptr_int__std_default_delete_int__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(__tmp_5 = Rc::new(RefCell::new(4)));
                temporary!(
                    __tmp_6,
                    std_unique_ptr_int__std_default_delete_int__::constructor_3_2(
                        __tmp_6.as_pointer(),
                        Ptr::alloc(9)
                    )
                );
                pair_construct_5(
                    source.clone(),
                    RvalueRef::bind(__tmp_5.as_pointer()),
                    RvalueRef::bind(__tmp_6.as_pointer()),
                )
            })
        }
    );
    let mut original: Ptr<i32> = ({
        std_unique_ptr_int__std_default_delete_int__::get(LvalueRef::bind({
            (*source.borrow()).1.as_pointer()
        }))
    });
    let target: Value<(
        Value<i64>,
        Value<std_unique_ptr_int__std_default_delete_int__>,
    )> = Rc::new(RefCell::new((
        Rc::new(RefCell::new(0_i64)),
        Rc::new(RefCell::new(
            <std_unique_ptr_int__std_default_delete_int__>::default_constructed(),
        )),
    )));
    let _dtor_target = DestroyGuard::new(&target);
    AssignableFrom::assign_from(
        (target.as_pointer()).bind_lvalue(),
        (source.as_pointer()).bind_rvalue(),
    )
    .as_pointer();
    assert!(({ ((*(*target.borrow()).0.borrow()) == 4_i64) }));
    assert!(
        ({
            ({
                std_unique_ptr_int__std_default_delete_int__::get(LvalueRef::bind({
                    (*target.borrow()).1.as_pointer()
                }))
            })
        } == { (original).clone() })
    );
    assert!(
        ((({
            std_unique_ptr_int__std_default_delete_int__::operator_deref(LvalueRef::bind({
                (*target.borrow()).1.as_pointer()
            }))
        })
        .as_pointer()
        .read())
            == 9)
    );
    assert!(
        (({
            std_unique_ptr_int__std_default_delete_int__::get(LvalueRef::bind({
                (*source.borrow()).1.as_pointer()
            }))
        })
        .is_null())
    );
}
pub fn test_7() {
    let a: Value<(Value<i32>, Value<i32>)> = Rc::new(RefCell::new((
        Rc::new(RefCell::new((1))),
        Rc::new(RefCell::new((2))),
    )));
    let b: Value<(Value<i32>, Value<i32>)> = Rc::new(RefCell::new((
        Rc::new(RefCell::new((1))),
        Rc::new(RefCell::new((3))),
    )));
    let c: Value<(Value<i32>, Value<i32>)> = Rc::new(RefCell::new((
        Rc::new(RefCell::new((2))),
        Rc::new(RefCell::new((0))),
    )));
    assert!(
        (NotEqualComparable::is_not_equal(
            (a.as_pointer()).bind_lvalue_const(),
            (b.as_pointer()).bind_lvalue_const()
        ))
    );
    assert!(
        (!(NotEqualComparable::is_not_equal(
            (a.as_pointer()).bind_lvalue_const(),
            (a.as_pointer()).bind_lvalue_const()
        )))
    );
    assert!(
        (LessThanComparable::is_less(
            (a.as_pointer()).bind_lvalue_const(),
            (b.as_pointer()).bind_lvalue_const()
        ))
    );
    assert!(
        (!(LessThanComparable::is_less(
            (b.as_pointer()).bind_lvalue_const(),
            (a.as_pointer()).bind_lvalue_const()
        )))
    );
    assert!(
        (LessThanComparable::is_less(
            (b.as_pointer()).bind_lvalue_const(),
            (c.as_pointer()).bind_lvalue_const()
        ))
    );
    assert!(
        (!LessThanComparable::is_less(
            (a.as_pointer()).bind_lvalue_const(),
            (a.as_pointer()).bind_lvalue_const()
        ))
    );
    assert!(
        (!(!LessThanComparable::is_less(
            (b.as_pointer()).bind_lvalue_const(),
            (c.as_pointer()).bind_lvalue_const()
        )))
    );
    assert!(
        (LessThanComparable::is_less(
            (b.as_pointer()).bind_lvalue_const(),
            (c.as_pointer()).bind_lvalue_const()
        ))
    );
    assert!(
        (!(LessThanComparable::is_less(
            (a.as_pointer()).bind_lvalue_const(),
            (a.as_pointer()).bind_lvalue_const()
        )))
    );
    assert!(
        (!LessThanComparable::is_less(
            (c.as_pointer()).bind_lvalue_const(),
            (a.as_pointer()).bind_lvalue_const()
        ))
    );
    assert!(
        (!(!LessThanComparable::is_less(
            (a.as_pointer()).bind_lvalue_const(),
            (b.as_pointer()).bind_lvalue_const()
        )))
    );
    let mut ordered: bool = (LessThanComparable::is_less(
        (a.as_pointer()).bind_lvalue_const(),
        (b.as_pointer()).bind_lvalue_const(),
    )) && (LessThanComparable::is_less(
        (b.as_pointer()).bind_lvalue_const(),
        (c.as_pointer()).bind_lvalue_const(),
    ));
    assert!((ordered));
}
pub fn test_8() {
    let x: Value<i32> = Rc::new(RefCell::new(1));
    let y: Value<i32> = Rc::new(RefCell::new(2));
    let to_x: Value<(Value<LvalueRef<i32>>, Value<i32>)> = Rc::new(RefCell::new((
        Rc::new(RefCell::new((x.as_pointer()).bind_lvalue())),
        Rc::new(RefCell::new((0))),
    )));
    let to_y: Value<(Value<LvalueRef<i32>>, Value<i32>)> = Rc::new(RefCell::new((
        Rc::new(RefCell::new((y.as_pointer()).bind_lvalue())),
        Rc::new(RefCell::new((5))),
    )));
    CopyAssignable::copy_assign(
        (to_x.as_pointer()).bind_lvalue(),
        (to_y.as_pointer()).bind_lvalue_const(),
    )
    .as_pointer();
    assert!(({ ((*x.borrow()) == 2) }));
    assert!(({ ({ ((*to_x.borrow()).0.borrow().as_pointer()).clone() } == { (x.as_pointer()) }) }));
    assert!(({ ((*(*to_x.borrow()).1.borrow()) == 5) }));
    (*y.borrow_mut()) = 9;
    assert!(({ (((*to_x.borrow()).0.borrow().as_pointer().read()) == 2) }));
    let u: Value<i32> = Rc::new(RefCell::new(1));
    let v: Value<i32> = Rc::new(RefCell::new(2));
    let at_u: Value<(Value<Ptr<i32>>, Value<i32>)> = Rc::new(RefCell::new((
        Rc::new(RefCell::new((u.as_pointer()))),
        Rc::new(RefCell::new((0))),
    )));
    let at_v: Value<(Value<Ptr<i32>>, Value<i32>)> = Rc::new(RefCell::new((
        Rc::new(RefCell::new((v.as_pointer()))),
        Rc::new(RefCell::new((5))),
    )));
    CopyAssignable::copy_assign(
        (at_u.as_pointer()).bind_lvalue(),
        (at_v.as_pointer()).bind_lvalue_const(),
    )
    .as_pointer();
    assert!(({ ((*u.borrow()) == 1) }));
    assert!(({ ({ (*(*at_u.borrow()).0.borrow()).clone() } == { (v.as_pointer()) }) }));
}
pub fn test_9() {
    let x: Value<i32> = Rc::new(RefCell::new(1));
    let y: Value<i32> = Rc::new(RefCell::new(2));
    let to_x: Value<(Value<LvalueRef<i32>>, Value<i32>)> = Rc::new(RefCell::new((
        Rc::new(RefCell::new((x.as_pointer()).bind_lvalue())),
        Rc::new(RefCell::new((0))),
    )));
    let to_y: Value<(Value<LvalueRef<i32>>, Value<i32>)> = Rc::new(RefCell::new((
        Rc::new(RefCell::new((y.as_pointer()).bind_lvalue())),
        Rc::new(RefCell::new((5))),
    )));
    MoveAssignable::move_assign(
        (to_x.as_pointer()).bind_lvalue(),
        (to_y.as_pointer()).bind_rvalue(),
    )
    .as_pointer();
    assert!(({ ((*x.borrow()) == 2) }));
    assert!(({ ((*y.borrow()) == 2) }));
    assert!(({ ({ ((*to_x.borrow()).0.borrow().as_pointer()).clone() } == { (x.as_pointer()) }) }));
}
pub fn test_10() {
    let x: Value<i32> = Rc::new(RefCell::new(4));
    let y: Value<i32> = Rc::new(RefCell::new(4));
    let to_x: Value<(Value<LvalueRef<i32>>, Value<i32>)> = Rc::new(RefCell::new((
        Rc::new(RefCell::new((x.as_pointer()).bind_lvalue())),
        Rc::new(RefCell::new((0))),
    )));
    let to_y: Value<(Value<LvalueRef<i32>>, Value<i32>)> = Rc::new(RefCell::new((
        Rc::new(RefCell::new((y.as_pointer()).bind_lvalue())),
        Rc::new(RefCell::new((0))),
    )));
    assert!(
        (Cpp17EqualityComparable::is_equal(
            (to_x.as_pointer()).bind_lvalue_const(),
            (to_y.as_pointer()).bind_lvalue_const()
        ))
    );
    (*y.borrow_mut()) = 5;
    assert!(
        (NotEqualComparable::is_not_equal(
            (to_x.as_pointer()).bind_lvalue_const(),
            (to_y.as_pointer()).bind_lvalue_const()
        ))
    );
}
pub fn test_11() {
    let x: Value<i32> = Rc::new(RefCell::new(1));
    let to_x: Value<(Value<LvalueRef<i32>>, Value<i32>)> = Rc::new(RefCell::new((
        Rc::new(RefCell::new((x.as_pointer()).bind_lvalue())),
        Rc::new(RefCell::new((0))),
    )));
    ({ (*to_x.borrow()).get_value::<0>().as_pointer() })
        .with(|__r| __r.as_pointer())
        .write(7);
    assert!(({ ((*x.borrow()) == 7) }));
    ({ (*to_x.borrow()).get_value::<1>().as_pointer() }).write(3);
    assert!(({ ((*(*to_x.borrow()).1.borrow()) == 3) }));
}
pub fn test_12() {
    let x: Value<i32> = Rc::new(RefCell::new(1));
    let read_only: Value<(Value<LvalueRef<Const<i32>>>, Value<i32>)> = Rc::new(RefCell::new((
        Rc::new(RefCell::new((x.as_pointer()).bind_lvalue_const())),
        Rc::new(RefCell::new((0))),
    )));
    (*x.borrow_mut()) = 5;
    assert!(({ (((*read_only.borrow()).0.borrow().const_cast().read()) == 5) }));
    assert!(
        ({ ({ ((*read_only.borrow()).0.borrow().const_cast()).clone() } == { (x.as_pointer()) }) })
    );
}
pub fn test_13() {
    let x: Value<i32> = Rc::new(RefCell::new(2));
    let owned: Value<(Value<RvalueRef<i32>>, Value<i32>)> = Rc::new(RefCell::new((
        Rc::new(RefCell::new((x.as_pointer()).bind_rvalue())),
        Rc::new(RefCell::new((0))),
    )));
    (*owned.borrow()).0.borrow().as_pointer().write(7);
    assert!(({ ((*x.borrow()) == 7) }));
    assert!(
        ({ ({ ((*owned.borrow()).0.borrow().as_pointer()).clone() } == { (x.as_pointer()) }) })
    );
    let a: Value<i32> = Rc::new(RefCell::new(1));
    let b: Value<i32> = Rc::new(RefCell::new(2));
    let to_a: Value<(Value<RvalueRef<i32>>, Value<i32>)> = Rc::new(RefCell::new((
        Rc::new(RefCell::new((a.as_pointer()).bind_rvalue())),
        Rc::new(RefCell::new((0))),
    )));
    let to_b: Value<(Value<RvalueRef<i32>>, Value<i32>)> = Rc::new(RefCell::new((
        Rc::new(RefCell::new((b.as_pointer()).bind_rvalue())),
        Rc::new(RefCell::new((0))),
    )));
    MoveAssignable::move_assign(
        (to_a.as_pointer()).bind_lvalue(),
        (to_b.as_pointer()).bind_rvalue(),
    )
    .as_pointer();
    assert!(({ ((*a.borrow()) == 2) }));
    assert!(({ ({ ((*to_a.borrow()).0.borrow().as_pointer()).clone() } == { (a.as_pointer()) }) }));
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    ({ test_1() });
    ({ test_3() });
    ({ test_4() });
    ({ test_6() });
    ({ test_7() });
    ({ test_8() });
    ({ test_9() });
    ({ test_10() });
    ({ test_11() });
    ({ test_12() });
    ({ test_13() });
    return 0;
}
pub fn pair_construct_2(
    __return: Ptr<(
        Value<std_unique_ptr_int__std_default_delete_int__>,
        Value<i32>,
    )>,
    first: RvalueRef<std_unique_ptr_int__std_default_delete_int__>,
    second: RvalueRef<i32>,
) {
    let first = first.as_pointer();
    let second = second.as_pointer();
    {
        std_unique_ptr_int__std_default_delete_int__::constructor_6(
            (__return.clone()).with(|__p| __p.0.as_pointer()),
            RvalueRef::bind((first).clone()),
        );
        ((__return.clone()).with(|__p| __p.1.as_pointer())).write((second.read()));
    };
    return;
}
pub fn pair_construct_5(
    __return: Ptr<(
        Value<i32>,
        Value<std_unique_ptr_int__std_default_delete_int__>,
    )>,
    first: RvalueRef<i32>,
    second: RvalueRef<std_unique_ptr_int__std_default_delete_int__>,
) {
    let first = first.as_pointer();
    let second = second.as_pointer();
    {
        ((__return.clone()).with(|__p| __p.0.as_pointer())).write((first.read()));
        std_unique_ptr_int__std_default_delete_int__::constructor_6(
            (__return.clone()).with(|__p| __p.1.as_pointer()),
            RvalueRef::bind((second).clone()),
        );
    };
    return;
}
impl Constructor<(RvalueRef<Self>,)> for std_unique_ptr_int__std_default_delete_int__ {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        std_unique_ptr_int__std_default_delete_int__::constructor_6(
            __return.clone(),
            RvalueRef::bind((args).clone()),
        );
    }
}
impl AssignableFrom<RvalueRef<Self>> for std_unique_ptr_int__std_default_delete_int__ {
    fn assign_from(lhs: LvalueRef<Self>, rhs: RvalueRef<Self>) -> LvalueRef<Self> {
        let lhs = lhs.as_pointer();
        let rhs = rhs.as_pointer();
        LvalueRef::bind((assign!(lhs = RvalueRef(rhs))).as_pointer())
    }
}
impl Constructor<()> for std_unique_ptr_int__std_default_delete_int__ {
    fn construct(__return: Ptr<Self>, __args: ()) {
        let () = __args;
        std_unique_ptr_int__std_default_delete_int__::constructor_1_1(__return.clone());
    }
}
libcc2rs::foreign_struct!(sigval);
libcc2rs::foreign_struct!(itimerspec);
pub fn __cpp2rust_init_globals() {}
