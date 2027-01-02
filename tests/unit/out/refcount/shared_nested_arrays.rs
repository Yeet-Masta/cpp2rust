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
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_type_info {
    #[offset(0)]
    #[byte_size(8)]
    name_: Ptr<i8>,
}
impl std_type_info {
    pub fn constructor_1(this: Ptr<Self>, mut name: Ptr<i8>) {
        field!(this, name_).write((name).clone());
    }
    pub fn name(this: LvalueRef<Const<Self>>) -> Ptr<i8> {
        let this = this.const_cast();
        return field!(this, name_).cloned();
    }
    pub fn before(this: LvalueRef<Const<Self>>, other: LvalueRef<Const<std_type_info>>) -> bool {
        let this = this.const_cast();
        let other = other.const_cast();
        return ({
            std_type_info::__compare(
                LvalueRef::bind(this.clone()),
                LvalueRef::bind((other).clone()),
            )
        }) < 0;
    }
    pub fn hash_code(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.const_cast();
        let mut hash: usize = 14695981039346656037_u64 as usize;
        {
            let mut c: Ptr<i8> = field!(this, name_).cloned();
            'loop_: while ((c.read()) as i32) != 0 {
                'for_body: {
                    hash = (({ hash } ^ { ((c.read()) as u8) as usize }) as u64)
                        .wrapping_mul(1099511628211_u64 as u64) as usize;
                }
                c.prefix_inc();
            }
        }
        return hash;
    }
    pub fn operator_eq(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<std_type_info>>,
    ) -> bool {
        let this = this.const_cast();
        let other = other.const_cast();
        return ({
            std_type_info::__compare(
                LvalueRef::bind(this.clone()),
                LvalueRef::bind((other).clone()),
            )
        }) == 0;
    }
    fn __compare(this: LvalueRef<Const<Self>>, other: LvalueRef<Const<std_type_info>>) -> i32 {
        let this = this.const_cast();
        let other = other.const_cast();
        let mut a: Ptr<i8> = field!(this, name_).cloned();
        let mut b: Ptr<i8> = field!(other, name_).cloned();
        'loop_: while (((a.read()) as i32) != 0) && ({ (a.read()) as i32 } == { (b.read()) as i32 })
        {
            a.prefix_inc();
            b.prefix_inc();
        }
        return { ((a.read()) as u8) as i32 } - { ((b.read()) as u8) as i32 };
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_default_delete_intarrarrarr3arr_ {}
impl std_default_delete_intarrarrarr3arr_ {
    pub fn operator_call_3_intarr3arr(this: LvalueRef<Const<Self>>, mut p: Ptr<Box<[i32]>>) {
        let this = this.const_cast();
        const _: () = assert!(::std::mem::size_of::<[i32; 3]>() > 0_usize, "sizeof(T) > 0");;
        p.delete();
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___unique_ptr_data_int__ptr_arr3arr__std_default_delete_intarrarrarr3arr___true_ {
    #[offset(0)]
    #[byte_size(8)]
    pub pointer_: Ptr<Box<[i32]>>,
}
impl std___unique_ptr_data_int__ptr_arr3arr__std_default_delete_intarrarrarr3arr___true_ {
    pub fn constructor_2(this: Ptr<Self>, mut p: Ptr<Box<[i32]>>) {
        field!(this, pointer_).write((p).clone());
    }
    pub fn __destroy(this: LvalueRef<Self>, mut p: Ptr<Box<[i32]>>) {
        let this = this.as_pointer();
        let deleter: Value<std_default_delete_intarrarrarr3arr_> = Rc::new(RefCell::new(
            <std_default_delete_intarrarrarr3arr_>::default(),
        ));
        std_default_delete_intarrarrarr3arr_::operator_call_3_intarr3arr(
            LvalueRef::bind(deleter.as_pointer()),
            (p).clone(),
        );
    }
}
impl std_unique_ptr_intarrarrarr3arr__std_default_delete_intarrarrarr3arr__ {
    pub fn constructor_3_1(this: Ptr<Self>, mut p: Ptr<Box<[i32]>>) {
        std___unique_ptr_data_int__ptr_arr3arr__std_default_delete_intarrarrarr3arr___true_::constructor_2(field_ptr!(this, data_), (p ).clone() ) ;
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_three_way_comparable]
#[derive(CppRecord)]
#[byte_size(8)]
pub struct std_unique_ptr_intarrarrarr3arr__std_default_delete_intarrarrarr3arr__ {
    #[offset(0)]
    #[byte_size(8)]
    data_: std___unique_ptr_data_int__ptr_arr3arr__std_default_delete_intarrarrarr3arr___true_,
}
impl std_unique_ptr_intarrarrarr3arr__std_default_delete_intarrarrarr3arr__ {
    pub fn operator_index(this: LvalueRef<Const<Self>>, mut i: usize) -> Ptr<i32> {
        let this = this.const_cast();
        return field!(field!(this, data_), pointer_)
            .cloned()
            .offset((i) as isize)
            .decay();
    }
}
impl Destructible for std_unique_ptr_intarrarrarr3arr__std_default_delete_intarrarrarr3arr__ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        if !((field!(field!(this, data_), pointer_).cloned()).is_null()) {
            {
                std___unique_ptr_data_int__ptr_arr3arr__std_default_delete_intarrarrarr3arr___true_::__destroy ( LvalueRef::bind(field_ptr!(this , data_) ) , field!(field!(this , data_), pointer_).cloned() , )
            };
        }
        field!(field!(this, data_), pointer_).write(Ptr::<Box<[i32]>>::null());
    }
}
pub fn make_unique_0(
    __return: Ptr<std_unique_ptr_intarrarrarr3arr__std_default_delete_intarrarrarr3arr__>,
    mut size: usize,
) {
    std_unique_ptr_intarrarrarr3arr__std_default_delete_intarrarrarr3arr__::constructor_3_1(
        __return.clone(),
        Ptr::alloc_array(
            (0..size)
                .map(|_| (0..3).map(|_| 0_i32).collect::<Box<[i32]>>())
                .collect::<Box<[Box<[i32]>]>>(),
        ),
    );
    return;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(CppRecord)]
#[byte_size(16)]
pub struct std_shared_ptr_intarr3arrarr4arr_ {
    #[offset(0)]
    #[byte_size(8)]
    pointer_: Ptr<Box<[i32]>>,
    #[offset(8)]
    #[byte_size(8)]
    block_: Ptr<std___control_block>,
}
impl std_shared_ptr_intarr3arrarr4arr_ {
    pub fn constructor_10(
        this: Ptr<Self>,
        other: LvalueRef<Const<std_shared_ptr_intarr3arrarr4arr_>>,
    ) {
        let other = other.const_cast();
        field!(this, pointer_).write(field!(other, pointer_).cloned());
        field!(this, block_).write(field!(other, block_).cloned());
        {
            std___control_block::acquire(field!(this, block_).cloned())
        };
    }
    pub fn use_count(this: LvalueRef<Const<Self>>) -> i64 {
        let this = this.const_cast();
        return if (field!(this, block_).cloned()).is_null() {
            0_i64
        } else {
            ::libcc2rs::atomic_load(field_ptr!(field!(this, block_).cloned(), uses))
        };
    }
    pub fn constructor_17(
        this: Ptr<Self>,
        _a0: TrueType,
        mut p: Ptr<Box<[i32]>>,
        mut block: Ptr<std___control_block>,
    ) {
        let _a0: Value<TrueType> = Rc::new(RefCell::new(_a0));
        field!(this, pointer_).write((p).clone());
        field!(this, block_).write((block).clone());
        {
            std_shared_ptr_intarr3arrarr4arr_::__share_this_44_intarr4arr(
                LvalueRef::bind(this.clone()),
                (p).clone(),
            )
        };
    }
    pub fn operator_index_32_intarr4arr(this: LvalueRef<Const<Self>>, mut i: isize) -> Ptr<i32> {
        let this = this.const_cast();
        return field!(this, pointer_).cloned().offset((i) as isize).decay();
    }
    fn __share_43_intarr4arr_struct_std_integral_constant__Bool__true_(
        this: LvalueRef<Self>,
        mut _a0: Ptr<Box<[i32]>>,
        _a1: TrueType,
        mut _a2: i64,
    ) {
        let this = this.as_pointer();
        let _a1: Value<TrueType> = Rc::new(RefCell::new(_a1));
    }
    fn __share_this_44_intarr4arr(this: LvalueRef<Self>, mut p: Ptr<Box<[i32]>>) {
        let this = this.as_pointer();
        {
            std_shared_ptr_intarr3arrarr4arr_::__share_43_intarr4arr_struct_std_integral_constant__Bool__true_ ( LvalueRef::bind(this.clone()) , (p ).clone() , TrueType , 0_i64 , )
        };
    }
}
impl Destructible for std_shared_ptr_intarr3arrarr4arr_ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            std___control_block::release(field!(this, block_).cloned())
        };
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(CppRecord)]
#[byte_size(16)]
pub struct std_shared_ptr_intarrarrarr5arr_ {
    #[offset(0)]
    #[byte_size(8)]
    pointer_: Ptr<Box<[i32]>>,
    #[offset(8)]
    #[byte_size(8)]
    block_: Ptr<std___control_block>,
}
impl std_shared_ptr_intarrarrarr5arr_ {
    pub fn constructor_17(
        this: Ptr<Self>,
        _a0: TrueType,
        mut p: Ptr<Box<[i32]>>,
        mut block: Ptr<std___control_block>,
    ) {
        let _a0: Value<TrueType> = Rc::new(RefCell::new(_a0));
        field!(this, pointer_).write((p).clone());
        field!(this, block_).write((block).clone());
        {
            std_shared_ptr_intarrarrarr5arr_::__share_this_44_intarr5arr(
                LvalueRef::bind(this.clone()),
                (p).clone(),
            )
        };
    }
    pub fn operator_index_32_intarr5arr(this: LvalueRef<Const<Self>>, mut i: isize) -> Ptr<i32> {
        let this = this.const_cast();
        return field!(this, pointer_).cloned().offset((i) as isize).decay();
    }
    fn __share_43_intarr5arr_struct_std_integral_constant__Bool__true_(
        this: LvalueRef<Self>,
        mut _a0: Ptr<Box<[i32]>>,
        _a1: TrueType,
        mut _a2: i64,
    ) {
        let this = this.as_pointer();
        let _a1: Value<TrueType> = Rc::new(RefCell::new(_a1));
    }
    fn __share_this_44_intarr5arr(this: LvalueRef<Self>, mut p: Ptr<Box<[i32]>>) {
        let this = this.as_pointer();
        {
            std_shared_ptr_intarrarrarr5arr_::__share_43_intarr5arr_struct_std_integral_constant__Bool__true_ ( LvalueRef::bind(this.clone()) , (p ).clone() , TrueType , 0_i64 , )
        };
    }
}
impl Destructible for std_shared_ptr_intarrarrarr5arr_ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            std___control_block::release(field!(this, block_).cloned())
        };
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(CppRecord)]
#[byte_size(16)]
pub struct std_shared_ptr_intarrarrarr2arr_ {
    #[offset(0)]
    #[byte_size(8)]
    pointer_: Ptr<Box<[i32]>>,
    #[offset(8)]
    #[byte_size(8)]
    block_: Ptr<std___control_block>,
}
impl std_shared_ptr_intarrarrarr2arr_ {
    pub fn constructor_17(
        this: Ptr<Self>,
        _a0: TrueType,
        mut p: Ptr<Box<[i32]>>,
        mut block: Ptr<std___control_block>,
    ) {
        let _a0: Value<TrueType> = Rc::new(RefCell::new(_a0));
        field!(this, pointer_).write((p).clone());
        field!(this, block_).write((block).clone());
        {
            std_shared_ptr_intarrarrarr2arr_::__share_this_44_intarr2arr(
                LvalueRef::bind(this.clone()),
                (p).clone(),
            )
        };
    }
    pub fn operator_index_32_intarr2arr(this: LvalueRef<Const<Self>>, mut i: isize) -> Ptr<i32> {
        let this = this.const_cast();
        return field!(this, pointer_).cloned().offset((i) as isize).decay();
    }
    fn __share_43_intarr2arr_struct_std_integral_constant__Bool__true_(
        this: LvalueRef<Self>,
        mut _a0: Ptr<Box<[i32]>>,
        _a1: TrueType,
        mut _a2: i64,
    ) {
        let this = this.as_pointer();
        let _a1: Value<TrueType> = Rc::new(RefCell::new(_a1));
    }
    fn __share_this_44_intarr2arr(this: LvalueRef<Self>, mut p: Ptr<Box<[i32]>>) {
        let this = this.as_pointer();
        {
            std_shared_ptr_intarrarrarr2arr_::__share_43_intarr2arr_struct_std_integral_constant__Bool__true_ ( LvalueRef::bind(this.clone()) , (p ).clone() , TrueType , 0_i64 , )
        };
    }
}
impl Destructible for std_shared_ptr_intarrarrarr2arr_ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            std___control_block::release(field!(this, block_).cloned())
        };
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(CppRecord)]
#[byte_size(16)]
pub struct std_shared_ptr_intarr2arrarr2arr_ {
    #[offset(0)]
    #[byte_size(8)]
    pointer_: Ptr<Box<[i32]>>,
    #[offset(8)]
    #[byte_size(8)]
    block_: Ptr<std___control_block>,
}
impl std_shared_ptr_intarr2arrarr2arr_ {
    pub fn constructor_17(
        this: Ptr<Self>,
        _a0: TrueType,
        mut p: Ptr<Box<[i32]>>,
        mut block: Ptr<std___control_block>,
    ) {
        let _a0: Value<TrueType> = Rc::new(RefCell::new(_a0));
        field!(this, pointer_).write((p).clone());
        field!(this, block_).write((block).clone());
        {
            std_shared_ptr_intarr2arrarr2arr_::__share_this_44_intarr2arr(
                LvalueRef::bind(this.clone()),
                (p).clone(),
            )
        };
    }
    pub fn operator_index_32_intarr2arr(this: LvalueRef<Const<Self>>, mut i: isize) -> Ptr<i32> {
        let this = this.const_cast();
        return field!(this, pointer_).cloned().offset((i) as isize).decay();
    }
    fn __share_43_intarr2arr_struct_std_integral_constant__Bool__true_(
        this: LvalueRef<Self>,
        mut _a0: Ptr<Box<[i32]>>,
        _a1: TrueType,
        mut _a2: i64,
    ) {
        let this = this.as_pointer();
        let _a1: Value<TrueType> = Rc::new(RefCell::new(_a1));
    }
    fn __share_this_44_intarr2arr(this: LvalueRef<Self>, mut p: Ptr<Box<[i32]>>) {
        let this = this.as_pointer();
        {
            std_shared_ptr_intarr2arrarr2arr_::__share_43_intarr2arr_struct_std_integral_constant__Bool__true_ ( LvalueRef::bind(this.clone()) , (p ).clone() , TrueType , 0_i64 , )
        };
    }
}
impl Destructible for std_shared_ptr_intarr2arrarr2arr_ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            std___control_block::release(field!(this, block_).cloned())
        };
    }
}
impl std_shared_ptr_int_ {
    pub fn constructor_3_1(this: Ptr<Self>, mut p: Ptr<i32>) {
        field!(this, pointer_).write((p).clone());
        field!(this, block_)
            .write({ std_shared_ptr_int_::__new_block_40_int((p).clone(), FalseType) });
        {
            std_shared_ptr_int_::__share_this_44_int(LvalueRef::bind(this.clone()), (p).clone())
        };
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(CppRecord)]
#[byte_size(16)]
pub struct std_shared_ptr_int_ {
    #[offset(0)]
    #[byte_size(8)]
    pointer_: Ptr<i32>,
    #[offset(8)]
    #[byte_size(8)]
    block_: Ptr<std___control_block>,
}
impl std_shared_ptr_int_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_12(this: Ptr<Self>, other: RvalueRef<std_shared_ptr_int_>) {
        let other = other.as_pointer();
        field!(this, pointer_).write(field!(other, pointer_).cloned());
        field!(this, block_).write(field!(other, block_).cloned());
        field!(other, pointer_).write(Ptr::<i32>::null());
        field!(other, block_).write(Ptr::<std___control_block>::null());
    }
    pub fn swap(this: LvalueRef<Self>, other: LvalueRef<std_shared_ptr_int_>) {
        let this = this.as_pointer();
        let other = other.as_pointer();
        swap(
            (field_ptr!(this, pointer_)).bind_lvalue(),
            (field_ptr!(other, pointer_)).bind_lvalue(),
        );
        swap(
            (field_ptr!(this, block_)).bind_lvalue(),
            (field_ptr!(other, block_)).bind_lvalue(),
        );
    }
    pub fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<i32> {
        let this = this.const_cast();
        return LvalueRef::bind(field!(this, pointer_).cloned());
    }
    fn __new_block_40_int(mut p: Ptr<i32>, _a1: FalseType) -> Ptr<std___control_block> {
        let _a1: Value<FalseType> = Rc::new(RefCell::new(_a1));
        const _: () = assert!(true, "!is_void<U>::value");;
        const _: () = assert!(::std::mem::size_of::<i32>() > 0_usize, "sizeof(U) > 0");;
        match ::libcc2rs::catch::<Ptr<std___control_block>>(&["..."], || {
            return ::libcc2rs::Flow::Return(
                ({
                    let __p =
                        Ptr::alloc(<std___pointer_block_int_ as ZeroInitialization>::zero_init());
                    std___pointer_block_int_::constructor_1(__p.clone(), (p).clone());
                    __p
                })
                .map_non_null(|__p| field_ptr!(__p, __base)),
            );
            ::libcc2rs::Flow::Next
        }) {
            Ok(::libcc2rs::Flow::Next) => {}
            Ok(::libcc2rs::Flow::Return(__value)) => {
                return __value;
            }
            Err(__caught) => {
                p.delete();
                ::libcc2rs::rethrow();
            }
            _ => unreachable!(),
        };
        panic!("ub: non-void function does not return a value")
    }
    fn __share_43_int_struct_std_integral_constant__Bool__false_(
        this: LvalueRef<Self>,
        mut _a0: Ptr<i32>,
        _a1: FalseType,
        mut _a2: i64,
    ) {
        let this = this.as_pointer();
        let _a1: Value<FalseType> = Rc::new(RefCell::new(_a1));
    }
    fn __share_this_44_int(this: LvalueRef<Self>, mut p: Ptr<i32>) {
        let this = this.as_pointer();
        {
            std_shared_ptr_int_::__share_43_int_struct_std_integral_constant__Bool__false_(
                LvalueRef::bind(this.clone()),
                (p).clone(),
                FalseType,
                0_i64,
            )
        };
    }
}
impl Destructible for std_shared_ptr_int_ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            std___control_block::release(field!(this, block_).cloned())
        };
    }
}
impl MoveAssignable for std_shared_ptr_int_ {
    fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<std_shared_ptr_int_>,
    ) -> LvalueRef<std_shared_ptr_int_> {
        let this = this.as_pointer();
        let other = other.as_pointer();
        {
            temporary!(__tmp_0: Value<std_shared_ptr_int_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                std_shared_ptr_int_::swap(
                    LvalueRef::bind(temporary!(
                        __tmp_0,
                        std_shared_ptr_int_::constructor_12(
                            __tmp_0.as_pointer(),
                            RvalueRef::bind((other).clone())
                        )
                    )),
                    LvalueRef::bind((this).clone()),
                )
            }
        };
        return LvalueRef::bind((this).clone());
    }
}
impl Default for std_shared_ptr_int_ {
    fn default() -> Self {
        {
            std_shared_ptr_int_ {
                pointer_: Ptr::<i32>::null(),
                block_: Ptr::<std___control_block>::null(),
            }
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(CppRecord)]
#[byte_size(16)]
pub struct std_shared_ptr_std_shared_ptr_int_arr2arrarr2arr_ {
    #[offset(0)]
    #[byte_size(8)]
    pointer_: Ptr<Box<[std_shared_ptr_int_]>>,
    #[offset(8)]
    #[byte_size(8)]
    block_: Ptr<std___control_block>,
}
impl std_shared_ptr_std_shared_ptr_int_arr2arrarr2arr_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn swap(
        this: LvalueRef<Self>,
        other: LvalueRef<std_shared_ptr_std_shared_ptr_int_arr2arrarr2arr_>,
    ) {
        let this = this.as_pointer();
        let other = other.as_pointer();
        swap(
            (field_ptr!(this, pointer_)).bind_lvalue(),
            (field_ptr!(other, pointer_)).bind_lvalue(),
        );
        swap(
            (field_ptr!(this, block_)).bind_lvalue(),
            (field_ptr!(other, block_)).bind_lvalue(),
        );
    }
    pub fn reset(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            temporary!(__tmp_1: Value<std_shared_ptr_std_shared_ptr_int_arr2arrarr2arr_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                std_shared_ptr_std_shared_ptr_int_arr2arrarr2arr_::swap(
                    LvalueRef::bind(temporary!(
                        __tmp_1 = Rc::new(RefCell::new(
                            <std_shared_ptr_std_shared_ptr_int_arr2arrarr2arr_>::default()
                        ))
                    )),
                    LvalueRef::bind((this).clone()),
                )
            }
        };
    }
    pub fn constructor_17(
        this: Ptr<Self>,
        _a0: TrueType,
        mut p: Ptr<Box<[std_shared_ptr_int_]>>,
        mut block: Ptr<std___control_block>,
    ) {
        let _a0: Value<TrueType> = Rc::new(RefCell::new(_a0));
        field!(this, pointer_).write((p).clone());
        field!(this, block_).write((block).clone());
        {
            std_shared_ptr_std_shared_ptr_int_arr2arrarr2arr_::__share_this_44_class_std_shared_ptr_int_arr2arr ( LvalueRef::bind(this.clone()) , (p ).clone() , )
        };
    }
    pub fn operator_index_32_class_std_shared_ptr_int_arr2arr(
        this: LvalueRef<Const<Self>>,
        mut i: isize,
    ) -> Ptr<std_shared_ptr_int_> {
        let this = this.const_cast();
        return field!(this, pointer_).cloned().offset((i) as isize).decay();
    }
    fn __share_43_class_std_shared_ptr_int_arr2arr_struct_std_integral_constant__Bool__true_(
        this: LvalueRef<Self>,
        mut _a0: Ptr<Box<[std_shared_ptr_int_]>>,
        _a1: TrueType,
        mut _a2: i64,
    ) {
        let this = this.as_pointer();
        let _a1: Value<TrueType> = Rc::new(RefCell::new(_a1));
    }
    fn __share_this_44_class_std_shared_ptr_int_arr2arr(
        this: LvalueRef<Self>,
        mut p: Ptr<Box<[std_shared_ptr_int_]>>,
    ) {
        let this = this.as_pointer();
        {
            std_shared_ptr_std_shared_ptr_int_arr2arrarr2arr_::__share_43_class_std_shared_ptr_int_arr2arr_struct_std_integral_constant__Bool__true_ ( LvalueRef::bind(this.clone()) , (p ).clone() , TrueType , 0_i64 , )
        };
    }
}
impl Destructible for std_shared_ptr_std_shared_ptr_int_arr2arrarr2arr_ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            std___control_block::release(field!(this, block_).cloned())
        };
    }
}
impl Default for std_shared_ptr_std_shared_ptr_int_arr2arrarr2arr_ {
    fn default() -> Self {
        {
            std_shared_ptr_std_shared_ptr_int_arr2arrarr2arr_ {
                pointer_: Ptr::<Box<[std_shared_ptr_int_]>>::null(),
                block_: Ptr::<std___control_block>::null(),
            }
        }
    }
}
impl std_weak_ptr_int_ {
    pub fn constructor_4_1(this: Ptr<Self>, other: LvalueRef<Const<std_shared_ptr_int_>>) {
        let other = other.const_cast();
        field!(this, pointer_).write(field!(other, pointer_).cloned());
        field!(this, block_).write(field!(other, block_).cloned());
        {
            std___control_block::acquire_weak(field!(this, block_).cloned())
        };
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord)]
#[byte_size(16)]
pub struct std_weak_ptr_int_ {
    #[offset(0)]
    #[byte_size(8)]
    pointer_: Ptr<i32>,
    #[offset(8)]
    #[byte_size(8)]
    block_: Ptr<std___control_block>,
}
impl std_weak_ptr_int_ {
    pub fn use_count(this: LvalueRef<Const<Self>>) -> i64 {
        let this = this.const_cast();
        return if (field!(this, block_).cloned()).is_null() {
            0_i64
        } else {
            ::libcc2rs::atomic_load(field_ptr!(field!(this, block_).cloned(), uses))
        };
    }
    pub fn expired(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return ({ std_weak_ptr_int_::use_count(LvalueRef::bind(this.clone())) }) == 0_i64;
    }
}
impl Destructible for std_weak_ptr_int_ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            std___control_block::release_weak(field!(this, block_).cloned())
        };
    }
}
#[derive(TypeTraits, CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(24)]
pub struct std___control_block {
    #[offset(0)]
    #[byte_size(8)]
    pub __vptr: VPtr<std___control_block_VTable>,
    #[offset(8)]
    pub uses: i64,
    #[offset(16)]
    pub weak_uses: i64,
}
pub struct std___control_block_VTable {
    pub __type: TypeInfo,
    pub __cast:
        fn(Ptr<std___control_block>, ::std::any::TypeId) -> Option<Box<dyn ::std::any::Any>>,
    pub __delete: fn(Ptr<std___control_block>),
    pub __destroy: fn(Ptr<std___control_block>),
    pub dispose: fn(LvalueRef<std___control_block>),
    pub deleter: fn(LvalueRef<std___control_block>, LvalueRef<Const<std_type_info>>) -> AnyPtr,
}
impl std___control_block {
    const __VTABLE_0: std___control_block_VTable = std___control_block_VTable {
        __type: TypeInfo::of::<std___control_block>(c"St15__control_block"),
        __cast: |__this, __type| {
            let __p = __this;
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            None
        },
        __delete: |_| pure_virtual_call(),
        __destroy: |_| pure_virtual_call(),
        dispose: |__this| pure_virtual_call(),
        deleter: |__this, __a0| {
            std___control_block::deleter(LvalueRef::bind(__this.as_pointer()), __a0)
        },
    };
    pub fn dispose_virtual(this: LvalueRef<std___control_block>) {
        let __f = this.as_pointer().with(|__s| __s.__vptr).get().dispose;
        __f(this)
    }
    pub fn deleter_virtual(
        this: LvalueRef<std___control_block>,
        __a0: LvalueRef<Const<std_type_info>>,
    ) -> AnyPtr {
        let __f = this.as_pointer().with(|__s| __s.__vptr).get().deleter;
        __f(this, __a0)
    }
}
impl std___control_block {
    fn delete_virtual(__p: Ptr<std___control_block>) {
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std___control_block {
    fn destroy_virtual(this: LvalueRef<std___control_block>) {
        let __p = this.as_pointer();
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std___control_block {
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, __vptr).write(VPtr::new(&std___control_block::__VTABLE_0));
        field!(this, uses).write(1_i64);
        field!(this, weak_uses).write(1_i64);
    }
    pub fn deleter(this: LvalueRef<Self>, _a0: LvalueRef<Const<std_type_info>>) -> AnyPtr {
        let this = this.as_pointer();
        let _a0 = _a0.const_cast();
        return AnyPtr::default();
    }
    pub fn acquire(mut block: Ptr<std___control_block>) {
        if !((block).is_null()) {
            {
                let __p = field_ptr!(block, uses);
                let __a = 1_i64;
                ::libcc2rs::atomic_update(__p, |__v: i64| __v.wrapping_add(__a));
            };
        }
    }
    pub fn acquire_used(mut block: Ptr<std___control_block>) -> bool {
        if (block).is_null() {
            return false;
        }
        let uses: Value<i64> = Rc::new(RefCell::new(::libcc2rs::atomic_load(field_ptr!(
            block, uses
        ))));
        'loop_: while (*uses.borrow()) != 0_i64 {
            if ::libcc2rs::atomic_compare_exchange(
                field_ptr!(block, uses),
                uses.as_pointer(),
                { (*uses.borrow()) + 1_i64 },
                |__a, __b| __a == __b,
            ) {
                return true;
            }
        }
        return false;
    }
    pub fn release(mut block: Ptr<std___control_block>) {
        if !((block).is_null()) {
            if {
                let __p = field_ptr!(block, uses);
                let __a = 1_i64;
                ::libcc2rs::atomic_update(__p, |__v: i64| __v.wrapping_sub(__a)).1
            } == 0_i64
            {
                {
                    std___control_block::dispose_virtual(LvalueRef::bind((block).clone()))
                };
                {
                    std___control_block::release_weak((block).clone())
                };
            }
        }
    }
    pub fn acquire_weak(mut block: Ptr<std___control_block>) {
        if !((block).is_null()) {
            {
                let __p = field_ptr!(block, weak_uses);
                let __a = 1_i64;
                ::libcc2rs::atomic_update(__p, |__v: i64| __v.wrapping_add(__a));
            };
        }
    }
    pub fn release_weak(mut block: Ptr<std___control_block>) {
        if !((block).is_null()) {
            if {
                let __p = field_ptr!(block, weak_uses);
                let __a = 1_i64;
                ::libcc2rs::atomic_update(__p, |__v: i64| __v.wrapping_sub(__a)).1
            } == 0_i64
            {
                {
                    let __p = (block).clone();
                    if !__p.is_null() {
                        let __p = __p.clone();
                        let __f = __p.with(|__s| __s.__vptr).get().__delete;
                        __f(__p);
                    }
                };
            }
        }
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: LvalueRef<Const<std___control_block>>) {
        let _a0 = _a0.const_cast();
        field!(this, __vptr).write(VPtr::new(&std___control_block::__VTABLE_0));
        field!(this, uses).write(field!(_a0, uses).read());
        field!(this, weak_uses).write(field!(_a0, weak_uses).read());
    }
}
impl Destructible for std___control_block {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        field!(this, __vptr).write(VPtr::new(&std___control_block::__VTABLE_0));
    }
    fn delete_object(this: Ptr<Self>) {
        Self::delete_virtual(this)
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
#[byte_size(32)]
pub struct std___pointer_block_int_ {
    #[offset(0)]
    #[byte_size(24)]
    pub __base: std___control_block,
    #[offset(24)]
    #[byte_size(8)]
    pointer_: Ptr<i32>,
}
impl std___pointer_block_int_ {
    const __VTABLE_0: std___control_block_VTable = std___control_block_VTable {
        __type: TypeInfo::of::<std___pointer_block_int_>(c"St15__pointer_blockIiE"),
        __cast: |__this, __type| {
            let __p = (__this).derived_ptr::<std___pointer_block_int_>(offset_of_field!(
                std___pointer_block_int_,
                __base
            ));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<std___pointer_block_int_>() {
                return Some(Box::new(__p.clone()));
            }
            None
        },
        __delete: |__this| {
            let __p = (__this).derived_ptr::<std___pointer_block_int_>(offset_of_field!(
                std___pointer_block_int_,
                __base
            ));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = (__this).derived_ptr::<std___pointer_block_int_>(offset_of_field!(
                std___pointer_block_int_,
                __base
            ));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        dispose: |__this| {
            std___pointer_block_int_::dispose(LvalueRef::bind(
                (__this.as_pointer()).derived_ptr::<std___pointer_block_int_>(offset_of_field!(
                    std___pointer_block_int_,
                    __base
                )),
            ))
        },
        deleter: |__this, __a0| {
            std___control_block::deleter(LvalueRef::bind(__this.as_pointer()), __a0)
        },
    };
    pub fn dispose_virtual(this: LvalueRef<std___pointer_block_int_>) {
        std___control_block::dispose_virtual(LvalueRef::bind(
            (this.as_pointer()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
}
impl std___pointer_block_int_ {
    fn delete_virtual(__p: Ptr<std___pointer_block_int_>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std___pointer_block_int_ {
    fn destroy_virtual(this: LvalueRef<std___pointer_block_int_>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std___pointer_block_int_ {
    pub fn constructor_1(this: Ptr<Self>, mut p: Ptr<i32>) {
        std___control_block::constructor_1(field_ptr!(this, __base));
        field!(field!(this, __base), __vptr)
            .write(VPtr::new(&std___pointer_block_int_::__VTABLE_0));
        field!(this, pointer_).write((p).clone());
    }
    pub fn dispose(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        field!(this, pointer_).cloned().delete();
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: LvalueRef<Const<std___pointer_block_int_>>) {
        let _a0 = _a0.const_cast();
        std___control_block::constructor_3(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr)
            .write(VPtr::new(&std___pointer_block_int_::__VTABLE_0));
        field!(this, pointer_).write(field!(_a0, pointer_).cloned());
    }
    pub fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<std___pointer_block_int_>) {
        let _a0 = _a0.as_pointer();
        std___control_block::constructor_3(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr)
            .write(VPtr::new(&std___pointer_block_int_::__VTABLE_0));
        field!(this, pointer_).write({ (*_a0.upgrade().deref()).pointer_.clone() });
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___default_initialize {}
pub fn __destroy_shared_1(allocator: LvalueRef<CxxAllocator<i32>>, mut p: Ptr<i32>) {
    let allocator = allocator.as_pointer();
    {
        {
            {
                allocator_traits_destroy_2(LvalueRef::bind((allocator).clone()), (p).clone())
            };
        }
    }
}
pub fn __destroy_shared_3(allocator: LvalueRef<CxxAllocator<i32>>, mut p: Ptr<Box<[i32]>>) {
    let allocator = allocator.as_pointer();
    {
        {
            let mut i: usize = (4 as u64) as usize;
            'loop_: while i > 0_usize {
                'for_body: {
                    {
                        __destroy_shared_1(
                            LvalueRef::bind((allocator).clone()),
                            (p).decay().offset((i).wrapping_sub(1_usize)),
                        )
                    };
                }
                i.prefix_dec();
            }
        }
    }
}
pub fn __destroy_shared_4(allocator: LvalueRef<CxxAllocator<i32>>, mut p: Ptr<Box<[i32]>>) {
    let allocator = allocator.as_pointer();
    {
        {
            let mut i: usize = (5 as u64) as usize;
            'loop_: while i > 0_usize {
                'for_body: {
                    {
                        __destroy_shared_1(
                            LvalueRef::bind((allocator).clone()),
                            (p).decay().offset((i).wrapping_sub(1_usize)),
                        )
                    };
                }
                i.prefix_dec();
            }
        }
    }
}
pub fn __destroy_shared_5(allocator: LvalueRef<CxxAllocator<i32>>, mut p: Ptr<Box<[i32]>>) {
    let allocator = allocator.as_pointer();
    {
        {
            let mut i: usize = (2 as u64) as usize;
            'loop_: while i > 0_usize {
                'for_body: {
                    {
                        __destroy_shared_1(
                            LvalueRef::bind((allocator).clone()),
                            (p).decay().offset((i).wrapping_sub(1_usize)),
                        )
                    };
                }
                i.prefix_dec();
            }
        }
    }
}
pub fn __destroy_shared_6(allocator: LvalueRef<CxxAllocator<i32>>, mut p: Ptr<Box<[i32]>>) {
    let allocator = allocator.as_pointer();
    {
        {
            let mut i: usize = (5 as u64) as usize;
            'loop_: while i > 0_usize {
                'for_body: {
                    {
                        __destroy_shared_7(
                            LvalueRef::bind((allocator).clone()),
                            (p).decay().offset((i).wrapping_sub(1_usize)),
                        )
                    };
                }
                i.prefix_dec();
            }
        }
    }
}
pub fn __destroy_shared_7(allocator: LvalueRef<CxxAllocator<i32>>, mut p: Ptr<i32>) {
    let allocator = allocator.as_pointer();
    { {} }
}
pub fn __destroy_shared_8(
    allocator: LvalueRef<CxxAllocator<std_shared_ptr_int_>>,
    mut p: Ptr<std_shared_ptr_int_>,
) {
    let allocator = allocator.as_pointer();
    {
        {
            {
                allocator_traits_destroy_9(LvalueRef::bind((allocator).clone()), (p).clone())
            };
        }
    }
}
pub fn __destroy_shared_10(
    allocator: LvalueRef<CxxAllocator<std_shared_ptr_int_>>,
    mut p: Ptr<Box<[std_shared_ptr_int_]>>,
) {
    let allocator = allocator.as_pointer();
    {
        {
            let mut i: usize = (2 as u64) as usize;
            'loop_: while i > 0_usize {
                'for_body: {
                    {
                        __destroy_shared_8(
                            LvalueRef::bind((allocator).clone()),
                            (p).decay().offset((i).wrapping_sub(1_usize)),
                        )
                    };
                }
                i.prefix_dec();
            }
        }
    }
}
pub fn __construct_shared_11(allocator: LvalueRef<CxxAllocator<i32>>, mut p: Ptr<Box<[i32]>>) {
    let allocator = allocator.as_pointer();
    {
        let mut size: usize = 0_usize;
        match ::libcc2rs::catch::<()>(&["..."], || {
            'loop_: while size < ((4 as u64) as usize) {
                'for_body: {
                    {
                        __construct_shared_12(
                            LvalueRef::bind((allocator).clone()),
                            (p).decay().offset(size),
                        )
                    };
                }
                size.prefix_inc();
            }
            ::libcc2rs::Flow::Next
        }) {
            Ok(::libcc2rs::Flow::Next) => {}
            Err(__caught) => {
                'loop_: while size > 0_usize {
                    size.prefix_dec();
                    {
                        __destroy_shared_1(
                            LvalueRef::bind((allocator).clone()),
                            (p).decay().offset(size),
                        )
                    };
                }
                ::libcc2rs::rethrow();
            }
            _ => unreachable!(),
        };
    }
}
pub fn __construct_shared_12(allocator: LvalueRef<CxxAllocator<i32>>, mut p: Ptr<i32>) {
    let allocator = allocator.as_pointer();
    {
        {
            allocator_traits_construct_13(LvalueRef::bind((allocator).clone()), (p).clone())
        };
    }
}
pub fn __construct_shared_14(allocator: LvalueRef<CxxAllocator<i32>>, mut p: Ptr<Box<[i32]>>) {
    let allocator = allocator.as_pointer();
    {
        let mut size: usize = 0_usize;
        match ::libcc2rs::catch::<()>(&["..."], || {
            'loop_: while size < ((5 as u64) as usize) {
                'for_body: {
                    {
                        __construct_shared_12(
                            LvalueRef::bind((allocator).clone()),
                            (p).decay().offset(size),
                        )
                    };
                }
                size.prefix_inc();
            }
            ::libcc2rs::Flow::Next
        }) {
            Ok(::libcc2rs::Flow::Next) => {}
            Err(__caught) => {
                'loop_: while size > 0_usize {
                    size.prefix_dec();
                    {
                        __destroy_shared_1(
                            LvalueRef::bind((allocator).clone()),
                            (p).decay().offset(size),
                        )
                    };
                }
                ::libcc2rs::rethrow();
            }
            _ => unreachable!(),
        };
    }
}
pub fn __construct_shared_15(
    allocator: LvalueRef<CxxAllocator<i32>>,
    mut p: Ptr<Box<[i32]>>,
    args: Ptr<i32>,
) {
    let allocator = allocator.as_pointer();
    {
        let mut size: usize = 0_usize;
        match ::libcc2rs::catch::<()>(&["..."], || {
            'loop_: while size < ((2 as u64) as usize) {
                'for_body: {
                    {
                        __construct_shared_16(
                            LvalueRef::bind((allocator).clone()),
                            (p).decay().offset(size),
                            LvalueRef::bind(args.offset((size) as isize)),
                        )
                    };
                }
                size.prefix_inc();
            }
            ::libcc2rs::Flow::Next
        }) {
            Ok(::libcc2rs::Flow::Next) => {}
            Err(__caught) => {
                'loop_: while size > 0_usize {
                    size.prefix_dec();
                    {
                        __destroy_shared_1(
                            LvalueRef::bind((allocator).clone()),
                            (p).decay().offset(size),
                        )
                    };
                }
                ::libcc2rs::rethrow();
            }
            _ => unreachable!(),
        };
    }
}
pub fn __construct_shared_16(
    allocator: LvalueRef<CxxAllocator<i32>>,
    mut p: Ptr<i32>,
    args: LvalueRef<Const<i32>>,
) {
    let allocator = allocator.as_pointer();
    let args = args.const_cast();
    {
        {
            allocator_traits_construct_17(
                LvalueRef::bind((allocator).clone()),
                (p).clone(),
                LvalueRef::bind((args).clone()),
            )
        };
    }
}
pub fn __construct_shared_18(
    allocator: LvalueRef<CxxAllocator<std_shared_ptr_int_>>,
    mut p: Ptr<Box<[std_shared_ptr_int_]>>,
) {
    let allocator = allocator.as_pointer();
    {
        let mut size: usize = 0_usize;
        match ::libcc2rs::catch::<()>(&["..."], || {
            'loop_: while size < ((2 as u64) as usize) {
                'for_body: {
                    {
                        __construct_shared_19(
                            LvalueRef::bind((allocator).clone()),
                            (p).decay().offset(size),
                        )
                    };
                }
                size.prefix_inc();
            }
            ::libcc2rs::Flow::Next
        }) {
            Ok(::libcc2rs::Flow::Next) => {}
            Err(__caught) => {
                'loop_: while size > 0_usize {
                    size.prefix_dec();
                    {
                        __destroy_shared_8(
                            LvalueRef::bind((allocator).clone()),
                            (p).decay().offset(size),
                        )
                    };
                }
                ::libcc2rs::rethrow();
            }
            _ => unreachable!(),
        };
    }
}
pub fn __construct_shared_19(
    allocator: LvalueRef<CxxAllocator<std_shared_ptr_int_>>,
    mut p: Ptr<std_shared_ptr_int_>,
) {
    let allocator = allocator.as_pointer();
    {
        {
            allocator_traits_construct_20(LvalueRef::bind((allocator).clone()), (p).clone())
        };
    }
}
pub fn __construct_shared_21(
    allocator: LvalueRef<CxxAllocator<i32>>,
    mut p: Ptr<Box<[i32]>>,
    tag: LvalueRef<Const<std___default_initialize>>,
) {
    let allocator = allocator.as_pointer();
    let tag = tag.const_cast();
    {
        {
            let mut i: usize = 0_usize;
            'loop_: while i < ((5 as u64) as usize) {
                'for_body: {
                    {
                        __construct_shared_22(
                            LvalueRef::bind((allocator).clone()),
                            (p).decay().offset(i),
                            LvalueRef::bind((tag).clone()),
                        )
                    };
                }
                i.prefix_inc();
            }
        }
    }
}
pub fn __construct_shared_22(
    allocator: LvalueRef<CxxAllocator<i32>>,
    mut p: Ptr<i32>,
    tag: LvalueRef<Const<std___default_initialize>>,
) {
    let allocator = allocator.as_pointer();
    let tag = tag.const_cast();
    { {} }
}
impl std___allocated_block_intarr4arr__std_allocator_int___std___value_initialize_ {
    pub fn constructor_1_1(
        this: Ptr<Self>,
        allocator: LvalueRef<Const<CxxAllocator<i32>>>,
        mut size: usize,
    ) {
        let allocator = allocator.const_cast();
        std___control_block::constructor_1(field_ptr!(this, __base));
        field!(field!(this, __base), __vptr).write(VPtr::new(&std___allocated_block_intarr4arr__std_allocator_int___std___value_initialize_::__VTABLE_0));
        field!(this, allocator_).write(Default::default());
        field!(this, pointer_).write({
            allocator_traits_allocate_23(
                LvalueRef::bind(field_ptr!(this, allocator_)),
                (size).wrapping_mul(4 as usize),
            )
        });
        field!(this, size_).write(0_usize);
        field!(this, capacity_).write(size);
        match ::libcc2rs::catch::<()>(&["..."], || {
            'loop_: while field!(this, size_).read() < size {
                'for_body: {
                    {
                        __construct_shared_11 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , ( { std___allocated_block_intarr4arr__std_allocator_int___std___value_initialize_::get ( LvalueRef::bind(this.clone()) , ) } ) . offset ( ( field!(this , size_).read() ) as isize ) , )
                    };
                }
                field!(this, size_).with_mut(|__v| {
                    __v.prefix_inc();
                });
            }
            ::libcc2rs::Flow::Next
        }) {
            Ok(::libcc2rs::Flow::Next) => {}
            Err(__caught) => {
                {
                    std___allocated_block_intarr4arr__std_allocator_int___std___value_initialize_::clear ( LvalueRef::bind(this.clone()) , )
                };
                ::libcc2rs::rethrow();
            }
            _ => unreachable!(),
        };
    }
}
thread_local!(
    static units_24: Value<usize> = Rc::new(RefCell::new(
        (::std::mem::size_of::<[i32; 4]>() as usize)
            .wrapping_div(::std::mem::size_of::<i32>() as usize),
    ));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
#[byte_size(56)]
pub struct std___allocated_block_intarr4arr__std_allocator_int___std___value_initialize_ {
    #[offset(0)]
    #[byte_size(24)]
    pub __base: std___control_block,
    #[offset(24)]
    #[byte_size(1)]
    allocator_: CxxAllocator<i32>,
    #[offset(32)]
    #[byte_size(8)]
    pointer_: Ptr<i32>,
    #[offset(40)]
    size_: usize,
    #[offset(48)]
    capacity_: usize,
}
impl std___allocated_block_intarr4arr__std_allocator_int___std___value_initialize_ {
    const __VTABLE_0: std___control_block_VTable = std___control_block_VTable {
        __type: TypeInfo::of::<
            std___allocated_block_intarr4arr__std_allocator_int___std___value_initialize_,
        >(c"St17__allocated_blockIA4_iSaIiESt18__value_initializeE"),
        __cast: |__this, __type| {
            let __p = (__this).derived_ptr::<std___allocated_block_intarr4arr__std_allocator_int___std___value_initialize_>(offset_of_field!(std___allocated_block_intarr4arr__std_allocator_int___std___value_initialize_, __base));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type
                == ::std::any::TypeId::of::<
                    std___allocated_block_intarr4arr__std_allocator_int___std___value_initialize_,
                >()
            {
                return Some(Box::new(__p.clone()));
            }
            None
        },
        __delete: |__this| {
            let __p = (__this).derived_ptr::<std___allocated_block_intarr4arr__std_allocator_int___std___value_initialize_>(offset_of_field!(std___allocated_block_intarr4arr__std_allocator_int___std___value_initialize_, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = (__this).derived_ptr::<std___allocated_block_intarr4arr__std_allocator_int___std___value_initialize_>(offset_of_field!(std___allocated_block_intarr4arr__std_allocator_int___std___value_initialize_, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        dispose: |__this| {
            std___allocated_block_intarr4arr__std_allocator_int___std___value_initialize_::dispose(LvalueRef::bind((__this.as_pointer()).derived_ptr::<std___allocated_block_intarr4arr__std_allocator_int___std___value_initialize_>(offset_of_field!(std___allocated_block_intarr4arr__std_allocator_int___std___value_initialize_, __base))), )
        },
        deleter: |__this, __a0| {
            std___control_block::deleter(LvalueRef::bind(__this.as_pointer()), __a0)
        },
    };
    pub fn dispose_virtual(
        this: LvalueRef<
            std___allocated_block_intarr4arr__std_allocator_int___std___value_initialize_,
        >,
    ) {
        std___control_block::dispose_virtual(LvalueRef::bind(
            (this.as_pointer()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
}
impl std___allocated_block_intarr4arr__std_allocator_int___std___value_initialize_ {
    fn delete_virtual(
        __p: Ptr<std___allocated_block_intarr4arr__std_allocator_int___std___value_initialize_>,
    ) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std___allocated_block_intarr4arr__std_allocator_int___std___value_initialize_ {
    fn destroy_virtual(
        this: LvalueRef<
            std___allocated_block_intarr4arr__std_allocator_int___std___value_initialize_,
        >,
    ) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std___allocated_block_intarr4arr__std_allocator_int___std___value_initialize_ {
    pub fn dispose(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            std___allocated_block_intarr4arr__std_allocator_int___std___value_initialize_::clear(
                LvalueRef::bind(this.clone()),
            )
        };
    }
    pub fn get(this: LvalueRef<Const<Self>>) -> Ptr<Box<[i32]>> {
        let this = this.const_cast();
        {
            return ( { std___allocated_block_intarr4arr__std_allocator_int___std___value_initialize_::__address_5_int ( field!(this , pointer_).cloned() , ) } ) .reinterpret_cast::<i32 >().to_array(4) ;
        }
        panic!("ub: non-void function does not return a value")
    }
    fn clear(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        'loop_: while field!(this, size_).read() > 0_usize {
            field!(this, size_).with_mut(|__v| {
                __v.prefix_dec();
            });
            {
                __destroy_shared_3 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , ( { std___allocated_block_intarr4arr__std_allocator_int___std___value_initialize_::get ( LvalueRef::bind(this.clone()) , ) } ) . offset ( ( field!(this , size_).read() ) as isize ) , )
            };
        }
        ({
            allocator_traits_deallocate_25(
                LvalueRef::bind(field_ptr!(this, allocator_)),
                field!(this, pointer_).cloned(),
                (field!(this, capacity_).read()).wrapping_mul(4 as usize),
            )
        });
    }
    pub fn constructor_4(
        this: Ptr<Self>,
        _a0: LvalueRef<
            Const<std___allocated_block_intarr4arr__std_allocator_int___std___value_initialize_>,
        >,
    ) {
        let _a0 = _a0.const_cast();
        std___control_block::constructor_3(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(&std___allocated_block_intarr4arr__std_allocator_int___std___value_initialize_::__VTABLE_0));
        field!(this, allocator_).write(Default::default());
        field!(this, pointer_).write(field!(_a0, pointer_).cloned());
        field!(this, size_).write(field!(_a0, size_).read());
        field!(this, capacity_).write(field!(_a0, capacity_).read());
    }
    pub fn constructor_5(
        this: Ptr<Self>,
        _a0: RvalueRef<
            std___allocated_block_intarr4arr__std_allocator_int___std___value_initialize_,
        >,
    ) {
        let _a0 = _a0.as_pointer();
        std___control_block::constructor_3(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(&std___allocated_block_intarr4arr__std_allocator_int___std___value_initialize_::__VTABLE_0));
        field!(this, allocator_).write(Default::default());
        field!(this, pointer_).write({ (*_a0.upgrade().deref()).pointer_.clone() });
        field!(this, size_).write({ (*_a0.upgrade().deref()).size_ });
        field!(this, capacity_).write({ (*_a0.upgrade().deref()).capacity_ });
    }
    fn __address_5_int(mut pointer: Ptr<i32>) -> Ptr<i32> {
        return pointer;
    }
}
impl std___allocated_block_intarr5arr__std_allocator_int___std___value_initialize_ {
    pub fn constructor_1_1(
        this: Ptr<Self>,
        allocator: LvalueRef<Const<CxxAllocator<i32>>>,
        mut size: usize,
    ) {
        let allocator = allocator.const_cast();
        std___control_block::constructor_1(field_ptr!(this, __base));
        field!(field!(this, __base), __vptr).write(VPtr::new(&std___allocated_block_intarr5arr__std_allocator_int___std___value_initialize_::__VTABLE_0));
        field!(this, allocator_).write(Default::default());
        field!(this, pointer_).write({
            allocator_traits_allocate_23(
                LvalueRef::bind(field_ptr!(this, allocator_)),
                (size).wrapping_mul(5 as usize),
            )
        });
        field!(this, size_).write(0_usize);
        field!(this, capacity_).write(size);
        match ::libcc2rs::catch::<()>(&["..."], || {
            'loop_: while field!(this, size_).read() < size {
                'for_body: {
                    {
                        __construct_shared_14 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , ( { std___allocated_block_intarr5arr__std_allocator_int___std___value_initialize_::get ( LvalueRef::bind(this.clone()) , ) } ) . offset ( ( field!(this , size_).read() ) as isize ) , )
                    };
                }
                field!(this, size_).with_mut(|__v| {
                    __v.prefix_inc();
                });
            }
            ::libcc2rs::Flow::Next
        }) {
            Ok(::libcc2rs::Flow::Next) => {}
            Err(__caught) => {
                {
                    std___allocated_block_intarr5arr__std_allocator_int___std___value_initialize_::clear ( LvalueRef::bind(this.clone()) , )
                };
                ::libcc2rs::rethrow();
            }
            _ => unreachable!(),
        };
    }
}
thread_local!(
    static units_26: Value<usize> = Rc::new(RefCell::new(
        (::std::mem::size_of::<[i32; 5]>() as usize)
            .wrapping_div(::std::mem::size_of::<i32>() as usize),
    ));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
#[byte_size(56)]
pub struct std___allocated_block_intarr5arr__std_allocator_int___std___value_initialize_ {
    #[offset(0)]
    #[byte_size(24)]
    pub __base: std___control_block,
    #[offset(24)]
    #[byte_size(1)]
    allocator_: CxxAllocator<i32>,
    #[offset(32)]
    #[byte_size(8)]
    pointer_: Ptr<i32>,
    #[offset(40)]
    size_: usize,
    #[offset(48)]
    capacity_: usize,
}
impl std___allocated_block_intarr5arr__std_allocator_int___std___value_initialize_ {
    const __VTABLE_0: std___control_block_VTable = std___control_block_VTable {
        __type: TypeInfo::of::<
            std___allocated_block_intarr5arr__std_allocator_int___std___value_initialize_,
        >(c"St17__allocated_blockIA5_iSaIiESt18__value_initializeE"),
        __cast: |__this, __type| {
            let __p = (__this).derived_ptr::<std___allocated_block_intarr5arr__std_allocator_int___std___value_initialize_>(offset_of_field!(std___allocated_block_intarr5arr__std_allocator_int___std___value_initialize_, __base));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type
                == ::std::any::TypeId::of::<
                    std___allocated_block_intarr5arr__std_allocator_int___std___value_initialize_,
                >()
            {
                return Some(Box::new(__p.clone()));
            }
            None
        },
        __delete: |__this| {
            let __p = (__this).derived_ptr::<std___allocated_block_intarr5arr__std_allocator_int___std___value_initialize_>(offset_of_field!(std___allocated_block_intarr5arr__std_allocator_int___std___value_initialize_, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = (__this).derived_ptr::<std___allocated_block_intarr5arr__std_allocator_int___std___value_initialize_>(offset_of_field!(std___allocated_block_intarr5arr__std_allocator_int___std___value_initialize_, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        dispose: |__this| {
            std___allocated_block_intarr5arr__std_allocator_int___std___value_initialize_::dispose(LvalueRef::bind((__this.as_pointer()).derived_ptr::<std___allocated_block_intarr5arr__std_allocator_int___std___value_initialize_>(offset_of_field!(std___allocated_block_intarr5arr__std_allocator_int___std___value_initialize_, __base))), )
        },
        deleter: |__this, __a0| {
            std___control_block::deleter(LvalueRef::bind(__this.as_pointer()), __a0)
        },
    };
    pub fn dispose_virtual(
        this: LvalueRef<
            std___allocated_block_intarr5arr__std_allocator_int___std___value_initialize_,
        >,
    ) {
        std___control_block::dispose_virtual(LvalueRef::bind(
            (this.as_pointer()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
}
impl std___allocated_block_intarr5arr__std_allocator_int___std___value_initialize_ {
    fn delete_virtual(
        __p: Ptr<std___allocated_block_intarr5arr__std_allocator_int___std___value_initialize_>,
    ) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std___allocated_block_intarr5arr__std_allocator_int___std___value_initialize_ {
    fn destroy_virtual(
        this: LvalueRef<
            std___allocated_block_intarr5arr__std_allocator_int___std___value_initialize_,
        >,
    ) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std___allocated_block_intarr5arr__std_allocator_int___std___value_initialize_ {
    pub fn dispose(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            std___allocated_block_intarr5arr__std_allocator_int___std___value_initialize_::clear(
                LvalueRef::bind(this.clone()),
            )
        };
    }
    pub fn get(this: LvalueRef<Const<Self>>) -> Ptr<Box<[i32]>> {
        let this = this.const_cast();
        {
            return ( { std___allocated_block_intarr5arr__std_allocator_int___std___value_initialize_::__address_5_int ( field!(this , pointer_).cloned() , ) } ) .reinterpret_cast::<i32 >().to_array(5) ;
        }
        panic!("ub: non-void function does not return a value")
    }
    fn clear(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        'loop_: while field!(this, size_).read() > 0_usize {
            field!(this, size_).with_mut(|__v| {
                __v.prefix_dec();
            });
            {
                __destroy_shared_4 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , ( { std___allocated_block_intarr5arr__std_allocator_int___std___value_initialize_::get ( LvalueRef::bind(this.clone()) , ) } ) . offset ( ( field!(this , size_).read() ) as isize ) , )
            };
        }
        ({
            allocator_traits_deallocate_25(
                LvalueRef::bind(field_ptr!(this, allocator_)),
                field!(this, pointer_).cloned(),
                (field!(this, capacity_).read()).wrapping_mul(5 as usize),
            )
        });
    }
    pub fn constructor_4(
        this: Ptr<Self>,
        _a0: LvalueRef<
            Const<std___allocated_block_intarr5arr__std_allocator_int___std___value_initialize_>,
        >,
    ) {
        let _a0 = _a0.const_cast();
        std___control_block::constructor_3(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(&std___allocated_block_intarr5arr__std_allocator_int___std___value_initialize_::__VTABLE_0));
        field!(this, allocator_).write(Default::default());
        field!(this, pointer_).write(field!(_a0, pointer_).cloned());
        field!(this, size_).write(field!(_a0, size_).read());
        field!(this, capacity_).write(field!(_a0, capacity_).read());
    }
    pub fn constructor_5(
        this: Ptr<Self>,
        _a0: RvalueRef<
            std___allocated_block_intarr5arr__std_allocator_int___std___value_initialize_,
        >,
    ) {
        let _a0 = _a0.as_pointer();
        std___control_block::constructor_3(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(&std___allocated_block_intarr5arr__std_allocator_int___std___value_initialize_::__VTABLE_0));
        field!(this, allocator_).write(Default::default());
        field!(this, pointer_).write({ (*_a0.upgrade().deref()).pointer_.clone() });
        field!(this, size_).write({ (*_a0.upgrade().deref()).size_ });
        field!(this, capacity_).write({ (*_a0.upgrade().deref()).capacity_ });
    }
    fn __address_5_int(mut pointer: Ptr<i32>) -> Ptr<i32> {
        return pointer;
    }
}
impl std___allocated_block_intarr2arr__std_allocator_int___std___value_initialize_ {
    pub fn constructor_1_1(
        this: Ptr<Self>,
        allocator: LvalueRef<Const<CxxAllocator<i32>>>,
        mut size: usize,
        args: Ptr<i32>,
    ) {
        let allocator = allocator.const_cast();
        std___control_block::constructor_1(field_ptr!(this, __base));
        field!(field!(this, __base), __vptr).write(VPtr::new(&std___allocated_block_intarr2arr__std_allocator_int___std___value_initialize_::__VTABLE_0));
        field!(this, allocator_).write(Default::default());
        field!(this, pointer_).write({
            allocator_traits_allocate_23(
                LvalueRef::bind(field_ptr!(this, allocator_)),
                (size).wrapping_mul(2 as usize),
            )
        });
        field!(this, size_).write(0_usize);
        field!(this, capacity_).write(size);
        match ::libcc2rs::catch::<()>(&["..."], || {
            'loop_: while field!(this, size_).read() < size {
                'for_body: {
                    {
                        __construct_shared_15 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , ( { std___allocated_block_intarr2arr__std_allocator_int___std___value_initialize_::get ( LvalueRef::bind(this.clone()) , ) } ) . offset ( ( field!(this , size_).read() ) as isize ) , (args ).clone() , )
                    };
                }
                field!(this, size_).with_mut(|__v| {
                    __v.prefix_inc();
                });
            }
            ::libcc2rs::Flow::Next
        }) {
            Ok(::libcc2rs::Flow::Next) => {}
            Err(__caught) => {
                {
                    std___allocated_block_intarr2arr__std_allocator_int___std___value_initialize_::clear ( LvalueRef::bind(this.clone()) , )
                };
                ::libcc2rs::rethrow();
            }
            _ => unreachable!(),
        };
    }
}
thread_local!(
    static units_27: Value<usize> = Rc::new(RefCell::new(
        (::std::mem::size_of::<[i32; 2]>() as usize)
            .wrapping_div(::std::mem::size_of::<i32>() as usize),
    ));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
#[byte_size(56)]
pub struct std___allocated_block_intarr2arr__std_allocator_int___std___value_initialize_ {
    #[offset(0)]
    #[byte_size(24)]
    pub __base: std___control_block,
    #[offset(24)]
    #[byte_size(1)]
    allocator_: CxxAllocator<i32>,
    #[offset(32)]
    #[byte_size(8)]
    pointer_: Ptr<i32>,
    #[offset(40)]
    size_: usize,
    #[offset(48)]
    capacity_: usize,
}
impl std___allocated_block_intarr2arr__std_allocator_int___std___value_initialize_ {
    const __VTABLE_0: std___control_block_VTable = std___control_block_VTable {
        __type: TypeInfo::of::<
            std___allocated_block_intarr2arr__std_allocator_int___std___value_initialize_,
        >(c"St17__allocated_blockIA2_iSaIiESt18__value_initializeE"),
        __cast: |__this, __type| {
            let __p = (__this).derived_ptr::<std___allocated_block_intarr2arr__std_allocator_int___std___value_initialize_>(offset_of_field!(std___allocated_block_intarr2arr__std_allocator_int___std___value_initialize_, __base));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type
                == ::std::any::TypeId::of::<
                    std___allocated_block_intarr2arr__std_allocator_int___std___value_initialize_,
                >()
            {
                return Some(Box::new(__p.clone()));
            }
            None
        },
        __delete: |__this| {
            let __p = (__this).derived_ptr::<std___allocated_block_intarr2arr__std_allocator_int___std___value_initialize_>(offset_of_field!(std___allocated_block_intarr2arr__std_allocator_int___std___value_initialize_, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = (__this).derived_ptr::<std___allocated_block_intarr2arr__std_allocator_int___std___value_initialize_>(offset_of_field!(std___allocated_block_intarr2arr__std_allocator_int___std___value_initialize_, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        dispose: |__this| {
            std___allocated_block_intarr2arr__std_allocator_int___std___value_initialize_::dispose(LvalueRef::bind((__this.as_pointer()).derived_ptr::<std___allocated_block_intarr2arr__std_allocator_int___std___value_initialize_>(offset_of_field!(std___allocated_block_intarr2arr__std_allocator_int___std___value_initialize_, __base))), )
        },
        deleter: |__this, __a0| {
            std___control_block::deleter(LvalueRef::bind(__this.as_pointer()), __a0)
        },
    };
    pub fn dispose_virtual(
        this: LvalueRef<
            std___allocated_block_intarr2arr__std_allocator_int___std___value_initialize_,
        >,
    ) {
        std___control_block::dispose_virtual(LvalueRef::bind(
            (this.as_pointer()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
}
impl std___allocated_block_intarr2arr__std_allocator_int___std___value_initialize_ {
    fn delete_virtual(
        __p: Ptr<std___allocated_block_intarr2arr__std_allocator_int___std___value_initialize_>,
    ) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std___allocated_block_intarr2arr__std_allocator_int___std___value_initialize_ {
    fn destroy_virtual(
        this: LvalueRef<
            std___allocated_block_intarr2arr__std_allocator_int___std___value_initialize_,
        >,
    ) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std___allocated_block_intarr2arr__std_allocator_int___std___value_initialize_ {
    pub fn dispose(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            std___allocated_block_intarr2arr__std_allocator_int___std___value_initialize_::clear(
                LvalueRef::bind(this.clone()),
            )
        };
    }
    pub fn get(this: LvalueRef<Const<Self>>) -> Ptr<Box<[i32]>> {
        let this = this.const_cast();
        {
            return ( { std___allocated_block_intarr2arr__std_allocator_int___std___value_initialize_::__address_5_int ( field!(this , pointer_).cloned() , ) } ) .reinterpret_cast::<i32 >().to_array(2) ;
        }
        panic!("ub: non-void function does not return a value")
    }
    fn clear(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        'loop_: while field!(this, size_).read() > 0_usize {
            field!(this, size_).with_mut(|__v| {
                __v.prefix_dec();
            });
            {
                __destroy_shared_5 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , ( { std___allocated_block_intarr2arr__std_allocator_int___std___value_initialize_::get ( LvalueRef::bind(this.clone()) , ) } ) . offset ( ( field!(this , size_).read() ) as isize ) , )
            };
        }
        ({
            allocator_traits_deallocate_25(
                LvalueRef::bind(field_ptr!(this, allocator_)),
                field!(this, pointer_).cloned(),
                (field!(this, capacity_).read()).wrapping_mul(2 as usize),
            )
        });
    }
    pub fn constructor_4(
        this: Ptr<Self>,
        _a0: LvalueRef<
            Const<std___allocated_block_intarr2arr__std_allocator_int___std___value_initialize_>,
        >,
    ) {
        let _a0 = _a0.const_cast();
        std___control_block::constructor_3(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(&std___allocated_block_intarr2arr__std_allocator_int___std___value_initialize_::__VTABLE_0));
        field!(this, allocator_).write(Default::default());
        field!(this, pointer_).write(field!(_a0, pointer_).cloned());
        field!(this, size_).write(field!(_a0, size_).read());
        field!(this, capacity_).write(field!(_a0, capacity_).read());
    }
    pub fn constructor_5(
        this: Ptr<Self>,
        _a0: RvalueRef<
            std___allocated_block_intarr2arr__std_allocator_int___std___value_initialize_,
        >,
    ) {
        let _a0 = _a0.as_pointer();
        std___control_block::constructor_3(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(&std___allocated_block_intarr2arr__std_allocator_int___std___value_initialize_::__VTABLE_0));
        field!(this, allocator_).write(Default::default());
        field!(this, pointer_).write({ (*_a0.upgrade().deref()).pointer_.clone() });
        field!(this, size_).write({ (*_a0.upgrade().deref()).size_ });
        field!(this, capacity_).write({ (*_a0.upgrade().deref()).capacity_ });
    }
    fn __address_5_int(mut pointer: Ptr<i32>) -> Ptr<i32> {
        return pointer;
    }
}
impl std___allocated_block_intarr5arr__std_allocator_int___std___default_initialize_ {
    pub fn constructor_1_1(
        this: Ptr<Self>,
        allocator: LvalueRef<Const<CxxAllocator<i32>>>,
        mut size: usize,
        args: LvalueRef<Const<std___default_initialize>>,
    ) {
        let allocator = allocator.const_cast();
        let args = args.const_cast();
        std___control_block::constructor_1(field_ptr!(this, __base));
        field!(field!(this, __base), __vptr).write(VPtr::new(&std___allocated_block_intarr5arr__std_allocator_int___std___default_initialize_::__VTABLE_0));
        field!(this, allocator_).write(Default::default());
        field!(this, pointer_).write({
            allocator_traits_allocate_23(
                LvalueRef::bind(field_ptr!(this, allocator_)),
                (size).wrapping_mul(5 as usize),
            )
        });
        field!(this, size_).write(0_usize);
        field!(this, capacity_).write(size);
        match ::libcc2rs::catch::<()>(&["..."], || {
            'loop_: while field!(this, size_).read() < size {
                'for_body: {
                    {
                        __construct_shared_21 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , ( { std___allocated_block_intarr5arr__std_allocator_int___std___default_initialize_::get ( LvalueRef::bind(this.clone()) , ) } ) . offset ( ( field!(this , size_).read() ) as isize ) , LvalueRef ::bind ( (args ).clone() ) , )
                    };
                }
                field!(this, size_).with_mut(|__v| {
                    __v.prefix_inc();
                });
            }
            ::libcc2rs::Flow::Next
        }) {
            Ok(::libcc2rs::Flow::Next) => {}
            Err(__caught) => {
                {
                    std___allocated_block_intarr5arr__std_allocator_int___std___default_initialize_::clear ( LvalueRef::bind(this.clone()) , )
                };
                ::libcc2rs::rethrow();
            }
            _ => unreachable!(),
        };
    }
}
thread_local!(
    static units_28: Value<usize> = Rc::new(RefCell::new(
        (::std::mem::size_of::<[i32; 5]>() as usize)
            .wrapping_div(::std::mem::size_of::<i32>() as usize),
    ));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
#[byte_size(56)]
pub struct std___allocated_block_intarr5arr__std_allocator_int___std___default_initialize_ {
    #[offset(0)]
    #[byte_size(24)]
    pub __base: std___control_block,
    #[offset(24)]
    #[byte_size(1)]
    allocator_: CxxAllocator<i32>,
    #[offset(32)]
    #[byte_size(8)]
    pointer_: Ptr<i32>,
    #[offset(40)]
    size_: usize,
    #[offset(48)]
    capacity_: usize,
}
impl std___allocated_block_intarr5arr__std_allocator_int___std___default_initialize_ {
    const __VTABLE_0: std___control_block_VTable = std___control_block_VTable {
        __type: TypeInfo::of::<
            std___allocated_block_intarr5arr__std_allocator_int___std___default_initialize_,
        >(c"St17__allocated_blockIA5_iSaIiESt20__default_initializeE"),
        __cast: |__this, __type| {
            let __p = (__this).derived_ptr::<std___allocated_block_intarr5arr__std_allocator_int___std___default_initialize_>(offset_of_field!(std___allocated_block_intarr5arr__std_allocator_int___std___default_initialize_, __base));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type
                == ::std::any::TypeId::of::<
                    std___allocated_block_intarr5arr__std_allocator_int___std___default_initialize_,
                >()
            {
                return Some(Box::new(__p.clone()));
            }
            None
        },
        __delete: |__this| {
            let __p = (__this).derived_ptr::<std___allocated_block_intarr5arr__std_allocator_int___std___default_initialize_>(offset_of_field!(std___allocated_block_intarr5arr__std_allocator_int___std___default_initialize_, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = (__this).derived_ptr::<std___allocated_block_intarr5arr__std_allocator_int___std___default_initialize_>(offset_of_field!(std___allocated_block_intarr5arr__std_allocator_int___std___default_initialize_, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        dispose: |__this| {
            std___allocated_block_intarr5arr__std_allocator_int___std___default_initialize_::dispose(LvalueRef::bind((__this.as_pointer()).derived_ptr::<std___allocated_block_intarr5arr__std_allocator_int___std___default_initialize_>(offset_of_field!(std___allocated_block_intarr5arr__std_allocator_int___std___default_initialize_, __base))), )
        },
        deleter: |__this, __a0| {
            std___control_block::deleter(LvalueRef::bind(__this.as_pointer()), __a0)
        },
    };
    pub fn dispose_virtual(
        this: LvalueRef<
            std___allocated_block_intarr5arr__std_allocator_int___std___default_initialize_,
        >,
    ) {
        std___control_block::dispose_virtual(LvalueRef::bind(
            (this.as_pointer()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
}
impl std___allocated_block_intarr5arr__std_allocator_int___std___default_initialize_ {
    fn delete_virtual(
        __p: Ptr<std___allocated_block_intarr5arr__std_allocator_int___std___default_initialize_>,
    ) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std___allocated_block_intarr5arr__std_allocator_int___std___default_initialize_ {
    fn destroy_virtual(
        this: LvalueRef<
            std___allocated_block_intarr5arr__std_allocator_int___std___default_initialize_,
        >,
    ) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std___allocated_block_intarr5arr__std_allocator_int___std___default_initialize_ {
    pub fn dispose(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            std___allocated_block_intarr5arr__std_allocator_int___std___default_initialize_::clear(
                LvalueRef::bind(this.clone()),
            )
        };
    }
    pub fn get(this: LvalueRef<Const<Self>>) -> Ptr<Box<[i32]>> {
        let this = this.const_cast();
        {
            return ( { std___allocated_block_intarr5arr__std_allocator_int___std___default_initialize_::__address_5_int ( field!(this , pointer_).cloned() , ) } ) .reinterpret_cast::<i32 >().to_array(5) ;
        }
        panic!("ub: non-void function does not return a value")
    }
    fn clear(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        'loop_: while field!(this, size_).read() > 0_usize {
            field!(this, size_).with_mut(|__v| {
                __v.prefix_dec();
            });
            {
                __destroy_shared_6 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , ( { std___allocated_block_intarr5arr__std_allocator_int___std___default_initialize_::get ( LvalueRef::bind(this.clone()) , ) } ) . offset ( ( field!(this , size_).read() ) as isize ) , )
            };
        }
        ({
            allocator_traits_deallocate_25(
                LvalueRef::bind(field_ptr!(this, allocator_)),
                field!(this, pointer_).cloned(),
                (field!(this, capacity_).read()).wrapping_mul(5 as usize),
            )
        });
    }
    pub fn constructor_4(
        this: Ptr<Self>,
        _a0: LvalueRef<
            Const<std___allocated_block_intarr5arr__std_allocator_int___std___default_initialize_>,
        >,
    ) {
        let _a0 = _a0.const_cast();
        std___control_block::constructor_3(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(&std___allocated_block_intarr5arr__std_allocator_int___std___default_initialize_::__VTABLE_0));
        field!(this, allocator_).write(Default::default());
        field!(this, pointer_).write(field!(_a0, pointer_).cloned());
        field!(this, size_).write(field!(_a0, size_).read());
        field!(this, capacity_).write(field!(_a0, capacity_).read());
    }
    pub fn constructor_5(
        this: Ptr<Self>,
        _a0: RvalueRef<
            std___allocated_block_intarr5arr__std_allocator_int___std___default_initialize_,
        >,
    ) {
        let _a0 = _a0.as_pointer();
        std___control_block::constructor_3(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(&std___allocated_block_intarr5arr__std_allocator_int___std___default_initialize_::__VTABLE_0));
        field!(this, allocator_).write(Default::default());
        field!(this, pointer_).write({ (*_a0.upgrade().deref()).pointer_.clone() });
        field!(this, size_).write({ (*_a0.upgrade().deref()).size_ });
        field!(this, capacity_).write({ (*_a0.upgrade().deref()).capacity_ });
    }
    fn __address_5_int(mut pointer: Ptr<i32>) -> Ptr<i32> {
        return pointer;
    }
}
impl std___allocated_block_std_shared_ptr_int_arr2arr__std_allocator_std_shared_ptr_int____std___value_initialize_ { pub  fn constructor_1_1(this: Ptr<Self>, allocator: LvalueRef<Const<CxxAllocator<std_shared_ptr_int_> >>, mut size: usize , ) { let allocator = allocator.const_cast(); std___control_block::constructor_1(field_ptr!(this, __base)) ;
field!(field!(this, __base), __vptr).write(VPtr::new(&std___allocated_block_std_shared_ptr_int_arr2arr__std_allocator_std_shared_ptr_int____std___value_initialize_::__VTABLE_0)); field!(this, allocator_).write(Default::default() ); field!(this, pointer_).write(  { allocator_traits_allocate_29 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , ( size ) . wrapping_mul (  2 as usize   ) , ) }   ); field!(this, size_).write(0_usize ); field!(this, capacity_).write(size ); match ::libcc2rs::catch::<()>(&["...", ], ||  { 'loop_: while   field!(this , size_).read() < size   { 'for_body: {   { __construct_shared_18 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , ( { std___allocated_block_std_shared_ptr_int_arr2arr__std_allocator_std_shared_ptr_int____std___value_initialize_::get ( LvalueRef::bind(this.clone()) , ) } ) . offset ( ( field!(this , size_).read() ) as isize ) , ) }   ;
} field!(this , size_) .with_mut(|__v| { __v. prefix_inc (); }) ;
} ; ::libcc2rs::Flow::Next }) { Ok(::libcc2rs::Flow::Next) => {} Err(__caught) => { {   { std___allocated_block_std_shared_ptr_int_arr2arr__std_allocator_std_shared_ptr_int____std___value_initialize_::clear ( LvalueRef::bind(this.clone()) , ) }   ;
::libcc2rs::rethrow() ;
} } _ => unreachable!(), } ;
} }
thread_local!(
    static units_30: Value<usize> = Rc::new(RefCell::new(
        (32usize as usize).wrapping_div(16usize as usize),
    ));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
#[byte_size(56)]
pub struct std___allocated_block_std_shared_ptr_int_arr2arr__std_allocator_std_shared_ptr_int____std___value_initialize_
{
    #[offset(0)]
    #[byte_size(24)]
    pub __base: std___control_block,
    #[offset(24)]
    #[byte_size(1)]
    allocator_: CxxAllocator<std_shared_ptr_int_>,
    #[offset(32)]
    #[byte_size(8)]
    pointer_: Ptr<std_shared_ptr_int_>,
    #[offset(40)]
    size_: usize,
    #[offset(48)]
    capacity_: usize,
}
impl std___allocated_block_std_shared_ptr_int_arr2arr__std_allocator_std_shared_ptr_int____std___value_initialize_ { const __VTABLE_0: std___control_block_VTable = std___control_block_VTable {__type: TypeInfo::of::<std___allocated_block_std_shared_ptr_int_arr2arr__std_allocator_std_shared_ptr_int____std___value_initialize_>(c"St17__allocated_blockIA2_St10shared_ptrIiESaIS1_ESt18__value_initializeE"),__cast: |__this, __type|  { let __p = (__this).derived_ptr::<std___allocated_block_std_shared_ptr_int_arr2arr__std_allocator_std_shared_ptr_int____std___value_initialize_>(offset_of_field!(std___allocated_block_std_shared_ptr_int_arr2arr__std_allocator_std_shared_ptr_int____std___value_initialize_, __base)); if __type == ::std::any::TypeId::of::<()>() { return Some(Box::new(__p.to_any().clone())); }if __type == ::std::any::TypeId::of::<std___allocated_block_std_shared_ptr_int_arr2arr__std_allocator_std_shared_ptr_int____std___value_initialize_>() { return Some(Box::new(__p.clone())); } None },__delete: |__this|  { let __p = (__this).derived_ptr::<std___allocated_block_std_shared_ptr_int_arr2arr__std_allocator_std_shared_ptr_int____std___value_initialize_>(offset_of_field!(std___allocated_block_std_shared_ptr_int_arr2arr__std_allocator_std_shared_ptr_int____std___value_initialize_, __base)); Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));__p.delete(); },__destroy: |__this|  { let __p = (__this).derived_ptr::<std___allocated_block_std_shared_ptr_int_arr2arr__std_allocator_std_shared_ptr_int____std___value_initialize_>(offset_of_field!(std___allocated_block_std_shared_ptr_int_arr2arr__std_allocator_std_shared_ptr_int____std___value_initialize_, __base)); Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) },dispose: |__this, |  { std___allocated_block_std_shared_ptr_int_arr2arr__std_allocator_std_shared_ptr_int____std___value_initialize_::dispose(LvalueRef::bind((__this.as_pointer()).derived_ptr::<std___allocated_block_std_shared_ptr_int_arr2arr__std_allocator_std_shared_ptr_int____std___value_initialize_>(offset_of_field!(std___allocated_block_std_shared_ptr_int_arr2arr__std_allocator_std_shared_ptr_int____std___value_initialize_, __base))), ) },deleter: |__this, __a0,|  { std___control_block::deleter(LvalueRef::bind(__this.as_pointer()), __a0,) },}; pub  fn dispose_virtual(this: LvalueRef<std___allocated_block_std_shared_ptr_int_arr2arr__std_allocator_std_shared_ptr_int____std___value_initialize_>, ) { std___control_block::dispose_virtual(LvalueRef::bind((this.as_pointer()).map_non_null(|__p| field_ptr!(__p, __base))), ) } }
impl std___allocated_block_std_shared_ptr_int_arr2arr__std_allocator_std_shared_ptr_int____std___value_initialize_ {  fn delete_virtual(__p: Ptr< std___allocated_block_std_shared_ptr_int_arr2arr__std_allocator_std_shared_ptr_int____std___value_initialize_ > ) { let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base)); let __f = __p.with(|__s| __s.__vptr).get().__delete; __f(__p); } }
impl std___allocated_block_std_shared_ptr_int_arr2arr__std_allocator_std_shared_ptr_int____std___value_initialize_ {  fn destroy_virtual(this: LvalueRef<std___allocated_block_std_shared_ptr_int_arr2arr__std_allocator_std_shared_ptr_int____std___value_initialize_>) { let __p = this.as_pointer(); let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base)); let __f = __p.with(|__s| __s.__vptr).get().__destroy; __f(__p); } }
impl std___allocated_block_std_shared_ptr_int_arr2arr__std_allocator_std_shared_ptr_int____std___value_initialize_ { pub fn dispose ( this: LvalueRef<Self> , ) { let this = this.as_pointer();   { std___allocated_block_std_shared_ptr_int_arr2arr__std_allocator_std_shared_ptr_int____std___value_initialize_::clear ( LvalueRef::bind(this.clone()) , ) }   ;
} pub fn get ( this: LvalueRef<Const<Self>> , ) -> Ptr< Box<[ std_shared_ptr_int_ ]> > { let this = this.const_cast(); { return ( { std___allocated_block_std_shared_ptr_int_arr2arr__std_allocator_std_shared_ptr_int____std___value_initialize_::__address_5_class_std_shared_ptr_int_ ( field!(this , pointer_).cloned() , ) } ) .reinterpret_cast::<std_shared_ptr_int_ >().to_array(2) ;
} panic!("ub: non-void function does not return a value") } fn clear ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); 'loop_: while   field!(this , size_).read() > 0_usize   { field!(this , size_) .with_mut(|__v| { __v. prefix_dec (); }) ;
  { __destroy_shared_10 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , ( { std___allocated_block_std_shared_ptr_int_arr2arr__std_allocator_std_shared_ptr_int____std___value_initialize_::get ( LvalueRef::bind(this.clone()) , ) } ) . offset ( ( field!(this , size_).read() ) as isize ) , ) }   ;
} ( { allocator_traits_deallocate_31 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , field!(this , pointer_).cloned() , ( field!(this , capacity_).read() ) . wrapping_mul (  2 as usize   ) , ) } ) ;
} pub  fn constructor_4(this: Ptr<Self>, _a0: LvalueRef<Const<std___allocated_block_std_shared_ptr_int_arr2arr__std_allocator_std_shared_ptr_int____std___value_initialize_ >>, ) { let _a0 = _a0.const_cast(); std___control_block::constructor_3(field_ptr!(this, __base), LvalueRef::bind(field_ptr!(_a0 , __base) )) ;
field!(field!(this, __base), __vptr).write(VPtr::new(&std___allocated_block_std_shared_ptr_int_arr2arr__std_allocator_std_shared_ptr_int____std___value_initialize_::__VTABLE_0)); field!(this, allocator_).write(Default::default() ); field!(this, pointer_).write(field!(_a0, pointer_).cloned() ); field!(this, size_).write(field!(_a0, size_).read() ); field!(this, capacity_).write(field!(_a0, capacity_).read() ); } pub  fn constructor_5(this: Ptr<Self>, _a0: RvalueRef<std___allocated_block_std_shared_ptr_int_arr2arr__std_allocator_std_shared_ptr_int____std___value_initialize_ >, ) { let _a0 = _a0.as_pointer(); std___control_block::constructor_3(field_ptr!(this, __base), LvalueRef::bind(field_ptr!(_a0 , __base) )) ;
field!(field!(this, __base), __vptr).write(VPtr::new(&std___allocated_block_std_shared_ptr_int_arr2arr__std_allocator_std_shared_ptr_int____std___value_initialize_::__VTABLE_0)); field!(this, allocator_).write(Default::default() ); field!(this, pointer_).write({ (*_a0.upgrade().deref()) . pointer_ .clone() } ); field!(this, size_).write({ (*_a0.upgrade().deref()) . size_  } ); field!(this, capacity_).write({ (*_a0.upgrade().deref()) . capacity_  } ); } fn __address_5_class_std_shared_ptr_int_ ( mut pointer : Ptr< std_shared_ptr_int_ > , ) -> Ptr< std_shared_ptr_int_ > { return pointer ;
} }
impl std_shared_ptr_int_ {}
impl std_weak_ptr_int_ {}
pub fn make_shared_32(__return: Ptr<std_shared_ptr_int_>, args: RvalueRef<i32>) {
    let args = args.as_pointer();
    let mut p: Ptr<i32> = Ptr::alloc(args.read());
    std_shared_ptr_int_::constructor_3_1(__return.clone(), (p).clone());
    return;
}
pub fn __allocate_shared_array_33(
    __return: Ptr<std_shared_ptr_intarr3arrarr4arr_>,
    allocator: LvalueRef<Const<CxxAllocator<()>>>,
    mut size: usize,
) {
    let allocator = allocator.const_cast();
    let mut block: Ptr<
        std___allocated_block_intarr4arr__std_allocator_int___std___value_initialize_,
    > = {
        temporary!(__tmp_2: Value<CxxAllocator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __p = Ptr::alloc(<std___allocated_block_intarr4arr__std_allocator_int___std___value_initialize_  as ZeroInitialization>::zero_init());
            std___allocated_block_intarr4arr__std_allocator_int___std___value_initialize_::constructor_1_1(__p.clone(), LvalueRef::bind(temporary!(__tmp_2 = Rc::new(RefCell::new(Default::default() ))) ), size ) ;
            __p
        }
    };
    std_shared_ptr_intarr3arrarr4arr_::constructor_17(
        __return.clone(),
        TrueType,
        {
            std___allocated_block_intarr4arr__std_allocator_int___std___value_initialize_::get(
                LvalueRef::bind((block).clone()),
            )
        },
        (block).map_non_null(|__p| field_ptr!(__p, __base)),
    );
    return;
}
pub fn __allocate_shared_array_34(
    __return: Ptr<std_shared_ptr_intarrarrarr5arr_>,
    allocator: LvalueRef<Const<CxxAllocator<()>>>,
    mut size: usize,
) {
    let allocator = allocator.const_cast();
    let mut block: Ptr<
        std___allocated_block_intarr5arr__std_allocator_int___std___value_initialize_,
    > = {
        temporary!(__tmp_3: Value<CxxAllocator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __p = Ptr::alloc(<std___allocated_block_intarr5arr__std_allocator_int___std___value_initialize_  as ZeroInitialization>::zero_init());
            std___allocated_block_intarr5arr__std_allocator_int___std___value_initialize_::constructor_1_1(__p.clone(), LvalueRef::bind(temporary!(__tmp_3 = Rc::new(RefCell::new(Default::default() ))) ), size ) ;
            __p
        }
    };
    std_shared_ptr_intarrarrarr5arr_::constructor_17(
        __return.clone(),
        TrueType,
        {
            std___allocated_block_intarr5arr__std_allocator_int___std___value_initialize_::get(
                LvalueRef::bind((block).clone()),
            )
        },
        (block).map_non_null(|__p| field_ptr!(__p, __base)),
    );
    return;
}
pub fn __allocate_shared_array_35(
    __return: Ptr<std_shared_ptr_intarrarrarr2arr_>,
    allocator: LvalueRef<Const<CxxAllocator<()>>>,
    mut size: usize,
    args: Ptr<i32>,
) {
    let allocator = allocator.const_cast();
    let mut block: Ptr<
        std___allocated_block_intarr2arr__std_allocator_int___std___value_initialize_,
    > = {
        temporary!(__tmp_4: Value<CxxAllocator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __p = Ptr::alloc(<std___allocated_block_intarr2arr__std_allocator_int___std___value_initialize_  as ZeroInitialization>::zero_init());
            std___allocated_block_intarr2arr__std_allocator_int___std___value_initialize_::constructor_1_1(__p.clone(), LvalueRef::bind(temporary!(__tmp_4 = Rc::new(RefCell::new(Default::default() ))) ), size , (args ).clone() ) ;
            __p
        }
    };
    std_shared_ptr_intarrarrarr2arr_::constructor_17(
        __return.clone(),
        TrueType,
        {
            std___allocated_block_intarr2arr__std_allocator_int___std___value_initialize_::get(
                LvalueRef::bind((block).clone()),
            )
        },
        (block).map_non_null(|__p| field_ptr!(__p, __base)),
    );
    return;
}
pub fn __allocate_shared_array_36(
    __return: Ptr<std_shared_ptr_intarr2arrarr2arr_>,
    allocator: LvalueRef<Const<CxxAllocator<()>>>,
    mut size: usize,
    args: Ptr<i32>,
) {
    let allocator = allocator.const_cast();
    let mut block: Ptr<
        std___allocated_block_intarr2arr__std_allocator_int___std___value_initialize_,
    > = {
        temporary!(__tmp_5: Value<CxxAllocator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __p = Ptr::alloc(<std___allocated_block_intarr2arr__std_allocator_int___std___value_initialize_  as ZeroInitialization>::zero_init());
            std___allocated_block_intarr2arr__std_allocator_int___std___value_initialize_::constructor_1_1(__p.clone(), LvalueRef::bind(temporary!(__tmp_5 = Rc::new(RefCell::new(Default::default() ))) ), size , (args ).clone() ) ;
            __p
        }
    };
    std_shared_ptr_intarr2arrarr2arr_::constructor_17(
        __return.clone(),
        TrueType,
        {
            std___allocated_block_intarr2arr__std_allocator_int___std___value_initialize_::get(
                LvalueRef::bind((block).clone()),
            )
        },
        (block).map_non_null(|__p| field_ptr!(__p, __base)),
    );
    return;
}
pub fn __allocate_shared_array_37(
    __return: Ptr<std_shared_ptr_intarrarrarr5arr_>,
    allocator: LvalueRef<Const<CxxAllocator<()>>>,
    mut size: usize,
    args: LvalueRef<Const<std___default_initialize>>,
) {
    let allocator = allocator.const_cast();
    let args = args.const_cast();
    let mut block: Ptr<
        std___allocated_block_intarr5arr__std_allocator_int___std___default_initialize_,
    > = {
        temporary!(__tmp_6: Value<CxxAllocator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __p = Ptr::alloc(<std___allocated_block_intarr5arr__std_allocator_int___std___default_initialize_  as ZeroInitialization>::zero_init());
            std___allocated_block_intarr5arr__std_allocator_int___std___default_initialize_::constructor_1_1(__p.clone(), LvalueRef::bind(temporary!(__tmp_6 = Rc::new(RefCell::new(Default::default() ))) ), size , LvalueRef::bind((args ).clone() )) ;
            __p
        }
    };
    std_shared_ptr_intarrarrarr5arr_::constructor_17(
        __return.clone(),
        TrueType,
        {
            std___allocated_block_intarr5arr__std_allocator_int___std___default_initialize_::get(
                LvalueRef::bind((block).clone()),
            )
        },
        (block).map_non_null(|__p| field_ptr!(__p, __base)),
    );
    return;
}
pub fn __allocate_shared_array_38(
    __return: Ptr<std_shared_ptr_std_shared_ptr_int_arr2arrarr2arr_>,
    allocator: LvalueRef<Const<CxxAllocator<()>>>,
    mut size: usize,
) {
    let allocator = allocator.const_cast();
    let mut block : Ptr< std___allocated_block_std_shared_ptr_int_arr2arr__std_allocator_std_shared_ptr_int____std___value_initialize_ > = { temporary!(__tmp_7: Value<CxxAllocator<std_shared_ptr_int_> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));{ let __p = Ptr::alloc(<std___allocated_block_std_shared_ptr_int_arr2arr__std_allocator_std_shared_ptr_int____std___value_initialize_  as ZeroInitialization>::zero_init()); std___allocated_block_std_shared_ptr_int_arr2arr__std_allocator_std_shared_ptr_int____std___value_initialize_::constructor_1_1(__p.clone(), LvalueRef::bind(temporary!(__tmp_7 = Rc::new(RefCell::new(Default::default() ))) ), size ) ;
__p } } ;
    std_shared_ptr_std_shared_ptr_int_arr2arrarr2arr_::constructor_17(
        __return.clone(),
        TrueType,
        {
            std___allocated_block_std_shared_ptr_int_arr2arr__std_allocator_std_shared_ptr_int____std___value_initialize_::get ( LvalueRef::bind((block ).clone()) , )
        },
        (block).map_non_null(|__p| field_ptr!(__p, __base)),
    );
    return;
}
pub fn make_shared_39(__return: Ptr<std_shared_ptr_intarrarrarr5arr_>, mut size: usize) {
    {
        temporary!(__tmp_8: Value<CxxAllocator<()> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(__tmp_8 = Rc::new(RefCell::new(CxxAllocator::zero_init())));
            __allocate_shared_array_34(
                __return.clone(),
                LvalueRef::bind(__tmp_8.as_pointer()),
                size,
            )
        }
    };
    return;
}
pub fn make_shared_40(
    __return: Ptr<std_shared_ptr_intarrarrarr2arr_>,
    mut size: usize,
    value: Ptr<i32>,
) {
    {
        temporary!(__tmp_9: Value<CxxAllocator<()> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(__tmp_9 = Rc::new(RefCell::new(CxxAllocator::zero_init())));
            __allocate_shared_array_35(
                __return.clone(),
                LvalueRef::bind(__tmp_9.as_pointer()),
                size,
                (value).clone(),
            )
        }
    };
    return;
}
pub fn make_shared_41(__return: Ptr<std_shared_ptr_intarr3arrarr4arr_>) {
    {
        temporary!(__tmp_10: Value<CxxAllocator<()> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(__tmp_10 = Rc::new(RefCell::new(CxxAllocator::zero_init())));
            __allocate_shared_array_33(
                __return.clone(),
                LvalueRef::bind(__tmp_10.as_pointer()),
                3 as usize,
            )
        }
    };
    return;
}
pub fn make_shared_42(__return: Ptr<std_shared_ptr_std_shared_ptr_int_arr2arrarr2arr_>) {
    {
        temporary!(__tmp_11: Value<CxxAllocator<()> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(__tmp_11 = Rc::new(RefCell::new(CxxAllocator::zero_init())));
            __allocate_shared_array_38(
                __return.clone(),
                LvalueRef::bind(__tmp_11.as_pointer()),
                2 as usize,
            )
        }
    };
    return;
}
pub fn make_shared_43(__return: Ptr<std_shared_ptr_intarr2arrarr2arr_>, value: Ptr<i32>) {
    {
        temporary!(__tmp_12: Value<CxxAllocator<()> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(__tmp_12 = Rc::new(RefCell::new(CxxAllocator::zero_init())));
            __allocate_shared_array_36(
                __return.clone(),
                LvalueRef::bind(__tmp_12.as_pointer()),
                2 as usize,
                (value).clone(),
            )
        }
    };
    return;
}
pub fn allocate_shared_for_overwrite_44(
    __return: Ptr<std_shared_ptr_intarrarrarr5arr_>,
    allocator: LvalueRef<Const<CxxAllocator<()>>>,
    mut size: usize,
) {
    let allocator = allocator.const_cast();
    {
        temporary!(__tmp_13: Value<std___default_initialize > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(__tmp_13 = Rc::new(RefCell::new(<std___default_initialize>::default())));
            __allocate_shared_array_37(
                __return.clone(),
                LvalueRef::bind((allocator).clone()),
                size,
                LvalueRef::bind(__tmp_13.as_pointer()),
            )
        }
    };
    return;
}
pub fn make_shared_for_overwrite_45(
    __return: Ptr<std_shared_ptr_intarrarrarr5arr_>,
    mut size: usize,
) {
    {
        temporary!(__tmp_14: Value<CxxAllocator<()> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(__tmp_14 = Rc::new(RefCell::new(CxxAllocator::zero_init())));
            allocate_shared_for_overwrite_44(
                __return.clone(),
                LvalueRef::bind(__tmp_14.as_pointer()),
                size,
            )
        }
    };
    return;
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    object!(a, std_shared_ptr_intarr3arrarr4arr_, |a| ({
        make_shared_41(a.clone())
    }));
    elem!(
        {
            std_shared_ptr_intarr3arrarr4arr_::operator_index_32_intarr4arr(
                LvalueRef::bind(a.as_pointer()),
                2_isize,
            )
        },
        3
    )
    .write(7);
    elem!(
        {
            std_shared_ptr_intarr3arrarr4arr_::operator_index_32_intarr4arr(
                LvalueRef::bind(a.as_pointer()),
                0_isize,
            )
        },
        1
    )
    .write(5);
    object!(b, std_shared_ptr_intarrarrarr5arr_, |b| ({
        make_shared_39(b.clone(), 6_usize)
    }));
    elem!(
        {
            std_shared_ptr_intarrarrarr5arr_::operator_index_32_intarr5arr(
                LvalueRef::bind(b.as_pointer()),
                5_isize,
            )
        },
        4
    )
    .write(9);
    object!(c, std_shared_ptr_intarrarrarr2arr_, |c| {
        temporary!(__tmp_15: Value<Box<[ i32 ]> > = Rc::new(RefCell::new((0..2).map(|_| ZeroInitialization::zero_init()).collect())));
        {
            temporary!(__tmp_15 = Rc::new(RefCell::new(Box::<[_]>::from([1, 2,]))));
            make_shared_40(c.clone(), 3_usize, __tmp_15.decay())
        }
    });
    object!(d, std_shared_ptr_intarr2arrarr2arr_, |d| {
        temporary!(__tmp_16: Value<Box<[ i32 ]> > = Rc::new(RefCell::new((0..2).map(|_| ZeroInitialization::zero_init()).collect())));
        {
            temporary!(__tmp_16 = Rc::new(RefCell::new(Box::<[_]>::from([3, 4,]))));
            make_shared_43(d.clone(), __tmp_16.decay())
        }
    });
    printf!(
        b"%d %d %d %d %d %d\n",
        elem!(
            {
                std_shared_ptr_intarr3arrarr4arr_::operator_index_32_intarr4arr(
                    LvalueRef::bind(a.as_pointer()),
                    2_isize,
                )
            },
            3
        )
        .read(),
        elem!(
            {
                std_shared_ptr_intarr3arrarr4arr_::operator_index_32_intarr4arr(
                    LvalueRef::bind(a.as_pointer()),
                    0_isize,
                )
            },
            1
        )
        .read(),
        elem!(
            {
                std_shared_ptr_intarr3arrarr4arr_::operator_index_32_intarr4arr(
                    LvalueRef::bind(a.as_pointer()),
                    1_isize,
                )
            },
            1
        )
        .read(),
        elem!(
            {
                std_shared_ptr_intarrarrarr5arr_::operator_index_32_intarr5arr(
                    LvalueRef::bind(b.as_pointer()),
                    5_isize,
                )
            },
            4
        )
        .read(),
        elem!(
            {
                std_shared_ptr_intarrarrarr5arr_::operator_index_32_intarr5arr(
                    LvalueRef::bind(b.as_pointer()),
                    0_isize,
                )
            },
            0
        )
        .read(),
        ((elem!(
            {
                std_shared_ptr_intarrarrarr2arr_::operator_index_32_intarr2arr(
                    LvalueRef::bind(c.as_pointer()),
                    2_isize,
                )
            },
            1
        )
        .read())
            * 10)
            + (elem!(
                {
                    std_shared_ptr_intarr2arrarr2arr_::operator_index_32_intarr2arr(
                        LvalueRef::bind(d.as_pointer()),
                        1_isize,
                    )
                },
                0
            )
            .read())
    );
    object!(
        e,
        std_shared_ptr_intarr3arrarr4arr_::constructor_10(LvalueRef::bind(a.as_pointer()))
    );
    elem!(
        {
            std_shared_ptr_intarr3arrarr4arr_::operator_index_32_intarr4arr(
                LvalueRef::bind(e.as_pointer()),
                2_isize,
            )
        },
        0
    )
    .write(1);
    printf!(
        b"%d %ld\n",
        elem!(
            {
                std_shared_ptr_intarr3arrarr4arr_::operator_index_32_intarr4arr(
                    LvalueRef::bind(a.as_pointer()),
                    2_isize,
                )
            },
            0
        )
        .read(),
        { std_shared_ptr_intarr3arrarr4arr_::use_count(LvalueRef::bind(e.as_pointer()),) }
    );
    object!(f, std_shared_ptr_intarrarrarr5arr_, |f| ({
        make_shared_for_overwrite_45(f.clone(), 2_usize)
    }));
    elem!(
        {
            std_shared_ptr_intarrarrarr5arr_::operator_index_32_intarr5arr(
                LvalueRef::bind(f.as_pointer()),
                1_isize,
            )
        },
        4
    )
    .write(3);
    printf!(
        b"%d\n",
        elem!(
            {
                std_shared_ptr_intarrarrarr5arr_::operator_index_32_intarr5arr(
                    LvalueRef::bind(f.as_pointer()),
                    1_isize,
                )
            },
            4
        )
        .read()
    );
    object!(g, std_shared_ptr_std_shared_ptr_int_arr2arrarr2arr_, |g| ({
        make_shared_42(g.clone())
    }));
    {
        temporary!(__tmp_18: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_17: Value<std_shared_ptr_int_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(__tmp_17, {
                temporary!(__tmp_18 = Rc::new(RefCell::new(12)));
                make_shared_32(
                    __tmp_17.as_pointer(),
                    RvalueRef::bind(__tmp_18.as_pointer()),
                )
            });
            assign!(*( { std_shared_ptr_std_shared_ptr_int_arr2arrarr2arr_ :: operator_index_32_class_std_shared_ptr_int_arr2arr ( LvalueRef::bind(g .as_pointer() ) , 1_isize , ) } ) . offset ( ( 0 ) as isize )  = RvalueRef(__tmp_17))
        }
    };
    object!(w, std_weak_ptr_int_::constructor_4_1(LvalueRef::bind(( { std_shared_ptr_std_shared_ptr_int_arr2arrarr2arr_ :: operator_index_32_class_std_shared_ptr_int_arr2arr ( LvalueRef::bind(g .as_pointer() ) , 1_isize , ) } ) . offset ( ( 0 ) as isize ) )));
    printf!( b"%d %d\n" ,  (  { std_shared_ptr_int_ :: operator_deref ( LvalueRef::bind(( { std_shared_ptr_std_shared_ptr_int_arr2arrarr2arr_ :: operator_index_32_class_std_shared_ptr_int_arr2arr ( LvalueRef::bind(g .as_pointer() ) , 1_isize , ) } ) . offset ( ( 0 ) as isize ) ) , ) }   ).as_pointer().read()  ,   ( { std_weak_ptr_int_::expired ( LvalueRef::bind(w .as_pointer() ) , ) } ) as i32   );
    {
        std_shared_ptr_std_shared_ptr_int_arr2arrarr2arr_::reset(LvalueRef::bind(g.as_pointer()))
    };
    printf!(
        b"%d\n",
        ({ std_weak_ptr_int_::expired(LvalueRef::bind(w.as_pointer()),) }) as i32
    );
    object!(
        u,
        std_unique_ptr_intarrarrarr3arr__std_default_delete_intarrarrarr3arr__,
        |u| ({ make_unique_0(u.clone(), 2_usize,) })
    );
    elem!(
        {
            std_unique_ptr_intarrarrarr3arr__std_default_delete_intarrarrarr3arr__::operator_index(
                LvalueRef::bind(u.as_pointer()),
                1_usize,
            )
        },
        2
    )
    .write(8);
    printf!( b"%d %d\n" ,   elem!(  { std_unique_ptr_intarrarrarr3arr__std_default_delete_intarrarrarr3arr__ :: operator_index ( LvalueRef::bind(u .as_pointer() ) , 1_usize , ) }   , 2 ) .read()   ,   elem!(  { std_unique_ptr_intarrarrarr3arr__std_default_delete_intarrarrarr3arr__ :: operator_index ( LvalueRef::bind(u .as_pointer() ) , 0_usize , ) }   , 0 ) .read()   );
    0
}
pub fn allocator_traits_allocate_23(
    allocator: LvalueRef<CxxAllocator<i32>>,
    mut size: usize,
) -> Ptr<i32> {
    let allocator = allocator.as_pointer();
    return <CxxAllocator<i32> as Cpp17Allocator>::allocate(
        ((allocator).clone()).bind_lvalue(),
        size,
    );
}
pub fn allocator_traits_allocate_29(
    allocator: LvalueRef<CxxAllocator<std_shared_ptr_int_>>,
    mut size: usize,
) -> Ptr<std_shared_ptr_int_> {
    let allocator = allocator.as_pointer();
    return <CxxAllocator<std_shared_ptr_int_> as Cpp17Allocator>::allocate(
        ((allocator).clone()).bind_lvalue(),
        size,
    );
}
pub fn allocator_traits_deallocate_25(
    allocator: LvalueRef<CxxAllocator<i32>>,
    mut pointer: Ptr<i32>,
    mut size: usize,
) {
    let allocator = allocator.as_pointer();
    <CxxAllocator<i32> as Cpp17Allocator>::deallocate(
        ((allocator).clone()).bind_lvalue(),
        (pointer).clone(),
        size,
    );
}
pub fn allocator_traits_deallocate_31(
    allocator: LvalueRef<CxxAllocator<std_shared_ptr_int_>>,
    mut pointer: Ptr<std_shared_ptr_int_>,
    mut size: usize,
) {
    let allocator = allocator.as_pointer();
    <CxxAllocator<std_shared_ptr_int_> as Cpp17Allocator>::deallocate(
        ((allocator).clone()).bind_lvalue(),
        (pointer).clone(),
        size,
    );
}
pub fn __allocator_construct_46(
    mut _a0: i64,
    _a1: LvalueRef<CxxAllocator<i32>>,
    mut object: Ptr<i32>,
) {
    let _a1 = _a1.as_pointer();
    {
        let __p = ((object).to_any()).reinterpret_cast::<i32>();
        (__p.clone()).write(0_i32);
        __p
    };
}
pub fn __allocator_construct_47(
    mut _a0: i64,
    _a1: LvalueRef<CxxAllocator<i32>>,
    mut object: Ptr<i32>,
    args: LvalueRef<Const<i32>>,
) {
    let _a1 = _a1.as_pointer();
    let args = args.const_cast();
    {
        let __p = ((object).to_any()).reinterpret_cast::<i32>();
        (__p.clone()).write(args.read());
        __p
    };
}
pub fn __allocator_construct_48(
    mut _a0: i64,
    _a1: LvalueRef<CxxAllocator<std_shared_ptr_int_>>,
    mut object: Ptr<std_shared_ptr_int_>,
) {
    let _a1 = _a1.as_pointer();
    {
        let __p = ((object).to_any()).reinterpret_cast::<std_shared_ptr_int_>();
        (__p.clone()).write(<std_shared_ptr_int_>::default());
        __p
    };
}
pub fn allocator_traits_construct_13(
    allocator: LvalueRef<CxxAllocator<i32>>,
    mut object: Ptr<i32>,
) {
    let allocator = allocator.as_pointer();
    {
        __allocator_construct_46(
            0_i64,
            LvalueRef::bind((allocator).clone()),
            (object).clone(),
        )
    };
}
pub fn allocator_traits_construct_17(
    allocator: LvalueRef<CxxAllocator<i32>>,
    mut object: Ptr<i32>,
    args: LvalueRef<Const<i32>>,
) {
    let allocator = allocator.as_pointer();
    let args = args.const_cast();
    {
        __allocator_construct_47(
            0_i64,
            LvalueRef::bind((allocator).clone()),
            (object).clone(),
            LvalueRef::bind((args).clone()),
        )
    };
}
pub fn allocator_traits_construct_20(
    allocator: LvalueRef<CxxAllocator<std_shared_ptr_int_>>,
    mut object: Ptr<std_shared_ptr_int_>,
) {
    let allocator = allocator.as_pointer();
    {
        __allocator_construct_48(
            0_i64,
            LvalueRef::bind((allocator).clone()),
            (object).clone(),
        )
    };
}
pub fn __allocator_destroy_49(
    mut _a0: i64,
    _a1: LvalueRef<CxxAllocator<i32>>,
    mut object: Ptr<i32>,
) {
    let _a1 = _a1.as_pointer();
}
pub fn __allocator_destroy_50(
    mut _a0: i64,
    _a1: LvalueRef<CxxAllocator<std_shared_ptr_int_>>,
    mut object: Ptr<std_shared_ptr_int_>,
) {
    let _a1 = _a1.as_pointer();
    {
        <std_shared_ptr_int_ as Destructible>::destroy(LvalueRef::bind((object).clone()))
    };
}
pub fn allocator_traits_destroy_2(allocator: LvalueRef<CxxAllocator<i32>>, mut object: Ptr<i32>) {
    let allocator = allocator.as_pointer();
    {
        __allocator_destroy_49(
            0_i64,
            LvalueRef::bind((allocator).clone()),
            (object).clone(),
        )
    };
}
pub fn allocator_traits_destroy_9(
    allocator: LvalueRef<CxxAllocator<std_shared_ptr_int_>>,
    mut object: Ptr<std_shared_ptr_int_>,
) {
    let allocator = allocator.as_pointer();
    {
        __allocator_destroy_50(
            0_i64,
            LvalueRef::bind((allocator).clone()),
            (object).clone(),
        )
    };
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_is_array_int_ {}
libcc2rs::foreign_struct!(std_is_array_int_);
impl CopyAssignable for std_shared_ptr_int_ {
    fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_shared_ptr_int_::copy_assign is never defined")
    }
}
impl CopyAssignable for std_shared_ptr_intarr2arrarr2arr_ {
    fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_shared_ptr_intarr2arrarr2arr_::copy_assign is never defined")
    }
}
impl MoveAssignable for std_shared_ptr_intarr2arrarr2arr_ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_shared_ptr_intarr2arrarr2arr_::move_assign is never defined")
    }
}
impl CopyAssignable for std_shared_ptr_intarr3arrarr4arr_ {
    fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_shared_ptr_intarr3arrarr4arr_::copy_assign is never defined")
    }
}
impl MoveAssignable for std_shared_ptr_intarr3arrarr4arr_ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_shared_ptr_intarr3arrarr4arr_::move_assign is never defined")
    }
}
impl CopyAssignable for std_shared_ptr_intarrarrarr2arr_ {
    fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_shared_ptr_intarrarrarr2arr_::copy_assign is never defined")
    }
}
impl MoveAssignable for std_shared_ptr_intarrarrarr2arr_ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_shared_ptr_intarrarrarr2arr_::move_assign is never defined")
    }
}
impl CopyAssignable for std_shared_ptr_intarrarrarr5arr_ {
    fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_shared_ptr_intarrarrarr5arr_::copy_assign is never defined")
    }
}
impl MoveAssignable for std_shared_ptr_intarrarrarr5arr_ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_shared_ptr_intarrarrarr5arr_::move_assign is never defined")
    }
}
impl CopyAssignable for std_shared_ptr_std_shared_ptr_int_arr2arrarr2arr_ {
    fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!(
            "std_shared_ptr_std_shared_ptr_int_arr2arrarr2arr_::copy_assign is never defined"
        )
    }
}
impl MoveAssignable for std_shared_ptr_std_shared_ptr_int_arr2arrarr2arr_ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_shared_ptr_std_shared_ptr_int_arr2arrarr2arr_::move_assign is never defined"
        )
    }
}
impl MoveAssignable for std_unique_ptr_intarrarrarr3arr__std_default_delete_intarrarrarr3arr__ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_unique_ptr_intarrarrarr3arr__std_default_delete_intarrarrarr3arr__::move_assign is never defined"
        )
    }
}
impl CopyAssignable for std_weak_ptr_int_ {
    fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_weak_ptr_int_::copy_assign is never defined")
    }
}
impl MoveAssignable for std_weak_ptr_int_ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_weak_ptr_int_::move_assign is never defined")
    }
}
pub fn __cpp2rust_init_globals() {
    let _ = units_24.with(|_| ());
    let _ = units_26.with(|_| ());
    let _ = units_27.with(|_| ());
    let _ = units_28.with(|_| ());
    let _ = units_30.with(|_| ());
}
