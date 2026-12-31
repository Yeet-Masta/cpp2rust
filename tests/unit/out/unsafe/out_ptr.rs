#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_allocator_arg_t {
    __empty: u8,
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
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_type_info {
    name_: *const libc::c_char,
}
impl std_type_info {
    pub unsafe fn constructor_1(this: *mut Self, mut name: *const libc::c_char) {
        (&raw mut (*this).name_).write(name);
    }
    pub unsafe fn name(this: LvalueRef<Const<Self>>) -> *const libc::c_char {
        let this = (this.as_ptr() as *const std_type_info);
        return (*this).name_;
    }
    pub unsafe fn before(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<std_type_info>>,
    ) -> bool {
        let this = (this.as_ptr() as *const std_type_info);
        let other = (other.as_ptr() as *const std_type_info);
        return ((std_type_info::__compare(LvalueRef::bind(this), LvalueRef::bind(other))) < (0));
    }
    pub unsafe fn hash_code(this: LvalueRef<Const<Self>>) -> usize {
        let this = (this.as_ptr() as *const std_type_info);
        let mut hash: usize = (14695981039346656037_u64 as usize);
        {
            let mut c: *const libc::c_char = (*this).name_;
            'loop_: while (((*c) as i32) != (0)) {
                'for_body: {
                    hash = ((((hash) ^ (((*c) as u8) as usize)) as u64)
                        .wrapping_mul((1099511628211_u64 as u64))
                        as usize);
                }
                c.prefix_inc();
            }
        }
        return hash;
    }
    pub unsafe fn operator_eq(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<std_type_info>>,
    ) -> bool {
        let this = (this.as_ptr() as *const std_type_info);
        let other = (other.as_ptr() as *const std_type_info);
        return ((std_type_info::__compare(LvalueRef::bind(this), LvalueRef::bind(other))) == (0));
    }
    unsafe fn __compare(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<std_type_info>>,
    ) -> i32 {
        let this = (this.as_ptr() as *const std_type_info);
        let other = (other.as_ptr() as *const std_type_info);
        let mut a: *const libc::c_char = (*this).name_;
        let mut b: *const libc::c_char = (*other).name_;
        'loop_: while (((*a) as i32) != (0)) && (((*a) as i32) == ((*b) as i32)) {
            a.prefix_inc();
            b.prefix_inc();
        }
        return ((((*a) as u8) as i32) - (((*b) as u8) as i32));
    }
}
pub unsafe fn __invoke_0(f: RvalueRef<FnPtr<Generic>>) {
    let f = (f.as_ptr() as *mut FnPtr<Generic>);
    {
        (*f).spec::<fn()>(0).call();
        return;
    }
}
pub unsafe fn __invoke_1(f: RvalueRef<FnPtr<Generic>>) {
    let f = (f.as_ptr() as *mut FnPtr<Generic>);
    {
        (*f).spec::<fn()>(0).call();
        return;
    }
}
pub unsafe fn __invoke_2(f: RvalueRef<FnPtr<Generic>>, args: LvalueRef<FnPtr<fn(*mut i32)>>) {
    let f = (f.as_ptr() as *mut FnPtr<Generic>);
    let args = (args.as_ptr() as *mut FnPtr<fn(*mut i32)>);
    {
        (*f).spec::<fn(LvalueRef<FnPtr<fn(*mut i32)>>)>(0)
            .call(LvalueRef::bind(args));
        return;
    }
}
impl std___cpp2rust_tuple_elements_0___lambda_at_out_ptr_cpp_26_21__refref_ {
    pub unsafe fn constructor_2_1(
        this: *mut Self,
        mut _a0: std___cpp2rust_elements_tag,
        first: RvalueRef<FnPtr<fn(*mut i32)>>,
    ) {
        let first = (first.as_ptr() as *mut FnPtr<fn(*mut i32)>);
        (&raw mut (*this).__base).write(<std___cpp2rust_tuple_elements_1_>::default());
        (&raw mut (*this).element).write(first);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible)]
pub struct std___cpp2rust_tuple_elements_0___lambda_at_out_ptr_cpp_26_21__refref_ {
    pub __base: std___cpp2rust_tuple_elements_1_,
    pub element: *mut FnPtr<fn(*mut i32)>,
}
impl Upcast<std___cpp2rust_tuple_elements_1_>
    for std___cpp2rust_tuple_elements_0___lambda_at_out_ptr_cpp_26_21__refref_
{
    unsafe fn upcast(
        __p: *mut std___cpp2rust_tuple_elements_0___lambda_at_out_ptr_cpp_26_21__refref_,
    ) -> *mut std___cpp2rust_tuple_elements_1_ {
        (base_ptr!(__p, __base) as *mut std___cpp2rust_tuple_elements_1_)
    }
}
impl Downcast<std___cpp2rust_tuple_elements_0___lambda_at_out_ptr_cpp_26_21__refref_>
    for std___cpp2rust_tuple_elements_1_
{
    unsafe fn downcast(
        __p: *mut std___cpp2rust_tuple_elements_1_,
    ) -> *mut std___cpp2rust_tuple_elements_0___lambda_at_out_ptr_cpp_26_21__refref_ {
        (derived_ptr!(
            __p,
            std___cpp2rust_tuple_elements_0___lambda_at_out_ptr_cpp_26_21__refref_,
            __base
        ) as *mut std___cpp2rust_tuple_elements_0___lambda_at_out_ptr_cpp_26_21__refref_)
    }
}
impl std___cpp2rust_tuple_elements_0___lambda_at_out_ptr_cpp_26_21__refref_ {
    pub unsafe fn constructor_7(
        this: *mut Self,
        _a0: RvalueRef<std___cpp2rust_tuple_elements_0___lambda_at_out_ptr_cpp_26_21__refref_>,
    ) {
        let _a0 = (_a0.as_ptr()
            as *mut std___cpp2rust_tuple_elements_0___lambda_at_out_ptr_cpp_26_21__refref_);
        (&raw mut (*this).__base).write((*_a0).__base);
        (&raw mut (*this).element).write((*_a0).element);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tuple_elements_1_ {
    __empty: u8,
}
impl std___cpp2rust_tuple_elements_1_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default for std___cpp2rust_tuple_elements_1_ {
    fn default() -> Self {
        unsafe { std___cpp2rust_tuple_elements_1_ { __empty: 0 } }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_elements_tag {
    __empty: u8,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_indices__ {
    __empty: u8,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_indices_0_ {
    __empty: u8,
}
pub unsafe fn __cpp2rust_element_3(
    elements: LvalueRef<std___cpp2rust_tuple_elements_0___lambda_at_out_ptr_cpp_26_21__refref_>,
) -> LvalueRef<FnPtr<fn(*mut i32)>> {
    let elements = (elements.as_ptr()
        as *mut std___cpp2rust_tuple_elements_0___lambda_at_out_ptr_cpp_26_21__refref_);
    return LvalueRef::bind((*elements).element);
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_tuple__ {
    __empty: u8,
}
impl std_tuple__ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn swap(this: LvalueRef<Self>, _a0: LvalueRef<std_tuple__>) {
        let this = (this.as_ptr() as *mut std_tuple__);
        let _a0 = (_a0.as_ptr() as *mut std_tuple__);
    }
}
impl Default for std_tuple__ {
    fn default() -> Self {
        unsafe { std_tuple__ { __empty: 0 } }
    }
}
impl std_tuple__lambda_at_out_ptr_cpp_26_21__refref_ {
    pub unsafe fn constructor_3_1(this: *mut Self, values: RvalueRef<FnPtr<fn(*mut i32)>>) {
        let values = (values.as_ptr() as *mut FnPtr<fn(*mut i32)>);
        std___cpp2rust_tuple_elements_0___lambda_at_out_ptr_cpp_26_21__refref_::constructor_2_1(
            &raw mut (*this).__elements,
            <std___cpp2rust_elements_tag>::default(),
            RvalueRef::bind(values),
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_three_way_comparable]
#[derive(CppRecord, Destructible, TriviallyDestructible)]
pub struct std_tuple__lambda_at_out_ptr_cpp_26_21__refref_ {
    pub __elements: std___cpp2rust_tuple_elements_0___lambda_at_out_ptr_cpp_26_21__refref_,
}
impl std_tuple__lambda_at_out_ptr_cpp_26_21__refref_ {
    pub unsafe fn constructor_5(
        this: *mut Self,
        _a0: RvalueRef<std_tuple__lambda_at_out_ptr_cpp_26_21__refref_>,
    ) {
        let _a0 = (_a0.as_ptr() as *mut std_tuple__lambda_at_out_ptr_cpp_26_21__refref_);
        std___cpp2rust_tuple_elements_0___lambda_at_out_ptr_cpp_26_21__refref_::constructor_7(
            &raw mut (*this).__elements,
            RvalueRef::bind(&mut (*_a0).__elements),
        );
    }
}
pub unsafe fn get_4(
    t: LvalueRef<std_tuple__lambda_at_out_ptr_cpp_26_21__refref_>,
) -> LvalueRef<FnPtr<fn(*mut i32)>> {
    let t = (t.as_ptr() as *mut std_tuple__lambda_at_out_ptr_cpp_26_21__refref_);
    return LvalueRef::bind(
        ((__cpp2rust_element_3(LvalueRef::bind(&mut (*t).__elements))).as_ptr()
            as *mut FnPtr<fn(*mut i32)>),
    );
}
pub unsafe fn __cpp2rust_apply_5(
    f: RvalueRef<FnPtr<Generic>>,
    t: LvalueRef<std_tuple__>,
    mut _a2: std___cpp2rust_indices__,
) {
    let f = (f.as_ptr() as *mut FnPtr<Generic>);
    let t = (t.as_ptr() as *mut std_tuple__);
    __invoke_0(RvalueRef::bind(f));
    return;
}
pub unsafe fn __cpp2rust_apply_6(
    f: RvalueRef<FnPtr<Generic>>,
    t: LvalueRef<std_tuple__>,
    mut _a2: std___cpp2rust_indices__,
) {
    let f = (f.as_ptr() as *mut FnPtr<Generic>);
    let t = (t.as_ptr() as *mut std_tuple__);
    __invoke_1(RvalueRef::bind(f));
    return;
}
pub unsafe fn __cpp2rust_apply_7(
    f: RvalueRef<FnPtr<Generic>>,
    t: LvalueRef<std_tuple__lambda_at_out_ptr_cpp_26_21__refref_>,
    mut _a2: std___cpp2rust_indices_0_,
) {
    let f = (f.as_ptr() as *mut FnPtr<Generic>);
    let t = (t.as_ptr() as *mut std_tuple__lambda_at_out_ptr_cpp_26_21__refref_);
    __invoke_2(
        RvalueRef::bind(f),
        LvalueRef::bind(((get_4(LvalueRef::bind(t))).as_ptr() as *mut FnPtr<fn(*mut i32)>)),
    );
    return;
}
pub unsafe fn apply_8(f: RvalueRef<FnPtr<Generic>>, t: LvalueRef<std_tuple__>) {
    let f = (f.as_ptr() as *mut FnPtr<Generic>);
    let t = (t.as_ptr() as *mut std_tuple__);
    __cpp2rust_apply_5(
        RvalueRef::bind(f),
        LvalueRef::bind(t),
        <std___cpp2rust_indices__>::default(),
    );
    return;
}
pub unsafe fn apply_9(f: RvalueRef<FnPtr<Generic>>, t: LvalueRef<std_tuple__>) {
    let f = (f.as_ptr() as *mut FnPtr<Generic>);
    let t = (t.as_ptr() as *mut std_tuple__);
    __cpp2rust_apply_6(
        RvalueRef::bind(f),
        LvalueRef::bind(t),
        <std___cpp2rust_indices__>::default(),
    );
    return;
}
pub unsafe fn apply_10(
    f: RvalueRef<FnPtr<Generic>>,
    t: LvalueRef<std_tuple__lambda_at_out_ptr_cpp_26_21__refref_>,
) {
    let f = (f.as_ptr() as *mut FnPtr<Generic>);
    let t = (t.as_ptr() as *mut std_tuple__lambda_at_out_ptr_cpp_26_21__refref_);
    __cpp2rust_apply_7(
        RvalueRef::bind(f),
        LvalueRef::bind(t),
        <std___cpp2rust_indices_0_>::default(),
    );
    return;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_default_delete_int_ {
    __empty: u8,
}
impl std_default_delete_int_ {
    pub unsafe fn operator_call(this: LvalueRef<Const<Self>>, mut p: *mut i32) {
        let this = (this.as_ptr() as *const std_default_delete_int_);
        const _: () = assert!(true, "!is_void<T>::value");;
        const _: () = assert!(
            ((::std::mem::size_of::<i32>()) > (0_usize)),
            "sizeof(T) > 0"
        );;
        {
            let __p = p;
            if !__p.is_null() {
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___unique_ptr_data_int_ptr__std_default_delete_int___true_ {
    pub pointer_: *mut i32,
}
impl std___unique_ptr_data_int_ptr__std_default_delete_int___true_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn __destroy(this: LvalueRef<Self>, mut p: *mut i32) {
        let this =
            (this.as_ptr() as *mut std___unique_ptr_data_int_ptr__std_default_delete_int___true_);
        let mut deleter: std_default_delete_int_ = <std_default_delete_int_>::default();
        std_default_delete_int_::operator_call(LvalueRef::bind(&raw const deleter), p);
    }
    pub unsafe fn __reset(this: LvalueRef<Self>, mut p: *mut i32) {
        let this =
            (this.as_ptr() as *mut std___unique_ptr_data_int_ptr__std_default_delete_int___true_);
        let mut old: *mut i32 = (*this).pointer_;
        (*this).pointer_ = p;
        if !((old).is_null()) {
            std___unique_ptr_data_int_ptr__std_default_delete_int___true_::__destroy(
                LvalueRef::bind(this),
                old,
            );
        }
    }
}
impl Default for std___unique_ptr_data_int_ptr__std_default_delete_int___true_ {
    fn default() -> Self {
        unsafe {
            std___unique_ptr_data_int_ptr__std_default_delete_int___true_ {
                pointer_: std::ptr::null_mut(),
            }
        }
    }
}
impl std_unique_ptr_int__std_default_delete_int__ {
    pub unsafe fn constructor_1_1(this: *mut Self) {
        (&raw mut (*this).data_)
            .write(<std___unique_ptr_data_int_ptr__std_default_delete_int___true_>::default());
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_three_way_comparable]
#[derive(CppRecord)]
pub struct std_unique_ptr_int__std_default_delete_int__ {
    data_: std___unique_ptr_data_int_ptr__std_default_delete_int___true_,
}
impl std_unique_ptr_int__std_default_delete_int__ {
    pub unsafe fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<i32> {
        let this = (this.as_ptr() as *const std_unique_ptr_int__std_default_delete_int__);
        return LvalueRef::bind(&mut (*(*this).data_.pointer_));
    }
    pub unsafe fn release(this: LvalueRef<Self>) -> *mut i32 {
        let this = (this.as_ptr() as *mut std_unique_ptr_int__std_default_delete_int__);
        let mut p: *mut i32 = (*this).data_.pointer_;
        (*this).data_.pointer_ = std::ptr::null_mut();
        return p;
    }
    pub unsafe fn reset(this: LvalueRef<Self>, mut p: *mut i32) {
        let this = (this.as_ptr() as *mut std_unique_ptr_int__std_default_delete_int__);
        std___unique_ptr_data_int_ptr__std_default_delete_int___true_::__reset(
            LvalueRef::bind(&raw mut (*this).data_),
            p,
        );
    }
}
impl Destructible for std_unique_ptr_int__std_default_delete_int__ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std_unique_ptr_int__std_default_delete_int__);
        if !(((*this).data_.pointer_).is_null()) {
            ({
                let _p: *mut i32 = (*this).data_.pointer_;
                std___unique_ptr_data_int_ptr__std_default_delete_int___true_::__destroy(
                    LvalueRef::bind(&raw mut (*this).data_),
                    _p,
                )
            });
        }
        (*this).data_.pointer_ = std::ptr::null_mut();
    }
}
impl std_shared_ptr_int_ {
    pub unsafe fn constructor_4_1(
        this: *mut Self,
        mut p: *mut i32,
        mut deleter: FnPtr<fn(*mut i32)>,
    ) {
        (&raw mut (*this).pointer_).write(p);
        (&raw mut (*this).block_).write((base_ptr!({ let __p: *mut std___deleter_block_int_ptr___lambda_at_out_ptr_cpp_26_21__  = Box::leak(Box::new(<std___deleter_block_int_ptr___lambda_at_out_ptr_cpp_26_21__ >::zero_init())); std___deleter_block_int_ptr___lambda_at_out_ptr_cpp_26_21__::constructor_1(__p, p , LvalueRef::bind(& mut deleter )) ;
__p } , __base) as *mut std___control_block ) );
        std_shared_ptr_int_::__share_this_44_int(LvalueRef::bind(this), p);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(CppRecord)]
pub struct std_shared_ptr_int_ {
    pointer_: *mut i32,
    block_: *mut std___control_block,
}
impl std_shared_ptr_int_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn swap(this: LvalueRef<Self>, other: LvalueRef<std_shared_ptr_int_>) {
        let this = (this.as_ptr() as *mut std_shared_ptr_int_);
        let other = (other.as_ptr() as *mut std_shared_ptr_int_);
        swap(
            (&mut (*this).pointer_).bind_lvalue(),
            (&mut (*other).pointer_).bind_lvalue(),
        );
        swap(
            (&mut (*this).block_).bind_lvalue(),
            (&mut (*other).block_).bind_lvalue(),
        );
    }
    pub unsafe fn reset(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std_shared_ptr_int_);
        {
            temporary!(__tmp_0: std_shared_ptr_int_ = ZeroInitialization::zero_init());
            std_shared_ptr_int_::swap(
                LvalueRef::bind(&mut (*(temporary!(__tmp_0 = <std_shared_ptr_int_>::default())))),
                LvalueRef::bind(&mut (*this)),
            )
        };
    }
    pub unsafe fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<i32> {
        let this = (this.as_ptr() as *const std_shared_ptr_int_);
        return LvalueRef::bind(&mut (*(*this).pointer_));
    }
    pub unsafe fn reset_27_int_class__lambda_at_out_ptr_cpp_26_21__void(
        this: LvalueRef<Self>,
        mut p: *mut i32,
        mut deleter: FnPtr<fn(*mut i32)>,
    ) {
        let this = (this.as_ptr() as *mut std_shared_ptr_int_);
        {
            temporary!(__tmp_1: std_shared_ptr_int_ = ZeroInitialization::zero_init());
            std_shared_ptr_int_::swap(
                LvalueRef::bind(
                    &mut (*(temporary!(
                        __tmp_1,
                        std_shared_ptr_int_::constructor_4_1(
                            &raw mut __tmp_1,
                            p,
                            deleter.move_from()
                        )
                    ))),
                ),
                LvalueRef::bind(&mut (*this)),
            )
        };
    }
    unsafe fn __share_43_int_struct_std_integral_constant__Bool__false_(
        this: LvalueRef<Self>,
        mut _a0: *mut i32,
        mut _a1: FalseType,
        mut _a2: i64,
    ) {
        let this = (this.as_ptr() as *mut std_shared_ptr_int_);
    }
    unsafe fn __share_this_44_int(this: LvalueRef<Self>, mut p: *mut i32) {
        let this = (this.as_ptr() as *mut std_shared_ptr_int_);
        std_shared_ptr_int_::__share_43_int_struct_std_integral_constant__Bool__false_(
            LvalueRef::bind(this),
            p,
            FalseType,
            0_i64,
        );
    }
}
impl Destructible for std_shared_ptr_int_ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std_shared_ptr_int_);
        std___control_block::release((*this).block_);
    }
}
impl Default for std_shared_ptr_int_ {
    fn default() -> Self {
        unsafe {
            std_shared_ptr_int_ {
                pointer_: std::ptr::null_mut(),
                block_: std::ptr::null_mut(),
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct std___control_block {
    pub __vptr: VPtr<std___control_block_VTable>,
    pub uses: i64,
    pub weak_uses: i64,
}
pub struct std___control_block_VTable {
    pub __type: TypeInfo,
    pub __cast: unsafe fn(*mut std___control_block, ::std::any::TypeId) -> *mut (),
    pub __delete: unsafe fn(*mut std___control_block),
    pub __destroy: unsafe fn(*mut std___control_block),
    pub dispose: unsafe fn(LvalueRef<std___control_block>),
    pub deleter: unsafe fn(
        LvalueRef<std___control_block>,
        LvalueRef<Const<std_type_info>>,
    ) -> *mut ::libc::c_void,
}
impl std___control_block {
    const __VTABLE_0: std___control_block_VTable = std___control_block_VTable {
        __type: TypeInfo::of::<std___control_block>(c"St15__control_block"),
        __cast: |__this, __type| unsafe {
            let __p = __this;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std___control_block>() {
                return __p.cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |_| pure_virtual_call(),
        __destroy: |_| pure_virtual_call(),
        dispose: |__this| pure_virtual_call(),
        deleter: |__this, __a0| unsafe {
            std___control_block::deleter(
                LvalueRef::bind((__this.as_ptr() as *mut std___control_block)),
                __a0,
            )
        },
    };
    pub unsafe fn dispose_virtual(this: LvalueRef<std___control_block>) {
        let __f = (*(this.as_ptr() as *mut std___control_block))
            .__vptr
            .get()
            .dispose;
        __f(this)
    }
    pub unsafe fn deleter_virtual(
        this: LvalueRef<std___control_block>,
        __a0: LvalueRef<Const<std_type_info>>,
    ) -> *mut ::libc::c_void {
        let __f = (*(this.as_ptr() as *mut std___control_block))
            .__vptr
            .get()
            .deleter;
        __f(this, __a0)
    }
}
impl Polymorphic for std___control_block {
    unsafe fn dynamic_cast<__D: 'static>(__p: *mut std___control_block) -> *mut __D {
        if __p.is_null() {
            return ::std::ptr::null_mut();
        }
        let __p = (__p as *mut std___control_block);
        let __f = (*__p).__vptr.get().__cast;
        __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D
    }
}
impl std___control_block {
    unsafe fn delete_virtual(__p: *mut std___control_block) {
        let __p = (__p as *mut std___control_block);
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std___control_block {
    unsafe fn destroy_virtual(this: LvalueRef<std___control_block>) {
        let __p = (this.as_ptr() as *mut std___control_block);
        let __p = (__p as *mut std___control_block);
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std___control_block {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).__vptr).write(VPtr::new(&std___control_block::__VTABLE_0));
        (&raw mut (*this).uses).write(1_i64);
        (&raw mut (*this).weak_uses).write(1_i64);
    }
    pub unsafe fn deleter(
        this: LvalueRef<Self>,
        _a0: LvalueRef<Const<std_type_info>>,
    ) -> *mut ::libc::c_void {
        let this = (this.as_ptr() as *mut std___control_block);
        let _a0 = (_a0.as_ptr() as *const std_type_info);
        return std::ptr::null_mut();
    }
    pub unsafe fn acquire(mut block: *mut std___control_block) {
        if !((block).is_null()) {
            (*block).uses = (((*block).uses) + (1_i64));
        }
    }
    pub unsafe fn release(mut block: *mut std___control_block) {
        if !((block).is_null()) {
            (*block).uses = (((*block).uses) - (1_i64));
            if (((*block).uses) == (0_i64)) {
                std___control_block::dispose_virtual(LvalueRef::bind(&raw mut (*block)));
                std___control_block::release_weak(block);
            }
        }
    }
    pub unsafe fn acquire_weak(mut block: *mut std___control_block) {
        if !((block).is_null()) {
            (*block).weak_uses = (((*block).weak_uses) + (1_i64));
        }
    }
    pub unsafe fn release_weak(mut block: *mut std___control_block) {
        if !((block).is_null()) {
            (*block).weak_uses = (((*block).weak_uses) - (1_i64));
            if (((*block).weak_uses) == (0_i64)) {
                {
                    let __p = block;
                    if !__p.is_null() {
                        let __p = (__p as *mut std___control_block);
                        let __f = (*__p).__vptr.get().__delete;
                        __f(__p);
                    }
                };
            }
        }
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: LvalueRef<Const<std___control_block>>) {
        let _a0 = (_a0.as_ptr() as *const std___control_block);
        (&raw mut (*this).__vptr).write(VPtr::new(&std___control_block::__VTABLE_0));
        (&raw mut (*this).uses).write((*_a0).uses);
        (&raw mut (*this).weak_uses).write((*_a0).weak_uses);
    }
}
impl Destructible for std___control_block {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std___control_block);
        (&raw mut (*this).__vptr).write(VPtr::new(&std___control_block::__VTABLE_0));
    }
    unsafe fn delete_object(this: *mut Self) {
        Self::delete_virtual(this)
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
pub struct std___deleter_block_int_ptr___lambda_at_out_ptr_cpp_26_21__ {
    pub __base: std___control_block,
    pointer_: *mut i32,
    deleter_: FnPtr<fn(*mut i32)>,
}
impl std___deleter_block_int_ptr___lambda_at_out_ptr_cpp_26_21__ {
    const __VTABLE_0: std___control_block_VTable = std___control_block_VTable {
        __type: TypeInfo::of::<std___deleter_block_int_ptr___lambda_at_out_ptr_cpp_26_21__>(
            c"St15__deleter_blockIPiZ4mainE3$_0E",
        ),
        __cast: |__this, __type| unsafe {
            let __p = (derived_ptr!(
                __this,
                std___deleter_block_int_ptr___lambda_at_out_ptr_cpp_26_21__,
                __base
            )
                as *mut std___deleter_block_int_ptr___lambda_at_out_ptr_cpp_26_21__);
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type
                == ::std::any::TypeId::of::<
                    std___deleter_block_int_ptr___lambda_at_out_ptr_cpp_26_21__,
                >()
            {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std___control_block>() {
                return (base_ptr!(__p, __base) as *mut std___control_block).cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = (derived_ptr!(
                __this,
                std___deleter_block_int_ptr___lambda_at_out_ptr_cpp_26_21__,
                __base
            )
                as *mut std___deleter_block_int_ptr___lambda_at_out_ptr_cpp_26_21__);
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = (derived_ptr!(
                __this,
                std___deleter_block_int_ptr___lambda_at_out_ptr_cpp_26_21__,
                __base
            )
                as *mut std___deleter_block_int_ptr___lambda_at_out_ptr_cpp_26_21__);
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        dispose: |__this| unsafe {
            std___deleter_block_int_ptr___lambda_at_out_ptr_cpp_26_21__::dispose(LvalueRef::bind(
                (derived_ptr!(
                    (__this.as_ptr() as *mut std___control_block),
                    std___deleter_block_int_ptr___lambda_at_out_ptr_cpp_26_21__,
                    __base
                )
                    as *mut std___deleter_block_int_ptr___lambda_at_out_ptr_cpp_26_21__),
            ))
        },
        deleter: |__this, __a0| unsafe {
            std___deleter_block_int_ptr___lambda_at_out_ptr_cpp_26_21__::deleter(
                LvalueRef::bind(
                    (derived_ptr!(
                        (__this.as_ptr() as *mut std___control_block),
                        std___deleter_block_int_ptr___lambda_at_out_ptr_cpp_26_21__,
                        __base
                    )
                        as *mut std___deleter_block_int_ptr___lambda_at_out_ptr_cpp_26_21__),
                ),
                __a0,
            )
        },
    };
    pub unsafe fn dispose_virtual(
        this: LvalueRef<std___deleter_block_int_ptr___lambda_at_out_ptr_cpp_26_21__>,
    ) {
        std___control_block::dispose_virtual(LvalueRef::bind(
            (base_ptr!(
                (this.as_ptr() as *mut std___deleter_block_int_ptr___lambda_at_out_ptr_cpp_26_21__),
                __base
            ) as *mut std___control_block),
        ))
    }
    pub unsafe fn deleter_virtual(
        this: LvalueRef<std___deleter_block_int_ptr___lambda_at_out_ptr_cpp_26_21__>,
        __a0: LvalueRef<Const<std_type_info>>,
    ) -> *mut ::libc::c_void {
        std___control_block::deleter_virtual(
            LvalueRef::bind(
                (base_ptr!(
                    (this.as_ptr()
                        as *mut std___deleter_block_int_ptr___lambda_at_out_ptr_cpp_26_21__),
                    __base
                ) as *mut std___control_block),
            ),
            __a0,
        )
    }
}
impl Upcast<std___control_block> for std___deleter_block_int_ptr___lambda_at_out_ptr_cpp_26_21__ {
    unsafe fn upcast(
        __p: *mut std___deleter_block_int_ptr___lambda_at_out_ptr_cpp_26_21__,
    ) -> *mut std___control_block {
        (base_ptr!(__p, __base) as *mut std___control_block)
    }
}
impl Downcast<std___deleter_block_int_ptr___lambda_at_out_ptr_cpp_26_21__> for std___control_block {
    unsafe fn downcast(
        __p: *mut std___control_block,
    ) -> *mut std___deleter_block_int_ptr___lambda_at_out_ptr_cpp_26_21__ {
        (derived_ptr!(
            __p,
            std___deleter_block_int_ptr___lambda_at_out_ptr_cpp_26_21__,
            __base
        ) as *mut std___deleter_block_int_ptr___lambda_at_out_ptr_cpp_26_21__)
    }
}
impl Polymorphic for std___deleter_block_int_ptr___lambda_at_out_ptr_cpp_26_21__ {
    unsafe fn dynamic_cast<__D: 'static>(
        __p: *mut std___deleter_block_int_ptr___lambda_at_out_ptr_cpp_26_21__,
    ) -> *mut __D {
        if __p.is_null() {
            return ::std::ptr::null_mut();
        }
        let __p = (base_ptr!(__p, __base) as *mut std___control_block);
        let __f = (*__p).__vptr.get().__cast;
        __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D
    }
}
impl std___deleter_block_int_ptr___lambda_at_out_ptr_cpp_26_21__ {
    unsafe fn delete_virtual(
        __p: *mut std___deleter_block_int_ptr___lambda_at_out_ptr_cpp_26_21__,
    ) {
        let __p = (base_ptr!(__p, __base) as *mut std___control_block);
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std___deleter_block_int_ptr___lambda_at_out_ptr_cpp_26_21__ {
    unsafe fn destroy_virtual(
        this: LvalueRef<std___deleter_block_int_ptr___lambda_at_out_ptr_cpp_26_21__>,
    ) {
        let __p =
            (this.as_ptr() as *mut std___deleter_block_int_ptr___lambda_at_out_ptr_cpp_26_21__);
        let __p = (base_ptr!(__p, __base) as *mut std___control_block);
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std___deleter_block_int_ptr___lambda_at_out_ptr_cpp_26_21__ {
    pub unsafe fn constructor_1(
        this: *mut Self,
        mut p: *mut i32,
        deleter: LvalueRef<FnPtr<fn(*mut i32)>>,
    ) {
        let deleter = (deleter.as_ptr() as *mut FnPtr<fn(*mut i32)>);
        std___control_block::constructor_1(&raw mut (*this).__base);
        (&raw mut (*this).__base.__vptr).write(VPtr::new(
            &std___deleter_block_int_ptr___lambda_at_out_ptr_cpp_26_21__::__VTABLE_0,
        ));
        (&raw mut (*this).pointer_).write(p);
        (&raw mut (*this).deleter_).write((*deleter).move_from());
    }
    pub unsafe fn dispose(this: LvalueRef<Self>) {
        let this =
            (this.as_ptr() as *mut std___deleter_block_int_ptr___lambda_at_out_ptr_cpp_26_21__);
        ({
            let _p: *mut i32 = (*this).pointer_;
            (*this).deleter_.call(_p)
        });
    }
    pub unsafe fn deleter(
        this: LvalueRef<Self>,
        type_: LvalueRef<Const<std_type_info>>,
    ) -> *mut ::libc::c_void {
        let this =
            (this.as_ptr() as *mut std___deleter_block_int_ptr___lambda_at_out_ptr_cpp_26_21__);
        let type_ = (type_.as_ptr() as *const std_type_info);
        return if std_type_info::operator_eq(
            LvalueRef::bind(&raw const (*type_)),
            LvalueRef::bind(
                ((type_info_of_11(c"Z4mainE3$_0".as_ptr())).as_ptr() as *const std_type_info),
            ),
        ) {
            ((&mut (*this).deleter_) as *mut _ as *mut ::libc::c_void)
        } else {
            std::ptr::null_mut()
        };
    }
    pub unsafe fn constructor_3(
        this: *mut Self,
        _a0: LvalueRef<Const<std___deleter_block_int_ptr___lambda_at_out_ptr_cpp_26_21__>>,
    ) {
        let _a0 =
            (_a0.as_ptr() as *const std___deleter_block_int_ptr___lambda_at_out_ptr_cpp_26_21__);
        std___control_block::constructor_3(
            &raw mut (*this).__base,
            LvalueRef::bind(&(*_a0).__base),
        );
        (&raw mut (*this).__base.__vptr).write(VPtr::new(
            &std___deleter_block_int_ptr___lambda_at_out_ptr_cpp_26_21__::__VTABLE_0,
        ));
        (&raw mut (*this).pointer_).write((*_a0).pointer_);
        (&raw mut (*this).deleter_).write((*_a0).deleter_.copy_from());
    }
    pub unsafe fn constructor_4(
        this: *mut Self,
        _a0: RvalueRef<std___deleter_block_int_ptr___lambda_at_out_ptr_cpp_26_21__>,
    ) {
        let _a0 =
            (_a0.as_ptr() as *mut std___deleter_block_int_ptr___lambda_at_out_ptr_cpp_26_21__);
        std___control_block::constructor_3(
            &raw mut (*this).__base,
            LvalueRef::bind(&mut (*_a0).__base),
        );
        (&raw mut (*this).__base.__vptr).write(VPtr::new(
            &std___deleter_block_int_ptr___lambda_at_out_ptr_cpp_26_21__::__VTABLE_0,
        ));
        (&raw mut (*this).pointer_).write((*_a0).pointer_);
        (&raw mut (*this).deleter_).write((*_a0).deleter_.move_from());
    }
}
impl std_shared_ptr_int_ {}
#[repr(C)]
#[derive(TypeTraits, CppRecord)]
pub struct std_out_ptr_t_std_unique_ptr_int__std_default_delete_int____int_ptr_ {
    smart_: *mut std_unique_ptr_int__std_default_delete_int__,
    args_: std_tuple__,
    pointer_: *mut i32,
}
impl std_out_ptr_t_std_unique_ptr_int__std_default_delete_int____int_ptr_ {
    pub unsafe fn constructor_1(
        this: *mut Self,
        smart: LvalueRef<std_unique_ptr_int__std_default_delete_int__>,
    ) {
        let smart = (smart.as_ptr() as *mut std_unique_ptr_int__std_default_delete_int__);
        (&raw mut (*this).smart_).write(smart);
        (&raw mut (*this).args_).write(<std_tuple__>::default());
        (&raw mut (*this).pointer_).write(std::ptr::null_mut());
        {
            std_unique_ptr_int__std_default_delete_int__::reset(
                LvalueRef::bind(&raw mut (*smart)),
                std::ptr::null_mut(),
            );
        }
    }
    pub unsafe fn to_pmutpmuti32(this: LvalueRef<Const<Self>>) -> *mut *mut i32 {
        let this = (this.as_ptr()
            as *const std_out_ptr_t_std_unique_ptr_int__std_default_delete_int____int_ptr_);
        return ((&raw const (*this).pointer_).cast_mut());
    }
}
impl Destructible for std_out_ptr_t_std_unique_ptr_int__std_default_delete_int____int_ptr_ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr()
            as *mut std_out_ptr_t_std_unique_ptr_int__std_default_delete_int____int_ptr_);
        if !(((*this).pointer_).is_null()) {
            {
                temporary!(__tmp_2: FnPtr<Generic> = ZeroInitialization::zero_init());
                ({
                    temporary!(
                        __tmp_2 = lambda!(
                            Generic,
                            {
                                let this_ : *mut std_out_ptr_t_std_unique_ptr_int__std_default_delete_int____int_ptr_ = this ;
                            },
                            || {
                                ({
                                    let _smart: *mut std_unique_ptr_int__std_default_delete_int__ =
                                        (*this_).smart_;
                                    let _pointer: *mut i32 = (*this_).pointer_;
                                    __store_pointer_12(LvalueRef::bind(_smart), _pointer)
                                });
                            }
                        )
                    );
                    let _t: *mut std_tuple__ = &mut (*this).args_;
                    apply_8(RvalueRef::bind(&mut __tmp_2), LvalueRef::bind(_t))
                })
            };
        }
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord)]
pub struct std_out_ptr_t_std_shared_ptr_int___int_ptr___lambda_at_out_ptr_cpp_26_21__refref_ {
    smart_: *mut std_shared_ptr_int_,
    args_: std_tuple__lambda_at_out_ptr_cpp_26_21__refref_,
    pointer_: *mut i32,
}
impl std_out_ptr_t_std_shared_ptr_int___int_ptr___lambda_at_out_ptr_cpp_26_21__refref_ {
    pub unsafe fn constructor_1(
        this: *mut Self,
        smart: LvalueRef<std_shared_ptr_int_>,
        args: RvalueRef<FnPtr<fn(*mut i32)>>,
    ) {
        let smart = (smart.as_ptr() as *mut std_shared_ptr_int_);
        let args = (args.as_ptr() as *mut FnPtr<fn(*mut i32)>);
        (&raw mut (*this).smart_).write(smart);
        std_tuple__lambda_at_out_ptr_cpp_26_21__refref_::constructor_3_1(
            &raw mut (*this).args_,
            RvalueRef::bind(args),
        );
        (&raw mut (*this).pointer_).write(std::ptr::null_mut());
        {
            std_shared_ptr_int_::reset(LvalueRef::bind(&raw mut (*smart)));
        }
    }
    pub unsafe fn to_pmutpmuti32(this: LvalueRef<Const<Self>>) -> *mut *mut i32 {
        let this = (this.as_ptr() as *const std_out_ptr_t_std_shared_ptr_int___int_ptr___lambda_at_out_ptr_cpp_26_21__refref_ );
        return ((&raw const (*this).pointer_).cast_mut());
    }
}
impl Destructible
    for std_out_ptr_t_std_shared_ptr_int___int_ptr___lambda_at_out_ptr_cpp_26_21__refref_
{
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std_out_ptr_t_std_shared_ptr_int___int_ptr___lambda_at_out_ptr_cpp_26_21__refref_ );
        if !(((*this).pointer_).is_null()) {
            {
                temporary!(__tmp_3: FnPtr<Generic> = ZeroInitialization::zero_init());
                ({
                    temporary!(
                        __tmp_3 = lambda!(
                            Generic,
                            {
                                let this_ : *mut std_out_ptr_t_std_shared_ptr_int___int_ptr___lambda_at_out_ptr_cpp_26_21__refref_ = this ;
                            },
                            |args: LvalueRef<FnPtr<fn(*mut i32)>>| {
                                let args = (args.as_ptr() as *mut FnPtr<fn(*mut i32)>);
                                ({
                                    let _smart: *mut std_shared_ptr_int_ = (*this_).smart_;
                                    let _pointer: *mut i32 = (*this_).pointer_;
                                    __store_pointer_13(
                                        LvalueRef::bind(_smart),
                                        _pointer,
                                        LvalueRef::bind(args),
                                    )
                                });
                            }
                        )
                    );
                    let _t: *mut std_tuple__lambda_at_out_ptr_cpp_26_21__refref_ =
                        &mut (*this).args_;
                    apply_10(RvalueRef::bind(&mut __tmp_3), LvalueRef::bind(_t))
                })
            };
        }
    }
}
pub unsafe fn __store_pointer_12(
    smart: LvalueRef<std_unique_ptr_int__std_default_delete_int__>,
    mut pointer: *mut i32,
) {
    let smart = (smart.as_ptr() as *mut std_unique_ptr_int__std_default_delete_int__);
    {
        std_unique_ptr_int__std_default_delete_int__::reset(
            LvalueRef::bind(&raw mut (*smart)),
            (pointer as *mut i32),
        );
    }
}
pub unsafe fn __store_pointer_13(
    smart: LvalueRef<std_shared_ptr_int_>,
    mut pointer: *mut i32,
    args: LvalueRef<FnPtr<fn(*mut i32)>>,
) {
    let smart = (smart.as_ptr() as *mut std_shared_ptr_int_);
    let args = (args.as_ptr() as *mut FnPtr<fn(*mut i32)>);
    {
        std_shared_ptr_int_::reset_27_int_class__lambda_at_out_ptr_cpp_26_21__void(
            LvalueRef::bind(&raw mut (*smart)),
            (pointer as *mut i32),
            (*args).move_from(),
        );
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord)]
pub struct std_inout_ptr_t_std_unique_ptr_int__std_default_delete_int____int_ptr_ {
    smart_: *mut std_unique_ptr_int__std_default_delete_int__,
    args_: std_tuple__,
    pointer_: *mut i32,
}
impl std_inout_ptr_t_std_unique_ptr_int__std_default_delete_int____int_ptr_ {
    pub unsafe fn constructor_1(
        this: *mut Self,
        smart: LvalueRef<std_unique_ptr_int__std_default_delete_int__>,
    ) {
        let smart = (smart.as_ptr() as *mut std_unique_ptr_int__std_default_delete_int__);
        (&raw mut (*this).smart_).write(smart);
        (&raw mut (*this).args_).write(<std_tuple__>::default());
        (&raw mut (*this).pointer_).write(std::ptr::null_mut());
        {
            (*this).pointer_ = std_unique_ptr_int__std_default_delete_int__::release(
                LvalueRef::bind(&raw mut (*smart)),
            );
        }
    }
    pub unsafe fn to_pmutpmuti32(this: LvalueRef<Const<Self>>) -> *mut *mut i32 {
        let this = (this.as_ptr()
            as *const std_inout_ptr_t_std_unique_ptr_int__std_default_delete_int____int_ptr_);
        return ((&raw const (*this).pointer_).cast_mut());
    }
}
impl Destructible for std_inout_ptr_t_std_unique_ptr_int__std_default_delete_int____int_ptr_ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr()
            as *mut std_inout_ptr_t_std_unique_ptr_int__std_default_delete_int____int_ptr_);
        if !(((*this).pointer_).is_null()) {
            {
                temporary!(__tmp_4: FnPtr<Generic> = ZeroInitialization::zero_init());
                ({
                    temporary!(
                        __tmp_4 = lambda!(
                            Generic,
                            {
                                let this_ : *mut std_inout_ptr_t_std_unique_ptr_int__std_default_delete_int____int_ptr_ = this ;
                            },
                            || {
                                ({
                                    let _smart: *mut std_unique_ptr_int__std_default_delete_int__ =
                                        (*this_).smart_;
                                    let _pointer: *mut i32 = (*this_).pointer_;
                                    __store_pointer_12(LvalueRef::bind(_smart), _pointer)
                                });
                            }
                        )
                    );
                    let _t: *mut std_tuple__ = &mut (*this).args_;
                    apply_9(RvalueRef::bind(&mut __tmp_4), LvalueRef::bind(_t))
                })
            };
        }
    }
}
pub unsafe fn out_ptr_14(
    __return: *mut std_out_ptr_t_std_unique_ptr_int__std_default_delete_int____int_ptr_,
    smart: LvalueRef<std_unique_ptr_int__std_default_delete_int__>,
) {
    let smart = (smart.as_ptr() as *mut std_unique_ptr_int__std_default_delete_int__);
    std_out_ptr_t_std_unique_ptr_int__std_default_delete_int____int_ptr_::constructor_1(
        __return,
        LvalueRef::bind(smart),
    );
    return;
}
pub unsafe fn out_ptr_15(
    __return: *mut std_out_ptr_t_std_shared_ptr_int___int_ptr___lambda_at_out_ptr_cpp_26_21__refref_,
    smart: LvalueRef<std_shared_ptr_int_>,
    args: RvalueRef<FnPtr<fn(*mut i32)>>,
) {
    let smart = (smart.as_ptr() as *mut std_shared_ptr_int_);
    let args = (args.as_ptr() as *mut FnPtr<fn(*mut i32)>);
    std_out_ptr_t_std_shared_ptr_int___int_ptr___lambda_at_out_ptr_cpp_26_21__refref_::constructor_1(__return, LvalueRef::bind(smart ), RvalueRef::bind(args )) ;
    return;
}
pub unsafe fn inout_ptr_16(
    __return: *mut std_inout_ptr_t_std_unique_ptr_int__std_default_delete_int____int_ptr_,
    smart: LvalueRef<std_unique_ptr_int__std_default_delete_int__>,
) {
    let smart = (smart.as_ptr() as *mut std_unique_ptr_int__std_default_delete_int__);
    std_inout_ptr_t_std_unique_ptr_int__std_default_delete_int____int_ptr_::constructor_1(
        __return,
        LvalueRef::bind(smart),
    );
    return;
}
pub unsafe fn open_17(mut out: *mut *mut i32, mut v: i32) -> i32 {
    (*out) = (Box::leak(Box::new(v)) as *mut i32);
    return 0;
}
pub unsafe fn change_18(mut p: *mut *mut i32) -> i32 {
    {
        let __p = (*p);
        if !__p.is_null() {
            ::std::mem::drop(Box::from_raw(__p))
        }
    };
    (*p) = (Box::leak(Box::new(9)) as *mut i32);
    return 0;
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    object!(
        u,
        std_unique_ptr_int__std_default_delete_int__::constructor_1_1()
    );
    {
        temporary!(__tmp_5: std_out_ptr_t_std_unique_ptr_int__std_default_delete_int____int_ptr_ = ZeroInitialization::zero_init());
        open_17(
            std_out_ptr_t_std_unique_ptr_int__std_default_delete_int____int_ptr_::to_pmutpmuti32(
                LvalueRef::bind(
                    &(*(temporary!(
                        __tmp_5,
                        out_ptr_14(&raw mut __tmp_5, LvalueRef::bind(&mut u),)
                    ))),
                ),
            ),
            4,
        )
    };
    libc::printf(
        c"%d\n".as_ptr() as *const libc::c_char,
        (*((std_unique_ptr_int__std_default_delete_int__::operator_deref(LvalueRef::bind(
            &raw const u,
        )))
        .as_ptr() as *mut i32)),
    );
    {
        temporary!(__tmp_6: std_inout_ptr_t_std_unique_ptr_int__std_default_delete_int____int_ptr_ = ZeroInitialization::zero_init());
        change_18(
            std_inout_ptr_t_std_unique_ptr_int__std_default_delete_int____int_ptr_::to_pmutpmuti32(
                LvalueRef::bind(
                    &(*(temporary!(
                        __tmp_6,
                        inout_ptr_16(&raw mut __tmp_6, LvalueRef::bind(&mut u),)
                    ))),
                ),
            ),
        )
    };
    libc::printf(
        c"%d\n".as_ptr() as *const libc::c_char,
        (*((std_unique_ptr_int__std_default_delete_int__::operator_deref(LvalueRef::bind(
            &raw const u,
        )))
        .as_ptr() as *mut i32)),
    );
    let mut s: std_shared_ptr_int_ = <std_shared_ptr_int_>::default();
    let _dtor_s = DestroyGuard::new(&raw mut s);
    {
        temporary!(__tmp_8: FnPtr<fn(*mut i32 ,)> = ZeroInitialization::zero_init());
        temporary!(__tmp_7: std_out_ptr_t_std_shared_ptr_int___int_ptr___lambda_at_out_ptr_cpp_26_21__refref_ = ZeroInitialization::zero_init());
        open_17 ( std_out_ptr_t_std_shared_ptr_int___int_ptr___lambda_at_out_ptr_cpp_26_21__refref_::to_pmutpmuti32 ( LvalueRef::bind(& ( * (temporary!(__tmp_7, ( { temporary!(__tmp_8 = FnPtr::<fn(*mut i32 ,)>::new ( | mut p : *mut i32 , | { unsafe { libc::puts((c"del" .as_ptr() )) ;
{ let __p = p ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(__p)) } } ;
} } ) ); out_ptr_15 ( &raw mut __tmp_7 , LvalueRef ::bind ( & mut s ) , RvalueRef ::bind ( & mut __tmp_8 ) , ) } ) ) ) ) ) , ) , 5 , )
    };
    libc::printf(
        c"%d\n".as_ptr() as *const libc::c_char,
        (*((std_shared_ptr_int_::operator_deref(LvalueRef::bind(&raw const s))).as_ptr()
            as *mut i32)),
    );
    0
}
pub unsafe fn type_info_of_11(mut name: *const libc::c_char) -> LvalueRef<Const<std_type_info>> {
    if (name).is_null() {
        std::process::abort();
    }
    {
        let mut node: *mut Node_19 = (*libcc2rs::LazyStatic::get(&raw mut first_20));
        'loop_: while !((node).is_null()) {
            'for_body: {
                if ((libc::strcmp(
                    (std_type_info::name(LvalueRef::bind(&raw const (*node).info))),
                    (name),
                )) == (0))
                {
                    return LvalueRef::bind(&(*node).info);
                }
            }
            node = (*node).next;
        }
    }
    (*libcc2rs::LazyStatic::get(&raw mut first_20)) = {
        let __p: *mut Node_19 = Box::leak(Box::new(<Node_19>::zero_init()));
        {
            std_type_info::constructor_1(&raw mut (*__p).info, name);
            (&raw mut (*__p).next).write((*libcc2rs::LazyStatic::get(&raw mut first_20)));
        };
        __p
    };
    return LvalueRef::bind(&(*(*libcc2rs::LazyStatic::get(&raw mut first_20))).info);
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct Node_19 {
    pub info: std_type_info,
    pub next: *mut Node_19,
}
static mut first_20: libcc2rs::LazyStatic<*mut Node_19> =
    libcc2rs::LazyStatic::new(|| unsafe { std::ptr::null_mut() });
impl CopyAssignable for std_shared_ptr_int_ {
    unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_shared_ptr_int_::copy_assign is never defined")
    }
}
impl MoveAssignable for std_shared_ptr_int_ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_shared_ptr_int_::move_assign is never defined")
    }
}
impl CopyAssignable for std_tuple__lambda_at_out_ptr_cpp_26_21__refref_ {
    unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!(
            "std_tuple__lambda_at_out_ptr_cpp_26_21__refref_::copy_assign is never defined"
        )
    }
}
impl MoveAssignable for std_tuple__lambda_at_out_ptr_cpp_26_21__refref_ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_tuple__lambda_at_out_ptr_cpp_26_21__refref_::move_assign is never defined"
        )
    }
}
impl MoveAssignable for std_unique_ptr_int__std_default_delete_int__ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_unique_ptr_int__std_default_delete_int__::move_assign is never defined")
    }
}
pub unsafe fn __cpp2rust_init_globals() {}
