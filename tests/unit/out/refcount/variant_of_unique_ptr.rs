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
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_in_place_index_t_0_ {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_in_place_index_t_1_ {}
thread_local!(
    pub static in_place_index_0: Value<std_in_place_index_t_0_> =
        Rc::new(RefCell::new(<std_in_place_index_t_0_>::default()));
);
thread_local!(
    pub static in_place_index_1: Value<std_in_place_index_t_1_> =
        Rc::new(RefCell::new(<std_in_place_index_t_1_>::default()));
);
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
        const _: () = assert!(16usize > 0_usize, "sizeof(T) > 0");;
        {
            let __p = (p).clone();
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
        let mut old: Ptr<M> = field!(this, pointer_).cloned();
        field!(this, pointer_).write((p).clone());
        if !((old).is_null()) {
            {
                std___unique_ptr_data_M_ptr__std_default_delete_M___true_::__destroy(
                    LvalueRef::bind(this.clone()),
                    (old).clone(),
                )
            };
        }
    }
    pub fn __assign_8_struct_M_ptr_struct_std_default_delete_struct_M__1(
        this: LvalueRef<Self>,
        mut p: Ptr<M>,
        _a1: LvalueRef<std___unique_ptr_data_M_ptr__std_default_delete_M___true_>,
    ) {
        let this = this.as_pointer();
        let _a1 = _a1.as_pointer();
        {
            std___unique_ptr_data_M_ptr__std_default_delete_M___true_::__reset(
                LvalueRef::bind(this.clone()),
                (p).clone(),
            )
        };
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
    pub fn construct_1(this: Ptr<Self>) {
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
            { std_unique_ptr_M__std_default_delete_M__::release(LvalueRef::bind((other).clone())) },
            LvalueRef::bind(field_ptr!(other, data_)),
            TrueType,
        );
    }
    pub fn operator_arrow(this: LvalueRef<Const<Self>>) -> Ptr<M> {
        let this = this.const_cast();
        return field!(field!(this, data_), pointer_).cloned();
    }
    pub fn release(this: LvalueRef<Self>) -> Ptr<M> {
        let this = this.as_pointer();
        let mut p: Ptr<M> = field!(field!(this, data_), pointer_).cloned();
        field!(field!(this, data_), pointer_).write(Ptr::<M>::null());
        return p;
    }
}
impl Destructible for std_unique_ptr_M__std_default_delete_M__ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        if !((field!(field!(this, data_), pointer_).cloned()).is_null()) {
            {
                std___unique_ptr_data_M_ptr__std_default_delete_M___true_::__destroy(
                    LvalueRef::bind(field_ptr!(this, data_)),
                    field!(field!(this, data_), pointer_).cloned(),
                )
            };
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
        {
            std___unique_ptr_data_M_ptr__std_default_delete_M___true_::__assign_8_struct_M_ptr_struct_std_default_delete_struct_M__1 ( LvalueRef::bind(field_ptr!(this , data_) ) ,   { std_unique_ptr_M__std_default_delete_M__::release ( LvalueRef::bind((other ).clone()) , ) }   , LvalueRef ::bind ( field_ptr!(other , data_) ) , )
        };
        return LvalueRef::bind((this).clone());
    }
}
pub fn make_unique_2(__return: Ptr<std_unique_ptr_M__std_default_delete_M__>, args: RvalueRef<M>) {
    let args = args.as_pointer();
    std_unique_ptr_M__std_default_delete_M__::constructor_3_2(__return.clone(), {
        let __p = Ptr::alloc(<M as ZeroInitialization>::zero_init());
        M::constructor_3(__p.clone(), RvalueRef::bind((args).clone()));
        __p
    });
    return;
}
pub fn __cpp2rust_construct_3(object: LvalueRef<N>, args: RvalueRef<N>) {
    let object = object.as_pointer();
    let args = args.as_pointer();
    {
        let __p = (((object).clone()).to_any()).reinterpret_cast::<N>();
        (__p.clone()).write(*args.upgrade().deref());
        __p
    };
}
pub fn __cpp2rust_construct_4(
    object: LvalueRef<std_unique_ptr_M__std_default_delete_M__>,
    args: RvalueRef<std_unique_ptr_M__std_default_delete_M__>,
) {
    let object = object.as_pointer();
    let args = args.as_pointer();
    {
        let __p = (((object).clone()).to_any())
            .reinterpret_cast::<std_unique_ptr_M__std_default_delete_M__>();
        std_unique_ptr_M__std_default_delete_M__::constructor_6(
            __p.clone(),
            RvalueRef::bind((args).clone()),
        );
        __p
    };
}
thread_local!(
    pub static variant_npos_5: Value<usize> = Rc::new(RefCell::new(-1_i32 as usize));
);
impl std_variant_N__std_unique_ptr_M__std_default_delete_M___ {
    pub fn construct_1(this: Ptr<Self>) {
        std___cpp2rust_variant_storage_false__N__std_unique_ptr_M__std_default_delete_M___::constructor_2_1(field_ptr!(this, __base), in_place_index_0 .with(|rc| *rc.borrow()) ) ;
    }
}
impl std_variant_N__std_unique_ptr_M__std_default_delete_M___ {
    pub fn constructor_4_2(this: Ptr<Self>, value: RvalueRef<N>) {
        let value = value.as_pointer();
        std___cpp2rust_variant_storage_false__N__std_unique_ptr_M__std_default_delete_M___::constructor_2_2(field_ptr!(this, __base), in_place_index_0 .with(|rc| *rc.borrow()) , RvalueRef::bind((value ).clone() )) ;
    }
}
impl std_variant_N__std_unique_ptr_M__std_default_delete_M___ {
    pub fn constructor_4_3(
        this: Ptr<Self>,
        value: RvalueRef<std_unique_ptr_M__std_default_delete_M__>,
    ) {
        let value = value.as_pointer();
        std___cpp2rust_variant_storage_false__N__std_unique_ptr_M__std_default_delete_M___::constructor_2_3(field_ptr!(this, __base), in_place_index_1 .with(|rc| *rc.borrow()) , RvalueRef::bind((value ).clone() )) ;
    }
}
thread_local!(
    static __trivial_6: Value<bool> = Rc::new(RefCell::new((true) && (false)));
);
thread_local!(
    static __copies_9: Value<bool> = Rc::new(RefCell::new((true) && (false)));
);
thread_local!(
    static __moves_12: Value<bool> = Rc::new(RefCell::new((true) && (true)));
);
thread_local!(
    static __copy_assigns_15: Value<bool> = Rc::new(RefCell::new((false) && ((true) && (false))));
);
thread_local!(
    static __move_assigns_18: Value<bool> = Rc::new(RefCell::new((true) && ((true) && (true))));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible)]
#[byte_size(16)]
pub struct std_variant_N__std_unique_ptr_M__std_default_delete_M___ {
    #[offset(0)]
    #[byte_size(16)]
    pub __base: std___cpp2rust_variant_storage_false__N__std_unique_ptr_M__std_default_delete_M___,
}
impl std_variant_N__std_unique_ptr_M__std_default_delete_M___ {
    pub fn constructor_3(
        this: Ptr<Self>,
        other: RvalueRef<std_variant_N__std_unique_ptr_M__std_default_delete_M___>,
    ) {
        let other = other.as_pointer();
        std___cpp2rust_variant_storage_false__N__std_unique_ptr_M__std_default_delete_M___::constructor_1(field_ptr!(this, __base)) ;
        {
            std_variant_N__std_unique_ptr_M__std_default_delete_M___::__move_21_0(
                LvalueRef::bind(this.clone()),
                LvalueRef::bind((other).clone()),
            )
        };
    }
    pub fn valueless_by_exception(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return (field!(field!(this, __base), __index).read() as i32)
            == (((18446744073709551615 as usize) as u8) as i32);
    }
    pub fn index(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.const_cast();
        return if {
            std_variant_N__std_unique_ptr_M__std_default_delete_M___::valueless_by_exception(
                LvalueRef::bind(this.clone()),
            )
        } {
            18446744073709551615 as usize
        } else {
            field!(field!(this, __base), __index).read() as usize
        };
    }
    pub fn operator_assign_11_struct_N_0_0_0(
        this: LvalueRef<Self>,
        value: RvalueRef<N>,
    ) -> LvalueRef<std_variant_N__std_unique_ptr_M__std_default_delete_M___> {
        let this = this.as_pointer();
        let value = value.as_pointer();
        if (field!(field!(this, __base), __index).read() as u64) == 0_u64 {
            let __rhs = *value.upgrade().deref();
            ({
                __cpp2rust_alternative_21(LvalueRef::bind(field_ptr!(
                    field_ptr!(this, __base),
                    __all
                )))
            })
            .as_pointer()
            .write(__rhs);
        } else {
            {
                std_variant_N__std_unique_ptr_M__std_default_delete_M___::emplace_12_0_struct_N_0(
                    LvalueRef::bind(this.clone()),
                    RvalueRef::bind((value).clone()),
                )
            };
        }
        return LvalueRef::bind((this).clone());
    }
    pub fn emplace_12_0_struct_N_0(this: LvalueRef<Self>, args: RvalueRef<N>) -> LvalueRef<N> {
        let this = this.as_pointer();
        let args = args.as_pointer();
        {
            {
                std___cpp2rust_variant_storage_false__N__std_unique_ptr_M__std_default_delete_M___::__reset ( LvalueRef::bind(field_ptr!(this , __base) ) , )
            };
            {
                std_variant_N__std_unique_ptr_M__std_default_delete_M___::__construct_19_0_struct_N(
                    LvalueRef::bind(this.clone()),
                    RvalueRef::bind((args).clone()),
                )
            };
        }
        return LvalueRef::bind(
            ({
                __cpp2rust_alternative_21(LvalueRef::bind(field_ptr!(
                    field_ptr!(this, __base),
                    __all
                )))
            })
            .as_pointer(),
        );
    }
    fn __construct_19_0_struct_N(this: LvalueRef<Self>, args: RvalueRef<N>) {
        let this = this.as_pointer();
        let args = args.as_pointer();
        {
            __cpp2rust_construct_3(
                LvalueRef::bind(
                    ({
                        __cpp2rust_alternative_21(LvalueRef::bind(field_ptr!(
                            field_ptr!(this, __base),
                            __all
                        )))
                    })
                    .as_pointer(),
                ),
                RvalueRef::bind((args).clone()),
            )
        };
        field!(field!(this, __base), __index).write(0_u64 as u8);
    }
    fn __construct_19_1_class_std_unique_ptr_struct_M_(
        this: LvalueRef<Self>,
        args: RvalueRef<std_unique_ptr_M__std_default_delete_M__>,
    ) {
        let this = this.as_pointer();
        let args = args.as_pointer();
        {
            __cpp2rust_construct_4(
                LvalueRef::bind(
                    ({
                        __cpp2rust_alternative_22(LvalueRef::bind(field_ptr!(
                            field_ptr!(this, __base),
                            __all
                        )))
                    })
                    .as_pointer(),
                ),
                RvalueRef::bind((args).clone()),
            )
        };
        field!(field!(this, __base), __index).write(1_u64 as u8);
    }
    fn __move_21_0(
        this: LvalueRef<Self>,
        other: LvalueRef<std_variant_N__std_unique_ptr_M__std_default_delete_M___>,
    ) {
        let this = this.as_pointer();
        let other = other.as_pointer();
        {
            if ({ (*other.upgrade().deref()).__base.__index } as u64) == 0_u64 {
                {
                    std_variant_N__std_unique_ptr_M__std_default_delete_M___::__construct_19_0_struct_N ( LvalueRef::bind(this.clone()) , RvalueRef ::bind ( (  { __cpp2rust_alternative_21 ( LvalueRef ::bind ( field_ptr!(field_ptr!(other , __base) , __all) ) , ) }   ).as_pointer() ) , )
                };
            } else {
                {
                    std_variant_N__std_unique_ptr_M__std_default_delete_M___::__move_21_1(
                        LvalueRef::bind(this.clone()),
                        LvalueRef::bind((other).clone()),
                    )
                };
            }
        }
    }
    fn __move_21_1(
        this: LvalueRef<Self>,
        other: LvalueRef<std_variant_N__std_unique_ptr_M__std_default_delete_M___>,
    ) {
        let this = this.as_pointer();
        let other = other.as_pointer();
        {
            if ({ (*other.upgrade().deref()).__base.__index } as u64) == 1_u64 {
                {
                    std_variant_N__std_unique_ptr_M__std_default_delete_M___::__construct_19_1_class_std_unique_ptr_struct_M_ ( LvalueRef::bind(this.clone()) , RvalueRef ::bind ( (  { __cpp2rust_alternative_22 ( LvalueRef ::bind ( field_ptr!(field_ptr!(other , __base) , __all) ) , ) }   ).as_pointer() ) , )
                };
            } else {
                {
                    std_variant_N__std_unique_ptr_M__std_default_delete_M___::__move_21_2(
                        LvalueRef::bind(this.clone()),
                        LvalueRef::bind((other).clone()),
                    )
                };
            }
        }
    }
    fn __move_21_2(
        this: LvalueRef<Self>,
        other: LvalueRef<std_variant_N__std_unique_ptr_M__std_default_delete_M___>,
    ) {
        let this = this.as_pointer();
        let other = other.as_pointer();
        {}
    }
    fn __assign_moved_24_0(
        this: LvalueRef<Self>,
        other: LvalueRef<std_variant_N__std_unique_ptr_M__std_default_delete_M___>,
    ) {
        let this = this.as_pointer();
        let other = other.as_pointer();
        {
            if (field!(field!(this, __base), __index).read() as u64) == 0_u64 {
                let __rhs = *({
                    __cpp2rust_alternative_21(LvalueRef::bind(field_ptr!(
                        field_ptr!(other, __base),
                        __all
                    )))
                })
                .as_pointer()
                .upgrade()
                .deref();
                ({
                    __cpp2rust_alternative_21(LvalueRef::bind(field_ptr!(
                        field_ptr!(this, __base),
                        __all
                    )))
                })
                .as_pointer()
                .write(__rhs);
            } else {
                {
                    std_variant_N__std_unique_ptr_M__std_default_delete_M___::__assign_moved_24_1(
                        LvalueRef::bind(this.clone()),
                        LvalueRef::bind((other).clone()),
                    )
                };
            }
        }
    }
    fn __assign_moved_24_1(
        this: LvalueRef<Self>,
        other: LvalueRef<std_variant_N__std_unique_ptr_M__std_default_delete_M___>,
    ) {
        let this = this.as_pointer();
        let other = other.as_pointer();
        {
            if (field!(field!(this, __base), __index).read() as u64) == 1_u64 {
                {
                    let _other: Ptr<std_unique_ptr_M__std_default_delete_M__> = ({
                        __cpp2rust_alternative_22(LvalueRef::bind(field_ptr!(
                            field_ptr!(other, __base),
                            __all
                        )))
                    })
                    .as_pointer();
                    assign!(
                        *({
                            __cpp2rust_alternative_22(LvalueRef::bind(field_ptr!(
                                field_ptr!(this, __base),
                                __all
                            )))
                        })
                        .as_pointer() = RvalueRef(*_other)
                    )
                };
            } else {
                {
                    std_variant_N__std_unique_ptr_M__std_default_delete_M___::__assign_moved_24_2(
                        LvalueRef::bind(this.clone()),
                        LvalueRef::bind((other).clone()),
                    )
                };
            }
        }
    }
    fn __assign_moved_24_2(
        this: LvalueRef<Self>,
        other: LvalueRef<std_variant_N__std_unique_ptr_M__std_default_delete_M___>,
    ) {
        let this = this.as_pointer();
        let other = other.as_pointer();
        {}
    }
}
impl MoveAssignable for std_variant_N__std_unique_ptr_M__std_default_delete_M___ {
    fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<std_variant_N__std_unique_ptr_M__std_default_delete_M___>,
    ) -> LvalueRef<std_variant_N__std_unique_ptr_M__std_default_delete_M___> {
        let this = this.as_pointer();
        let other = other.as_pointer();
        if { field!(field!(this, __base), __index).read() as i32 } == {
            ({ (*other.upgrade().deref()).__base.__index } as i32)
        } {
            {
                std_variant_N__std_unique_ptr_M__std_default_delete_M___::__assign_moved_24_0(
                    LvalueRef::bind(this.clone()),
                    LvalueRef::bind((other).clone()),
                )
            };
        } else {
            {
                std___cpp2rust_variant_storage_false__N__std_unique_ptr_M__std_default_delete_M___::__reset ( LvalueRef::bind(field_ptr!(this , __base) ) , )
            };
            {
                std_variant_N__std_unique_ptr_M__std_default_delete_M___::__move_21_0(
                    LvalueRef::bind(this.clone()),
                    LvalueRef::bind((other).clone()),
                )
            };
        }
        return LvalueRef::bind((this).clone());
    }
}
thread_local!(
    pub static __cpp2rust_moves_into_variant_23: Value<bool> = Rc::new(RefCell::new(false));
);
thread_local!(
    pub static __cpp2rust_is_made_first_25: Value<bool> = Rc::new(RefCell::new(
        (false)
            || ((((true) && (8usize <= 256_usize)) || (false))
                && (true)
                && (((true) && (true)) && ((true) && (true)))),
    ));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(1)]
pub struct std___cpp2rust_unusable {}
impl std___cpp2rust_unusable {}
thread_local!(
    pub static __cpp2rust_is_trivial_alternative_8: Value<bool> = Rc::new(RefCell::new(
        (false) && (false) && (false) && (false) && (false),
    ));
);
thread_local!(
    pub static __cpp2rust_is_trivial_alternative_7: Value<bool> =
        Rc::new(RefCell::new((true) && (true) && (true) && (true) && (true)));
);
impl std___cpp2rust_union_false__N__std_unique_ptr_M__std_default_delete_M___ {
    pub fn construct_1(this: Ptr<Self>, mut _a0: std_in_place_index_t_0_, args: RvalueRef<N>) {
        let args = args.as_pointer();
        this.write({ let __u: Value<std___cpp2rust_union_false__N__std_unique_ptr_M__std_default_delete_M___> = Rc::new(RefCell::new(<std___cpp2rust_union_false__N__std_unique_ptr_M__std_default_delete_M___ as ZeroInitialization>::zero_init())); std___cpp2rust_union_false__N__std_unique_ptr_M__std_default_delete_M___::first(__u.as_pointer()).write(  *args.upgrade().deref()  ); Rc::try_unwrap(__u).ok().unwrap().into_inner() } );
    }
}
impl std___cpp2rust_union_false__N__std_unique_ptr_M__std_default_delete_M___ {
    pub fn construct_2(this: Ptr<Self>, mut _a0: std_in_place_index_t_0_) {
        this.write({ let __u: Value<std___cpp2rust_union_false__N__std_unique_ptr_M__std_default_delete_M___> = Rc::new(RefCell::new(<std___cpp2rust_union_false__N__std_unique_ptr_M__std_default_delete_M___ as ZeroInitialization>::zero_init())); std___cpp2rust_union_false__N__std_unique_ptr_M__std_default_delete_M___::first(__u.as_pointer()).write( <N >::default() ); Rc::try_unwrap(__u).ok().unwrap().into_inner() } );
    }
}
impl std___cpp2rust_union_false__N__std_unique_ptr_M__std_default_delete_M___ {
    pub fn construct_3(
        this: Ptr<Self>,
        mut _a0: std_in_place_index_t_1_,
        args: RvalueRef<std_unique_ptr_M__std_default_delete_M__>,
    ) {
        let args = args.as_pointer();
        this.write(<std___cpp2rust_union_false__N__std_unique_ptr_M__std_default_delete_M___ as ZeroInitialization>::zero_init());
        std___cpp2rust_union_false__std_unique_ptr_M__std_default_delete_M___::construct_1(
            std___cpp2rust_union_false__N__std_unique_ptr_M__std_default_delete_M___::rest(
                this.clone(),
            ),
            in_place_index_0.with(|rc| *rc.borrow()),
            RvalueRef::bind((args).clone()),
        );
    }
}
#[derive(TypeTraits, CppRecord)]
#[byte_size(8)]
pub struct std___cpp2rust_union_false__N__std_unique_ptr_M__std_default_delete_M___ {
    #[offset(0)]
    #[byte_size(8)]
    #[array_len(8)]
    __bytes: Box<[u8]>,
    #[object]
    #[offset(0)]
    #[byte_size(8)]
    pub rest: std___cpp2rust_union_false__std_unique_ptr_M__std_default_delete_M___,
}
impl std___cpp2rust_union_false__N__std_unique_ptr_M__std_default_delete_M___ {
    pub fn none(this: Ptr<Self>) -> Ptr<i8> {
        this.reinterpret_cast()
    }
    pub fn first(this: Ptr<Self>) -> Ptr<N> {
        this.reinterpret_cast()
    }
    pub fn rest(
        this: Ptr<Self>,
    ) -> Ptr<std___cpp2rust_union_false__std_unique_ptr_M__std_default_delete_M___> {
        field_ptr!(this, rest)
    }
}
impl std___cpp2rust_union_false__N__std_unique_ptr_M__std_default_delete_M___ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write({ let __u: Value<std___cpp2rust_union_false__N__std_unique_ptr_M__std_default_delete_M___> = Rc::new(RefCell::new(<std___cpp2rust_union_false__N__std_unique_ptr_M__std_default_delete_M___ as ZeroInitialization>::zero_init())); std___cpp2rust_union_false__N__std_unique_ptr_M__std_default_delete_M___::none(__u.as_pointer()).write( 0_i8 ); Rc::try_unwrap(__u).ok().unwrap().into_inner() } );
    }
}
impl Destructible for std___cpp2rust_union_false__N__std_unique_ptr_M__std_default_delete_M___ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
    }
}
impl std___cpp2rust_union_false__std_unique_ptr_M__std_default_delete_M___ {
    pub fn construct_1(
        this: Ptr<Self>,
        mut _a0: std_in_place_index_t_0_,
        args: RvalueRef<std_unique_ptr_M__std_default_delete_M__>,
    ) {
        let args = args.as_pointer();
        this.write(<std___cpp2rust_union_false__std_unique_ptr_M__std_default_delete_M___ as ZeroInitialization>::zero_init());
        std_unique_ptr_M__std_default_delete_M__::constructor_6(
            std___cpp2rust_union_false__std_unique_ptr_M__std_default_delete_M___::first(
                this.clone(),
            ),
            RvalueRef::bind((args).clone()),
        );
    }
}
#[derive(TypeTraits, CppRecord)]
#[byte_size(8)]
pub struct std___cpp2rust_union_false__std_unique_ptr_M__std_default_delete_M___ {
    #[offset(0)]
    #[byte_size(8)]
    #[array_len(8)]
    __bytes: Box<[u8]>,
    #[object]
    #[offset(0)]
    #[byte_size(8)]
    pub first: std_unique_ptr_M__std_default_delete_M__,
}
impl std___cpp2rust_union_false__std_unique_ptr_M__std_default_delete_M___ {
    pub fn none(this: Ptr<Self>) -> Ptr<i8> {
        this.reinterpret_cast()
    }
    pub fn first(this: Ptr<Self>) -> Ptr<std_unique_ptr_M__std_default_delete_M__> {
        field_ptr!(this, first)
    }
    pub fn rest(this: Ptr<Self>) -> Ptr<std___cpp2rust_union_false_> {
        this.reinterpret_cast()
    }
}
impl std___cpp2rust_union_false__std_unique_ptr_M__std_default_delete_M___ {}
impl Destructible for std___cpp2rust_union_false__std_unique_ptr_M__std_default_delete_M___ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(VaArg, FnPtrArg, Trivial, Record, Clone, ZeroInitialization)]
#[byte_size(1)]
pub struct std___cpp2rust_union_false_ {
    #[offset(0)]
    #[byte_size(1)]
    #[array_len(1)]
    __bytes: Box<[u8]>,
}
impl std___cpp2rust_union_false_ {}
pub fn __cpp2rust_alternative_22(
    all: LvalueRef<std___cpp2rust_union_false__N__std_unique_ptr_M__std_default_delete_M___>,
) -> LvalueRef<std_unique_ptr_M__std_default_delete_M__> {
    let all = all.as_pointer();
    {
        return LvalueRef ::bind ( (  { __cpp2rust_alternative_39 ( LvalueRef ::bind ( (std___cpp2rust_union_false__N__std_unique_ptr_M__std_default_delete_M___::rest(all .clone()) ).clone() ) , ) }   ).as_pointer() ) ;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_alternative_39(
    all: LvalueRef<std___cpp2rust_union_false__std_unique_ptr_M__std_default_delete_M___>,
) -> LvalueRef<std_unique_ptr_M__std_default_delete_M__> {
    let all = all.as_pointer();
    {
        return LvalueRef::bind(
            (std___cpp2rust_union_false__std_unique_ptr_M__std_default_delete_M___::first(
                all.clone(),
            ))
            .clone(),
        );
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_alternative_21(
    all: LvalueRef<std___cpp2rust_union_false__N__std_unique_ptr_M__std_default_delete_M___>,
) -> LvalueRef<N> {
    let all = all.as_pointer();
    {
        return LvalueRef::bind(
            (std___cpp2rust_union_false__N__std_unique_ptr_M__std_default_delete_M___::first(
                all.clone(),
            ))
            .clone(),
        );
    }
    panic!("ub: non-void function does not return a value")
}
impl std___cpp2rust_variant_storage_false__N__std_unique_ptr_M__std_default_delete_M___ {
    pub fn constructor_2_2(
        this: Ptr<Self>,
        mut index: std_in_place_index_t_0_,
        args: RvalueRef<N>,
    ) {
        let args = args.as_pointer();
        std___cpp2rust_union_false__N__std_unique_ptr_M__std_default_delete_M___::construct_1(
            field_ptr!(this, __all),
            index,
            RvalueRef::bind((args).clone()),
        );
        field!(this, __index).write(0_u64 as u8);
    }
}
impl std___cpp2rust_variant_storage_false__N__std_unique_ptr_M__std_default_delete_M___ {
    pub fn constructor_2_3(
        this: Ptr<Self>,
        mut index: std_in_place_index_t_1_,
        args: RvalueRef<std_unique_ptr_M__std_default_delete_M__>,
    ) {
        let args = args.as_pointer();
        std___cpp2rust_union_false__N__std_unique_ptr_M__std_default_delete_M___::construct_3(
            field_ptr!(this, __all),
            index,
            RvalueRef::bind((args).clone()),
        );
        field!(this, __index).write(1_u64 as u8);
    }
}
impl std___cpp2rust_variant_storage_false__N__std_unique_ptr_M__std_default_delete_M___ {
    pub fn constructor_2_1(this: Ptr<Self>, mut index: std_in_place_index_t_0_) {
        std___cpp2rust_union_false__N__std_unique_ptr_M__std_default_delete_M___::construct_2(
            field_ptr!(this, __all),
            index,
        );
        field!(this, __index).write(0_u64 as u8);
    }
}
#[derive(TypeTraits, CppRecord)]
#[byte_size(16)]
pub struct std___cpp2rust_variant_storage_false__N__std_unique_ptr_M__std_default_delete_M___ {
    #[offset(0)]
    #[byte_size(8)]
    pub __all: std___cpp2rust_union_false__N__std_unique_ptr_M__std_default_delete_M___,
    #[offset(8)]
    pub __index: u8,
}
impl std___cpp2rust_variant_storage_false__N__std_unique_ptr_M__std_default_delete_M___ {
    pub fn constructor_1(this: Ptr<Self>) {
        std___cpp2rust_union_false__N__std_unique_ptr_M__std_default_delete_M___::constructor_1(
            field_ptr!(this, __all),
        );
        field!(this, __index).write((18446744073709551615 as usize) as u8);
    }
    pub fn __reset(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            std___cpp2rust_variant_storage_false__N__std_unique_ptr_M__std_default_delete_M___::__destroy_7_0 ( LvalueRef::bind(this.clone()) , )
        };
    }
    pub fn __destroy_7_0(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            if (field!(this, __index).read() as u64) == 0_u64 {
                field!(this, __index).write((18446744073709551615 as usize) as u8);
                _ = ({ __cpp2rust_alternative_21(LvalueRef::bind(field_ptr!(this, __all))) })
                    .as_pointer();
            } else {
                {
                    std___cpp2rust_variant_storage_false__N__std_unique_ptr_M__std_default_delete_M___::__destroy_7_1 ( LvalueRef::bind(this.clone()) , )
                };
            }
        }
    }
    pub fn __destroy_7_1(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            if (field!(this, __index).read() as u64) == 1_u64 {
                field!(this, __index).write((18446744073709551615 as usize) as u8);
                {
                    <std_unique_ptr_M__std_default_delete_M__ as Destructible>::destroy(
                        LvalueRef::bind(
                            ({
                                __cpp2rust_alternative_22(LvalueRef::bind(field_ptr!(this, __all)))
                            })
                            .as_pointer(),
                        ),
                    )
                };
            } else {
                {
                    std___cpp2rust_variant_storage_false__N__std_unique_ptr_M__std_default_delete_M___::__destroy_7_2 ( LvalueRef::bind(this.clone()) , )
                };
            }
        }
    }
    pub fn __destroy_7_2(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {}
    }
}
impl Destructible
    for std___cpp2rust_variant_storage_false__N__std_unique_ptr_M__std_default_delete_M___
{
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            std___cpp2rust_variant_storage_false__N__std_unique_ptr_M__std_default_delete_M___::__reset ( LvalueRef::bind(this.clone()) , )
        };
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __all)));
    }
}
impl std_variant_N__std_unique_ptr_M__std_default_delete_M___ {}
impl std_variant_N__std_unique_ptr_M__std_default_delete_M___ {}
impl std_variant_N__std_unique_ptr_M__std_default_delete_M___ {}
pub fn get_40(
    v: LvalueRef<std_variant_N__std_unique_ptr_M__std_default_delete_M___>,
) -> LvalueRef<std_unique_ptr_M__std_default_delete_M__> {
    let v = v.as_pointer();
    if ({
        std_variant_N__std_unique_ptr_M__std_default_delete_M___::index(LvalueRef::bind(
            (v).clone(),
        ))
    }) != (1_u64 as usize)
    {
        std::process::abort();
    }
    return LvalueRef::bind(
        ({ __cpp2rust_alternative_22(LvalueRef::bind(field_ptr!(field_ptr!(v, __base), __all))) })
            .as_pointer(),
    );
}
pub fn get_41(
    v: LvalueRef<std_variant_N__std_unique_ptr_M__std_default_delete_M___>,
) -> LvalueRef<N> {
    let v = v.as_pointer();
    if ({
        std_variant_N__std_unique_ptr_M__std_default_delete_M___::index(LvalueRef::bind(
            (v).clone(),
        ))
    }) != (0_u64 as usize)
    {
        std::process::abort();
    }
    return LvalueRef::bind(
        ({ __cpp2rust_alternative_21(LvalueRef::bind(field_ptr!(field_ptr!(v, __base), __all))) })
            .as_pointer(),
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
#[byte_size(16)]
pub struct M {
    #[offset(0)]
    #[byte_size(16)]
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
        std_variant_N__std_unique_ptr_M__std_default_delete_M___::construct_1(field_ptr!(this, l));
    }
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    object!(
        e,
        std_variant_N__std_unique_ptr_M__std_default_delete_M___,
        |e| {
            temporary!(__tmp_2: Value<N > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_1: Value<M > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_0: Value<std_unique_ptr_M__std_default_delete_M__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            std_variant_N__std_unique_ptr_M__std_default_delete_M___::constructor_4_3(
                e.clone(),
                RvalueRef::bind(temporary!(__tmp_0, {
                    temporary!(__tmp_1, {
                        std_variant_N__std_unique_ptr_M__std_default_delete_M___::constructor_4_2(
                            field_ptr!(__tmp_1.as_pointer(), l),
                            RvalueRef::bind(temporary!(
                                __tmp_2 = Rc::new(RefCell::new(N { v: 2_f64 }))
                            )),
                        );
                    });
                    make_unique_2(__tmp_0.as_pointer(), RvalueRef::bind(__tmp_1.as_pointer()))
                })),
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
        {
            temporary!(__tmp_3 = Rc::new(RefCell::new(N { v: 3_f64 })));
            std_variant_N__std_unique_ptr_M__std_default_delete_M___ :: operator_assign_11_struct_N_0_0_0 ( LvalueRef::bind(e .as_pointer() ) , RvalueRef ::bind ( __tmp_3.as_pointer() ) , )
        }
    };
    {
        match (
            {
                let mut __tmp_5 = {
                    field!(
                        ({
                            get_41(LvalueRef::bind(field_ptr!(
                                {
                                    std_unique_ptr_M__std_default_delete_M__::operator_arrow(
                                        LvalueRef::bind(
                                            ({ get_40(LvalueRef::bind(f.as_pointer())) })
                                                .as_pointer(),
                                        ),
                                    )
                                },
                                l
                            )))
                        })
                        .as_pointer(),
                        v
                    )
                    .read()
                };
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_5));
                libcc2rs::cout()
            },
            {
                field!(
                    ({ get_41(LvalueRef::bind(e.as_pointer()),) }).as_pointer(),
                    v
                )
                .read()
            },
        ) {
            (__tmp_4, mut __tmp_6) => {
                __tmp_4.with_mut(|__v: &mut Stream| __v.put(__tmp_6));
            }
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put('\n' as i8));
        }
    };
    0
}
pub fn __cpp2rust_init_globals() {
    let _ = in_place_index_0.with(|_| ());
    let _ = in_place_index_1.with(|_| ());
    let _ = variant_npos_5.with(|_| ());
    let _ = __trivial_6.with(|_| ());
    let _ = __copies_9.with(|_| ());
    let _ = __moves_12.with(|_| ());
    let _ = __copy_assigns_15.with(|_| ());
    let _ = __move_assigns_18.with(|_| ());
    let _ = __cpp2rust_moves_into_variant_23.with(|_| ());
    let _ = __cpp2rust_is_made_first_25.with(|_| ());
    let _ = __cpp2rust_is_trivial_alternative_8.with(|_| ());
    let _ = __cpp2rust_is_trivial_alternative_7.with(|_| ());
}
