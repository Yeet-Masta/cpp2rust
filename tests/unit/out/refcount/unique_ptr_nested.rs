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
pub struct std_default_delete_Inner_ {}
impl std_default_delete_Inner_ {
    pub fn operator_call(this: LvalueRef<Const<Self>>, mut p: Ptr<Inner>) {
        let this = this.const_cast();
        const _: () = assert!(true, "!is_void<T>::value");;
        const _: () = assert!((8usize > 0_usize), "sizeof(T) > 0");;
        p.delete();
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_default_delete_Outer_ {}
impl std_default_delete_Outer_ {
    pub fn operator_call(this: LvalueRef<Const<Self>>, mut p: Ptr<Outer>) {
        let this = this.const_cast();
        const _: () = assert!(true, "!is_void<T>::value");;
        const _: () = assert!((8usize > 0_usize), "sizeof(T) > 0");;
        {
            let __p = p;
            if !__p.is_null() {
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
                __p.delete();
            }
        };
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
impl std___unique_ptr_data_Inner_ptr__std_default_delete_Inner___true_ {
    pub fn constructor_4_1(
        this: Ptr<Self>,
        mut p: Ptr<Inner>,
        _a1: LvalueRef<std___unique_ptr_data_Inner_ptr__std_default_delete_Inner___true_>,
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
pub struct std___unique_ptr_data_Inner_ptr__std_default_delete_Inner___true_ {
    #[offset(0)]
    #[byte_size(8)]
    pub pointer_: Ptr<Inner>,
}
impl std___unique_ptr_data_Inner_ptr__std_default_delete_Inner___true_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_2(this: Ptr<Self>, mut p: Ptr<Inner>) {
        field!(this, pointer_).write((p).clone());
    }
    pub fn __destroy(this: LvalueRef<Self>, mut p: Ptr<Inner>) {
        let this = this.as_pointer();
        let deleter: Value<std_default_delete_Inner_> =
            Rc::new(RefCell::new(<std_default_delete_Inner_>::default()));
        std_default_delete_Inner_::operator_call(
            LvalueRef::bind(deleter.as_pointer()),
            (p).clone(),
        );
    }
    pub fn __reset(this: LvalueRef<Self>, mut p: Ptr<Inner>) {
        let this = this.as_pointer();
        let mut old: Ptr<Inner> = this.with(|__s| __s.pointer_.clone());
        field!(this, pointer_).write((p).clone());
        if !((old).is_null()) {
            ({
                std___unique_ptr_data_Inner_ptr__std_default_delete_Inner___true_::__destroy(
                    LvalueRef::bind(this.clone()),
                    (old).clone(),
                )
            });
        }
    }
    pub fn __assign_8_struct_Inner_ptr_struct_std_default_delete_struct_Inner__1(
        this: LvalueRef<Self>,
        mut p: Ptr<Inner>,
        _a1: LvalueRef<std___unique_ptr_data_Inner_ptr__std_default_delete_Inner___true_>,
    ) {
        let this = this.as_pointer();
        let _a1 = _a1.as_pointer();
        ({
            std___unique_ptr_data_Inner_ptr__std_default_delete_Inner___true_::__reset(
                LvalueRef::bind(this.clone()),
                (p).clone(),
            )
        });
    }
}
impl Default for std___unique_ptr_data_Inner_ptr__std_default_delete_Inner___true_ {
    fn default() -> Self {
        {
            std___unique_ptr_data_Inner_ptr__std_default_delete_Inner___true_ {
                pointer_: Ptr::<Inner>::null(),
            }
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___unique_ptr_data_Outer_ptr__std_default_delete_Outer___true_ {
    #[offset(0)]
    #[byte_size(8)]
    pub pointer_: Ptr<Outer>,
}
impl std___unique_ptr_data_Outer_ptr__std_default_delete_Outer___true_ {
    pub fn constructor_2(this: Ptr<Self>, mut p: Ptr<Outer>) {
        field!(this, pointer_).write((p).clone());
    }
    pub fn __destroy(this: LvalueRef<Self>, mut p: Ptr<Outer>) {
        let this = this.as_pointer();
        let deleter: Value<std_default_delete_Outer_> =
            Rc::new(RefCell::new(<std_default_delete_Outer_>::default()));
        std_default_delete_Outer_::operator_call(
            LvalueRef::bind(deleter.as_pointer()),
            (p).clone(),
        );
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
    pub fn constructor_2(this: Ptr<Self>, mut p: Ptr<i32>) {
        field!(this, pointer_).write((p).clone());
    }
    pub fn __destroy(this: LvalueRef<Self>, mut p: Ptr<i32>) {
        let this = this.as_pointer();
        let deleter: Value<std_default_delete_int_> =
            Rc::new(RefCell::new(<std_default_delete_int_>::default()));
        std_default_delete_int_::operator_call(LvalueRef::bind(deleter.as_pointer()), (p).clone());
    }
}
impl std_unique_ptr_Inner__std_default_delete_Inner__ {
    pub fn constructor_1_1(this: Ptr<Self>) {
        field!(this, data_)
            .write(<std___unique_ptr_data_Inner_ptr__std_default_delete_Inner___true_>::default());
    }
}
impl std_unique_ptr_Inner__std_default_delete_Inner__ {
    pub fn constructor_3_2(this: Ptr<Self>, mut p: Ptr<Inner>) {
        std___unique_ptr_data_Inner_ptr__std_default_delete_Inner___true_::constructor_2(
            field_ptr!(this, data_),
            (p).clone(),
        );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
#[byte_size(8)]
pub struct std_unique_ptr_Inner__std_default_delete_Inner__ {
    #[offset(0)]
    #[byte_size(8)]
    data_: std___unique_ptr_data_Inner_ptr__std_default_delete_Inner___true_,
}
impl std_unique_ptr_Inner__std_default_delete_Inner__ {
    pub fn constructor_6(
        this: Ptr<Self>,
        other: RvalueRef<std_unique_ptr_Inner__std_default_delete_Inner__>,
    ) {
        let other = other.as_pointer();
        std___unique_ptr_data_Inner_ptr__std_default_delete_Inner___true_::constructor_4_1(
            field_ptr!(this, data_),
            ({
                std_unique_ptr_Inner__std_default_delete_Inner__::release(LvalueRef::bind(
                    (other).clone(),
                ))
            }),
            LvalueRef::bind(field_ptr!(other, data_)),
            TrueType,
        );
    }
    pub fn operator_arrow(this: LvalueRef<Const<Self>>) -> Ptr<Inner> {
        let this = this.const_cast();
        return this.with(|__s| __s.data_.pointer_.clone());
    }
    pub fn release(this: LvalueRef<Self>) -> Ptr<Inner> {
        let this = this.as_pointer();
        let mut p: Ptr<Inner> = this.with(|__s| __s.data_.pointer_.clone());
        field!(field!(this, data_), pointer_).write(Ptr::<Inner>::null());
        return p;
    }
}
impl Destructible for std_unique_ptr_Inner__std_default_delete_Inner__ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        if !((this.with(|__s| __s.data_.pointer_.clone())).is_null()) {
            ({
                std___unique_ptr_data_Inner_ptr__std_default_delete_Inner___true_::__destroy(
                    LvalueRef::bind(field_ptr!(this, data_)),
                    this.with(|__s| __s.data_.pointer_.clone()),
                )
            });
        }
        field!(field!(this, data_), pointer_).write(Ptr::<Inner>::null());
    }
}
impl MoveAssignable for std_unique_ptr_Inner__std_default_delete_Inner__ {
    fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<std_unique_ptr_Inner__std_default_delete_Inner__>,
    ) -> LvalueRef<std_unique_ptr_Inner__std_default_delete_Inner__> {
        let this = this.as_pointer();
        let other = other.as_pointer();
        ({
            std___unique_ptr_data_Inner_ptr__std_default_delete_Inner___true_::__assign_8_struct_Inner_ptr_struct_std_default_delete_struct_Inner__1 ( LvalueRef::bind(field_ptr!(this , data_) ) , ( { std_unique_ptr_Inner__std_default_delete_Inner__::release ( LvalueRef::bind((other ).clone()) , ) } ) , LvalueRef ::bind ( field_ptr!(other , data_) ) , )
        });
        return LvalueRef::bind((this).clone());
    }
}
impl std_unique_ptr_Outer__std_default_delete_Outer__ {
    pub fn constructor_3_1(this: Ptr<Self>, mut p: Ptr<Outer>) {
        std___unique_ptr_data_Outer_ptr__std_default_delete_Outer___true_::constructor_2(
            field_ptr!(this, data_),
            (p).clone(),
        );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
#[byte_size(8)]
pub struct std_unique_ptr_Outer__std_default_delete_Outer__ {
    #[offset(0)]
    #[byte_size(8)]
    data_: std___unique_ptr_data_Outer_ptr__std_default_delete_Outer___true_,
}
impl std_unique_ptr_Outer__std_default_delete_Outer__ {
    pub fn operator_arrow(this: LvalueRef<Const<Self>>) -> Ptr<Outer> {
        let this = this.const_cast();
        return this.with(|__s| __s.data_.pointer_.clone());
    }
}
impl Destructible for std_unique_ptr_Outer__std_default_delete_Outer__ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        if !((this.with(|__s| __s.data_.pointer_.clone())).is_null()) {
            ({
                std___unique_ptr_data_Outer_ptr__std_default_delete_Outer___true_::__destroy(
                    LvalueRef::bind(field_ptr!(this, data_)),
                    this.with(|__s| __s.data_.pointer_.clone()),
                )
            });
        }
        field!(field!(this, data_), pointer_).write(Ptr::<Outer>::null());
    }
}
impl std_unique_ptr_int__std_default_delete_int__ {
    pub fn constructor_3_1(this: Ptr<Self>, mut p: Ptr<i32>) {
        std___unique_ptr_data_int_ptr__std_default_delete_int___true_::constructor_2(
            field_ptr!(this, data_),
            (p).clone(),
        );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
#[byte_size(8)]
pub struct std_unique_ptr_int__std_default_delete_int__ {
    #[offset(0)]
    #[byte_size(8)]
    data_: std___unique_ptr_data_int_ptr__std_default_delete_int___true_,
}
impl std_unique_ptr_int__std_default_delete_int__ {
    pub fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<i32> {
        let this = this.const_cast();
        return LvalueRef::bind(this.with(|__s| __s.data_.pointer_.clone()));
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
pub fn make_unique_0(
    __return: Ptr<std_unique_ptr_Inner__std_default_delete_Inner__>,
    args: RvalueRef<Inner>,
) {
    let args = args.as_pointer();
    std_unique_ptr_Inner__std_default_delete_Inner__::constructor_3_2(__return.clone(), {
        Ptr::alloc((*args.upgrade().deref()))
    });
    return;
}
pub fn make_unique_1(
    __return: Ptr<std_unique_ptr_Outer__std_default_delete_Outer__>,
    args: RvalueRef<Outer>,
) {
    let args = args.as_pointer();
    std_unique_ptr_Outer__std_default_delete_Outer__::constructor_3_1(__return.clone(), {
        let __p = Ptr::alloc(<Outer as ZeroInitialization>::zero_init());
        Outer::constructor_3(__p.clone(), RvalueRef::bind((args).clone()));
        __p
    });
    return;
}
pub fn make_unique_2(
    __return: Ptr<std_unique_ptr_int__std_default_delete_int__>,
    args: RvalueRef<i32>,
) {
    let args = args.as_pointer();
    std_unique_ptr_int__std_default_delete_int__::constructor_3_1(
        __return.clone(),
        Ptr::alloc((args.read())),
    );
    return;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(8)]
pub struct Inner {
    #[offset(0)]
    pub x: i32,
    #[offset(4)]
    pub y: i32,
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
#[byte_size(8)]
pub struct Outer {
    #[offset(0)]
    #[byte_size(8)]
    pub inner: std_unique_ptr_Inner__std_default_delete_Inner__,
}
impl Outer {
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<Outer>) {
        let _a0 = _a0.as_pointer();
        std_unique_ptr_Inner__std_default_delete_Inner__::constructor_6(
            field_ptr!(this, inner),
            RvalueRef::bind(field_ptr!(_a0, inner)),
        );
    }
    pub fn constructor_1(this: Ptr<Self>) {
        std_unique_ptr_Inner__std_default_delete_Inner__::constructor_1_1(field_ptr!(this, inner));
    }
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    object!(o, (std_unique_ptr_Outer__std_default_delete_Outer__), |o| {
        temporary!(__tmp_1: Value<Inner > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_0: Value<Outer > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(__tmp_0, {
                ({
                    temporary!(__tmp_1 = Rc::new(RefCell::new(Inner { x: 10, y: 20 })));
                    make_unique_0(
                        field_ptr!(__tmp_0.as_pointer(), inner),
                        RvalueRef::bind(__tmp_1.as_pointer()),
                    )
                });
            });
            make_unique_1(o.clone(), RvalueRef::bind(__tmp_0.as_pointer()))
        })
    });
    {
        field!(
            ({
                std_unique_ptr_Inner__std_default_delete_Inner__::operator_arrow(LvalueRef::bind(
                    field_ptr!(
                        ({
                            std_unique_ptr_Outer__std_default_delete_Outer__::operator_arrow(
                                LvalueRef::bind(o.as_pointer()),
                            )
                        }),
                        inner
                    ),
                ))
            }),
            x
        )
        .with_mut(|__v| *__v = *__v + 5)
    };
    let mut sum: i32 = (({
        std_unique_ptr_Inner__std_default_delete_Inner__::operator_arrow(LvalueRef::bind(
            field_ptr!(
                ({
                    std_unique_ptr_Outer__std_default_delete_Outer__::operator_arrow(
                        LvalueRef::bind(o.as_pointer()),
                    )
                }),
                inner
            ),
        ))
    })
    .with(|__s| __s.x)
        + ({
            std_unique_ptr_Inner__std_default_delete_Inner__::operator_arrow(LvalueRef::bind(
                field_ptr!(
                    ({
                        std_unique_ptr_Outer__std_default_delete_Outer__::operator_arrow(
                            LvalueRef::bind(o.as_pointer()),
                        )
                    }),
                    inner
                ),
            ))
        })
        .with(|__s| __s.y));
    object!(a, (std_unique_ptr_int__std_default_delete_int__), |a| {
        temporary!(__tmp_2: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(__tmp_2 = Rc::new(RefCell::new(100)));
            make_unique_2(a.clone(), RvalueRef::bind(__tmp_2.as_pointer()))
        })
    });
    object!(b, (std_unique_ptr_int__std_default_delete_int__), |b| {
        temporary!(__tmp_3: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(__tmp_3 = Rc::new(RefCell::new(0)));
            make_unique_2(b.clone(), RvalueRef::bind(__tmp_3.as_pointer()))
        })
    });
    let __rhs = (({
        std_unique_ptr_int__std_default_delete_int__::operator_deref(LvalueRef::bind(
            a.as_pointer(),
        ))
    })
    .as_pointer()
    .read());
    ({
        std_unique_ptr_int__std_default_delete_int__::operator_deref(LvalueRef::bind(
            b.as_pointer(),
        ))
    })
    .as_pointer()
    .write(__rhs);
    assert!(
        ((sum
            + (({
                std_unique_ptr_int__std_default_delete_int__::operator_deref(LvalueRef::bind(
                    b.as_pointer(),
                ))
            })
            .as_pointer()
            .read()))
            == 135)
    );
    return 0;
}
libcc2rs::foreign_struct!(sigval);
libcc2rs::foreign_struct!(itimerspec);
impl MoveAssignable for std_unique_ptr_Outer__std_default_delete_Outer__ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_unique_ptr_Outer__std_default_delete_Outer__::move_assign is never defined"
        )
    }
}
impl MoveAssignable for std_unique_ptr_int__std_default_delete_int__ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_unique_ptr_int__std_default_delete_int__::move_assign is never defined")
    }
}
pub fn __cpp2rust_init_globals() {}
