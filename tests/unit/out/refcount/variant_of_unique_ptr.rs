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
pub struct std_default_delete_M_ {}
impl std_default_delete_M_ {
    pub fn operator_call(this: LvalueRef<Const<Self>>, mut p: Ptr<M>) {
        let this = this.const_cast();
        const _: () = assert!(true, "!is_void<T>::value");;
        const _: () = assert!((24usize > 0_usize), "sizeof(T) > 0");;
        {
            let __p = p;
            if !__p.is_null() {
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
                __p.delete();
            }
        };
    }
}
impl std___unique_ptr_data_M_ptr__std_default_delete_M___true_ {
    pub fn constructor_4_1(
        this: Ptr<Self>,
        mut p: Ptr<M>,
        _a1: LvalueRef<std___unique_ptr_data_M_ptr__std_default_delete_M___true_>,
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
pub struct std___unique_ptr_data_M_ptr__std_default_delete_M___true_ {
    #[offset(0)]
    #[byte_size(8)]
    pub pointer_: Ptr<M>,
}
impl std___unique_ptr_data_M_ptr__std_default_delete_M___true_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_2(this: Ptr<Self>, mut p: Ptr<M>) {
        field!(this, pointer_).write((p).clone());
    }
    pub fn __destroy(this: LvalueRef<Self>, mut p: Ptr<M>) {
        let this = this.as_pointer();
        let deleter: Value<std_default_delete_M_> =
            Rc::new(RefCell::new(<std_default_delete_M_>::default()));
        std_default_delete_M_::operator_call(LvalueRef::bind(deleter.as_pointer()), (p).clone());
    }
    pub fn __reset(this: LvalueRef<Self>, mut p: Ptr<M>) {
        let this = this.as_pointer();
        let mut old: Ptr<M> = this.with(|__s| __s.pointer_.clone());
        field!(this, pointer_).write((p).clone());
        if !((old).is_null()) {
            ({
                std___unique_ptr_data_M_ptr__std_default_delete_M___true_::__destroy(
                    LvalueRef::bind(this.clone()),
                    (old).clone(),
                )
            });
        }
    }
    pub fn __assign_8_struct_M_ptr_struct_std_default_delete_struct_M__1(
        this: LvalueRef<Self>,
        mut p: Ptr<M>,
        _a1: LvalueRef<std___unique_ptr_data_M_ptr__std_default_delete_M___true_>,
    ) {
        let this = this.as_pointer();
        let _a1 = _a1.as_pointer();
        ({
            std___unique_ptr_data_M_ptr__std_default_delete_M___true_::__reset(
                LvalueRef::bind(this.clone()),
                (p).clone(),
            )
        });
    }
}
impl Default for std___unique_ptr_data_M_ptr__std_default_delete_M___true_ {
    fn default() -> Self {
        {
            std___unique_ptr_data_M_ptr__std_default_delete_M___true_ {
                pointer_: Ptr::<M>::null(),
            }
        }
    }
}
impl std_unique_ptr_M__std_default_delete_M__ {
    pub fn constructor_1_1(this: Ptr<Self>) {
        field!(this, data_)
            .write(<std___unique_ptr_data_M_ptr__std_default_delete_M___true_>::default());
    }
}
impl std_unique_ptr_M__std_default_delete_M__ {
    pub fn constructor_3_2(this: Ptr<Self>, mut p: Ptr<M>) {
        std___unique_ptr_data_M_ptr__std_default_delete_M___true_::constructor_2(
            field_ptr!(this, data_),
            (p).clone(),
        );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
#[byte_size(8)]
pub struct std_unique_ptr_M__std_default_delete_M__ {
    #[offset(0)]
    #[byte_size(8)]
    data_: std___unique_ptr_data_M_ptr__std_default_delete_M___true_,
}
impl std_unique_ptr_M__std_default_delete_M__ {
    pub fn constructor_6(
        this: Ptr<Self>,
        other: RvalueRef<std_unique_ptr_M__std_default_delete_M__>,
    ) {
        let other = other.as_pointer();
        std___unique_ptr_data_M_ptr__std_default_delete_M___true_::constructor_4_1(
            field_ptr!(this, data_),
            ({
                std_unique_ptr_M__std_default_delete_M__::release(LvalueRef::bind((other).clone()))
            }),
            LvalueRef::bind(field_ptr!(other, data_)),
            TrueType,
        );
    }
    pub fn operator_arrow(this: LvalueRef<Const<Self>>) -> Ptr<M> {
        let this = this.const_cast();
        return this.with(|__s| __s.data_.pointer_.clone());
    }
    pub fn release(this: LvalueRef<Self>) -> Ptr<M> {
        let this = this.as_pointer();
        let mut p: Ptr<M> = this.with(|__s| __s.data_.pointer_.clone());
        field!(field!(this, data_), pointer_).write(Ptr::<M>::null());
        return p;
    }
}
impl Destructible for std_unique_ptr_M__std_default_delete_M__ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        if !((this.with(|__s| __s.data_.pointer_.clone())).is_null()) {
            ({
                std___unique_ptr_data_M_ptr__std_default_delete_M___true_::__destroy(
                    LvalueRef::bind(field_ptr!(this, data_)),
                    this.with(|__s| __s.data_.pointer_.clone()),
                )
            });
        }
        field!(field!(this, data_), pointer_).write(Ptr::<M>::null());
    }
}
impl MoveAssignable for std_unique_ptr_M__std_default_delete_M__ {
    fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<std_unique_ptr_M__std_default_delete_M__>,
    ) -> LvalueRef<std_unique_ptr_M__std_default_delete_M__> {
        let this = this.as_pointer();
        let other = other.as_pointer();
        ({
            std___unique_ptr_data_M_ptr__std_default_delete_M___true_::__assign_8_struct_M_ptr_struct_std_default_delete_struct_M__1 ( LvalueRef::bind(field_ptr!(this , data_) ) , ( { std_unique_ptr_M__std_default_delete_M__::release ( LvalueRef::bind((other ).clone()) , ) } ) , LvalueRef ::bind ( field_ptr!(other , data_) ) , )
        });
        return LvalueRef::bind((this).clone());
    }
}
pub fn make_unique_0(__return: Ptr<std_unique_ptr_M__std_default_delete_M__>, args: RvalueRef<M>) {
    let args = args.as_pointer();
    std_unique_ptr_M__std_default_delete_M__::constructor_3_2(__return.clone(), {
        let __p = Ptr::alloc(<M as ZeroInitialization>::zero_init());
        M::constructor_3(__p.clone(), RvalueRef::bind((args).clone()));
        __p
    });
    return;
}
libcc2rs::shared_static!(
    pub static variant_npos_1: Value<usize> = Rc::new(RefCell::new((-1_i32 as usize)));
);
impl std_variant_N__std_unique_ptr_M__std_default_delete_M___ {
    pub fn constructor_1_1(this: Ptr<Self>) {
        field!(this, __all).write(
            <std___cpp2rust_alternatives_0__N__std_unique_ptr_M__std_default_delete_M___>::default(
            ),
        );
        field!(this, index_).write(0_usize);
        ({ __cpp2rust_alternative_2(LvalueRef::bind(field_ptr!(this, __all))) })
            .as_pointer()
            .write(Ptr::alloc(<N>::default()));
    }
}
impl std_variant_N__std_unique_ptr_M__std_default_delete_M___ {
    pub fn constructor_4_2(this: Ptr<Self>, value: RvalueRef<N>) {
        let value = value.as_pointer();
        field!(this, __all).write(
            <std___cpp2rust_alternatives_0__N__std_unique_ptr_M__std_default_delete_M___>::default(
            ),
        );
        field!(this, index_).write((0_u64 as usize));
        let __rhs = Ptr::alloc((*value.upgrade().deref()));
        ({ __cpp2rust_alternative_2(LvalueRef::bind(field_ptr!(this, __all))) })
            .as_pointer()
            .write(__rhs);
    }
}
impl std_variant_N__std_unique_ptr_M__std_default_delete_M___ {
    pub fn constructor_4_3(
        this: Ptr<Self>,
        value: RvalueRef<std_unique_ptr_M__std_default_delete_M__>,
    ) {
        let value = value.as_pointer();
        field!(this, __all).write(
            <std___cpp2rust_alternatives_0__N__std_unique_ptr_M__std_default_delete_M___>::default(
            ),
        );
        field!(this, index_).write((1_u64 as usize));
        let __rhs = {
            let __p = Ptr::alloc(
                <std_unique_ptr_M__std_default_delete_M__ as ZeroInitialization>::zero_init(),
            );
            std_unique_ptr_M__std_default_delete_M__::constructor_6(
                __p.clone(),
                RvalueRef::bind((value).clone()),
            );
            __p
        };
        ({
            __cpp2rust_alternative_3(LvalueRef::bind(field_ptr!(field_ptr!(this, __all), __base)))
        })
        .as_pointer()
        .write(__rhs);
    }
}
libcc2rs::shared_static!(
    static __copies_4: Value<bool> = Rc::new(RefCell::new((true) && (false)));
);
libcc2rs::shared_static!(
    static __moves_7: Value<bool> = Rc::new(RefCell::new((true) && (true)));
);
libcc2rs::shared_static!(
    static __copy_assigns_10: Value<bool> = Rc::new(RefCell::new((false) && ((true) && (false))));
);
libcc2rs::shared_static!(
    static __move_assigns_13: Value<bool> = Rc::new(RefCell::new((true) && ((true) && (true))));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
#[byte_size(24)]
pub struct std_variant_N__std_unique_ptr_M__std_default_delete_M___ {
    #[offset(0)]
    #[byte_size(16)]
    pub __all: std___cpp2rust_alternatives_0__N__std_unique_ptr_M__std_default_delete_M___,
    #[offset(16)]
    index_: usize,
}
impl std_variant_N__std_unique_ptr_M__std_default_delete_M___ {
    pub fn constructor_3(
        this: Ptr<Self>,
        other: RvalueRef<std_variant_N__std_unique_ptr_M__std_default_delete_M___>,
    ) {
        let other = other.as_pointer();
        field!(this, __all).write(
            <std___cpp2rust_alternatives_0__N__std_unique_ptr_M__std_default_delete_M___>::default(
            ),
        );
        field!(this, index_).write(other.with(|__s| __s.index_));
        ({
            std_variant_N__std_unique_ptr_M__std_default_delete_M___::__move_22_0(
                LvalueRef::bind(this.clone()),
                LvalueRef::bind((other).clone()),
            )
        });
    }
    pub fn index(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.const_cast();
        return this.with(|__s| __s.index_);
    }
    pub fn operator_assign_12_struct_N_0_0_0(
        this: LvalueRef<Self>,
        value: RvalueRef<N>,
    ) -> LvalueRef<std_variant_N__std_unique_ptr_M__std_default_delete_M___> {
        let this = this.as_pointer();
        let value = value.as_pointer();
        if (this.with(|__s| __s.index_) == (0_u64 as usize)) {
            let __rhs = (*value.upgrade().deref());
            (({ __cpp2rust_alternative_2(LvalueRef::bind(field_ptr!(this, __all))) })
                .as_pointer()
                .read())
            .write(__rhs);
        } else {
            ({
                std_variant_N__std_unique_ptr_M__std_default_delete_M___::emplace_13_0_struct_N_0(
                    LvalueRef::bind(this.clone()),
                    RvalueRef::bind((value).clone()),
                )
            });
        }
        return LvalueRef::bind((this).clone());
    }
    pub fn emplace_13_0_struct_N_0(this: LvalueRef<Self>, args: RvalueRef<N>) -> LvalueRef<N> {
        let this = this.as_pointer();
        let args = args.as_pointer();
        ({
            std_variant_N__std_unique_ptr_M__std_default_delete_M___::__destroy_20_0(
                LvalueRef::bind(this.clone()),
            )
        });
        let __rhs = Ptr::alloc((*args.upgrade().deref()));
        ({ __cpp2rust_alternative_2(LvalueRef::bind(field_ptr!(this, __all))) })
            .as_pointer()
            .write(__rhs);
        field!(this, index_).write((0_u64 as usize));
        return LvalueRef::bind(
            (({ __cpp2rust_alternative_2(LvalueRef::bind(field_ptr!(this, __all))) })
                .as_pointer()
                .read()),
        );
    }
    fn __destroy_20_0(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            if (this.with(|__s| __s.index_) == (0_u64 as usize)) {
                field!(this, index_).write((18446744073709551615 as usize));
                (({ __cpp2rust_alternative_2(LvalueRef::bind(field_ptr!(this, __all))) })
                    .as_pointer()
                    .read())
                .delete();
                ({ __cpp2rust_alternative_2(LvalueRef::bind(field_ptr!(this, __all))) })
                    .as_pointer()
                    .write(Ptr::<N>::null());
            } else {
                ({
                    std_variant_N__std_unique_ptr_M__std_default_delete_M___::__destroy_20_1(
                        LvalueRef::bind(this.clone()),
                    )
                });
            }
        }
    }
    fn __destroy_20_1(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            if (this.with(|__s| __s.index_) == (1_u64 as usize)) {
                field!(this, index_).write((18446744073709551615 as usize));
                {
                    let __p = (({
                        __cpp2rust_alternative_3(LvalueRef::bind(field_ptr!(
                            field_ptr!(this, __all),
                            __base
                        )))
                    })
                    .as_pointer()
                    .read());
                    if !__p.is_null() {
                        Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
                        __p.delete();
                    }
                };
                ({
                    __cpp2rust_alternative_3(LvalueRef::bind(field_ptr!(
                        field_ptr!(this, __all),
                        __base
                    )))
                })
                .as_pointer()
                .write(Ptr::<std_unique_ptr_M__std_default_delete_M__>::null());
            } else {
                ({
                    std_variant_N__std_unique_ptr_M__std_default_delete_M___::__destroy_20_2(
                        LvalueRef::bind(this.clone()),
                    )
                });
            }
        }
    }
    fn __destroy_20_2(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {}
    }
    fn __move_22_0(
        this: LvalueRef<Self>,
        other: LvalueRef<std_variant_N__std_unique_ptr_M__std_default_delete_M___>,
    ) {
        let this = this.as_pointer();
        let other = other.as_pointer();
        {
            if (other.with(|__s| __s.index_) == (0_u64 as usize)) {
                let __rhs = Ptr::alloc(
                    (*(({ __cpp2rust_alternative_2(LvalueRef::bind(field_ptr!(other, __all))) })
                        .as_pointer()
                        .read())
                    .upgrade()
                    .deref()),
                );
                ({ __cpp2rust_alternative_2(LvalueRef::bind(field_ptr!(this, __all))) })
                    .as_pointer()
                    .write(__rhs);
            } else {
                ({
                    std_variant_N__std_unique_ptr_M__std_default_delete_M___::__move_22_1(
                        LvalueRef::bind(this.clone()),
                        LvalueRef::bind((other).clone()),
                    )
                });
            }
        }
    }
    fn __move_22_1(
        this: LvalueRef<Self>,
        other: LvalueRef<std_variant_N__std_unique_ptr_M__std_default_delete_M___>,
    ) {
        let this = this.as_pointer();
        let other = other.as_pointer();
        {
            if (other.with(|__s| __s.index_) == (1_u64 as usize)) {
                let __rhs = {
                    let __p = Ptr::alloc(
                        <std_unique_ptr_M__std_default_delete_M__ as ZeroInitialization>::zero_init(
                        ),
                    );
                    std_unique_ptr_M__std_default_delete_M__::constructor_6(
                        __p.clone(),
                        RvalueRef::bind(
                            (({
                                __cpp2rust_alternative_3(LvalueRef::bind(field_ptr!(
                                    field_ptr!(other, __all),
                                    __base
                                )))
                            })
                            .as_pointer()
                            .read()),
                        ),
                    );
                    __p
                };
                ({
                    __cpp2rust_alternative_3(LvalueRef::bind(field_ptr!(
                        field_ptr!(this, __all),
                        __base
                    )))
                })
                .as_pointer()
                .write(__rhs);
            } else {
                ({
                    std_variant_N__std_unique_ptr_M__std_default_delete_M___::__move_22_2(
                        LvalueRef::bind(this.clone()),
                        LvalueRef::bind((other).clone()),
                    )
                });
            }
        }
    }
    fn __move_22_2(
        this: LvalueRef<Self>,
        other: LvalueRef<std_variant_N__std_unique_ptr_M__std_default_delete_M___>,
    ) {
        let this = this.as_pointer();
        let other = other.as_pointer();
        {}
    }
    fn __assign_moved_25_0(
        this: LvalueRef<Self>,
        other: LvalueRef<std_variant_N__std_unique_ptr_M__std_default_delete_M___>,
    ) {
        let this = this.as_pointer();
        let other = other.as_pointer();
        {
            if (this.with(|__s| __s.index_) == (0_u64 as usize)) {
                let __rhs =
                    (*(({ __cpp2rust_alternative_2(LvalueRef::bind(field_ptr!(other, __all))) })
                        .as_pointer()
                        .read())
                    .upgrade()
                    .deref());
                (({ __cpp2rust_alternative_2(LvalueRef::bind(field_ptr!(this, __all))) })
                    .as_pointer()
                    .read())
                .write(__rhs);
            } else {
                ({
                    std_variant_N__std_unique_ptr_M__std_default_delete_M___::__assign_moved_25_1(
                        LvalueRef::bind(this.clone()),
                        LvalueRef::bind((other).clone()),
                    )
                });
            }
        }
    }
    fn __assign_moved_25_1(
        this: LvalueRef<Self>,
        other: LvalueRef<std_variant_N__std_unique_ptr_M__std_default_delete_M___>,
    ) {
        let this = this.as_pointer();
        let other = other.as_pointer();
        {
            if (this.with(|__s| __s.index_) == (1_u64 as usize)) {
                assign!(
                    *(({
                        __cpp2rust_alternative_3(LvalueRef::bind(field_ptr!(
                            field_ptr!(this, __all),
                            __base
                        )))
                    })
                    .as_pointer()
                    .read()) = RvalueRef(
                        *(({
                            __cpp2rust_alternative_3(LvalueRef::bind(field_ptr!(
                                field_ptr!(other, __all),
                                __base
                            )))
                        })
                        .as_pointer()
                        .read())
                    )
                );
            } else {
                ({
                    std_variant_N__std_unique_ptr_M__std_default_delete_M___::__assign_moved_25_2(
                        LvalueRef::bind(this.clone()),
                        LvalueRef::bind((other).clone()),
                    )
                });
            }
        }
    }
    fn __assign_moved_25_2(
        this: LvalueRef<Self>,
        other: LvalueRef<std_variant_N__std_unique_ptr_M__std_default_delete_M___>,
    ) {
        let this = this.as_pointer();
        let other = other.as_pointer();
        {}
    }
}
impl Destructible for std_variant_N__std_unique_ptr_M__std_default_delete_M___ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        ({
            std_variant_N__std_unique_ptr_M__std_default_delete_M___::__destroy_20_0(
                LvalueRef::bind(this.clone()),
            )
        });
    }
}
impl MoveAssignable for std_variant_N__std_unique_ptr_M__std_default_delete_M___ {
    fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<std_variant_N__std_unique_ptr_M__std_default_delete_M___>,
    ) -> LvalueRef<std_variant_N__std_unique_ptr_M__std_default_delete_M___> {
        let this = this.as_pointer();
        let other = other.as_pointer();
        if ({ this.with(|__s| __s.index_) } == { other.with(|__s| __s.index_) }) {
            ({
                std_variant_N__std_unique_ptr_M__std_default_delete_M___::__assign_moved_25_0(
                    LvalueRef::bind(this.clone()),
                    LvalueRef::bind((other).clone()),
                )
            });
        } else {
            ({
                std_variant_N__std_unique_ptr_M__std_default_delete_M___::__destroy_20_0(
                    LvalueRef::bind(this.clone()),
                )
            });
            ({
                std_variant_N__std_unique_ptr_M__std_default_delete_M___::__move_22_0(
                    LvalueRef::bind(this.clone()),
                    LvalueRef::bind((other).clone()),
                )
            });
            field!(this, index_).write(other.with(|__s| __s.index_));
        }
        return LvalueRef::bind((this).clone());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(1)]
pub struct std___cpp2rust_unusable {}
impl std___cpp2rust_unusable {}
#[derive(TypeTraits, CppRecord, Destructible, TriviallyDestructible)]
#[byte_size(16)]
pub struct std___cpp2rust_alternatives_0__N__std_unique_ptr_M__std_default_delete_M___ {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std___cpp2rust_alternatives_1__std_unique_ptr_M__std_default_delete_M___,
    #[offset(8)]
    #[byte_size(8)]
    pub value: Ptr<N>,
}
impl Upcast<std___cpp2rust_alternatives_1__std_unique_ptr_M__std_default_delete_M___>
    for std___cpp2rust_alternatives_0__N__std_unique_ptr_M__std_default_delete_M___
{
    fn upcast(
        __p: Ptr<std___cpp2rust_alternatives_0__N__std_unique_ptr_M__std_default_delete_M___>,
    ) -> Ptr<std___cpp2rust_alternatives_1__std_unique_ptr_M__std_default_delete_M___> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std___cpp2rust_alternatives_0__N__std_unique_ptr_M__std_default_delete_M___>
    for std___cpp2rust_alternatives_1__std_unique_ptr_M__std_default_delete_M___
{
    fn downcast(
        __p: Ptr<std___cpp2rust_alternatives_1__std_unique_ptr_M__std_default_delete_M___>,
    ) -> Ptr<std___cpp2rust_alternatives_0__N__std_unique_ptr_M__std_default_delete_M___> {
        (__p).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_alternatives_0__N__std_unique_ptr_M__std_default_delete_M___>(offset_of_field!(std___cpp2rust_alternatives_0__N__std_unique_ptr_M__std_default_delete_M___, __base)))
    }
}
impl Upcast<std___cpp2rust_alternatives_2_>
    for std___cpp2rust_alternatives_0__N__std_unique_ptr_M__std_default_delete_M___
{
    fn upcast(
        __p: Ptr<std___cpp2rust_alternatives_0__N__std_unique_ptr_M__std_default_delete_M___>,
    ) -> Ptr<std___cpp2rust_alternatives_2_> {
        (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base))
    }
}
impl Downcast<std___cpp2rust_alternatives_0__N__std_unique_ptr_M__std_default_delete_M___>
    for std___cpp2rust_alternatives_2_
{
    fn downcast(
        __p: Ptr<std___cpp2rust_alternatives_2_>,
    ) -> Ptr<std___cpp2rust_alternatives_0__N__std_unique_ptr_M__std_default_delete_M___> {
        (__p).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_alternatives_1__std_unique_ptr_M__std_default_delete_M___>(offset_of_field!(std___cpp2rust_alternatives_1__std_unique_ptr_M__std_default_delete_M___, __base)).derived_ptr::<std___cpp2rust_alternatives_0__N__std_unique_ptr_M__std_default_delete_M___>(offset_of_field!(std___cpp2rust_alternatives_0__N__std_unique_ptr_M__std_default_delete_M___, __base)))
    }
}
impl std___cpp2rust_alternatives_0__N__std_unique_ptr_M__std_default_delete_M___ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for std___cpp2rust_alternatives_0__N__std_unique_ptr_M__std_default_delete_M___ {
    fn default() -> Self {
        {
            std___cpp2rust_alternatives_0__N__std_unique_ptr_M__std_default_delete_M___ { __base : <std___cpp2rust_alternatives_1__std_unique_ptr_M__std_default_delete_M___ >::default() , value : Ptr::<N>::null() , }
        }
    }
}
#[derive(TypeTraits, CppRecord, Destructible, TriviallyDestructible)]
#[byte_size(8)]
pub struct std___cpp2rust_alternatives_1__std_unique_ptr_M__std_default_delete_M___ {
    #[offset(0)]
    #[byte_size(1)]
    pub __base: std___cpp2rust_alternatives_2_,
    #[offset(0)]
    #[byte_size(8)]
    pub value: Ptr<std_unique_ptr_M__std_default_delete_M__>,
}
impl Upcast<std___cpp2rust_alternatives_2_>
    for std___cpp2rust_alternatives_1__std_unique_ptr_M__std_default_delete_M___
{
    fn upcast(
        __p: Ptr<std___cpp2rust_alternatives_1__std_unique_ptr_M__std_default_delete_M___>,
    ) -> Ptr<std___cpp2rust_alternatives_2_> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std___cpp2rust_alternatives_1__std_unique_ptr_M__std_default_delete_M___>
    for std___cpp2rust_alternatives_2_
{
    fn downcast(
        __p: Ptr<std___cpp2rust_alternatives_2_>,
    ) -> Ptr<std___cpp2rust_alternatives_1__std_unique_ptr_M__std_default_delete_M___> {
        (__p).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_alternatives_1__std_unique_ptr_M__std_default_delete_M___>(offset_of_field!(std___cpp2rust_alternatives_1__std_unique_ptr_M__std_default_delete_M___, __base)))
    }
}
impl std___cpp2rust_alternatives_1__std_unique_ptr_M__std_default_delete_M___ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for std___cpp2rust_alternatives_1__std_unique_ptr_M__std_default_delete_M___ {
    fn default() -> Self {
        {
            std___cpp2rust_alternatives_1__std_unique_ptr_M__std_default_delete_M___ {
                __base: <std___cpp2rust_alternatives_2_>::default(),
                value: Ptr::<std_unique_ptr_M__std_default_delete_M__>::null(),
            }
        }
    }
}
#[derive(TypeTraits, CppRecord, Destructible, TriviallyDestructible)]
#[byte_size(1)]
pub struct std___cpp2rust_alternatives_2_ {}
impl std___cpp2rust_alternatives_2_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for std___cpp2rust_alternatives_2_ {
    fn default() -> Self {
        { std___cpp2rust_alternatives_2_ {} }
    }
}
pub fn __cpp2rust_alternative_2(
    all: LvalueRef<std___cpp2rust_alternatives_0__N__std_unique_ptr_M__std_default_delete_M___>,
) -> LvalueRef<Ptr<N>> {
    let all = all.as_pointer();
    return LvalueRef::bind(field_ptr!(all, value));
}
pub fn __cpp2rust_alternative_3(
    all: LvalueRef<std___cpp2rust_alternatives_1__std_unique_ptr_M__std_default_delete_M___>,
) -> LvalueRef<Ptr<std_unique_ptr_M__std_default_delete_M__>> {
    let all = all.as_pointer();
    return LvalueRef::bind(field_ptr!(all, value));
}
impl std_variant_N__std_unique_ptr_M__std_default_delete_M___ {}
impl std_variant_N__std_unique_ptr_M__std_default_delete_M___ {}
impl std_variant_N__std_unique_ptr_M__std_default_delete_M___ {}
pub fn get_16(
    v: LvalueRef<std_variant_N__std_unique_ptr_M__std_default_delete_M___>,
) -> LvalueRef<std_unique_ptr_M__std_default_delete_M__> {
    let v = v.as_pointer();
    if (({
        std_variant_N__std_unique_ptr_M__std_default_delete_M___::index(LvalueRef::bind(
            (v).clone(),
        ))
    }) != (1_u64 as usize))
    {
        std::process::abort();
    }
    return LvalueRef::bind(
        (({ __cpp2rust_alternative_3(LvalueRef::bind(field_ptr!(field_ptr!(v, __all), __base))) })
            .as_pointer()
            .read()),
    );
}
pub fn get_17(
    v: LvalueRef<std_variant_N__std_unique_ptr_M__std_default_delete_M___>,
) -> LvalueRef<N> {
    let v = v.as_pointer();
    if (({
        std_variant_N__std_unique_ptr_M__std_default_delete_M___::index(LvalueRef::bind(
            (v).clone(),
        ))
    }) != (0_u64 as usize))
    {
        std::process::abort();
    }
    return LvalueRef::bind(
        (({ __cpp2rust_alternative_2(LvalueRef::bind(field_ptr!(v, __all))) })
            .as_pointer()
            .read()),
    );
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(8)]
pub struct N {
    #[offset(0)]
    pub v: f64,
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
#[byte_size(24)]
pub struct M {
    #[offset(0)]
    #[byte_size(24)]
    pub l: std_variant_N__std_unique_ptr_M__std_default_delete_M___,
}
impl M {
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<M>) {
        let _a0 = _a0.as_pointer();
        std_variant_N__std_unique_ptr_M__std_default_delete_M___::constructor_3(
            field_ptr!(this, l),
            RvalueRef::bind(field_ptr!(_a0, l)),
        );
    }
    pub fn constructor_1(this: Ptr<Self>) {
        std_variant_N__std_unique_ptr_M__std_default_delete_M___::constructor_1_1(field_ptr!(
            this, l
        ));
    }
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    object!(
        e,
        (std_variant_N__std_unique_ptr_M__std_default_delete_M___),
        |e| {
            temporary!(__tmp_2: Value<N > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_1: Value<M > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_0: Value<std_unique_ptr_M__std_default_delete_M__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            std_variant_N__std_unique_ptr_M__std_default_delete_M___::constructor_4_3(
                e.clone(),
                RvalueRef::bind(temporary!(
                    __tmp_0,
                    ({
                        temporary!(__tmp_1, {
                            std_variant_N__std_unique_ptr_M__std_default_delete_M___::constructor_4_2(field_ptr!(__tmp_1.as_pointer(), l), RvalueRef::bind(temporary!(__tmp_2 = Rc::new(RefCell::new(N { v : 2_f64 , } ))) )) ;
                        });
                        make_unique_0(__tmp_0.as_pointer(), RvalueRef::bind(__tmp_1.as_pointer()))
                    })
                )),
            )
        }
    );
    object!(
        f,
        std_variant_N__std_unique_ptr_M__std_default_delete_M___::constructor_3(RvalueRef::bind(
            e.as_pointer()
        ))
    );
    {
        temporary!(__tmp_3: Value<N > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(__tmp_3 = Rc::new(RefCell::new(N { v: 3_f64 })));
            std_variant_N__std_unique_ptr_M__std_default_delete_M___ :: operator_assign_12_struct_N_0_0_0 ( LvalueRef::bind(e .as_pointer() ) , RvalueRef ::bind ( __tmp_3.as_pointer() ) , )
        })
    };
    {
        match (
            {
                let mut __tmp_5 = {
                    ({
                        get_17(LvalueRef::bind(field_ptr!(
                            ({
                                std_unique_ptr_M__std_default_delete_M__::operator_arrow(
                                    LvalueRef::bind(
                                        ({ get_16(LvalueRef::bind(f.as_pointer())) }).as_pointer(),
                                    ),
                                )
                            }),
                            l
                        )))
                    })
                    .as_pointer()
                    .with(|__s| __s.v)
                };
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_5)));
                libcc2rs::cout()
            },
            {
                ({ get_17(LvalueRef::bind(e.as_pointer())) })
                    .as_pointer()
                    .with(|__s| __s.v)
            },
        ) {
            (__tmp_4, mut __tmp_6) => {
                __tmp_4.with_mut(|__v: &mut Stream| __v.put((__tmp_6)));
            }
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(('\n' as i8)));
        }
    };
    0
}
libcc2rs::foreign_struct!(sigval);
libcc2rs::foreign_struct!(itimerspec);
pub fn __cpp2rust_init_globals() {
    let _ = variant_npos_1.with(|_| ());
    let _ = __copies_4.with(|_| ());
    let _ = __moves_7.with(|_| ());
    let _ = __copy_assigns_10.with(|_| ());
    let _ = __move_assigns_13.with(|_| ());
}
