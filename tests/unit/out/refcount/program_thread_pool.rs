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
#[derive(CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(8)]
pub struct std_exception {
    #[offset(0)]
    #[byte_size(8)]
    pub __vptr: VPtr<std_exception_VTable>,
}
pub struct std_exception_VTable {
    pub __type: TypeInfo,
    pub __cast: fn(Ptr<std_exception>, ::std::any::TypeId) -> Option<Box<dyn ::std::any::Any>>,
    pub __delete: fn(Ptr<std_exception>),
    pub __destroy: fn(Ptr<std_exception>),
    pub what: fn(LvalueRef<Const<std_exception>>) -> Ptr<i8>,
}
impl std_exception {
    const __VTABLE_0: std_exception_VTable = std_exception_VTable {
        __type: TypeInfo::of::<std_exception>(c"St9exception"),
        __cast: |__this, __type| {
            let __p = __this;
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<std_exception>() {
                return Some(Box::new(__p.clone()));
            }
            None
        },
        __delete: |__this| {
            let __p = __this;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = __this;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        what: |__this| std_exception::what(LvalueRef::bind(__this.const_cast())),
    };
    pub fn what_virtual(this: LvalueRef<Const<std_exception>>) -> Ptr<i8> {
        let __f = this.const_cast().with(|__s| __s.__vptr).get().what;
        __f(this)
    }
}
impl Polymorphic for std_exception {
    fn dynamic_cast<__D: 'static>(__p: Ptr<std_exception>) -> Ptr<__D> {
        if __p.is_null() {
            return Ptr::null();
        }
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__cast;
        __f(__p.clone(), ::std::any::TypeId::of::<__D>())
            .map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap())
    }
}
impl std_exception {
    fn delete_virtual(__p: Ptr<std_exception>) {
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std_exception {
    fn destroy_virtual(this: LvalueRef<std_exception>) {
        let __p = this.as_pointer();
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std_exception {
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, __vptr).write(VPtr::new(&std_exception::__VTABLE_0));
    }
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<std_exception>>) {
        let _a0 = _a0.const_cast();
        field!(this, __vptr).write(VPtr::new(&std_exception::__VTABLE_0));
    }
    pub fn what(this: LvalueRef<Const<Self>>) -> Ptr<i8> {
        let this = this.const_cast();
        return Ptr::<i8>::from_string_literal(b"std::exception");
    }
}
impl Destructible for std_exception {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        field!(this, __vptr).write(VPtr::new(&std_exception::__VTABLE_0));
    }
    fn delete_object(this: Ptr<Self>) {
        Self::delete_virtual(this)
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(24)]
pub struct std_reverse_iterator_std___cpp2rust_deque_iterator_std_function_void______false__ {
    #[offset(0)]
    #[byte_size(24)]
    base_: std___cpp2rust_deque_iterator_std_function_void______false_,
}
impl std_reverse_iterator_std___cpp2rust_deque_iterator_std_function_void______false__ {}
impl IteratorTraits
    for std_reverse_iterator_std___cpp2rust_deque_iterator_std_function_void______false__
{
    type DifferenceType = isize;
    type ValueType = std_function_void____;
    type Pointer = Ptr<std_function_void____>;
    type Reference = LvalueRef<std_function_void____>;
    type IteratorCategory = RandomAccessIteratorTag;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(24)]
pub struct std_reverse_iterator_std___cpp2rust_deque_iterator_std_function_void______true__ {
    #[offset(0)]
    #[byte_size(24)]
    base_: std___cpp2rust_deque_iterator_std_function_void______true_,
}
impl std_reverse_iterator_std___cpp2rust_deque_iterator_std_function_void______true__ {}
impl IteratorTraits
    for std_reverse_iterator_std___cpp2rust_deque_iterator_std_function_void______true__
{
    type DifferenceType = isize;
    type ValueType = std_function_void____;
    type Pointer = Ptr<std_function_void____>;
    type Reference = LvalueRef<Const<std_function_void____>>;
    type IteratorCategory = RandomAccessIteratorTag;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(24)]
pub struct std_reverse_iterator_std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false__ { #[offset(0)] #[byte_size(24)] base_ : std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ , }
impl std_reverse_iterator_std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false__ { }
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false__ { type DifferenceType = isize ; type ValueType = Vec<i8> ; type Pointer = Ptr< Vec<i8> > ; type Reference = LvalueRef<Vec<i8> >; type IteratorCategory = RandomAccessIteratorTag ; }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(24)]
pub struct std_reverse_iterator_std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true__ { #[offset(0)] #[byte_size(24)] base_ : std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ , }
impl std_reverse_iterator_std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true__ { }
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true__ { type DifferenceType = isize ; type ValueType = Vec<i8> ; type Pointer = Ptr< Vec<i8> > ; type Reference = LvalueRef<Const<Vec<i8> >>; type IteratorCategory = RandomAccessIteratorTag ; }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(8)]
pub struct anon_0 {
    #[offset(0)]
    pub __low: u32,
    #[offset(4)]
    pub __high: u32,
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(VaArg, FnPtrArg, Trivial, ByteRepr, Clone, ZeroInitialization)]
#[byte_size(8)]
pub struct __atomic_wide_counter {
    #[offset(0)]
    #[byte_size(8)]
    #[array_len(8)]
    __bytes: Box<[u8]>,
}
impl __atomic_wide_counter {
    pub fn __value64(this: Ptr<Self>) -> Ptr<u64> {
        this.reinterpret_cast()
    }
    pub fn __value32(this: Ptr<Self>) -> Ptr<anon_0> {
        this.reinterpret_cast()
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(16)]
pub struct __pthread_internal_list {
    #[offset(0)]
    #[byte_size(8)]
    pub __prev: Ptr<__pthread_internal_list>,
    #[offset(8)]
    #[byte_size(8)]
    pub __next: Ptr<__pthread_internal_list>,
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(40)]
pub struct __pthread_mutex_s {
    #[offset(0)]
    pub __lock: i32,
    #[offset(4)]
    pub __count: u32,
    #[offset(8)]
    pub __owner: i32,
    #[offset(12)]
    pub __nusers: u32,
    #[offset(16)]
    pub __kind: i32,
    #[offset(20)]
    pub __spins: i16,
    #[offset(22)]
    pub __elision: i16,
    #[offset(24)]
    #[byte_size(16)]
    pub __list: __pthread_internal_list,
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(56)]
pub struct __pthread_rwlock_arch_t {
    #[offset(0)]
    pub __readers: u32,
    #[offset(4)]
    pub __writers: u32,
    #[offset(8)]
    pub __wrphase_futex: u32,
    #[offset(12)]
    pub __writers_futex: u32,
    #[offset(16)]
    pub __pad3: u32,
    #[offset(20)]
    pub __pad4: u32,
    #[offset(24)]
    pub __cur_writer: i32,
    #[offset(28)]
    pub __shared: i32,
    #[offset(32)]
    pub __rwelision: i8,
    #[offset(33)]
    #[byte_size(7)]
    #[array_len(7)]
    pub __pad1: Box<[u8]>,
    #[offset(40)]
    pub __pad2: u64,
    #[offset(48)]
    pub __flags: u32,
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(48)]
pub struct __pthread_cond_s {
    #[offset(0)]
    #[byte_size(8)]
    pub __wseq: __atomic_wide_counter,
    #[offset(8)]
    #[byte_size(8)]
    pub __g1_start: __atomic_wide_counter,
    #[offset(16)]
    #[byte_size(8)]
    #[array_len(2)]
    pub __g_refs: Box<[u32]>,
    #[offset(24)]
    #[byte_size(8)]
    #[array_len(2)]
    pub __g_size: Box<[u32]>,
    #[offset(32)]
    pub __g1_orig_size: u32,
    #[offset(36)]
    pub __wrefs: u32,
    #[offset(40)]
    #[byte_size(8)]
    #[array_len(2)]
    pub __g_signals: Box<[u32]>,
}
pub fn __cpp2rust_invoke_memfun_deref_1(
    f: RvalueRef<MemberFunctionPointer< FnPtr<fn(LvalueRef<std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43___ >,)> > >,
    object: RvalueRef<Ptr< std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43___ > >,
) {
    let f = f.as_pointer();
    let object = object.as_pointer();
    ({ (f.read()).call(LvalueRef::bind((object.read()))) });
    return;
}
pub fn __cpp2rust_invoke_memfun_deref_2(
    f: RvalueRef<MemberFunctionPointer< FnPtr<fn(LvalueRef<std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46___ >,)> > >,
    object: RvalueRef<Ptr< std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46___ > >,
) {
    let f = f.as_pointer();
    let object = object.as_pointer();
    ({ (f.read()).call(LvalueRef::bind((object.read()))) });
    return;
}
pub fn __invoke_3(f: RvalueRef<FnPtr<fn()>>) {
    let f = f.as_pointer();
    {
        ({ ({ (*f.upgrade().deref()).clone() }).call() });
        return;
    }
}
pub fn __invoke_4(
    f: LvalueRef<std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_129_29___int__int_>,
) -> i32 {
    let f = f.as_pointer();
    {
        return ({
            std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_129_29___int__int_ :: operator_call_2 ( LvalueRef::bind((f ).clone()) , )
        });
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __invoke_5(
    f: LvalueRef<FnPtr<fn(i32, i32) -> i32>>,
    args_1: LvalueRef<i32>,
    args_2: LvalueRef<i32>,
) -> i32 {
    let f = f.as_pointer();
    let args_1 = args_1.as_pointer();
    let args_2 = args_2.as_pointer();
    {
        return ({ ({ (*f.upgrade().deref()).clone() }).call((args_1.read()), (args_2.read())) });
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __invoke_6(
    __return: Ptr<Vec<i8>>,
    f: LvalueRef<std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_135_18__>,
) {
    let f = f.as_pointer();
    {
        std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_135_18__::operator_call_2(
            LvalueRef::bind((f).clone()),
            __return.clone(),
        );
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __invoke_7(__return: Ptr<Vec<i8>>, f: LvalueRef<FnPtr<fn(Ptr<Vec<i8>>)>>) {
    let f = f.as_pointer();
    {
        ({ ({ (*f.upgrade().deref()).clone() }).call(__return.clone()) });
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __invoke_8(
    __return: Ptr<Vec<i8>>,
    f: LvalueRef<std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_142_18___const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char___ >,
) {
    let f = f.as_pointer();
    {
        std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_142_18___const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char___ :: operator_call_2 ( LvalueRef::bind((f ).clone()) , __return.clone() , ) ;
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __invoke_9(
    __return: Ptr<Vec<i8>>,
    f: LvalueRef<FnPtr<fn(Ptr<Vec<i8>>, ParameterObject<Vec<i8>>, LvalueRef<Const<Vec<i8>>>)>>,
    args_1: LvalueRef<Ptr<i8>>,
    args_2: LvalueRef<Vec<i8>>,
) {
    let f = f.as_pointer();
    let args_1 = args_1.as_pointer();
    let args_2 = args_2.as_pointer();
    {
        {
            temporary!(__tmp_0: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(
                    __tmp_0 = Rc::new(RefCell::new({
                        let mut __bytes = (args_1.read()).to_c_bytes();
                        __bytes.push(0);
                        __bytes
                    }))
                );
                ({ (*f.upgrade().deref()).clone() }).call(
                    __return.clone(),
                    ParameterObject::bind(__tmp_0.as_pointer()),
                    LvalueRef::bind((args_2).clone()),
                )
            })
        };
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __invoke_10(f: RvalueRef<FnPtr<fn()>>) {
    let f = f.as_pointer();
    {
        ({ ({ (*f.upgrade().deref()).clone() }).call() });
        return;
    }
}
pub fn __invoke_11(f: RvalueRef<FnPtr<fn()>>) {
    let f = f.as_pointer();
    {
        ({ ({ (*f.upgrade().deref()).clone() }).call() });
        return;
    }
}
pub fn __invoke_12(f: RvalueRef<FnPtr<fn() -> i32>>) -> i32 {
    let f = f.as_pointer();
    {
        return ({ ({ (*f.upgrade().deref()).clone() }).call() });
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __invoke_13(
    f: RvalueRef<MemberFunctionPointer< FnPtr<fn(LvalueRef<std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43___ >,)> > >,
    args: RvalueRef<Ptr< std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43___ > >,
) {
    let f = f.as_pointer();
    let args = args.as_pointer();
    {
        {
            {
                ({
                    __cpp2rust_invoke_memfun_deref_1(
                        RvalueRef::bind((f).clone()),
                        RvalueRef::bind((args).clone()),
                    )
                });
                return;
            }
        }
    }
}
pub fn __invoke_14(f: RvalueRef<FnPtr<fn() -> i32>>) -> i32 {
    let f = f.as_pointer();
    {
        return ({ ({ (*f.upgrade().deref()).clone() }).call() });
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __invoke_15(
    f: RvalueRef<MemberFunctionPointer< FnPtr<fn(LvalueRef<std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46___ >,)> > >,
    args: RvalueRef<Ptr< std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46___ > >,
) {
    let f = f.as_pointer();
    let args = args.as_pointer();
    {
        {
            {
                ({
                    __cpp2rust_invoke_memfun_deref_2(
                        RvalueRef::bind((f).clone()),
                        RvalueRef::bind((args).clone()),
                    )
                });
                return;
            }
        }
    }
}
pub fn __invoke_16(f: RvalueRef<FnPtr<fn()>>) {
    let f = f.as_pointer();
    {
        ({ ({ (*f.upgrade().deref()).clone() }).call() });
        return;
    }
}
pub fn __invoke_17(f: RvalueRef<FnPtr<fn()>>) {
    let f = f.as_pointer();
    {
        ({ ({ (*f.upgrade().deref()).clone() }).call() });
        return;
    }
}
pub fn __invoke_r_18(
    f: LvalueRef<std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_129_29___int__int_>,
) -> i32 {
    let f = f.as_pointer();
    {
        return ({ __invoke_4(LvalueRef::bind((f).clone())) });
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __invoke_r_19(
    __return: Ptr<Vec<i8>>,
    f: LvalueRef<std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_135_18__>,
) {
    let f = f.as_pointer();
    {
        ({ __invoke_6(__return.clone(), LvalueRef::bind((f).clone())) });
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __invoke_r_20(
    __return: Ptr<Vec<i8>>,
    f: LvalueRef<std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_142_18___const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char___ >,
) {
    let f = f.as_pointer();
    {
        ({ __invoke_8(__return.clone(), LvalueRef::bind((f).clone())) });
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub type std_memory_order = i32;
pub const std_memory_order_relaxed: std_memory_order = 0;
pub const std_memory_order_consume: std_memory_order = 1;
pub const std_memory_order_acquire: std_memory_order = 2;
pub const std_memory_order_release: std_memory_order = 3;
pub const std_memory_order_acq_rel: std_memory_order = 4;
pub const std_memory_order_seq_cst: std_memory_order = 5;
libcc2rs::shared_static!(
    pub static memory_order_relaxed_21: Value<std_memory_order> =
        Rc::new(RefCell::new(std_memory_order_relaxed));
);
libcc2rs::shared_static!(
    pub static memory_order_seq_cst_22: Value<std_memory_order> =
        Rc::new(RefCell::new(std_memory_order_seq_cst));
);
impl std___cpp2rust_atomic_scalar_bool__std___cpp2rust_atomic_object_bool__ {
    pub fn constructor_2_1(this: Ptr<Self>, value: LvalueRef<bool>) {
        let value = value.as_pointer();
        std___cpp2rust_atomic_object_bool_::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind((value).clone()),
        );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(1)]
pub struct std___cpp2rust_atomic_scalar_bool__std___cpp2rust_atomic_object_bool__ {
    #[offset(0)]
    #[byte_size(1)]
    pub __base: std___cpp2rust_atomic_object_bool_,
}
impl Upcast<std___cpp2rust_atomic_object_bool_>
    for std___cpp2rust_atomic_scalar_bool__std___cpp2rust_atomic_object_bool__
{
    fn upcast(
        __p: Ptr<std___cpp2rust_atomic_scalar_bool__std___cpp2rust_atomic_object_bool__>,
    ) -> Ptr<std___cpp2rust_atomic_object_bool_> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std___cpp2rust_atomic_scalar_bool__std___cpp2rust_atomic_object_bool__>
    for std___cpp2rust_atomic_object_bool_
{
    fn downcast(
        __p: Ptr<std___cpp2rust_atomic_object_bool_>,
    ) -> Ptr<std___cpp2rust_atomic_scalar_bool__std___cpp2rust_atomic_object_bool__> {
        (__p).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_atomic_scalar_bool__std___cpp2rust_atomic_object_bool__>(offset_of_field!(std___cpp2rust_atomic_scalar_bool__std___cpp2rust_atomic_object_bool__, __base)))
    }
}
impl std___cpp2rust_atomic_scalar_bool__std___cpp2rust_atomic_object_bool__ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn load(this: LvalueRef<Const<Self>>, mut _a0: std_memory_order) -> bool {
        let this = this.const_cast();
        return ::libcc2rs::atomic_load(
            ({
                std___cpp2rust_atomic_object_bool_::__object(LvalueRef::bind(field_ptr!(
                    this, __base
                )))
            }),
        );
    }
    pub fn store(this: LvalueRef<Self>, mut value: bool, mut _a1: std_memory_order) {
        let this = this.as_pointer();
        ::libcc2rs::atomic_store(
            ({
                std___cpp2rust_atomic_object_bool_::__object(LvalueRef::bind(field_ptr!(
                    this, __base
                )))
            }),
            value,
        );
    }
    pub fn exchange(this: LvalueRef<Self>, mut value: bool, mut _a1: std_memory_order) -> bool {
        let this = this.as_pointer();
        return ::libcc2rs::atomic_exchange(
            ({
                std___cpp2rust_atomic_object_bool_::__object(LvalueRef::bind(field_ptr!(
                    this, __base
                )))
            }),
            value,
        );
    }
}
impl Default for std___cpp2rust_atomic_scalar_bool__std___cpp2rust_atomic_object_bool__ {
    fn default() -> Self {
        {
            std___cpp2rust_atomic_scalar_bool__std___cpp2rust_atomic_object_bool__ {
                __base: <std___cpp2rust_atomic_object_bool_>::default(),
            }
        }
    }
}
impl std___cpp2rust_atomic_scalar_int__std___cpp2rust_atomic_object_int__ {
    pub fn constructor_2_1(this: Ptr<Self>, value: LvalueRef<i32>) {
        let value = value.as_pointer();
        std___cpp2rust_atomic_object_int_::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind((value).clone()),
        );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(4)]
pub struct std___cpp2rust_atomic_scalar_int__std___cpp2rust_atomic_object_int__ {
    #[offset(0)]
    #[byte_size(4)]
    pub __base: std___cpp2rust_atomic_object_int_,
}
impl Upcast<std___cpp2rust_atomic_object_int_>
    for std___cpp2rust_atomic_scalar_int__std___cpp2rust_atomic_object_int__
{
    fn upcast(
        __p: Ptr<std___cpp2rust_atomic_scalar_int__std___cpp2rust_atomic_object_int__>,
    ) -> Ptr<std___cpp2rust_atomic_object_int_> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std___cpp2rust_atomic_scalar_int__std___cpp2rust_atomic_object_int__>
    for std___cpp2rust_atomic_object_int_
{
    fn downcast(
        __p: Ptr<std___cpp2rust_atomic_object_int_>,
    ) -> Ptr<std___cpp2rust_atomic_scalar_int__std___cpp2rust_atomic_object_int__> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std___cpp2rust_atomic_scalar_int__std___cpp2rust_atomic_object_int__>(
                offset_of_field!(
                    std___cpp2rust_atomic_scalar_int__std___cpp2rust_atomic_object_int__,
                    __base
                ),
            )
        })
    }
}
impl std___cpp2rust_atomic_scalar_int__std___cpp2rust_atomic_object_int__ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for std___cpp2rust_atomic_scalar_int__std___cpp2rust_atomic_object_int__ {
    fn default() -> Self {
        {
            std___cpp2rust_atomic_scalar_int__std___cpp2rust_atomic_object_int__ {
                __base: <std___cpp2rust_atomic_object_int_>::default(),
            }
        }
    }
}
impl std___cpp2rust_atomic_scalar_long__std___cpp2rust_atomic_object_long__ {
    pub fn constructor_2_1(this: Ptr<Self>, value: LvalueRef<i64>) {
        let value = value.as_pointer();
        std___cpp2rust_atomic_object_long_::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind((value).clone()),
        );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___cpp2rust_atomic_scalar_long__std___cpp2rust_atomic_object_long__ {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std___cpp2rust_atomic_object_long_,
}
impl Upcast<std___cpp2rust_atomic_object_long_>
    for std___cpp2rust_atomic_scalar_long__std___cpp2rust_atomic_object_long__
{
    fn upcast(
        __p: Ptr<std___cpp2rust_atomic_scalar_long__std___cpp2rust_atomic_object_long__>,
    ) -> Ptr<std___cpp2rust_atomic_object_long_> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std___cpp2rust_atomic_scalar_long__std___cpp2rust_atomic_object_long__>
    for std___cpp2rust_atomic_object_long_
{
    fn downcast(
        __p: Ptr<std___cpp2rust_atomic_object_long_>,
    ) -> Ptr<std___cpp2rust_atomic_scalar_long__std___cpp2rust_atomic_object_long__> {
        (__p).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_atomic_scalar_long__std___cpp2rust_atomic_object_long__>(offset_of_field!(std___cpp2rust_atomic_scalar_long__std___cpp2rust_atomic_object_long__, __base)))
    }
}
impl std___cpp2rust_atomic_scalar_long__std___cpp2rust_atomic_object_long__ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn load(this: LvalueRef<Const<Self>>, mut _a0: std_memory_order) -> i64 {
        let this = this.const_cast();
        return ::libcc2rs::atomic_load(
            ({
                std___cpp2rust_atomic_object_long_::__object(LvalueRef::bind(field_ptr!(
                    this, __base
                )))
            }),
        );
    }
    pub fn to_i64(this: LvalueRef<Const<Self>>) -> i64 {
        let this = this.const_cast();
        return ({
            std___cpp2rust_atomic_scalar_long__std___cpp2rust_atomic_object_long__::load(
                LvalueRef::bind(this.clone()),
                memory_order_seq_cst_22.with(|rc| *rc.borrow()),
            )
        });
    }
}
impl Default for std___cpp2rust_atomic_scalar_long__std___cpp2rust_atomic_object_long__ {
    fn default() -> Self {
        {
            std___cpp2rust_atomic_scalar_long__std___cpp2rust_atomic_object_long__ {
                __base: <std___cpp2rust_atomic_object_long_>::default(),
            }
        }
    }
}
impl std___cpp2rust_atomic_integer_int__std___cpp2rust_atomic_object_int__ {
    pub fn constructor_2_1(this: Ptr<Self>, value: LvalueRef<i32>) {
        let value = value.as_pointer();
        std___cpp2rust_atomic_scalar_int__std___cpp2rust_atomic_object_int__::constructor_2_1(
            field_ptr!(this, __base),
            LvalueRef::bind((value).clone()),
        );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(4)]
pub struct std___cpp2rust_atomic_integer_int__std___cpp2rust_atomic_object_int__ {
    #[offset(0)]
    #[byte_size(4)]
    pub __base: std___cpp2rust_atomic_scalar_int__std___cpp2rust_atomic_object_int__,
}
impl Upcast<std___cpp2rust_atomic_scalar_int__std___cpp2rust_atomic_object_int__>
    for std___cpp2rust_atomic_integer_int__std___cpp2rust_atomic_object_int__
{
    fn upcast(
        __p: Ptr<std___cpp2rust_atomic_integer_int__std___cpp2rust_atomic_object_int__>,
    ) -> Ptr<std___cpp2rust_atomic_scalar_int__std___cpp2rust_atomic_object_int__> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std___cpp2rust_atomic_integer_int__std___cpp2rust_atomic_object_int__>
    for std___cpp2rust_atomic_scalar_int__std___cpp2rust_atomic_object_int__
{
    fn downcast(
        __p: Ptr<std___cpp2rust_atomic_scalar_int__std___cpp2rust_atomic_object_int__>,
    ) -> Ptr<std___cpp2rust_atomic_integer_int__std___cpp2rust_atomic_object_int__> {
        (__p).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_atomic_integer_int__std___cpp2rust_atomic_object_int__>(offset_of_field!(std___cpp2rust_atomic_integer_int__std___cpp2rust_atomic_object_int__, __base)))
    }
}
impl Upcast<std___cpp2rust_atomic_object_int_>
    for std___cpp2rust_atomic_integer_int__std___cpp2rust_atomic_object_int__
{
    fn upcast(
        __p: Ptr<std___cpp2rust_atomic_integer_int__std___cpp2rust_atomic_object_int__>,
    ) -> Ptr<std___cpp2rust_atomic_object_int_> {
        (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base))
    }
}
impl Downcast<std___cpp2rust_atomic_integer_int__std___cpp2rust_atomic_object_int__>
    for std___cpp2rust_atomic_object_int_
{
    fn downcast(
        __p: Ptr<std___cpp2rust_atomic_object_int_>,
    ) -> Ptr<std___cpp2rust_atomic_integer_int__std___cpp2rust_atomic_object_int__> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std___cpp2rust_atomic_scalar_int__std___cpp2rust_atomic_object_int__>(
                offset_of_field!(
                    std___cpp2rust_atomic_scalar_int__std___cpp2rust_atomic_object_int__,
                    __base
                ),
            )
            .derived_ptr::<std___cpp2rust_atomic_integer_int__std___cpp2rust_atomic_object_int__>(
                offset_of_field!(
                    std___cpp2rust_atomic_integer_int__std___cpp2rust_atomic_object_int__,
                    __base
                ),
            )
        })
    }
}
impl std___cpp2rust_atomic_integer_int__std___cpp2rust_atomic_object_int__ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn operator_inc_10(this: LvalueRef<Self>) -> i32 {
        let this = this.as_pointer();
        return {
            let __p = ({
                std___cpp2rust_atomic_object_int_::__object(LvalueRef::bind(field_ptr!(
                    field_ptr!(this, __base),
                    __base
                )))
            });
            let __a = 1;
            ::libcc2rs::atomic_update(__p, |__v: i32| __v.wrapping_add(__a)).1
        };
    }
}
impl Default for std___cpp2rust_atomic_integer_int__std___cpp2rust_atomic_object_int__ {
    fn default() -> Self {
        {
            std___cpp2rust_atomic_integer_int__std___cpp2rust_atomic_object_int__ {
                __base:
                    <std___cpp2rust_atomic_scalar_int__std___cpp2rust_atomic_object_int__>::default(
                    ),
            }
        }
    }
}
impl std___cpp2rust_atomic_integer_long__std___cpp2rust_atomic_object_long__ {
    pub fn constructor_2_1(this: Ptr<Self>, value: LvalueRef<i64>) {
        let value = value.as_pointer();
        std___cpp2rust_atomic_scalar_long__std___cpp2rust_atomic_object_long__::constructor_2_1(
            field_ptr!(this, __base),
            LvalueRef::bind((value).clone()),
        );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___cpp2rust_atomic_integer_long__std___cpp2rust_atomic_object_long__ {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std___cpp2rust_atomic_scalar_long__std___cpp2rust_atomic_object_long__,
}
impl Upcast<std___cpp2rust_atomic_scalar_long__std___cpp2rust_atomic_object_long__>
    for std___cpp2rust_atomic_integer_long__std___cpp2rust_atomic_object_long__
{
    fn upcast(
        __p: Ptr<std___cpp2rust_atomic_integer_long__std___cpp2rust_atomic_object_long__>,
    ) -> Ptr<std___cpp2rust_atomic_scalar_long__std___cpp2rust_atomic_object_long__> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std___cpp2rust_atomic_integer_long__std___cpp2rust_atomic_object_long__>
    for std___cpp2rust_atomic_scalar_long__std___cpp2rust_atomic_object_long__
{
    fn downcast(
        __p: Ptr<std___cpp2rust_atomic_scalar_long__std___cpp2rust_atomic_object_long__>,
    ) -> Ptr<std___cpp2rust_atomic_integer_long__std___cpp2rust_atomic_object_long__> {
        (__p).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_atomic_integer_long__std___cpp2rust_atomic_object_long__>(offset_of_field!(std___cpp2rust_atomic_integer_long__std___cpp2rust_atomic_object_long__, __base)))
    }
}
impl Upcast<std___cpp2rust_atomic_object_long_>
    for std___cpp2rust_atomic_integer_long__std___cpp2rust_atomic_object_long__
{
    fn upcast(
        __p: Ptr<std___cpp2rust_atomic_integer_long__std___cpp2rust_atomic_object_long__>,
    ) -> Ptr<std___cpp2rust_atomic_object_long_> {
        (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base))
    }
}
impl Downcast<std___cpp2rust_atomic_integer_long__std___cpp2rust_atomic_object_long__>
    for std___cpp2rust_atomic_object_long_
{
    fn downcast(
        __p: Ptr<std___cpp2rust_atomic_object_long_>,
    ) -> Ptr<std___cpp2rust_atomic_integer_long__std___cpp2rust_atomic_object_long__> {
        (__p).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_atomic_scalar_long__std___cpp2rust_atomic_object_long__>(offset_of_field!(std___cpp2rust_atomic_scalar_long__std___cpp2rust_atomic_object_long__, __base)).derived_ptr::<std___cpp2rust_atomic_integer_long__std___cpp2rust_atomic_object_long__>(offset_of_field!(std___cpp2rust_atomic_integer_long__std___cpp2rust_atomic_object_long__, __base)))
    }
}
impl std___cpp2rust_atomic_integer_long__std___cpp2rust_atomic_object_long__ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn fetch_add(this: LvalueRef<Self>, mut n: i64, mut _a1: std_memory_order) -> i64 {
        let this = this.as_pointer();
        return {
            let __p = ({
                std___cpp2rust_atomic_object_long_::__object(LvalueRef::bind(field_ptr!(
                    field_ptr!(this, __base),
                    __base
                )))
            });
            let __a = n;
            ::libcc2rs::atomic_update(__p, |__v: i64| __v.wrapping_add(__a)).0
        };
    }
}
impl Default for std___cpp2rust_atomic_integer_long__std___cpp2rust_atomic_object_long__ {
    fn default() -> Self {
        {
            std___cpp2rust_atomic_integer_long__std___cpp2rust_atomic_object_long__ { __base : <std___cpp2rust_atomic_scalar_long__std___cpp2rust_atomic_object_long__ >::default() , }
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(1)]
pub struct std___cpp2rust_atomic_object_bool_ {
    #[offset(0)]
    value_: bool,
}
impl std___cpp2rust_atomic_object_bool_ {
    fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    fn constructor_2(this: Ptr<Self>, value: LvalueRef<bool>) {
        let value = value.as_pointer();
        field!(this, value_).write((value.read()));
    }
    fn __object(this: LvalueRef<Const<Self>>) -> Ptr<bool> {
        let this = this.const_cast();
        return (field_ptr!(this, value_));
    }
}
impl Default for std___cpp2rust_atomic_object_bool_ {
    fn default() -> Self {
        { std___cpp2rust_atomic_object_bool_ { value_: false } }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(4)]
pub struct std___cpp2rust_atomic_object_int_ {
    #[offset(0)]
    value_: i32,
}
impl std___cpp2rust_atomic_object_int_ {
    fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    fn constructor_2(this: Ptr<Self>, value: LvalueRef<i32>) {
        let value = value.as_pointer();
        field!(this, value_).write((value.read()));
    }
    fn __object(this: LvalueRef<Const<Self>>) -> Ptr<i32> {
        let this = this.const_cast();
        return (field_ptr!(this, value_));
    }
}
impl Default for std___cpp2rust_atomic_object_int_ {
    fn default() -> Self {
        { std___cpp2rust_atomic_object_int_ { value_: 0_i32 } }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___cpp2rust_atomic_object_long_ {
    #[offset(0)]
    value_: i64,
}
impl std___cpp2rust_atomic_object_long_ {
    fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    fn constructor_2(this: Ptr<Self>, value: LvalueRef<i64>) {
        let value = value.as_pointer();
        field!(this, value_).write((value.read()));
    }
    fn __object(this: LvalueRef<Const<Self>>) -> Ptr<i64> {
        let this = this.const_cast();
        return (field_ptr!(this, value_));
    }
}
impl Default for std___cpp2rust_atomic_object_long_ {
    fn default() -> Self {
        { std___cpp2rust_atomic_object_long_ { value_: 0_i64 } }
    }
}
#[derive(TypeTraits)]
#[is_three_way_comparable]
#[derive(CppRecord, Destructible, TriviallyDestructible)]
#[byte_size(1)]
pub struct std_atomic_bool_ {
    #[offset(0)]
    #[byte_size(1)]
    pub __base: std___cpp2rust_atomic_scalar_bool__std___cpp2rust_atomic_object_bool__,
}
impl Upcast<std___cpp2rust_atomic_scalar_bool__std___cpp2rust_atomic_object_bool__>
    for std_atomic_bool_
{
    fn upcast(
        __p: Ptr<std_atomic_bool_>,
    ) -> Ptr<std___cpp2rust_atomic_scalar_bool__std___cpp2rust_atomic_object_bool__> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std_atomic_bool_>
    for std___cpp2rust_atomic_scalar_bool__std___cpp2rust_atomic_object_bool__
{
    fn downcast(
        __p: Ptr<std___cpp2rust_atomic_scalar_bool__std___cpp2rust_atomic_object_bool__>,
    ) -> Ptr<std_atomic_bool_> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std_atomic_bool_>(offset_of_field!(std_atomic_bool_, __base))
        })
    }
}
impl Upcast<std___cpp2rust_atomic_object_bool_> for std_atomic_bool_ {
    fn upcast(__p: Ptr<std_atomic_bool_>) -> Ptr<std___cpp2rust_atomic_object_bool_> {
        (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base))
    }
}
impl Downcast<std_atomic_bool_> for std___cpp2rust_atomic_object_bool_ {
    fn downcast(__p: Ptr<std___cpp2rust_atomic_object_bool_>) -> Ptr<std_atomic_bool_> {
        (__p).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_atomic_scalar_bool__std___cpp2rust_atomic_object_bool__>(offset_of_field!(std___cpp2rust_atomic_scalar_bool__std___cpp2rust_atomic_object_bool__, __base)).derived_ptr::<std_atomic_bool_>(offset_of_field!(std_atomic_bool_, __base)))
    }
}
impl std_atomic_bool_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_2(this: Ptr<Self>, value: bool) {
        let value: Value<bool> = Rc::new(RefCell::new(value));
        std___cpp2rust_atomic_scalar_bool__std___cpp2rust_atomic_object_bool__::constructor_2_1(
            field_ptr!(this, __base),
            LvalueRef::bind(value.as_pointer()),
        );
    }
}
impl Default for std_atomic_bool_ {
    fn default() -> Self {
        {
            std_atomic_bool_ { __base : <std___cpp2rust_atomic_scalar_bool__std___cpp2rust_atomic_object_bool__ >::default() , }
        }
    }
}
#[derive(TypeTraits)]
#[is_three_way_comparable]
#[derive(CppRecord, Destructible, TriviallyDestructible)]
#[byte_size(4)]
pub struct std_atomic_int_ {
    #[offset(0)]
    #[byte_size(4)]
    pub __base: std___cpp2rust_atomic_integer_int__std___cpp2rust_atomic_object_int__,
}
impl Upcast<std___cpp2rust_atomic_integer_int__std___cpp2rust_atomic_object_int__>
    for std_atomic_int_
{
    fn upcast(
        __p: Ptr<std_atomic_int_>,
    ) -> Ptr<std___cpp2rust_atomic_integer_int__std___cpp2rust_atomic_object_int__> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std_atomic_int_>
    for std___cpp2rust_atomic_integer_int__std___cpp2rust_atomic_object_int__
{
    fn downcast(
        __p: Ptr<std___cpp2rust_atomic_integer_int__std___cpp2rust_atomic_object_int__>,
    ) -> Ptr<std_atomic_int_> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std_atomic_int_>(offset_of_field!(std_atomic_int_, __base))
        })
    }
}
impl Upcast<std___cpp2rust_atomic_scalar_int__std___cpp2rust_atomic_object_int__>
    for std_atomic_int_
{
    fn upcast(
        __p: Ptr<std_atomic_int_>,
    ) -> Ptr<std___cpp2rust_atomic_scalar_int__std___cpp2rust_atomic_object_int__> {
        (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base))
    }
}
impl Downcast<std_atomic_int_>
    for std___cpp2rust_atomic_scalar_int__std___cpp2rust_atomic_object_int__
{
    fn downcast(
        __p: Ptr<std___cpp2rust_atomic_scalar_int__std___cpp2rust_atomic_object_int__>,
    ) -> Ptr<std_atomic_int_> {
        (__p).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_atomic_integer_int__std___cpp2rust_atomic_object_int__>(offset_of_field!(std___cpp2rust_atomic_integer_int__std___cpp2rust_atomic_object_int__, __base)).derived_ptr::<std_atomic_int_>(offset_of_field!(std_atomic_int_, __base)))
    }
}
impl Upcast<std___cpp2rust_atomic_object_int_> for std_atomic_int_ {
    fn upcast(__p: Ptr<std_atomic_int_>) -> Ptr<std___cpp2rust_atomic_object_int_> {
        (__p).map_non_null(|__p| field_ptr!(field_ptr!(field_ptr!(__p, __base), __base), __base))
    }
}
impl Downcast<std_atomic_int_> for std___cpp2rust_atomic_object_int_ {
    fn downcast(__p: Ptr<std___cpp2rust_atomic_object_int_>) -> Ptr<std_atomic_int_> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std___cpp2rust_atomic_scalar_int__std___cpp2rust_atomic_object_int__>(
                offset_of_field!(
                    std___cpp2rust_atomic_scalar_int__std___cpp2rust_atomic_object_int__,
                    __base
                ),
            )
            .derived_ptr::<std___cpp2rust_atomic_integer_int__std___cpp2rust_atomic_object_int__>(
                offset_of_field!(
                    std___cpp2rust_atomic_integer_int__std___cpp2rust_atomic_object_int__,
                    __base
                ),
            )
            .derived_ptr::<std_atomic_int_>(offset_of_field!(std_atomic_int_, __base))
        })
    }
}
impl std_atomic_int_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_2(this: Ptr<Self>, value: i32) {
        let value: Value<i32> = Rc::new(RefCell::new(value));
        std___cpp2rust_atomic_integer_int__std___cpp2rust_atomic_object_int__::constructor_2_1(
            field_ptr!(this, __base),
            LvalueRef::bind(value.as_pointer()),
        );
    }
}
impl Default for std_atomic_int_ {
    fn default() -> Self {
        {
            std_atomic_int_ {
                __base:
                    <std___cpp2rust_atomic_integer_int__std___cpp2rust_atomic_object_int__>::default(
                    ),
            }
        }
    }
}
#[derive(TypeTraits)]
#[is_three_way_comparable]
#[derive(CppRecord, Destructible, TriviallyDestructible)]
#[byte_size(8)]
pub struct std_atomic_long_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std___cpp2rust_atomic_integer_long__std___cpp2rust_atomic_object_long__,
}
impl Upcast<std___cpp2rust_atomic_integer_long__std___cpp2rust_atomic_object_long__>
    for std_atomic_long_
{
    fn upcast(
        __p: Ptr<std_atomic_long_>,
    ) -> Ptr<std___cpp2rust_atomic_integer_long__std___cpp2rust_atomic_object_long__> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std_atomic_long_>
    for std___cpp2rust_atomic_integer_long__std___cpp2rust_atomic_object_long__
{
    fn downcast(
        __p: Ptr<std___cpp2rust_atomic_integer_long__std___cpp2rust_atomic_object_long__>,
    ) -> Ptr<std_atomic_long_> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std_atomic_long_>(offset_of_field!(std_atomic_long_, __base))
        })
    }
}
impl Upcast<std___cpp2rust_atomic_scalar_long__std___cpp2rust_atomic_object_long__>
    for std_atomic_long_
{
    fn upcast(
        __p: Ptr<std_atomic_long_>,
    ) -> Ptr<std___cpp2rust_atomic_scalar_long__std___cpp2rust_atomic_object_long__> {
        (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base))
    }
}
impl Downcast<std_atomic_long_>
    for std___cpp2rust_atomic_scalar_long__std___cpp2rust_atomic_object_long__
{
    fn downcast(
        __p: Ptr<std___cpp2rust_atomic_scalar_long__std___cpp2rust_atomic_object_long__>,
    ) -> Ptr<std_atomic_long_> {
        (__p).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_atomic_integer_long__std___cpp2rust_atomic_object_long__>(offset_of_field!(std___cpp2rust_atomic_integer_long__std___cpp2rust_atomic_object_long__, __base)).derived_ptr::<std_atomic_long_>(offset_of_field!(std_atomic_long_, __base)))
    }
}
impl Upcast<std___cpp2rust_atomic_object_long_> for std_atomic_long_ {
    fn upcast(__p: Ptr<std_atomic_long_>) -> Ptr<std___cpp2rust_atomic_object_long_> {
        (__p).map_non_null(|__p| field_ptr!(field_ptr!(field_ptr!(__p, __base), __base), __base))
    }
}
impl Downcast<std_atomic_long_> for std___cpp2rust_atomic_object_long_ {
    fn downcast(__p: Ptr<std___cpp2rust_atomic_object_long_>) -> Ptr<std_atomic_long_> {
        (__p).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_atomic_scalar_long__std___cpp2rust_atomic_object_long__>(offset_of_field!(std___cpp2rust_atomic_scalar_long__std___cpp2rust_atomic_object_long__, __base)).derived_ptr::<std___cpp2rust_atomic_integer_long__std___cpp2rust_atomic_object_long__>(offset_of_field!(std___cpp2rust_atomic_integer_long__std___cpp2rust_atomic_object_long__, __base)).derived_ptr::<std_atomic_long_>(offset_of_field!(std_atomic_long_, __base)))
    }
}
impl std_atomic_long_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_2(this: Ptr<Self>, value: i64) {
        let value: Value<i64> = Rc::new(RefCell::new(value));
        std___cpp2rust_atomic_integer_long__std___cpp2rust_atomic_object_long__::constructor_2_1(
            field_ptr!(this, __base),
            LvalueRef::bind(value.as_pointer()),
        );
    }
}
impl Default for std_atomic_long_ {
    fn default() -> Self {
        {
            std_atomic_long_ { __base : <std___cpp2rust_atomic_integer_long__std___cpp2rust_atomic_object_long__ >::default() , }
        }
    }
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
impl std_chrono_duration_long__std_ratio_1__1000000000__ {
    pub fn constructor_3_1(this: Ptr<Self>, count: LvalueRef<Const<i64>>) {
        let count = count.const_cast();
        field!(this, count_).write(((count.read()) as i64));
    }
}
impl std_chrono_duration_long__std_ratio_1__1000000000__ {
    pub fn constructor_4_2(
        this: Ptr<Self>,
        other: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1__>>,
    ) {
        let other = other.const_cast();
        field!(this, count_).write({ temporary!(__tmp_1: Value<std_chrono_duration_long__std_ratio_1__1000000000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( { std_chrono_duration_long__std_ratio_1__1000000000__::count ( LvalueRef::bind(temporary!(__tmp_1 = Rc::new(RefCell::new(( { duration_cast_26 ( LvalueRef ::bind ( (other ).clone() ) , ) } ) )))) , ) } ) } );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(8)]
pub struct std_chrono_duration_long__std_ratio_1__1000000000__ {
    #[offset(0)]
    count_: i64,
}
impl std_chrono_duration_long__std_ratio_1__1000000000__ {
    pub fn count(this: LvalueRef<Const<Self>>) -> i64 {
        let this = this.const_cast();
        return this.with(|__s| __s.count_);
    }
    pub fn operator_add_assign(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000000000__>>,
    ) -> LvalueRef<std_chrono_duration_long__std_ratio_1__1000000000__> {
        let this = this.as_pointer();
        let other = other.const_cast();
        {
            let __rhs = other.with(|__s| __s.count_);
            field!(this, count_).with_mut(|__v| *__v = *__v + __rhs)
        };
        return LvalueRef::bind((this).clone());
    }
    pub fn zero() -> std_chrono_duration_long__std_ratio_1__1000000000__ {
        let _noexcept = ::libcc2rs::NoExcept::new();
        return {
            temporary!(__tmp_2: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                let __v: Value<std_chrono_duration_long__std_ratio_1__1000000000__> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                std_chrono_duration_long__std_ratio_1__1000000000__::constructor_3_1(
                    __v.as_pointer(),
                    LvalueRef::bind(temporary!(
                        __tmp_2 =
                            Rc::new(RefCell::new(({ std_chrono_duration_values_long_::zero() })))
                    )),
                );
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            }
        };
    }
}
impl std_chrono_duration_long__std_ratio_1__1__ {
    pub fn constructor_3_1(this: Ptr<Self>, count: LvalueRef<Const<i64>>) {
        let count = count.const_cast();
        field!(this, count_).write(((count.read()) as i64));
    }
}
impl std_chrono_duration_long__std_ratio_1__1__ {
    pub fn constructor_3_2(this: Ptr<Self>, count: LvalueRef<Const<i32>>) {
        let count = count.const_cast();
        field!(this, count_).write(((count.read()) as i64));
    }
}
impl std_chrono_duration_long__std_ratio_1__1__ {
    pub fn constructor_4_3(
        this: Ptr<Self>,
        other: LvalueRef<Const<std_chrono_duration_long__std_ratio_60__1__>>,
    ) {
        let other = other.const_cast();
        field!(this, count_).write({ temporary!(__tmp_3: Value<std_chrono_duration_long__std_ratio_1__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( { std_chrono_duration_long__std_ratio_1__1__::count ( LvalueRef::bind(temporary!(__tmp_3 = Rc::new(RefCell::new(( { duration_cast_27 ( LvalueRef ::bind ( (other ).clone() ) , ) } ) )))) , ) } ) } );
    }
}
impl std_chrono_duration_long__std_ratio_1__1__ {
    pub fn constructor_4_4(
        this: Ptr<Self>,
        other: LvalueRef<Const<std_chrono_duration_long__std_ratio_86400__1__>>,
    ) {
        let other = other.const_cast();
        field!(this, count_).write({ temporary!(__tmp_4: Value<std_chrono_duration_long__std_ratio_1__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( { std_chrono_duration_long__std_ratio_1__1__::count ( LvalueRef::bind(temporary!(__tmp_4 = Rc::new(RefCell::new(( { duration_cast_28 ( LvalueRef ::bind ( (other ).clone() ) , ) } ) )))) , ) } ) } );
    }
}
impl std_chrono_duration_long__std_ratio_1__1__ {
    pub fn constructor_4_5(
        this: Ptr<Self>,
        other: LvalueRef<Const<std_chrono_duration_long__std_ratio_3600__1__>>,
    ) {
        let other = other.const_cast();
        field!(this, count_).write({ temporary!(__tmp_5: Value<std_chrono_duration_long__std_ratio_1__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( { std_chrono_duration_long__std_ratio_1__1__::count ( LvalueRef::bind(temporary!(__tmp_5 = Rc::new(RefCell::new(( { duration_cast_29 ( LvalueRef ::bind ( (other ).clone() ) , ) } ) )))) , ) } ) } );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(8)]
pub struct std_chrono_duration_long__std_ratio_1__1__ {
    #[offset(0)]
    count_: i64,
}
impl std_chrono_duration_long__std_ratio_1__1__ {
    pub fn count(this: LvalueRef<Const<Self>>) -> i64 {
        let this = this.const_cast();
        return this.with(|__s| __s.count_);
    }
    pub fn operator_inc_9(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std_chrono_duration_long__std_ratio_1__1__> {
        let this = this.as_pointer();
        field!(this, count_).with_mut(|__v| {
            __v.prefix_inc();
        });
        return LvalueRef::bind((this).clone());
    }
    pub fn zero() -> std_chrono_duration_long__std_ratio_1__1__ {
        let _noexcept = ::libcc2rs::NoExcept::new();
        return {
            temporary!(__tmp_6: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                let __v: Value<std_chrono_duration_long__std_ratio_1__1__> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                std_chrono_duration_long__std_ratio_1__1__::constructor_3_1(
                    __v.as_pointer(),
                    LvalueRef::bind(temporary!(
                        __tmp_6 =
                            Rc::new(RefCell::new(({ std_chrono_duration_values_long_::zero() })))
                    )),
                );
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            }
        };
    }
    pub fn min() -> std_chrono_duration_long__std_ratio_1__1__ {
        let _noexcept = ::libcc2rs::NoExcept::new();
        return {
            temporary!(__tmp_7: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                let __v: Value<std_chrono_duration_long__std_ratio_1__1__> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                std_chrono_duration_long__std_ratio_1__1__::constructor_3_1(
                    __v.as_pointer(),
                    LvalueRef::bind(temporary!(
                        __tmp_7 =
                            Rc::new(RefCell::new(({ std_chrono_duration_values_long_::min() })))
                    )),
                );
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            }
        };
    }
    pub fn max() -> std_chrono_duration_long__std_ratio_1__1__ {
        let _noexcept = ::libcc2rs::NoExcept::new();
        return {
            temporary!(__tmp_8: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                let __v: Value<std_chrono_duration_long__std_ratio_1__1__> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                std_chrono_duration_long__std_ratio_1__1__::constructor_3_1(
                    __v.as_pointer(),
                    LvalueRef::bind(temporary!(
                        __tmp_8 =
                            Rc::new(RefCell::new(({ std_chrono_duration_values_long_::max() })))
                    )),
                );
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            }
        };
    }
}
impl std_chrono_duration_long__std_ratio_60__1__ {
    pub fn constructor_3_1(this: Ptr<Self>, count: LvalueRef<Const<i64>>) {
        let count = count.const_cast();
        field!(this, count_).write(((count.read()) as i64));
    }
}
impl std_chrono_duration_long__std_ratio_60__1__ {
    pub fn constructor_3_2(this: Ptr<Self>, count: LvalueRef<Const<i32>>) {
        let count = count.const_cast();
        field!(this, count_).write(((count.read()) as i64));
    }
}
impl std_chrono_duration_long__std_ratio_60__1__ {
    pub fn constructor_4_3(
        this: Ptr<Self>,
        other: LvalueRef<Const<std_chrono_duration_long__std_ratio_3600__1__>>,
    ) {
        let other = other.const_cast();
        field!(this, count_).write({ temporary!(__tmp_9: Value<std_chrono_duration_long__std_ratio_60__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( { std_chrono_duration_long__std_ratio_60__1__::count ( LvalueRef::bind(temporary!(__tmp_9 = Rc::new(RefCell::new(( { duration_cast_30 ( LvalueRef ::bind ( (other ).clone() ) , ) } ) )))) , ) } ) } );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(8)]
pub struct std_chrono_duration_long__std_ratio_60__1__ {
    #[offset(0)]
    count_: i64,
}
impl std_chrono_duration_long__std_ratio_60__1__ {
    pub fn count(this: LvalueRef<Const<Self>>) -> i64 {
        let this = this.const_cast();
        return this.with(|__s| __s.count_);
    }
}
impl std_chrono_duration_long__std_ratio_3600__1__ {
    pub fn constructor_3_1(this: Ptr<Self>, count: LvalueRef<Const<i64>>) {
        let count = count.const_cast();
        field!(this, count_).write(((count.read()) as i64));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(8)]
pub struct std_chrono_duration_long__std_ratio_3600__1__ {
    #[offset(0)]
    count_: i64,
}
impl std_chrono_duration_long__std_ratio_3600__1__ {
    pub fn count(this: LvalueRef<Const<Self>>) -> i64 {
        let this = this.const_cast();
        return this.with(|__s| __s.count_);
    }
}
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
#[is_three_way_comparable]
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
    pub fn operator_add_assign(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_chrono_duration_long__std_ratio_86400__1__>>,
    ) -> LvalueRef<std_chrono_duration_long__std_ratio_86400__1__> {
        let this = this.as_pointer();
        let other = other.const_cast();
        {
            let __rhs = other.with(|__s| __s.count_);
            field!(this, count_).with_mut(|__v| *__v = *__v + __rhs)
        };
        return LvalueRef::bind((this).clone());
    }
    pub fn zero() -> std_chrono_duration_long__std_ratio_86400__1__ {
        let _noexcept = ::libcc2rs::NoExcept::new();
        return {
            temporary!(__tmp_10: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                let __v: Value<std_chrono_duration_long__std_ratio_86400__1__> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                std_chrono_duration_long__std_ratio_86400__1__::constructor_3_2(
                    __v.as_pointer(),
                    LvalueRef::bind(temporary!(
                        __tmp_10 =
                            Rc::new(RefCell::new(({ std_chrono_duration_values_long_::zero() })))
                    )),
                );
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            }
        };
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___
{
    #[offset(0)]
    #[byte_size(8)]
    since_epoch_: std_chrono_duration_long__std_ratio_1__1000000000__,
}
impl std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___ { pub  fn constructor_2(this: Ptr<Self>, d: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000000000__ >>, ) { let d = d.const_cast(); field!(this, since_epoch_).write(d.read() ); } pub fn time_since_epoch ( this: LvalueRef<Const<Self>> , ) -> std_chrono_duration_long__std_ratio_1__1000000000__ { let this = this.const_cast(); return this .with(|__s| __s . since_epoch_ ) ;
} }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___
{
    #[offset(0)]
    #[byte_size(8)]
    since_epoch_: std_chrono_duration_long__std_ratio_1__1000000000__,
}
impl std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___ { pub  fn constructor_2(this: Ptr<Self>, d: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000000000__ >>, ) { let d = d.const_cast(); field!(this, since_epoch_).write(d.read() ); } pub fn time_since_epoch ( this: LvalueRef<Const<Self>> , ) -> std_chrono_duration_long__std_ratio_1__1000000000__ { let this = this.const_cast(); return this .with(|__s| __s . since_epoch_ ) ;
} }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_chrono_duration_values_long_ {}
impl std_chrono_duration_values_long_ {
    pub fn zero() -> i64 {
        return 0_i64;
    }
    pub fn max() -> i64 {
        return <i64>::MAX;
    }
    pub fn min() -> i64 {
        return (-9223372036854775808 as i64);
    }
}
pub fn duration_cast_31(
    d: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000000000__>>,
) -> std_chrono_duration_long__std_ratio_1__1__ {
    let d = d.const_cast();
    return {
        temporary!(__tmp_11: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<std_chrono_duration_long__std_ratio_1__1__> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_chrono_duration_long__std_ratio_1__1__::constructor_3_1(
                __v.as_pointer(),
                LvalueRef::bind(temporary!(
                    __tmp_11 = Rc::new(RefCell::new(
                        (if ((1000000000 as i64) == 1_i64) {
                            ({
                                (({
                                    std_chrono_duration_long__std_ratio_1__1000000000__::count(
                                        LvalueRef::bind((d).clone()),
                                    )
                                }) as i64)
                            } * { ((1 as i64) as i64) })
                        } else {
                            if ((1 as i64) == 1_i64) {
                                ({
                                    (({
                                        std_chrono_duration_long__std_ratio_1__1000000000__::count(
                                            LvalueRef::bind((d).clone()),
                                        )
                                    }) as i64)
                                } / { ((1000000000 as i64) as i64) })
                            } else {
                                ({
                                    ({
                                        (({
                                            std_chrono_duration_long__std_ratio_1__1000000000__::count ( LvalueRef::bind((d ).clone()) , )
                                        }) as i64)
                                    } * { ((1 as i64) as i64) })
                                } / { ((1000000000 as i64) as i64) })
                            }
                        } as i64)
                    ))
                )),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }
    };
}
pub fn duration_cast_26(
    d: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1__>>,
) -> std_chrono_duration_long__std_ratio_1__1000000000__ {
    let d = d.const_cast();
    return {
        temporary!(__tmp_12: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<std_chrono_duration_long__std_ratio_1__1000000000__> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_chrono_duration_long__std_ratio_1__1000000000__::constructor_3_1(
                __v.as_pointer(),
                LvalueRef::bind(temporary!(
                    __tmp_12 = Rc::new(RefCell::new(
                        (if ((1 as i64) == 1_i64) {
                            ({
                                (({
                                    std_chrono_duration_long__std_ratio_1__1__::count(
                                        LvalueRef::bind((d).clone()),
                                    )
                                }) as i64)
                            } * { ((1000000000 as i64) as i64) })
                        } else {
                            if ((1000000000 as i64) == 1_i64) {
                                ({
                                    (({
                                        std_chrono_duration_long__std_ratio_1__1__::count(
                                            LvalueRef::bind((d).clone()),
                                        )
                                    }) as i64)
                                } / { ((1 as i64) as i64) })
                            } else {
                                ({
                                    ({
                                        (({
                                            std_chrono_duration_long__std_ratio_1__1__::count(
                                                LvalueRef::bind((d).clone()),
                                            )
                                        }) as i64)
                                    } * { ((1000000000 as i64) as i64) })
                                } / { ((1 as i64) as i64) })
                            }
                        } as i64)
                    ))
                )),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }
    };
}
pub fn duration_cast_30(
    d: LvalueRef<Const<std_chrono_duration_long__std_ratio_3600__1__>>,
) -> std_chrono_duration_long__std_ratio_60__1__ {
    let d = d.const_cast();
    return {
        temporary!(__tmp_13: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<std_chrono_duration_long__std_ratio_60__1__> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_chrono_duration_long__std_ratio_60__1__::constructor_3_1(
                __v.as_pointer(),
                LvalueRef::bind(temporary!(
                    __tmp_13 = Rc::new(RefCell::new(
                        (if ((1 as i64) == 1_i64) {
                            ({
                                (({
                                    std_chrono_duration_long__std_ratio_3600__1__::count(
                                        LvalueRef::bind((d).clone()),
                                    )
                                }) as i64)
                            } * { ((60 as i64) as i64) })
                        } else {
                            if ((60 as i64) == 1_i64) {
                                ({
                                    (({
                                        std_chrono_duration_long__std_ratio_3600__1__::count(
                                            LvalueRef::bind((d).clone()),
                                        )
                                    }) as i64)
                                } / { ((1 as i64) as i64) })
                            } else {
                                ({
                                    ({
                                        (({
                                            std_chrono_duration_long__std_ratio_3600__1__::count(
                                                LvalueRef::bind((d).clone()),
                                            )
                                        }) as i64)
                                    } * { ((60 as i64) as i64) })
                                } / { ((1 as i64) as i64) })
                            }
                        } as i64)
                    ))
                )),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }
    };
}
pub fn duration_cast_27(
    d: LvalueRef<Const<std_chrono_duration_long__std_ratio_60__1__>>,
) -> std_chrono_duration_long__std_ratio_1__1__ {
    let d = d.const_cast();
    return {
        temporary!(__tmp_14: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<std_chrono_duration_long__std_ratio_1__1__> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_chrono_duration_long__std_ratio_1__1__::constructor_3_1(
                __v.as_pointer(),
                LvalueRef::bind(temporary!(
                    __tmp_14 = Rc::new(RefCell::new(
                        (if ((1 as i64) == 1_i64) {
                            ({
                                (({
                                    std_chrono_duration_long__std_ratio_60__1__::count(
                                        LvalueRef::bind((d).clone()),
                                    )
                                }) as i64)
                            } * { ((60 as i64) as i64) })
                        } else {
                            if ((60 as i64) == 1_i64) {
                                ({
                                    (({
                                        std_chrono_duration_long__std_ratio_60__1__::count(
                                            LvalueRef::bind((d).clone()),
                                        )
                                    }) as i64)
                                } / { ((1 as i64) as i64) })
                            } else {
                                ({
                                    ({
                                        (({
                                            std_chrono_duration_long__std_ratio_60__1__::count(
                                                LvalueRef::bind((d).clone()),
                                            )
                                        }) as i64)
                                    } * { ((60 as i64) as i64) })
                                } / { ((1 as i64) as i64) })
                            }
                        } as i64)
                    ))
                )),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }
    };
}
pub fn duration_cast_28(
    d: LvalueRef<Const<std_chrono_duration_long__std_ratio_86400__1__>>,
) -> std_chrono_duration_long__std_ratio_1__1__ {
    let d = d.const_cast();
    return {
        temporary!(__tmp_15: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<std_chrono_duration_long__std_ratio_1__1__> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_chrono_duration_long__std_ratio_1__1__::constructor_3_1(
                __v.as_pointer(),
                LvalueRef::bind(temporary!(
                    __tmp_15 = Rc::new(RefCell::new(
                        (if ((1 as i64) == 1_i64) {
                            ({
                                (({
                                    std_chrono_duration_long__std_ratio_86400__1__::count(
                                        LvalueRef::bind((d).clone()),
                                    )
                                }) as i64)
                            } * { ((86400 as i64) as i64) })
                        } else {
                            if ((86400 as i64) == 1_i64) {
                                ({
                                    (({
                                        std_chrono_duration_long__std_ratio_86400__1__::count(
                                            LvalueRef::bind((d).clone()),
                                        )
                                    }) as i64)
                                } / { ((1 as i64) as i64) })
                            } else {
                                ({
                                    ({
                                        (({
                                            std_chrono_duration_long__std_ratio_86400__1__::count(
                                                LvalueRef::bind((d).clone()),
                                            )
                                        }) as i64)
                                    } * { ((86400 as i64) as i64) })
                                } / { ((1 as i64) as i64) })
                            }
                        } as i64)
                    ))
                )),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }
    };
}
pub fn duration_cast_32(
    d: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000000000__>>,
) -> std_chrono_duration_long__std_ratio_1__1000000000__ {
    let d = d.const_cast();
    return {
        temporary!(__tmp_16: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<std_chrono_duration_long__std_ratio_1__1000000000__> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_chrono_duration_long__std_ratio_1__1000000000__::constructor_3_1(
                __v.as_pointer(),
                LvalueRef::bind(temporary!(
                    __tmp_16 = Rc::new(RefCell::new(
                        (if ((1 as i64) == 1_i64) {
                            ({
                                (({
                                    std_chrono_duration_long__std_ratio_1__1000000000__::count(
                                        LvalueRef::bind((d).clone()),
                                    )
                                }) as i64)
                            } * { ((1 as i64) as i64) })
                        } else {
                            if ((1 as i64) == 1_i64) {
                                ({
                                    (({
                                        std_chrono_duration_long__std_ratio_1__1000000000__::count(
                                            LvalueRef::bind((d).clone()),
                                        )
                                    }) as i64)
                                } / { ((1 as i64) as i64) })
                            } else {
                                ({
                                    ({
                                        (({
                                            std_chrono_duration_long__std_ratio_1__1000000000__::count ( LvalueRef::bind((d ).clone()) , )
                                        }) as i64)
                                    } * { ((1 as i64) as i64) })
                                } / { ((1 as i64) as i64) })
                            }
                        } as i64)
                    ))
                )),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }
    };
}
pub fn duration_cast_29(
    d: LvalueRef<Const<std_chrono_duration_long__std_ratio_3600__1__>>,
) -> std_chrono_duration_long__std_ratio_1__1__ {
    let d = d.const_cast();
    return {
        temporary!(__tmp_17: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<std_chrono_duration_long__std_ratio_1__1__> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_chrono_duration_long__std_ratio_1__1__::constructor_3_1(
                __v.as_pointer(),
                LvalueRef::bind(temporary!(
                    __tmp_17 = Rc::new(RefCell::new(
                        (if ((1 as i64) == 1_i64) {
                            ({
                                (({
                                    std_chrono_duration_long__std_ratio_3600__1__::count(
                                        LvalueRef::bind((d).clone()),
                                    )
                                }) as i64)
                            } * { ((3600 as i64) as i64) })
                        } else {
                            if ((3600 as i64) == 1_i64) {
                                ({
                                    (({
                                        std_chrono_duration_long__std_ratio_3600__1__::count(
                                            LvalueRef::bind((d).clone()),
                                        )
                                    }) as i64)
                                } / { ((1 as i64) as i64) })
                            } else {
                                ({
                                    ({
                                        (({
                                            std_chrono_duration_long__std_ratio_3600__1__::count(
                                                LvalueRef::bind((d).clone()),
                                            )
                                        }) as i64)
                                    } * { ((3600 as i64) as i64) })
                                } / { ((1 as i64) as i64) })
                            }
                        } as i64)
                    ))
                )),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }
    };
}
impl std_chrono_duration_long__std_ratio_1__1000000000__ {}
impl std_chrono_duration_long__std_ratio_1__1000000000__ {}
impl std_chrono_duration_long__std_ratio_1__1__ {}
impl std_chrono_duration_long__std_ratio_1__1__ {}
impl std_chrono_duration_long__std_ratio_1__1__ {}
impl std_chrono_duration_long__std_ratio_1__1__ {}
impl std_chrono_duration_long__std_ratio_1__1__ {}
impl std_chrono_duration_long__std_ratio_60__1__ {}
impl std_chrono_duration_long__std_ratio_60__1__ {}
impl std_chrono_duration_long__std_ratio_60__1__ {}
impl std_chrono_duration_long__std_ratio_3600__1__ {}
impl std_chrono_duration_long__std_ratio_86400__1__ {}
impl std_chrono_duration_long__std_ratio_86400__1__ {}
impl std_chrono_duration_long__std_ratio_86400__1__ {}
pub fn operator_add_33(
    a: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000000000__>>,
    b: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000000000__>>,
) -> std_chrono_duration_long__std_ratio_1__1000000000__ {
    let a = a.const_cast();
    let b = b.const_cast();
    return {
        temporary!(__tmp_19: Value<std_chrono_duration_long__std_ratio_1__1000000000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_20: Value<std_chrono_duration_long__std_ratio_1__1000000000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_18: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<std_chrono_duration_long__std_ratio_1__1000000000__> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_chrono_duration_long__std_ratio_1__1000000000__::constructor_3_1(
                __v.as_pointer(),
                LvalueRef::bind(temporary!(
                    __tmp_18 = Rc::new(RefCell::new(
                        ({
                            ({
                                std_chrono_duration_long__std_ratio_1__1000000000__::count(
                                    LvalueRef::bind(temporary!(
                                        __tmp_19 = Rc::new(RefCell::new(a.read()))
                                    )),
                                )
                            })
                        } + {
                            ({
                                std_chrono_duration_long__std_ratio_1__1000000000__::count(
                                    LvalueRef::bind(temporary!(
                                        __tmp_20 = Rc::new(RefCell::new(b.read()))
                                    )),
                                )
                            })
                        })
                    ))
                )),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }
    };
}
pub fn operator_sub_34(
    a: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000000000__>>,
    b: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000000000__>>,
) -> std_chrono_duration_long__std_ratio_1__1000000000__ {
    let a = a.const_cast();
    let b = b.const_cast();
    return {
        temporary!(__tmp_22: Value<std_chrono_duration_long__std_ratio_1__1000000000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_23: Value<std_chrono_duration_long__std_ratio_1__1000000000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_21: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<std_chrono_duration_long__std_ratio_1__1000000000__> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_chrono_duration_long__std_ratio_1__1000000000__::constructor_3_1(
                __v.as_pointer(),
                LvalueRef::bind(temporary!(
                    __tmp_21 = Rc::new(RefCell::new(
                        ({
                            ({
                                std_chrono_duration_long__std_ratio_1__1000000000__::count(
                                    LvalueRef::bind(temporary!(
                                        __tmp_22 = Rc::new(RefCell::new(a.read()))
                                    )),
                                )
                            })
                        } - {
                            ({
                                std_chrono_duration_long__std_ratio_1__1000000000__::count(
                                    LvalueRef::bind(temporary!(
                                        __tmp_23 = Rc::new(RefCell::new(b.read()))
                                    )),
                                )
                            })
                        })
                    ))
                )),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }
    };
}
pub fn operator_cmp_35(
    a: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000000000__>>,
    b: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000000000__>>,
) -> libcc2rs::StrongOrdering {
    let a = a.const_cast();
    let b = b.const_cast();
    return {
        temporary!(__tmp_24: Value<std_chrono_duration_long__std_ratio_1__1000000000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_25: Value<std_chrono_duration_long__std_ratio_1__1000000000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(
            &({
                std_chrono_duration_long__std_ratio_1__1000000000__::count(LvalueRef::bind(
                    temporary!(__tmp_24 = Rc::new(RefCell::new(a.read()))),
                ))
            }),
            &({
                std_chrono_duration_long__std_ratio_1__1000000000__::count(LvalueRef::bind(
                    temporary!(__tmp_25 = Rc::new(RefCell::new(b.read()))),
                ))
            }),
        ))
    };
}
pub fn operator_cmp_36(
    a: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000000000__>>,
    b: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1__>>,
) -> libcc2rs::StrongOrdering {
    let a = a.const_cast();
    let b = b.const_cast();
    return {
        temporary!(__tmp_26: Value<std_chrono_duration_long__std_ratio_1__1000000000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_27: Value<std_chrono_duration_long__std_ratio_1__1000000000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(
            &({
                std_chrono_duration_long__std_ratio_1__1000000000__::count(LvalueRef::bind(
                    temporary!(__tmp_26 = Rc::new(RefCell::new(a.read()))),
                ))
            }),
            &({
                std_chrono_duration_long__std_ratio_1__1000000000__::count(LvalueRef::bind(
                    temporary!(
                        __tmp_27,
                        std_chrono_duration_long__std_ratio_1__1000000000__::constructor_4_2(
                            __tmp_27.as_pointer(),
                            LvalueRef::bind((b).clone())
                        )
                    ),
                ))
            }),
        ))
    };
}
pub fn ceil_37(
    d: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1__>>,
) -> std_chrono_duration_long__std_ratio_1__1000000000__ {
    let d = d.const_cast();
    let t: Value<std_chrono_duration_long__std_ratio_1__1000000000__> = Rc::new(RefCell::new(
        ({ duration_cast_26(LvalueRef::bind((d).clone())) }),
    ));
    if libcc2rs::is_lt(
        ({
            operator_cmp_36(
                LvalueRef::bind(t.as_pointer()),
                LvalueRef::bind((d).clone()),
            )
        }),
    ) {
        return {
            temporary!(__tmp_28: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                let __v: Value<std_chrono_duration_long__std_ratio_1__1000000000__> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                std_chrono_duration_long__std_ratio_1__1000000000__::constructor_3_1(
                    __v.as_pointer(),
                    LvalueRef::bind(temporary!(
                        __tmp_28 = Rc::new(RefCell::new(
                            (({
                                std_chrono_duration_long__std_ratio_1__1000000000__::count(
                                    LvalueRef::bind(t.as_pointer()),
                                )
                            }) + 1_i64)
                        ))
                    )),
                );
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            }
        };
    }
    return (*t.borrow());
}pub fn operator_add_38 ( t: LvalueRef<Const<std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___ >>, d: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000000000__ >>, ) -> std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___{
    let t = t.const_cast();
    let d = d.const_cast();
    return {
        temporary!(__tmp_30: Value<std_chrono_duration_long__std_ratio_1__1000000000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_29: Value<std_chrono_duration_long__std_ratio_1__1000000000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___::constructor_2(__v.as_pointer(), LvalueRef::bind(temporary!(__tmp_29 = Rc::new(RefCell::new(( { temporary!(__tmp_30 = Rc::new(RefCell::new(( { std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___::time_since_epoch ( LvalueRef::bind((t ).clone()) , ) } ) ))); operator_add_33 ( LvalueRef ::bind ( __tmp_30.as_pointer() ) , LvalueRef ::bind ( (d ).clone() ) , ) } ) ))) )) ;
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }
    };
}
pub fn operator_sub_39(
    a: LvalueRef<Const<std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___ >>,
    b: LvalueRef<Const<std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___ >>,
) -> std_chrono_duration_long__std_ratio_1__1000000000__ {
    let a = a.const_cast();
    let b = b.const_cast();
    return {
        temporary!(__tmp_31: Value<std_chrono_duration_long__std_ratio_1__1000000000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_32: Value<std_chrono_duration_long__std_ratio_1__1000000000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(
                __tmp_31 = Rc::new(RefCell::new(
                    ({
                        std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___::time_since_epoch ( LvalueRef::bind((a ).clone()) , )
                    })
                ))
            );
            temporary!(
                __tmp_32 = Rc::new(RefCell::new(
                    ({
                        std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___::time_since_epoch ( LvalueRef::bind((b ).clone()) , )
                    })
                ))
            );
            operator_sub_34(
                LvalueRef::bind(__tmp_31.as_pointer()),
                LvalueRef::bind(__tmp_32.as_pointer()),
            )
        })
    };
}
pub fn operator_cmp_40(
    a: LvalueRef<Const<std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___ >>,
    b: LvalueRef<Const<std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___ >>,
) -> libcc2rs::StrongOrdering {
    let a = a.const_cast();
    let b = b.const_cast();
    return {
        temporary!(__tmp_33: Value<std_chrono_duration_long__std_ratio_1__1000000000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_34: Value<std_chrono_duration_long__std_ratio_1__1000000000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(
                __tmp_33 = Rc::new(RefCell::new(
                    ({
                        std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___::time_since_epoch ( LvalueRef::bind((a ).clone()) , )
                    })
                ))
            );
            temporary!(
                __tmp_34 = Rc::new(RefCell::new(
                    ({
                        std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___::time_since_epoch ( LvalueRef::bind((b ).clone()) , )
                    })
                ))
            );
            operator_cmp_35(
                LvalueRef::bind(__tmp_33.as_pointer()),
                LvalueRef::bind(__tmp_34.as_pointer()),
            )
        })
    };
}
pub fn __read_clock_41(mut id: i32) -> std_chrono_duration_long__std_ratio_1__1000000000__ {
    let time: Value<libcc2rs::Timespec> = Rc::new(RefCell::new(Default::default()));
    {
        let mut __tmp_35 = { (time.as_pointer()) };
        match nix::time::clock_gettime(nix::time::ClockId::from_raw((id))) {
            Ok(__ts) => {
                (__tmp_35).with_mut(|__t| {
                    __t.tv_sec = __ts.tv_sec() as i64;
                    __t.tv_nsec = __ts.tv_nsec() as i64;
                });
                0
            }
            Err(__e) => {
                libcc2rs::cpp2rust_errno().write(__e as i32);
                -1
            }
        }
    };
    return {
        temporary!(__tmp_36: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<std_chrono_duration_long__std_ratio_1__1000000000__> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_chrono_duration_long__std_ratio_1__1000000000__::constructor_3_1(
                __v.as_pointer(),
                LvalueRef::bind(temporary!(
                    __tmp_36 = Rc::new(RefCell::new(
                        ((({ (*time.borrow()).tv_sec } as i64) * 1000000000_i64) + {
                            (*time.borrow()).tv_nsec
                        })
                    ))
                )),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }
    };
}
libcc2rs::shared_static!(
    pub static is_steady_42: Value<bool> = Rc::new(RefCell::new(false));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_chrono_system_clock {}
impl std_chrono_system_clock {
    pub fn now ( ) -> std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___{
        let _noexcept = ::libcc2rs::NoExcept::new();
        return {
            temporary!(__tmp_37: Value<std_chrono_duration_long__std_ratio_1__1000000000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                let __v: Value<std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___::constructor_2(__v.as_pointer(), LvalueRef::bind(temporary!(__tmp_37 = Rc::new(RefCell::new(( { __read_clock_41 ( libc::CLOCK_REALTIME , ) } ) ))) )) ;
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            }
        };
    }
    pub fn to_time_t(
        t: LvalueRef<Const<std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___ >>,
    ) -> ::libc::time_t {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let t = t.const_cast();
        return {
            temporary!(__tmp_39: Value<std_chrono_duration_long__std_ratio_1__1000000000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_38: Value<std_chrono_duration_long__std_ratio_1__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            (({
                std_chrono_duration_long__std_ratio_1__1__::count(LvalueRef::bind(temporary!(
                    __tmp_38 = Rc::new(RefCell::new(
                        ({
                            temporary!(
                                __tmp_39 = Rc::new(RefCell::new(
                                    ({
                                        std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___::time_since_epoch ( LvalueRef::bind((t ).clone()) , )
                                    })
                                ))
                            );
                            duration_cast_31(LvalueRef::bind(__tmp_39.as_pointer()))
                        })
                    ))
                )))
            }) as ::libc::time_t)
        };
    }    pub fn from_time_t ( t : ::libc::time_t , ) -> std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___{
        let _noexcept = ::libcc2rs::NoExcept::new();
        let t: Value<::libc::time_t> = Rc::new(RefCell::new(t));
        return {
            temporary!(__tmp_41: Value<std_chrono_duration_long__std_ratio_1__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_40: Value<std_chrono_duration_long__std_ratio_1__1000000000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                let __v: Value<std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___::constructor_2(__v.as_pointer(), LvalueRef::bind(temporary!(__tmp_40, std_chrono_duration_long__std_ratio_1__1000000000__::constructor_4_2(__tmp_40.as_pointer(), LvalueRef::bind(temporary!(__tmp_41, std_chrono_duration_long__std_ratio_1__1__::constructor_3_1(__tmp_41.as_pointer(), LvalueRef::bind((t .as_pointer() ).reinterpret_cast::<i64 >() )) ) )) ) )) ;
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            }
        };
    }
}
libcc2rs::shared_static!(
    pub static is_steady_43: Value<bool> = Rc::new(RefCell::new(true));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_chrono_steady_clock {}
impl std_chrono_steady_clock {
    pub fn now ( ) -> std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___{
        let _noexcept = ::libcc2rs::NoExcept::new();
        return {
            temporary!(__tmp_42: Value<std_chrono_duration_long__std_ratio_1__1000000000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                let __v: Value<std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___::constructor_2(__v.as_pointer(), LvalueRef::bind(temporary!(__tmp_42 = Rc::new(RefCell::new(( { __read_clock_41 ( libc::CLOCK_MONOTONIC , ) } ) ))) )) ;
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            }
        };
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_equal_to_int_ {}
impl std_equal_to_int_ {
    pub fn operator_call(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<Const<i32>>,
        b: LvalueRef<Const<i32>>,
    ) -> bool {
        let this = this.const_cast();
        let a = a.const_cast();
        let b = b.const_cast();
        return ({ (a.read()) } == { (b.read()) });
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_allocator_arg_t {}
impl std___cpp2rust_tuple_elements_0__int__int_ {
    pub fn constructor_2_1(
        this: Ptr<Self>,
        mut tag: std___cpp2rust_elements_tag,
        first: LvalueRef<i32>,
        rest: RvalueRef<i32>,
    ) {
        let first = first.as_pointer();
        let rest = rest.as_pointer();
        std___cpp2rust_tuple_elements_1__int_::constructor_2_1(
            field_ptr!(this, __base),
            tag,
            RvalueRef::bind((rest).clone()),
        );
        field!(this, element).write((first.read()));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___cpp2rust_tuple_elements_0__int__int_ {
    #[offset(0)]
    #[byte_size(4)]
    pub __base: std___cpp2rust_tuple_elements_1__int_,
    #[offset(4)]
    pub element: i32,
}
impl Upcast<std___cpp2rust_tuple_elements_1__int_> for std___cpp2rust_tuple_elements_0__int__int_ {
    fn upcast(
        __p: Ptr<std___cpp2rust_tuple_elements_0__int__int_>,
    ) -> Ptr<std___cpp2rust_tuple_elements_1__int_> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std___cpp2rust_tuple_elements_0__int__int_>
    for std___cpp2rust_tuple_elements_1__int_
{
    fn downcast(
        __p: Ptr<std___cpp2rust_tuple_elements_1__int_>,
    ) -> Ptr<std___cpp2rust_tuple_elements_0__int__int_> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std___cpp2rust_tuple_elements_0__int__int_>(offset_of_field!(
                std___cpp2rust_tuple_elements_0__int__int_,
                __base
            ))
        })
    }
}
impl Upcast<std___cpp2rust_tuple_elements_2_> for std___cpp2rust_tuple_elements_0__int__int_ {
    fn upcast(
        __p: Ptr<std___cpp2rust_tuple_elements_0__int__int_>,
    ) -> Ptr<std___cpp2rust_tuple_elements_2_> {
        (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base))
    }
}
impl Downcast<std___cpp2rust_tuple_elements_0__int__int_> for std___cpp2rust_tuple_elements_2_ {
    fn downcast(
        __p: Ptr<std___cpp2rust_tuple_elements_2_>,
    ) -> Ptr<std___cpp2rust_tuple_elements_0__int__int_> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std___cpp2rust_tuple_elements_1__int_>(offset_of_field!(
                std___cpp2rust_tuple_elements_1__int_,
                __base
            ))
            .derived_ptr::<std___cpp2rust_tuple_elements_0__int__int_>(offset_of_field!(
                std___cpp2rust_tuple_elements_0__int__int_,
                __base
            ))
        })
    }
}
impl std___cpp2rust_tuple_elements_0__int__int_ {}
impl std___cpp2rust_tuple_elements_1__int_ {
    pub fn constructor_2_1(
        this: Ptr<Self>,
        mut _a0: std___cpp2rust_elements_tag,
        first: RvalueRef<i32>,
    ) {
        let first = first.as_pointer();
        field!(this, __base).write(<std___cpp2rust_tuple_elements_2_>::default());
        field!(this, element).write((first.read()));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(4)]
pub struct std___cpp2rust_tuple_elements_1__int_ {
    #[offset(0)]
    #[byte_size(1)]
    pub __base: std___cpp2rust_tuple_elements_2_,
    #[offset(0)]
    pub element: i32,
}
impl Upcast<std___cpp2rust_tuple_elements_2_> for std___cpp2rust_tuple_elements_1__int_ {
    fn upcast(
        __p: Ptr<std___cpp2rust_tuple_elements_1__int_>,
    ) -> Ptr<std___cpp2rust_tuple_elements_2_> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std___cpp2rust_tuple_elements_1__int_> for std___cpp2rust_tuple_elements_2_ {
    fn downcast(
        __p: Ptr<std___cpp2rust_tuple_elements_2_>,
    ) -> Ptr<std___cpp2rust_tuple_elements_1__int_> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std___cpp2rust_tuple_elements_1__int_>(offset_of_field!(
                std___cpp2rust_tuple_elements_1__int_,
                __base
            ))
        })
    }
}
impl std___cpp2rust_tuple_elements_1__int_ {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(1)]
pub struct std___cpp2rust_tuple_elements_2_ {}
impl std___cpp2rust_tuple_elements_2_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for std___cpp2rust_tuple_elements_2_ {
    fn default() -> Self {
        { std___cpp2rust_tuple_elements_2_ {} }
    }
}
impl std___cpp2rust_tuple_elements_0__const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char___ { pub  fn constructor_2_1(this: Ptr<Self>, mut tag: std___cpp2rust_elements_tag , first: Ptr< i8 > , rest: RvalueRef<Vec<i8> >, ) { let rest = rest.as_pointer(); std___cpp2rust_tuple_elements_1__std_basic_string_char__std_char_traits_char___std_allocator_char___::constructor_2_1(field_ptr!(this, __base), tag , RvalueRef::bind((rest ).clone() )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
 } }); field!(this, element).write((first ).clone() ); } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(40)]
pub struct std___cpp2rust_tuple_elements_0__const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char___ { #[offset(0)] #[byte_size(32)] pub __base : std___cpp2rust_tuple_elements_1__std_basic_string_char__std_char_traits_char___std_allocator_char___ , #[offset(32)] #[byte_size(8)] pub element : Ptr< i8 > , }
impl Upcast<std___cpp2rust_tuple_elements_1__std_basic_string_char__std_char_traits_char___std_allocator_char___> for std___cpp2rust_tuple_elements_0__const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char___ {  fn upcast(__p: Ptr< std___cpp2rust_tuple_elements_0__const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char___ > ) -> Ptr< std___cpp2rust_tuple_elements_1__std_basic_string_char__std_char_traits_char___std_allocator_char___ >  { (__p).map_non_null(|__p| field_ptr!(__p, __base)) } }
impl Downcast<std___cpp2rust_tuple_elements_0__const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char___> for std___cpp2rust_tuple_elements_1__std_basic_string_char__std_char_traits_char___std_allocator_char___ {  fn downcast(__p: Ptr< std___cpp2rust_tuple_elements_1__std_basic_string_char__std_char_traits_char___std_allocator_char___ > ) -> Ptr< std___cpp2rust_tuple_elements_0__const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char___ >  { (__p).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tuple_elements_0__const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char___>(offset_of_field!(std___cpp2rust_tuple_elements_0__const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char___, __base))) } }
impl Upcast<std___cpp2rust_tuple_elements_2_> for std___cpp2rust_tuple_elements_0__const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char___ {  fn upcast(__p: Ptr< std___cpp2rust_tuple_elements_0__const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char___ > ) -> Ptr< std___cpp2rust_tuple_elements_2_ >  { (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base)) } }
impl Downcast<std___cpp2rust_tuple_elements_0__const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char___> for std___cpp2rust_tuple_elements_2_ {  fn downcast(__p: Ptr< std___cpp2rust_tuple_elements_2_ > ) -> Ptr< std___cpp2rust_tuple_elements_0__const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char___ >  { (__p).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tuple_elements_1__std_basic_string_char__std_char_traits_char___std_allocator_char___>(offset_of_field!(std___cpp2rust_tuple_elements_1__std_basic_string_char__std_char_traits_char___std_allocator_char___, __base)).derived_ptr::<std___cpp2rust_tuple_elements_0__const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char___>(offset_of_field!(std___cpp2rust_tuple_elements_0__const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char___, __base))) } }
impl std___cpp2rust_tuple_elements_0__const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char___ { pub  fn constructor_7(this: Ptr<Self>, _a0: RvalueRef<std___cpp2rust_tuple_elements_0__const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char___ >, ) { let _a0 = _a0.as_pointer(); std___cpp2rust_tuple_elements_1__std_basic_string_char__std_char_traits_char___std_allocator_char___::constructor_7(field_ptr!(this, __base), RvalueRef::bind(field_ptr!(_a0 , __base) )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
 } }); field!(this, element).write({ (*_a0.upgrade().deref()) . element .clone() } ); } }
impl std___cpp2rust_tuple_elements_1__std_basic_string_char__std_char_traits_char___std_allocator_char___ { pub  fn constructor_2_1(this: Ptr<Self>, mut _a0: std___cpp2rust_elements_tag , first: RvalueRef<Vec<i8> >, ) { let first = first.as_pointer(); field!(this, __base).write(<std___cpp2rust_tuple_elements_2_ >::default() ); field!(this, element).write(first.with_mut(|__v: &mut Vec<i8>| __v.take_chars()) ); let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, element)));
 } }); } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(32)]
pub struct std___cpp2rust_tuple_elements_1__std_basic_string_char__std_char_traits_char___std_allocator_char___
{
    #[offset(0)]
    #[byte_size(1)]
    pub __base: std___cpp2rust_tuple_elements_2_,
    #[offset(0)]
    #[byte_size(32)]
    pub element: Vec<i8>,
}
impl Upcast<std___cpp2rust_tuple_elements_2_> for std___cpp2rust_tuple_elements_1__std_basic_string_char__std_char_traits_char___std_allocator_char___ {  fn upcast(__p: Ptr< std___cpp2rust_tuple_elements_1__std_basic_string_char__std_char_traits_char___std_allocator_char___ > ) -> Ptr< std___cpp2rust_tuple_elements_2_ >  { (__p).map_non_null(|__p| field_ptr!(__p, __base)) } }
impl Downcast<std___cpp2rust_tuple_elements_1__std_basic_string_char__std_char_traits_char___std_allocator_char___> for std___cpp2rust_tuple_elements_2_ {  fn downcast(__p: Ptr< std___cpp2rust_tuple_elements_2_ > ) -> Ptr< std___cpp2rust_tuple_elements_1__std_basic_string_char__std_char_traits_char___std_allocator_char___ >  { (__p).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tuple_elements_1__std_basic_string_char__std_char_traits_char___std_allocator_char___>(offset_of_field!(std___cpp2rust_tuple_elements_1__std_basic_string_char__std_char_traits_char___std_allocator_char___, __base))) } }
impl std___cpp2rust_tuple_elements_1__std_basic_string_char__std_char_traits_char___std_allocator_char___ { pub  fn constructor_7(this: Ptr<Self>, _a0: RvalueRef<std___cpp2rust_tuple_elements_1__std_basic_string_char__std_char_traits_char___std_allocator_char___ >, ) { let _a0 = _a0.as_pointer(); field!(this, __base).write({ (*_a0.upgrade().deref()) . __base  } ); field!(this, element).write(field!(_a0, element).with_mut(|__v: &mut Vec<i8>| __v.take_chars()) ); let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, element)));
 } }); } }
impl std___cpp2rust_tuple_elements_0__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____ptr_ { pub  fn constructor_2_1(this: Ptr<Self>, mut _a0: std___cpp2rust_elements_tag , first: RvalueRef<Ptr< std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43___ > >, ) { let first = first.as_pointer(); field!(this, __base).write(<std___cpp2rust_tuple_elements_1_ >::default() ); field!(this, element).write((first.read()) ); } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___cpp2rust_tuple_elements_0__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____ptr_ { #[offset(0)] #[byte_size(1)] pub __base : std___cpp2rust_tuple_elements_1_ , #[offset(0)] #[byte_size(8)] pub element : Ptr< std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43___ > , }
impl Upcast<std___cpp2rust_tuple_elements_1_> for std___cpp2rust_tuple_elements_0__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____ptr_ {  fn upcast(__p: Ptr< std___cpp2rust_tuple_elements_0__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____ptr_ > ) -> Ptr< std___cpp2rust_tuple_elements_1_ >  { (__p).map_non_null(|__p| field_ptr!(__p, __base)) } }
impl Downcast<std___cpp2rust_tuple_elements_0__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____ptr_> for std___cpp2rust_tuple_elements_1_ {  fn downcast(__p: Ptr< std___cpp2rust_tuple_elements_1_ > ) -> Ptr< std___cpp2rust_tuple_elements_0__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____ptr_ >  { (__p).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tuple_elements_0__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____ptr_>(offset_of_field!(std___cpp2rust_tuple_elements_0__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____ptr_, __base))) } }
impl std___cpp2rust_tuple_elements_0__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____ptr_ { }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(1)]
pub struct std___cpp2rust_tuple_elements_1_ {}
impl std___cpp2rust_tuple_elements_1_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for std___cpp2rust_tuple_elements_1_ {
    fn default() -> Self {
        { std___cpp2rust_tuple_elements_1_ {} }
    }
}
impl std___cpp2rust_tuple_elements_0__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____ptr_ { pub  fn constructor_2_1(this: Ptr<Self>, mut _a0: std___cpp2rust_elements_tag , first: RvalueRef<Ptr< std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46___ > >, ) { let first = first.as_pointer(); field!(this, __base).write(<std___cpp2rust_tuple_elements_1_ >::default() ); field!(this, element).write((first.read()) ); } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___cpp2rust_tuple_elements_0__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____ptr_ { #[offset(0)] #[byte_size(1)] pub __base : std___cpp2rust_tuple_elements_1_ , #[offset(0)] #[byte_size(8)] pub element : Ptr< std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46___ > , }
impl Upcast<std___cpp2rust_tuple_elements_1_> for std___cpp2rust_tuple_elements_0__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____ptr_ {  fn upcast(__p: Ptr< std___cpp2rust_tuple_elements_0__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____ptr_ > ) -> Ptr< std___cpp2rust_tuple_elements_1_ >  { (__p).map_non_null(|__p| field_ptr!(__p, __base)) } }
impl Downcast<std___cpp2rust_tuple_elements_0__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____ptr_> for std___cpp2rust_tuple_elements_1_ {  fn downcast(__p: Ptr< std___cpp2rust_tuple_elements_1_ > ) -> Ptr< std___cpp2rust_tuple_elements_0__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____ptr_ >  { (__p).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tuple_elements_0__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____ptr_>(offset_of_field!(std___cpp2rust_tuple_elements_0__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____ptr_, __base))) } }
impl std___cpp2rust_tuple_elements_0__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____ptr_ { }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_elements_tag {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_indices__ {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_indices_0__1_ {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_indices_0_ {}
pub fn __cpp2rust_element_44(
    elements: LvalueRef<std___cpp2rust_tuple_elements_0__int__int_>,
) -> LvalueRef<i32> {
    let elements = elements.as_pointer();
    return LvalueRef::bind(field_ptr!(elements, element));
}
pub fn __cpp2rust_element_45(
    elements: LvalueRef<std___cpp2rust_tuple_elements_1__int_>,
) -> LvalueRef<i32> {
    let elements = elements.as_pointer();
    return LvalueRef::bind(field_ptr!(elements, element));
}
pub fn __cpp2rust_element_46(
    elements: LvalueRef<std___cpp2rust_tuple_elements_0__const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char___ >,
) -> LvalueRef<Ptr<i8>> {
    let elements = elements.as_pointer();
    return LvalueRef::bind(field_ptr!(elements, element));
}
pub fn __cpp2rust_element_47(
    elements: LvalueRef<std___cpp2rust_tuple_elements_1__std_basic_string_char__std_char_traits_char___std_allocator_char___ >,
) -> LvalueRef<Vec<i8>> {
    let elements = elements.as_pointer();
    return LvalueRef::bind(field_ref!(elements, element).as_pointer());
}pub fn __cpp2rust_element_48 ( elements: LvalueRef<std___cpp2rust_tuple_elements_0__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____ptr_ >, ) -> LvalueRef<Ptr< std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43___ > >{
    let elements = elements.as_pointer();
    return LvalueRef::bind(field_ptr!(elements, element));
}pub fn __cpp2rust_element_49 ( elements: LvalueRef<std___cpp2rust_tuple_elements_0__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____ptr_ >, ) -> LvalueRef<Ptr< std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46___ > >{
    let elements = elements.as_pointer();
    return LvalueRef::bind(field_ptr!(elements, element));
}
pub fn __cpp2rust_element_50(
    elements: LvalueRef<Const<std___cpp2rust_tuple_elements_0__int__int_>>,
) -> LvalueRef<Const<i32>> {
    let elements = elements.const_cast();
    return LvalueRef::bind(field_ptr!(elements, element));
}
pub fn __cpp2rust_element_51(
    elements: LvalueRef<Const<std___cpp2rust_tuple_elements_1__int_>>,
) -> LvalueRef<Const<i32>> {
    let elements = elements.const_cast();
    return LvalueRef::bind(field_ptr!(elements, element));
}
pub fn __cpp2rust_element_52(
    elements: LvalueRef<Const<std___cpp2rust_tuple_elements_0__const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char___ >>,
) -> LvalueRef<Const<Ptr<i8>>> {
    let elements = elements.const_cast();
    return LvalueRef::bind(field_ptr!(elements, element));
}
pub fn __cpp2rust_element_53(
    elements: LvalueRef<Const<std___cpp2rust_tuple_elements_1__std_basic_string_char__std_char_traits_char___std_allocator_char___ >>,
) -> LvalueRef<Const<Vec<i8>>> {
    let elements = elements.const_cast();
    return LvalueRef::bind(field_ref!(elements, element).as_pointer());
}pub fn __cpp2rust_element_54 ( elements: LvalueRef<Const<std___cpp2rust_tuple_elements_0__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____ptr_ >>, ) -> LvalueRef<Const<Ptr< std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43___ > >>{
    let elements = elements.const_cast();
    return LvalueRef::bind(field_ptr!(elements, element));
}pub fn __cpp2rust_element_55 ( elements: LvalueRef<Const<std___cpp2rust_tuple_elements_0__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____ptr_ >>, ) -> LvalueRef<Const<Ptr< std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46___ > >>{
    let elements = elements.const_cast();
    return LvalueRef::bind(field_ptr!(elements, element));
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(1)]
pub struct std_tuple__ {}
impl std_tuple__ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn swap(this: LvalueRef<Self>, _a0: LvalueRef<std_tuple__>) {
        let this = this.as_pointer();
        let _a0 = _a0.as_pointer();
    }
}
impl Default for std_tuple__ {
    fn default() -> Self {
        { std_tuple__ {} }
    }
}
impl std_tuple_int__int_ {
    pub fn constructor_3_1(this: Ptr<Self>, values_0: LvalueRef<i32>, values_1: RvalueRef<i32>) {
        let values_0 = values_0.as_pointer();
        let values_1 = values_1.as_pointer();
        std___cpp2rust_tuple_elements_0__int__int_::constructor_2_1(
            field_ptr!(this, __elements),
            <std___cpp2rust_elements_tag>::default(),
            LvalueRef::bind((values_0).clone()),
            RvalueRef::bind((values_1).clone()),
        );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, CppRecord, VaArg, Destructible, TriviallyDestructible)]
#[byte_size(8)]
pub struct std_tuple_int__int_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __elements: std___cpp2rust_tuple_elements_0__int__int_,
}
impl std_tuple_int__int_ {
    fn __assign_28_int_int_0_1(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_tuple_int__int_>>,
        mut _a1: std___cpp2rust_indices_0__1_,
    ) {
        let this = this.as_pointer();
        let other = other.const_cast();
        {
            let __rhs =
                (({ __cpp2rust_element_50(LvalueRef::bind(field_ptr!(other, __elements))) })
                    .const_cast()
                    .read());
            ({ __cpp2rust_element_44(LvalueRef::bind(field_ptr!(this, __elements))) })
                .as_pointer()
                .write(__rhs);
            let __rhs = (({
                __cpp2rust_element_51(LvalueRef::bind(field_ptr!(
                    field_ptr!(other, __elements),
                    __base
                )))
            })
            .const_cast()
            .read());
            ({
                __cpp2rust_element_45(LvalueRef::bind(field_ptr!(
                    field_ptr!(this, __elements),
                    __base
                )))
            })
            .as_pointer()
            .write(__rhs)
        };
    }
    fn __assign_moved_29_int_int_0_1(
        this: LvalueRef<Self>,
        other: LvalueRef<std_tuple_int__int_>,
        mut _a1: std___cpp2rust_indices_0__1_,
    ) {
        let this = this.as_pointer();
        let other = other.as_pointer();
        {
            let __rhs =
                (({ __cpp2rust_element_44(LvalueRef::bind(field_ptr!(other, __elements))) })
                    .as_pointer()
                    .read());
            ({ __cpp2rust_element_44(LvalueRef::bind(field_ptr!(this, __elements))) })
                .as_pointer()
                .write(__rhs);
            let __rhs = (({
                __cpp2rust_element_45(LvalueRef::bind(field_ptr!(
                    field_ptr!(other, __elements),
                    __base
                )))
            })
            .as_pointer()
            .read());
            ({
                __cpp2rust_element_45(LvalueRef::bind(field_ptr!(
                    field_ptr!(this, __elements),
                    __base
                )))
            })
            .as_pointer()
            .write(__rhs)
        };
    }
}
impl CopyAssignable for std_tuple_int__int_ {
    fn copy_assign(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_tuple_int__int_>>,
    ) -> LvalueRef<std_tuple_int__int_> {
        let this = this.as_pointer();
        let other = other.const_cast();
        ({
            std_tuple_int__int_::__assign_28_int_int_0_1(
                LvalueRef::bind(this.clone()),
                LvalueRef::bind((other).clone()),
                <std___cpp2rust_indices_0__1_>::default(),
            )
        });
        return LvalueRef::bind((this).clone());
    }
}
impl MoveAssignable for std_tuple_int__int_ {
    fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<std_tuple_int__int_>,
    ) -> LvalueRef<std_tuple_int__int_> {
        let this = this.as_pointer();
        let other = other.as_pointer();
        ({
            std_tuple_int__int_::__assign_moved_29_int_int_0_1(
                LvalueRef::bind(this.clone()),
                LvalueRef::bind((other).clone()),
                <std___cpp2rust_indices_0__1_>::default(),
            )
        });
        return LvalueRef::bind((this).clone());
    }
}
impl std_tuple_const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    pub fn constructor_3_1(this: Ptr<Self>, values_0: Ptr<i8>, values_1: RvalueRef<Vec<i8>>) {
        let values_1 = values_1.as_pointer();
        std___cpp2rust_tuple_elements_0__const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char___::constructor_2_1(field_ptr!(this, __elements), <std___cpp2rust_elements_tag >::default() , (values_0 ).clone() , RvalueRef::bind((values_1 ).clone() )) ;
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __elements)));
            }
        });
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Clone, CppRecord, VaArg, Destructible)]
#[byte_size(40)]
pub struct std_tuple_const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char___ { #[offset(0)] #[byte_size(40)] pub __elements : std___cpp2rust_tuple_elements_0__const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char___ , }
impl std_tuple_const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    pub fn constructor_5(
        this: Ptr<Self>,
        _a0: RvalueRef<std_tuple_const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char___ >,
    ) {
        let _a0 = _a0.as_pointer();
        std___cpp2rust_tuple_elements_0__const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char___::constructor_7(field_ptr!(this, __elements), RvalueRef::bind(field_ptr!(_a0 , __elements) )) ;
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __elements)));
            }
        });
    }
    fn __assign_28_const_char_ptr_class_std_basic_string_char__0_1(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_tuple_const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char___ >>,
        mut _a1: std___cpp2rust_indices_0__1_,
    ) {
        let this = this.as_pointer();
        let other = other.const_cast();
        {
            let __rhs =
                (({ __cpp2rust_element_52(LvalueRef::bind(field_ptr!(other, __elements))) })
                    .const_cast()
                    .read());
            ({ __cpp2rust_element_46(LvalueRef::bind(field_ptr!(this, __elements))) })
                .as_pointer()
                .write(__rhs);
            match (
                ({
                    __cpp2rust_element_47(LvalueRef::bind(field_ptr!(
                        field_ptr!(this, __elements),
                        __base
                    )))
                })
                .as_pointer(),
                ({
                    __cpp2rust_element_53(LvalueRef::bind(field_ptr!(
                        field_ptr!(other, __elements),
                        __base
                    )))
                })
                .const_cast(),
            ) {
                (__tmp_43, __tmp_44) => {
                    __tmp_43.write(({ (*__tmp_44.upgrade().deref()).clone() }));
                }
            }
        };
    }
    fn __assign_moved_29_const_char_ptr_class_std_basic_string_char__0_1(
        this: LvalueRef<Self>,
        other: LvalueRef<std_tuple_const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char___ >,
        mut _a1: std___cpp2rust_indices_0__1_,
    ) {
        let this = this.as_pointer();
        let other = other.as_pointer();
        {
            let __rhs =
                (({ __cpp2rust_element_46(LvalueRef::bind(field_ptr!(other, __elements))) })
                    .as_pointer()
                    .read());
            ({ __cpp2rust_element_46(LvalueRef::bind(field_ptr!(this, __elements))) })
                .as_pointer()
                .write(__rhs);
            match (
                ({
                    __cpp2rust_element_47(LvalueRef::bind(field_ptr!(
                        field_ptr!(this, __elements),
                        __base
                    )))
                })
                .as_pointer(),
                ({
                    __cpp2rust_element_47(LvalueRef::bind(field_ptr!(
                        field_ptr!(other, __elements),
                        __base
                    )))
                })
                .as_pointer(),
            ) {
                (__tmp_45, __tmp_46) => {
                    __tmp_45.write(__tmp_46.with_mut(|__v: &mut Vec<i8>| __v.take_chars()));
                }
            }
        };
    }
}
impl CopyAssignable for std_tuple_const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char___ { fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std_tuple_const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char___ >>, ) -> LvalueRef<std_tuple_const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char___ > { let this = this.as_pointer(); let other = other.const_cast(); ( { std_tuple_const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char___::__assign_28_const_char_ptr_class_std_basic_string_char__0_1 ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , <std___cpp2rust_indices_0__1_ >::default() , ) } ) ;
return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl MoveAssignable for std_tuple_const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char___ { fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std_tuple_const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char___ >, ) -> LvalueRef<std_tuple_const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char___ > { let this = this.as_pointer(); let other = other.as_pointer(); ( { std_tuple_const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char___::__assign_moved_29_const_char_ptr_class_std_basic_string_char__0_1 ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , <std___cpp2rust_indices_0__1_ >::default() , ) } ) ;
return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl std_tuple_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____ptr_ { pub  fn constructor_3_1(this: Ptr<Self>, values: RvalueRef<Ptr< std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43___ > >, ) { let values = values.as_pointer(); std___cpp2rust_tuple_elements_0__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____ptr_::constructor_2_1(field_ptr!(this, __elements), <std___cpp2rust_elements_tag >::default() , RvalueRef::bind((values ).clone() )) ;
} }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Clone, CppRecord, VaArg, Destructible, TriviallyDestructible)]
#[byte_size(8)]
pub struct std_tuple_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____ptr_ { #[offset(0)] #[byte_size(8)] pub __elements : std___cpp2rust_tuple_elements_0__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____ptr_ , }
impl std_tuple_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____ptr_ { fn __assign_28_class_std___cpp2rust_async_state_int__class_std___cpp2rust_async_call_int__class__lambda_at_program_thread_pool_cpp_172_43_____ptr_0 ( this: LvalueRef<Self> , other: LvalueRef<Const<std_tuple_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____ptr_ >>, mut _a1 : std___cpp2rust_indices_0_ , ) { let this = this.as_pointer(); let other = other.const_cast(); let __rhs = ((( { __cpp2rust_element_54 ( LvalueRef ::bind ( field_ptr!(other , __elements) ) , ) } ) ).const_cast().read()) ;
(( { __cpp2rust_element_48 ( LvalueRef ::bind ( field_ptr!(this , __elements) ) , ) } ) ).as_pointer() .write( __rhs ) ;
} fn __assign_moved_29_class_std___cpp2rust_async_state_int__class_std___cpp2rust_async_call_int__class__lambda_at_program_thread_pool_cpp_172_43_____ptr_0 ( this: LvalueRef<Self> , other: LvalueRef<std_tuple_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____ptr_ >, mut _a1 : std___cpp2rust_indices_0_ , ) { let this = this.as_pointer(); let other = other.as_pointer(); let __rhs = ((( { __cpp2rust_element_48 ( LvalueRef ::bind ( field_ptr!(other , __elements) ) , ) } ) ).as_pointer().read()) ;
(( { __cpp2rust_element_48 ( LvalueRef ::bind ( field_ptr!(this , __elements) ) , ) } ) ).as_pointer() .write( __rhs ) ;
} }
impl CopyAssignable for std_tuple_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____ptr_ { fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std_tuple_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____ptr_ >>, ) -> LvalueRef<std_tuple_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____ptr_ > { let this = this.as_pointer(); let other = other.const_cast(); ( { std_tuple_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____ptr_::__assign_28_class_std___cpp2rust_async_state_int__class_std___cpp2rust_async_call_int__class__lambda_at_program_thread_pool_cpp_172_43_____ptr_0 ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , <std___cpp2rust_indices_0_ >::default() , ) } ) ;
return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl MoveAssignable for std_tuple_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____ptr_ { fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std_tuple_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____ptr_ >, ) -> LvalueRef<std_tuple_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____ptr_ > { let this = this.as_pointer(); let other = other.as_pointer(); ( { std_tuple_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____ptr_::__assign_moved_29_class_std___cpp2rust_async_state_int__class_std___cpp2rust_async_call_int__class__lambda_at_program_thread_pool_cpp_172_43_____ptr_0 ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , <std___cpp2rust_indices_0_ >::default() , ) } ) ;
return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl std_tuple_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____ptr_ { pub  fn constructor_3_1(this: Ptr<Self>, values: RvalueRef<Ptr< std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46___ > >, ) { let values = values.as_pointer(); std___cpp2rust_tuple_elements_0__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____ptr_::constructor_2_1(field_ptr!(this, __elements), <std___cpp2rust_elements_tag >::default() , RvalueRef::bind((values ).clone() )) ;
} }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Clone, CppRecord, VaArg, Destructible, TriviallyDestructible)]
#[byte_size(8)]
pub struct std_tuple_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____ptr_ { #[offset(0)] #[byte_size(8)] pub __elements : std___cpp2rust_tuple_elements_0__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____ptr_ , }
impl std_tuple_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____ptr_ { fn __assign_28_class_std___cpp2rust_async_state_int__class_std___cpp2rust_async_call_int__class__lambda_at_program_thread_pool_cpp_173_46_____ptr_0 ( this: LvalueRef<Self> , other: LvalueRef<Const<std_tuple_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____ptr_ >>, mut _a1 : std___cpp2rust_indices_0_ , ) { let this = this.as_pointer(); let other = other.const_cast(); let __rhs = ((( { __cpp2rust_element_55 ( LvalueRef ::bind ( field_ptr!(other , __elements) ) , ) } ) ).const_cast().read()) ;
(( { __cpp2rust_element_49 ( LvalueRef ::bind ( field_ptr!(this , __elements) ) , ) } ) ).as_pointer() .write( __rhs ) ;
} fn __assign_moved_29_class_std___cpp2rust_async_state_int__class_std___cpp2rust_async_call_int__class__lambda_at_program_thread_pool_cpp_173_46_____ptr_0 ( this: LvalueRef<Self> , other: LvalueRef<std_tuple_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____ptr_ >, mut _a1 : std___cpp2rust_indices_0_ , ) { let this = this.as_pointer(); let other = other.as_pointer(); let __rhs = ((( { __cpp2rust_element_49 ( LvalueRef ::bind ( field_ptr!(other , __elements) ) , ) } ) ).as_pointer().read()) ;
(( { __cpp2rust_element_49 ( LvalueRef ::bind ( field_ptr!(this , __elements) ) , ) } ) ).as_pointer() .write( __rhs ) ;
} }
impl CopyAssignable for std_tuple_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____ptr_ { fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std_tuple_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____ptr_ >>, ) -> LvalueRef<std_tuple_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____ptr_ > { let this = this.as_pointer(); let other = other.const_cast(); ( { std_tuple_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____ptr_::__assign_28_class_std___cpp2rust_async_state_int__class_std___cpp2rust_async_call_int__class__lambda_at_program_thread_pool_cpp_173_46_____ptr_0 ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , <std___cpp2rust_indices_0_ >::default() , ) } ) ;
return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl MoveAssignable for std_tuple_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____ptr_ { fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std_tuple_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____ptr_ >, ) -> LvalueRef<std_tuple_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____ptr_ > { let this = this.as_pointer(); let other = other.as_pointer(); ( { std_tuple_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____ptr_::__assign_moved_29_class_std___cpp2rust_async_state_int__class_std___cpp2rust_async_call_int__class__lambda_at_program_thread_pool_cpp_173_46_____ptr_0 ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , <std___cpp2rust_indices_0_ >::default() , ) } ) ;
return LvalueRef ::bind ( (this ).clone() ) ;
} }
pub fn get_56(t: LvalueRef<std_tuple_int__int_>) -> LvalueRef<i32> {
    let t = t.as_pointer();
    return LvalueRef::bind(
        ({ __cpp2rust_element_44(LvalueRef::bind(field_ptr!(t, __elements))) }).as_pointer(),
    );
}
pub fn get_57(t: LvalueRef<std_tuple_int__int_>) -> LvalueRef<i32> {
    let t = t.as_pointer();
    return LvalueRef::bind(
        ({
            __cpp2rust_element_45(LvalueRef::bind(field_ptr!(
                field_ptr!(t, __elements),
                __base
            )))
        })
        .as_pointer(),
    );
}
pub fn get_58(
    t: LvalueRef<std_tuple_const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char___ >,
) -> LvalueRef<Ptr<i8>> {
    let t = t.as_pointer();
    return LvalueRef::bind(
        ({ __cpp2rust_element_46(LvalueRef::bind(field_ptr!(t, __elements))) }).as_pointer(),
    );
}
pub fn get_59(
    t: LvalueRef<std_tuple_const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char___ >,
) -> LvalueRef<Vec<i8>> {
    let t = t.as_pointer();
    return LvalueRef::bind(
        ({
            __cpp2rust_element_47(LvalueRef::bind(field_ptr!(
                field_ptr!(t, __elements),
                __base
            )))
        })
        .as_pointer(),
    );
}pub fn get_60 ( t: LvalueRef<std_tuple_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____ptr_ >, ) -> LvalueRef<Ptr< std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43___ > >{
    let t = t.as_pointer();
    return LvalueRef::bind(
        ({ __cpp2rust_element_48(LvalueRef::bind(field_ptr!(t, __elements))) }).as_pointer(),
    );
}pub fn get_61 ( t: LvalueRef<std_tuple_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____ptr_ >, ) -> LvalueRef<Ptr< std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46___ > >{
    let t = t.as_pointer();
    return LvalueRef::bind(
        ({ __cpp2rust_element_49(LvalueRef::bind(field_ptr!(t, __elements))) }).as_pointer(),
    );
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_mapped {}
pub fn __cpp2rust_new_node_62(
    allocator: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<i64>)>>>,
    args_1: RvalueRef<std___cpp2rust_mapped>,
    args_2: LvalueRef<Const<i32>>,
    args_3: LvalueRef<i64>,
) -> Ptr<std___cpp2rust_hash_node_std_pair_const_int__long__> {
    let allocator = allocator.const_cast();
    let args_1 = args_1.as_pointer();
    let args_2 = args_2.const_cast();
    let args_3 = args_3.as_pointer();
    {
        return {
            let __p = Ptr::alloc(<std___cpp2rust_hash_node_std_pair_const_int__long__  as ZeroInitialization>::zero_init());
            std___cpp2rust_hash_node_std_pair_const_int__long__::constructor_2_1(
                __p.clone(),
                { (*args_1.upgrade().deref()) },
                LvalueRef::bind((args_2).clone()),
                LvalueRef::bind((args_3).clone()),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_node_63(
    allocator: LvalueRef<Const<CxxAllocator<std_function_void____>>>,
    args: RvalueRef<FnPtr<fn()>>,
) -> Ptr<std_function_void____> {
    let allocator = allocator.const_cast();
    let args = args.as_pointer();
    {
        return {
            let __p = Ptr::alloc(<std_function_void____ as ZeroInitialization>::zero_init());
            std_function_void____::constructor_5_1(__p.clone(), RvalueRef::bind((args).clone()));
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_node_64(
    allocator: LvalueRef<Const<CxxAllocator<std_function_void____>>>,
    args: RvalueRef<FnPtr<fn()>>,
) -> Ptr<std_function_void____> {
    let allocator = allocator.const_cast();
    let args = args.as_pointer();
    {
        return {
            let __p = Ptr::alloc(<std_function_void____ as ZeroInitialization>::zero_init());
            std_function_void____::constructor_5_2(__p.clone(), RvalueRef::bind((args).clone()));
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_node_65(
    allocator: LvalueRef<Const<CxxAllocator<std_function_void____>>>,
    args: RvalueRef<FnPtr<fn()>>,
) -> Ptr<std_function_void____> {
    let allocator = allocator.const_cast();
    let args = args.as_pointer();
    {
        return {
            let __p = Ptr::alloc(<std_function_void____ as ZeroInitialization>::zero_init());
            std_function_void____::constructor_5_3(__p.clone(), RvalueRef::bind((args).clone()));
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_node_66(
    allocator: LvalueRef<Const<CxxAllocator<Vec<i8>>>>,
    args: RvalueRef<Vec<i8>>,
) -> Ptr<Vec<i8>> {
    let allocator = allocator.const_cast();
    let args = args.as_pointer();
    {
        return Ptr::alloc(args.with_mut(|__v: &mut Vec<i8>| __v.take_chars()));
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_node_67(
    allocator: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<i64>)>>>,
    args: LvalueRef<(Value<i32>, Value<i64>)>,
) -> Ptr<std___cpp2rust_hash_node_std_pair_const_int__long__> {
    let allocator = allocator.const_cast();
    let args = args.as_pointer();
    {
        return {
            let __p = Ptr::alloc(<std___cpp2rust_hash_node_std_pair_const_int__long__  as ZeroInitialization>::zero_init());
            std___cpp2rust_hash_node_std_pair_const_int__long__::constructor_1_2(
                __p.clone(),
                LvalueRef::bind((args).clone()),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_node_68(
    allocator: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<i64>)>>>,
    args: RvalueRef<(Value<i32>, Value<i64>)>,
) -> Ptr<std___cpp2rust_hash_node_std_pair_const_int__long__> {
    let allocator = allocator.const_cast();
    let args = args.as_pointer();
    {
        return {
            let __p = Ptr::alloc(<std___cpp2rust_hash_node_std_pair_const_int__long__  as ZeroInitialization>::zero_init());
            std___cpp2rust_hash_node_std_pair_const_int__long__::constructor_1_3(
                __p.clone(),
                RvalueRef::bind((args).clone()),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_node_69(
    allocator: LvalueRef<Const<CxxAllocator<std_function_void____>>>,
    args: LvalueRef<Const<std_function_void____>>,
) -> Ptr<std_function_void____> {
    let allocator = allocator.const_cast();
    let args = args.const_cast();
    {
        return {
            let __p = Ptr::alloc(<std_function_void____ as ZeroInitialization>::zero_init());
            std_function_void____::constructor_3(__p.clone(), LvalueRef::bind((args).clone()));
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_node_70(
    allocator: LvalueRef<Const<CxxAllocator<std_function_void____>>>,
    args: RvalueRef<std_function_void____>,
) -> Ptr<std_function_void____> {
    let allocator = allocator.const_cast();
    let args = args.as_pointer();
    {
        return {
            let __p = Ptr::alloc(<std_function_void____ as ZeroInitialization>::zero_init());
            std_function_void____::constructor_4(__p.clone(), RvalueRef::bind((args).clone()));
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_node_71(
    allocator: LvalueRef<Const<CxxAllocator<Vec<i8>>>>,
    args: LvalueRef<Const<Vec<i8>>>,
) -> Ptr<Vec<i8>> {
    let allocator = allocator.const_cast();
    let args = args.const_cast();
    {
        return Ptr::alloc((*args.upgrade().deref()).clone());
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_element_72(
    allocator: LvalueRef<Const<CxxAllocator<std_function_void____>>>,
    args: RvalueRef<FnPtr<fn()>>,
) -> Ptr<std_function_void____> {
    let allocator = allocator.const_cast();
    let args = args.as_pointer();
    {
        return ({
            __cpp2rust_new_node_63(
                LvalueRef::bind((allocator).clone()),
                RvalueRef::bind((args).clone()),
            )
        });
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_element_73(
    allocator: LvalueRef<Const<CxxAllocator<std_function_void____>>>,
    args: RvalueRef<FnPtr<fn()>>,
) -> Ptr<std_function_void____> {
    let allocator = allocator.const_cast();
    let args = args.as_pointer();
    {
        return ({
            __cpp2rust_new_node_64(
                LvalueRef::bind((allocator).clone()),
                RvalueRef::bind((args).clone()),
            )
        });
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_element_74(
    allocator: LvalueRef<Const<CxxAllocator<std_function_void____>>>,
    args: RvalueRef<FnPtr<fn()>>,
) -> Ptr<std_function_void____> {
    let allocator = allocator.const_cast();
    let args = args.as_pointer();
    {
        return ({
            __cpp2rust_new_node_65(
                LvalueRef::bind((allocator).clone()),
                RvalueRef::bind((args).clone()),
            )
        });
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_element_75(
    allocator: LvalueRef<Const<CxxAllocator<Vec<i8>>>>,
    args: RvalueRef<Vec<i8>>,
) -> Ptr<Vec<i8>> {
    let allocator = allocator.const_cast();
    let args = args.as_pointer();
    {
        return ({
            __cpp2rust_new_node_66(
                LvalueRef::bind((allocator).clone()),
                RvalueRef::bind((args).clone()),
            )
        });
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_element_76(
    allocator: LvalueRef<Const<CxxAllocator<std_function_void____>>>,
    args: LvalueRef<Const<std_function_void____>>,
) -> Ptr<std_function_void____> {
    let allocator = allocator.const_cast();
    let args = args.const_cast();
    {
        return ({
            __cpp2rust_new_node_69(
                LvalueRef::bind((allocator).clone()),
                LvalueRef::bind((args).clone()),
            )
        });
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_element_77(
    allocator: LvalueRef<Const<CxxAllocator<std_function_void____>>>,
    args: RvalueRef<std_function_void____>,
) -> Ptr<std_function_void____> {
    let allocator = allocator.const_cast();
    let args = args.as_pointer();
    {
        return ({
            __cpp2rust_new_node_70(
                LvalueRef::bind((allocator).clone()),
                RvalueRef::bind((args).clone()),
            )
        });
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_element_78(
    allocator: LvalueRef<Const<CxxAllocator<Vec<i8>>>>,
    args: LvalueRef<Const<Vec<i8>>>,
) -> Ptr<Vec<i8>> {
    let allocator = allocator.const_cast();
    let args = args.const_cast();
    {
        return ({
            __cpp2rust_new_node_71(
                LvalueRef::bind((allocator).clone()),
                LvalueRef::bind((args).clone()),
            )
        });
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_delete_79(
    allocator: LvalueRef<Const<CxxAllocator<std_function_void____>>>,
    mut object: Ptr<std_function_void____>,
) {
    let allocator = allocator.const_cast();
    {
        {
            let __p = object;
            if !__p.is_null() {
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
                __p.delete();
            }
        };
    }
}
pub fn __cpp2rust_delete_80(
    allocator: LvalueRef<Const<CxxAllocator<Vec<i8>>>>,
    mut object: Ptr<Vec<i8>>,
) {
    let allocator = allocator.const_cast();
    {
        {
            let __p = object;
            if !__p.is_null() {
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
                __p.delete();
            }
        };
    }
}
pub fn __cpp2rust_delete_81(
    allocator: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<i64>)>>>,
    mut object: Ptr<std___cpp2rust_hash_node_std_pair_const_int__long__>,
) {
    let allocator = allocator.const_cast();
    {
        object.delete();
    }
}
pub fn __cpp2rust_copied_82(
    __return: Ptr<CxxAllocator<(Value<i32>, Value<i64>)>>,
    allocator: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<i64>)>>>,
) {
    let allocator = allocator.const_cast();
    {
        __return.write(CxxAllocator::zero_init());
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_copied_83(
    __return: Ptr<CxxAllocator<std_function_void____>>,
    allocator: LvalueRef<Const<CxxAllocator<std_function_void____>>>,
) {
    let allocator = allocator.const_cast();
    {
        __return.write(CxxAllocator::zero_init());
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_copied_84(
    __return: Ptr<CxxAllocator<Vec<i8>>>,
    allocator: LvalueRef<Const<CxxAllocator<Vec<i8>>>>,
) {
    let allocator = allocator.const_cast();
    {
        __return.write(CxxAllocator::zero_init());
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_same_allocator_85(
    a: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<i64>)>>>,
    b: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<i64>)>>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_same_allocator_86(
    a: LvalueRef<Const<CxxAllocator<std_function_void____>>>,
    b: LvalueRef<Const<CxxAllocator<std_function_void____>>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_same_allocator_87(
    a: LvalueRef<Const<CxxAllocator<Vec<i8>>>>,
    b: LvalueRef<Const<CxxAllocator<Vec<i8>>>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_takes_memory_88(
    a: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<i64>)>>>,
    b: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<i64>)>>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_takes_memory_89(
    a: LvalueRef<Const<CxxAllocator<std_function_void____>>>,
    b: LvalueRef<Const<CxxAllocator<std_function_void____>>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_takes_memory_90(
    a: LvalueRef<Const<CxxAllocator<Vec<i8>>>>,
    b: LvalueRef<Const<CxxAllocator<Vec<i8>>>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_move_allocator_91(
    allocator: LvalueRef<CxxAllocator<(Value<i32>, Value<i64>)>>,
    other: LvalueRef<CxxAllocator<(Value<i32>, Value<i64>)>>,
) {
    let allocator = allocator.as_pointer();
    let other = other.as_pointer();
    {}
}
pub fn __cpp2rust_move_allocator_92(
    allocator: LvalueRef<CxxAllocator<std_function_void____>>,
    other: LvalueRef<CxxAllocator<std_function_void____>>,
) {
    let allocator = allocator.as_pointer();
    let other = other.as_pointer();
    {}
}
pub fn __cpp2rust_move_allocator_93(
    allocator: LvalueRef<CxxAllocator<Vec<i8>>>,
    other: LvalueRef<CxxAllocator<Vec<i8>>>,
) {
    let allocator = allocator.as_pointer();
    let other = other.as_pointer();
    {}
}
pub fn __cpp2rust_replaces_allocator_94(
    a: LvalueRef<Const<CxxAllocator<std_function_void____>>>,
    b: LvalueRef<Const<CxxAllocator<std_function_void____>>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return false;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_replaces_allocator_95(
    a: LvalueRef<Const<CxxAllocator<Vec<i8>>>>,
    b: LvalueRef<Const<CxxAllocator<Vec<i8>>>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return false;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_copy_allocator_96(
    allocator: LvalueRef<CxxAllocator<(Value<i32>, Value<i64>)>>,
    other: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<i64>)>>>,
) {
    let allocator = allocator.as_pointer();
    let other = other.const_cast();
    {}
}
pub fn __cpp2rust_copy_allocator_97(
    allocator: LvalueRef<CxxAllocator<std_function_void____>>,
    other: LvalueRef<Const<CxxAllocator<std_function_void____>>>,
) {
    let allocator = allocator.as_pointer();
    let other = other.const_cast();
    {}
}
pub fn __cpp2rust_copy_allocator_98(
    allocator: LvalueRef<CxxAllocator<Vec<i8>>>,
    other: LvalueRef<Const<CxxAllocator<Vec<i8>>>>,
) {
    let allocator = allocator.as_pointer();
    let other = other.const_cast();
    {}
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_hash_int_ {}
impl std_hash_int_ {
    pub fn operator_call(this: LvalueRef<Const<Self>>, mut value: i32) -> usize {
        let this = this.const_cast();
        return (value as usize);
    }
}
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
        return this.with(|__s| __s.name_.clone());
    }
    pub fn before(this: LvalueRef<Const<Self>>, other: LvalueRef<Const<std_type_info>>) -> bool {
        let this = this.const_cast();
        let other = other.const_cast();
        return (({
            std_type_info::__compare(
                LvalueRef::bind(this.clone()),
                LvalueRef::bind((other).clone()),
            )
        }) < 0);
    }
    pub fn hash_code(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.const_cast();
        let mut hash: usize = (14695981039346656037_u64 as usize);
        {
            let mut c: Ptr<i8> = this.with(|__s| __s.name_.clone());
            'loop_: while (((c.read()) as i32) != 0) {
                'for_body: {
                    hash = ((({ hash } ^ { (((c.read()) as u8) as usize) }) as u64)
                        .wrapping_mul((1099511628211_u64 as u64))
                        as usize);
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
        return (({
            std_type_info::__compare(
                LvalueRef::bind(this.clone()),
                LvalueRef::bind((other).clone()),
            )
        }) == 0);
    }
    fn __compare(this: LvalueRef<Const<Self>>, other: LvalueRef<Const<std_type_info>>) -> i32 {
        let this = this.const_cast();
        let other = other.const_cast();
        let mut a: Ptr<i8> = this.with(|__s| __s.name_.clone());
        let mut b: Ptr<i8> = other.with(|__s| __s.name_.clone());
        'loop_: while (((a.read()) as i32) != 0)
            && ({ ((a.read()) as i32) } == { ((b.read()) as i32) })
        {
            a.prefix_inc();
            b.prefix_inc();
        }
        return ({ (((a.read()) as u8) as i32) } - { (((b.read()) as u8) as i32) });
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
#[byte_size(8)]
pub struct std_bad_typeid {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std_exception,
}
impl std_bad_typeid {
    const __VTABLE_0: std_exception_VTable = std_exception_VTable {
        __type: TypeInfo::of::<std_bad_typeid>(c"St10bad_typeid"),
        __cast: |__this, __type| {
            let __p =
                (__this).derived_ptr::<std_bad_typeid>(offset_of_field!(std_bad_typeid, __base));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<std_bad_typeid>() {
                return Some(Box::new(__p.clone()));
            }
            if __type == ::std::any::TypeId::of::<std_exception>() {
                return Some(Box::new(
                    (__p).map_non_null(|__p| field_ptr!(__p, __base)).clone(),
                ));
            }
            None
        },
        __delete: |__this| {
            let __p =
                (__this).derived_ptr::<std_bad_typeid>(offset_of_field!(std_bad_typeid, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p =
                (__this).derived_ptr::<std_bad_typeid>(offset_of_field!(std_bad_typeid, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        what: |__this| {
            std_bad_typeid::what(LvalueRef::bind(
                (__this.const_cast())
                    .derived_ptr::<std_bad_typeid>(offset_of_field!(std_bad_typeid, __base)),
            ))
        },
    };
    pub fn what_virtual(this: LvalueRef<Const<std_bad_typeid>>) -> Ptr<i8> {
        std_exception::what_virtual(LvalueRef::bind(
            (this.const_cast()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
}
impl Upcast<std_exception> for std_bad_typeid {
    fn upcast(__p: Ptr<std_bad_typeid>) -> Ptr<std_exception> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std_bad_typeid> for std_exception {
    fn downcast(__p: Ptr<std_exception>) -> Ptr<std_bad_typeid> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std_bad_typeid>(offset_of_field!(std_bad_typeid, __base))
        })
    }
}
impl Polymorphic for std_bad_typeid {
    fn dynamic_cast<__D: 'static>(__p: Ptr<std_bad_typeid>) -> Ptr<__D> {
        if __p.is_null() {
            return Ptr::null();
        }
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__cast;
        __f(__p.clone(), ::std::any::TypeId::of::<__D>())
            .map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap())
    }
}
impl std_bad_typeid {
    fn delete_virtual(__p: Ptr<std_bad_typeid>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std_bad_typeid {
    fn destroy_virtual(this: LvalueRef<std_bad_typeid>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std_bad_typeid {
    pub fn what(this: LvalueRef<Const<Self>>) -> Ptr<i8> {
        let this = this.const_cast();
        return Ptr::<i8>::from_string_literal(b"std::bad_typeid");
    }
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<std_bad_typeid>>) {
        let _a0 = _a0.const_cast();
        std_exception::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(this, __base), __vptr).write(VPtr::new(&std_bad_typeid::__VTABLE_0));
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<std_bad_typeid>) {
        let _a0 = _a0.as_pointer();
        std_exception::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(this, __base), __vptr).write(VPtr::new(&std_bad_typeid::__VTABLE_0));
    }
    pub fn constructor_1(this: Ptr<Self>) {
        std_exception::constructor_1(field_ptr!(this, __base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(this, __base), __vptr).write(VPtr::new(&std_bad_typeid::__VTABLE_0));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
#[byte_size(40)]
pub struct std_logic_error {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std_exception,
    #[offset(8)]
    #[byte_size(32)]
    __what: Vec<i8>,
}
impl std_logic_error {
    const __VTABLE_0: std_exception_VTable = std_exception_VTable {
        __type: TypeInfo::of::<std_logic_error>(c"St11logic_error"),
        __cast: |__this, __type| {
            let __p =
                (__this).derived_ptr::<std_logic_error>(offset_of_field!(std_logic_error, __base));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<std_logic_error>() {
                return Some(Box::new(__p.clone()));
            }
            if __type == ::std::any::TypeId::of::<std_exception>() {
                return Some(Box::new(
                    (__p).map_non_null(|__p| field_ptr!(__p, __base)).clone(),
                ));
            }
            None
        },
        __delete: |__this| {
            let __p =
                (__this).derived_ptr::<std_logic_error>(offset_of_field!(std_logic_error, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p =
                (__this).derived_ptr::<std_logic_error>(offset_of_field!(std_logic_error, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        what: |__this| {
            std_logic_error::what(LvalueRef::bind(
                (__this.const_cast())
                    .derived_ptr::<std_logic_error>(offset_of_field!(std_logic_error, __base)),
            ))
        },
    };
    pub fn what_virtual(this: LvalueRef<Const<std_logic_error>>) -> Ptr<i8> {
        std_exception::what_virtual(LvalueRef::bind(
            (this.const_cast()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
}
impl Upcast<std_exception> for std_logic_error {
    fn upcast(__p: Ptr<std_logic_error>) -> Ptr<std_exception> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std_logic_error> for std_exception {
    fn downcast(__p: Ptr<std_exception>) -> Ptr<std_logic_error> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std_logic_error>(offset_of_field!(std_logic_error, __base))
        })
    }
}
impl Polymorphic for std_logic_error {
    fn dynamic_cast<__D: 'static>(__p: Ptr<std_logic_error>) -> Ptr<__D> {
        if __p.is_null() {
            return Ptr::null();
        }
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__cast;
        __f(__p.clone(), ::std::any::TypeId::of::<__D>())
            .map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap())
    }
}
impl std_logic_error {
    fn delete_virtual(__p: Ptr<std_logic_error>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std_logic_error {
    fn destroy_virtual(this: LvalueRef<std_logic_error>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std_logic_error {
    pub fn constructor_1(this: Ptr<Self>, what: LvalueRef<Const<Vec<i8>>>) {
        let what = what.const_cast();
        std_exception::constructor_1(field_ptr!(this, __base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(this, __base), __vptr).write(VPtr::new(&std_logic_error::__VTABLE_0));
        field!(this, __what).write((*what.upgrade().deref()).clone());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __what)));
            }
        });
    }
    pub fn constructor_2(this: Ptr<Self>, mut what: Ptr<i8>) {
        std_exception::constructor_1(field_ptr!(this, __base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(this, __base), __vptr).write(VPtr::new(&std_logic_error::__VTABLE_0));
        field!(this, __what).write({
            let mut __bytes = (what).to_c_bytes();
            __bytes.push(0);
            __bytes
        });
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __what)));
            }
        });
    }
    pub fn what(this: LvalueRef<Const<Self>>) -> Ptr<i8> {
        let this = this.const_cast();
        return (field_ref!(this, __what).decay());
    }
    pub fn constructor_4(this: Ptr<Self>, _a0: LvalueRef<Const<std_logic_error>>) {
        let _a0 = _a0.const_cast();
        std_exception::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(this, __base), __vptr).write(VPtr::new(&std_logic_error::__VTABLE_0));
        field!(this, __what).write(((*_a0.upgrade().deref()).__what).clone());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __what)));
            }
        });
    }
    pub fn constructor_5(this: Ptr<Self>, _a0: RvalueRef<std_logic_error>) {
        let _a0 = _a0.as_pointer();
        std_exception::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(this, __base), __vptr).write(VPtr::new(&std_logic_error::__VTABLE_0));
        field!(this, __what)
            .write(field!(_a0, __what).with_mut(|__v: &mut Vec<i8>| __v.take_chars()));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __what)));
            }
        });
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
#[byte_size(40)]
pub struct std_runtime_error {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std_exception,
    #[offset(8)]
    #[byte_size(32)]
    __what: Vec<i8>,
}
impl std_runtime_error {
    const __VTABLE_0: std_exception_VTable = std_exception_VTable {
        __type: TypeInfo::of::<std_runtime_error>(c"St13runtime_error"),
        __cast: |__this, __type| {
            let __p = (__this)
                .derived_ptr::<std_runtime_error>(offset_of_field!(std_runtime_error, __base));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<std_runtime_error>() {
                return Some(Box::new(__p.clone()));
            }
            if __type == ::std::any::TypeId::of::<std_exception>() {
                return Some(Box::new(
                    (__p).map_non_null(|__p| field_ptr!(__p, __base)).clone(),
                ));
            }
            None
        },
        __delete: |__this| {
            let __p = (__this)
                .derived_ptr::<std_runtime_error>(offset_of_field!(std_runtime_error, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = (__this)
                .derived_ptr::<std_runtime_error>(offset_of_field!(std_runtime_error, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        what: |__this| {
            std_runtime_error::what(LvalueRef::bind(
                (__this.const_cast())
                    .derived_ptr::<std_runtime_error>(offset_of_field!(std_runtime_error, __base)),
            ))
        },
    };
    pub fn what_virtual(this: LvalueRef<Const<std_runtime_error>>) -> Ptr<i8> {
        std_exception::what_virtual(LvalueRef::bind(
            (this.const_cast()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
}
impl Upcast<std_exception> for std_runtime_error {
    fn upcast(__p: Ptr<std_runtime_error>) -> Ptr<std_exception> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std_runtime_error> for std_exception {
    fn downcast(__p: Ptr<std_exception>) -> Ptr<std_runtime_error> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std_runtime_error>(offset_of_field!(std_runtime_error, __base))
        })
    }
}
impl Polymorphic for std_runtime_error {
    fn dynamic_cast<__D: 'static>(__p: Ptr<std_runtime_error>) -> Ptr<__D> {
        if __p.is_null() {
            return Ptr::null();
        }
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__cast;
        __f(__p.clone(), ::std::any::TypeId::of::<__D>())
            .map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap())
    }
}
impl std_runtime_error {
    fn delete_virtual(__p: Ptr<std_runtime_error>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std_runtime_error {
    fn destroy_virtual(this: LvalueRef<std_runtime_error>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std_runtime_error {
    pub fn constructor_1(this: Ptr<Self>, what: LvalueRef<Const<Vec<i8>>>) {
        let what = what.const_cast();
        std_exception::constructor_1(field_ptr!(this, __base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(this, __base), __vptr).write(VPtr::new(&std_runtime_error::__VTABLE_0));
        field!(this, __what).write((*what.upgrade().deref()).clone());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __what)));
            }
        });
    }
    pub fn constructor_2(this: Ptr<Self>, mut what: Ptr<i8>) {
        std_exception::constructor_1(field_ptr!(this, __base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(this, __base), __vptr).write(VPtr::new(&std_runtime_error::__VTABLE_0));
        field!(this, __what).write({
            let mut __bytes = (what).to_c_bytes();
            __bytes.push(0);
            __bytes
        });
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __what)));
            }
        });
    }
    pub fn what(this: LvalueRef<Const<Self>>) -> Ptr<i8> {
        let this = this.const_cast();
        return (field_ref!(this, __what).decay());
    }
    pub fn constructor_4(this: Ptr<Self>, _a0: LvalueRef<Const<std_runtime_error>>) {
        let _a0 = _a0.const_cast();
        std_exception::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(this, __base), __vptr).write(VPtr::new(&std_runtime_error::__VTABLE_0));
        field!(this, __what).write(((*_a0.upgrade().deref()).__what).clone());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __what)));
            }
        });
    }
    pub fn constructor_5(this: Ptr<Self>, _a0: RvalueRef<std_runtime_error>) {
        let _a0 = _a0.as_pointer();
        std_exception::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(this, __base), __vptr).write(VPtr::new(&std_runtime_error::__VTABLE_0));
        field!(this, __what)
            .write(field!(_a0, __what).with_mut(|__v: &mut Vec<i8>| __v.take_chars()));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __what)));
            }
        });
    }
}
#[derive(TypeTraits)]
#[is_three_way_comparable]
#[derive(CppRecord, Destructible)]
#[virtual_delete]
#[byte_size(8)]
pub struct std_error_category {
    #[offset(0)]
    #[byte_size(8)]
    pub __vptr: VPtr<std_error_category_VTable>,
}
pub struct std_error_category_VTable {
    pub __type: TypeInfo,
    pub __cast: fn(Ptr<std_error_category>, ::std::any::TypeId) -> Option<Box<dyn ::std::any::Any>>,
    pub __delete: fn(Ptr<std_error_category>),
    pub __destroy: fn(Ptr<std_error_category>),
    pub name: fn(LvalueRef<Const<std_error_category>>) -> Ptr<i8>,
    pub message: fn(LvalueRef<Const<std_error_category>>, Ptr<Vec<i8>>, i32),
    pub default_error_condition:
        fn(LvalueRef<Const<std_error_category>>, i32) -> std_error_condition,
    pub equivalent_8: fn(
        LvalueRef<Const<std_error_category>>,
        i32,
        LvalueRef<Const<std_error_condition>>,
    ) -> bool,
    pub equivalent_9:
        fn(LvalueRef<Const<std_error_category>>, LvalueRef<Const<std_error_code>>, i32) -> bool,
}
impl std_error_category {
    const __VTABLE_0: std_error_category_VTable = std_error_category_VTable {
        __type: TypeInfo::of::<std_error_category>(c"St14error_category"),
        __cast: |__this, __type| {
            let __p = __this;
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<std_error_category>() {
                return Some(Box::new(__p.clone()));
            }
            None
        },
        __delete: |_| pure_virtual_call(),
        __destroy: |_| pure_virtual_call(),
        name: |__this| pure_virtual_call(),
        message: |__this, __a0, __a1| pure_virtual_call(),
        default_error_condition: |__this, __a0| {
            std_error_category::default_error_condition(LvalueRef::bind(__this.const_cast()), __a0)
        },
        equivalent_8: |__this, __a0, __a1| {
            std_error_category::equivalent_8(LvalueRef::bind(__this.const_cast()), __a0, __a1)
        },
        equivalent_9: |__this, __a0, __a1| {
            std_error_category::equivalent_9(LvalueRef::bind(__this.const_cast()), __a0, __a1)
        },
    };
    pub fn name_virtual(this: LvalueRef<Const<std_error_category>>) -> Ptr<i8> {
        let __f = this.const_cast().with(|__s| __s.__vptr).get().name;
        __f(this)
    }
    pub fn message_virtual(
        this: LvalueRef<Const<std_error_category>>,
        __a0: Ptr<Vec<i8>>,
        __a1: i32,
    ) {
        let __f = this.const_cast().with(|__s| __s.__vptr).get().message;
        __f(this, __a0, __a1)
    }
    pub fn default_error_condition_virtual(
        this: LvalueRef<Const<std_error_category>>,
        __a0: i32,
    ) -> std_error_condition {
        let __f = this
            .const_cast()
            .with(|__s| __s.__vptr)
            .get()
            .default_error_condition;
        __f(this, __a0)
    }
    pub fn equivalent_8_virtual(
        this: LvalueRef<Const<std_error_category>>,
        __a0: i32,
        __a1: LvalueRef<Const<std_error_condition>>,
    ) -> bool {
        let __f = this.const_cast().with(|__s| __s.__vptr).get().equivalent_8;
        __f(this, __a0, __a1)
    }
    pub fn equivalent_9_virtual(
        this: LvalueRef<Const<std_error_category>>,
        __a0: LvalueRef<Const<std_error_code>>,
        __a1: i32,
    ) -> bool {
        let __f = this.const_cast().with(|__s| __s.__vptr).get().equivalent_9;
        __f(this, __a0, __a1)
    }
}
impl Polymorphic for std_error_category {
    fn dynamic_cast<__D: 'static>(__p: Ptr<std_error_category>) -> Ptr<__D> {
        if __p.is_null() {
            return Ptr::null();
        }
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__cast;
        __f(__p.clone(), ::std::any::TypeId::of::<__D>())
            .map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap())
    }
}
impl std_error_category {
    fn delete_virtual(__p: Ptr<std_error_category>) {
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std_error_category {
    fn destroy_virtual(this: LvalueRef<std_error_category>) {
        let __p = this.as_pointer();
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std_error_category {
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, __vptr).write(VPtr::new(&std_error_category::__VTABLE_0));
    }
    pub fn operator_eq(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<std_error_category>>,
    ) -> bool {
        let this = this.const_cast();
        let other = other.const_cast();
        return (this == (other));
    }
    pub fn operator_cmp(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<std_error_category>>,
    ) -> libcc2rs::StrongOrdering {
        let this = this.const_cast();
        let other = other.const_cast();
        return libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(&(this), &(other)));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct std_error_condition {
    #[offset(0)]
    value_: i32,
    #[offset(8)]
    #[byte_size(8)]
    category_: Ptr<std_error_category>,
}
impl std_error_condition {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_2(
        this: Ptr<Self>,
        mut value: i32,
        category: LvalueRef<Const<std_error_category>>,
    ) {
        let category = category.const_cast();
        field!(this, value_).write(value);
        field!(this, category_).write((category).clone());
    }
    pub fn assign(
        this: LvalueRef<Self>,
        mut value: i32,
        category: LvalueRef<Const<std_error_category>>,
    ) {
        let this = this.as_pointer();
        let category = category.const_cast();
        field!(this, value_).write(value);
        field!(this, category_).write((category).clone());
    }
    pub fn clear(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        ({
            std_error_condition::assign(
                LvalueRef::bind(this.clone()),
                0,
                LvalueRef::bind(({ generic_category_99() }).const_cast()),
            )
        });
    }
    pub fn value(this: LvalueRef<Const<Self>>) -> i32 {
        let this = this.const_cast();
        return this.with(|__s| __s.value_);
    }
    pub fn category(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<std_error_category>> {
        let this = this.const_cast();
        return LvalueRef::bind(this.with(|__s| __s.category_.clone()));
    }
    pub fn message(this: LvalueRef<Const<Self>>, __return: Ptr<Vec<i8>>) {
        let this = this.const_cast();
        ({
            std_error_category::message_virtual(
                LvalueRef::bind(this.with(|__s| __s.category_.clone())),
                __return.clone(),
                this.with(|__s| __s.value_),
            )
        });
        return;
    }
    pub fn to_bool(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return (this.with(|__s| __s.value_) != 0);
    }
}
impl Default for std_error_condition {
    fn default() -> Self {
        {
            std_error_condition {
                value_: 0,
                category_: (({ generic_category_99() }).const_cast()),
            }
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct std_error_code {
    #[offset(0)]
    value_: i32,
    #[offset(8)]
    #[byte_size(8)]
    category_: Ptr<std_error_category>,
}
impl std_error_code {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_2(
        this: Ptr<Self>,
        mut value: i32,
        category: LvalueRef<Const<std_error_category>>,
    ) {
        let category = category.const_cast();
        field!(this, value_).write(value);
        field!(this, category_).write((category).clone());
    }
    pub fn assign(
        this: LvalueRef<Self>,
        mut value: i32,
        category: LvalueRef<Const<std_error_category>>,
    ) {
        let this = this.as_pointer();
        let category = category.const_cast();
        field!(this, value_).write(value);
        field!(this, category_).write((category).clone());
    }
    pub fn clear(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        ({
            std_error_code::assign(
                LvalueRef::bind(this.clone()),
                0,
                LvalueRef::bind(({ system_category_100() }).const_cast()),
            )
        });
    }
    pub fn value(this: LvalueRef<Const<Self>>) -> i32 {
        let this = this.const_cast();
        return this.with(|__s| __s.value_);
    }
    pub fn category(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<std_error_category>> {
        let this = this.const_cast();
        return LvalueRef::bind(this.with(|__s| __s.category_.clone()));
    }
    pub fn default_error_condition(this: LvalueRef<Const<Self>>) -> std_error_condition {
        let this = this.const_cast();
        return ({
            std_error_category::default_error_condition_virtual(
                LvalueRef::bind(this.with(|__s| __s.category_.clone())),
                this.with(|__s| __s.value_),
            )
        });
    }
    pub fn message(this: LvalueRef<Const<Self>>, __return: Ptr<Vec<i8>>) {
        let this = this.const_cast();
        ({
            std_error_category::message_virtual(
                LvalueRef::bind(this.with(|__s| __s.category_.clone())),
                __return.clone(),
                this.with(|__s| __s.value_),
            )
        });
        return;
    }
    pub fn to_bool(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return (this.with(|__s| __s.value_) != 0);
    }
}
impl Default for std_error_code {
    fn default() -> Self {
        {
            std_error_code {
                value_: 0,
                category_: (({ system_category_100() }).const_cast()),
            }
        }
    }
}
pub fn operator_eq_101(
    a: LvalueRef<Const<std_error_condition>>,
    b: LvalueRef<Const<std_error_condition>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return ({
        std_error_category::operator_eq(
            LvalueRef::bind(
                ({ std_error_condition::category(LvalueRef::bind((a).clone())) }).const_cast(),
            ),
            LvalueRef::bind(
                ({ std_error_condition::category(LvalueRef::bind((b).clone())) }).const_cast(),
            ),
        )
    }) && ({ ({ std_error_condition::value(LvalueRef::bind((a).clone())) }) } == {
        ({ std_error_condition::value(LvalueRef::bind((b).clone())) })
    });
}
impl std_error_category {
    pub fn default_error_condition(
        this: LvalueRef<Const<Self>>,
        mut code: i32,
    ) -> std_error_condition {
        let this = this.const_cast();
        return {
            let __v: Value<std_error_condition> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_error_condition::constructor_2(
                __v.as_pointer(),
                code,
                LvalueRef::bind((this).clone()),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
}
impl std_error_category {
    pub fn equivalent_8(
        this: LvalueRef<Const<Self>>,
        mut code: i32,
        condition: LvalueRef<Const<std_error_condition>>,
    ) -> bool {
        let this = this.const_cast();
        let condition = condition.const_cast();
        return {
            temporary!(__tmp_47: Value<std_error_condition > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(
                    __tmp_47 = Rc::new(RefCell::new(
                        ({
                            std_error_category::default_error_condition_virtual(
                                LvalueRef::bind(this.clone()),
                                code,
                            )
                        })
                    ))
                );
                operator_eq_101(
                    LvalueRef::bind(__tmp_47.as_pointer()),
                    LvalueRef::bind((condition).clone()),
                )
            })
        };
    }
}
impl std_error_category {
    pub fn equivalent_9(
        this: LvalueRef<Const<Self>>,
        code: LvalueRef<Const<std_error_code>>,
        mut condition: i32,
    ) -> bool {
        let this = this.const_cast();
        let code = code.const_cast();
        return ({
            std_error_category::operator_eq(
                LvalueRef::bind((this).clone()),
                LvalueRef::bind(
                    ({ std_error_code::category(LvalueRef::bind((code).clone())) }).const_cast(),
                ),
            )
        }) && ({ ({ std_error_code::value(LvalueRef::bind((code).clone())) }) } == {
            condition
        });
    }
}
#[derive(TypeTraits)]
#[is_three_way_comparable]
#[derive(CppRecord, Destructible)]
#[virtual_delete]
#[byte_size(8)]
pub struct std___cpp2rust_generic_category {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std_error_category,
}
impl std___cpp2rust_generic_category {
    const __VTABLE_0: std_error_category_VTable = std_error_category_VTable {
        __type: TypeInfo::of::<std___cpp2rust_generic_category>(c"St27__cpp2rust_generic_category"),
        __cast: |__this, __type| {
            let __p = (__this).derived_ptr::<std___cpp2rust_generic_category>(offset_of_field!(
                std___cpp2rust_generic_category,
                __base
            ));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<std___cpp2rust_generic_category>() {
                return Some(Box::new(__p.clone()));
            }
            if __type == ::std::any::TypeId::of::<std_error_category>() {
                return Some(Box::new(
                    (__p).map_non_null(|__p| field_ptr!(__p, __base)).clone(),
                ));
            }
            None
        },
        __delete: |__this| {
            let __p = (__this).derived_ptr::<std___cpp2rust_generic_category>(offset_of_field!(
                std___cpp2rust_generic_category,
                __base
            ));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = (__this).derived_ptr::<std___cpp2rust_generic_category>(offset_of_field!(
                std___cpp2rust_generic_category,
                __base
            ));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        name: |__this| {
            std___cpp2rust_generic_category::name(LvalueRef::bind(
                (__this.const_cast()).derived_ptr::<std___cpp2rust_generic_category>(
                    offset_of_field!(std___cpp2rust_generic_category, __base),
                ),
            ))
        },
        message: |__this, __a0, __a1| {
            std___cpp2rust_generic_category::message(
                LvalueRef::bind(
                    (__this.const_cast()).derived_ptr::<std___cpp2rust_generic_category>(
                        offset_of_field!(std___cpp2rust_generic_category, __base),
                    ),
                ),
                __a0,
                __a1,
            )
        },
        default_error_condition: |__this, __a0| {
            std_error_category::default_error_condition(LvalueRef::bind(__this.const_cast()), __a0)
        },
        equivalent_8: |__this, __a0, __a1| {
            std_error_category::equivalent_8(LvalueRef::bind(__this.const_cast()), __a0, __a1)
        },
        equivalent_9: |__this, __a0, __a1| {
            std_error_category::equivalent_9(LvalueRef::bind(__this.const_cast()), __a0, __a1)
        },
    };
    pub fn name_virtual(this: LvalueRef<Const<std___cpp2rust_generic_category>>) -> Ptr<i8> {
        std_error_category::name_virtual(LvalueRef::bind(
            (this.const_cast()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
    pub fn message_virtual(
        this: LvalueRef<Const<std___cpp2rust_generic_category>>,
        __a0: Ptr<Vec<i8>>,
        __a1: i32,
    ) {
        std_error_category::message_virtual(
            LvalueRef::bind((this.const_cast()).map_non_null(|__p| field_ptr!(__p, __base))),
            __a0,
            __a1,
        )
    }
}
impl Upcast<std_error_category> for std___cpp2rust_generic_category {
    fn upcast(__p: Ptr<std___cpp2rust_generic_category>) -> Ptr<std_error_category> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std___cpp2rust_generic_category> for std_error_category {
    fn downcast(__p: Ptr<std_error_category>) -> Ptr<std___cpp2rust_generic_category> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std___cpp2rust_generic_category>(offset_of_field!(
                std___cpp2rust_generic_category,
                __base
            ))
        })
    }
}
impl Polymorphic for std___cpp2rust_generic_category {
    fn dynamic_cast<__D: 'static>(__p: Ptr<std___cpp2rust_generic_category>) -> Ptr<__D> {
        if __p.is_null() {
            return Ptr::null();
        }
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__cast;
        __f(__p.clone(), ::std::any::TypeId::of::<__D>())
            .map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap())
    }
}
impl std___cpp2rust_generic_category {
    fn delete_virtual(__p: Ptr<std___cpp2rust_generic_category>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std___cpp2rust_generic_category {
    fn destroy_virtual(this: LvalueRef<std___cpp2rust_generic_category>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std___cpp2rust_generic_category {
    pub fn name(this: LvalueRef<Const<Self>>) -> Ptr<i8> {
        let this = this.const_cast();
        return Ptr::<i8>::from_string_literal(b"generic");
    }
    pub fn message(this: LvalueRef<Const<Self>>, __return: Ptr<Vec<i8>>, mut code: i32) {
        let this = this.const_cast();
        __return.write({
            let mut __bytes = (libcc2rs::c_strerror((code))).to_c_bytes();
            __bytes.push(0);
            __bytes
        });
        return;
    }
    pub fn constructor_1(this: Ptr<Self>) {
        std_error_category::constructor_1(field_ptr!(this, __base));
        field!(field!(this, __base), __vptr)
            .write(VPtr::new(&std___cpp2rust_generic_category::__VTABLE_0));
    }
}
#[derive(TypeTraits)]
#[is_three_way_comparable]
#[derive(CppRecord, Destructible)]
#[virtual_delete]
#[byte_size(8)]
pub struct std___cpp2rust_system_category {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std_error_category,
}
impl std___cpp2rust_system_category {
    const __VTABLE_0: std_error_category_VTable = std_error_category_VTable {
        __type: TypeInfo::of::<std___cpp2rust_system_category>(c"St26__cpp2rust_system_category"),
        __cast: |__this, __type| {
            let __p = (__this).derived_ptr::<std___cpp2rust_system_category>(offset_of_field!(
                std___cpp2rust_system_category,
                __base
            ));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<std___cpp2rust_system_category>() {
                return Some(Box::new(__p.clone()));
            }
            if __type == ::std::any::TypeId::of::<std_error_category>() {
                return Some(Box::new(
                    (__p).map_non_null(|__p| field_ptr!(__p, __base)).clone(),
                ));
            }
            None
        },
        __delete: |__this| {
            let __p = (__this).derived_ptr::<std___cpp2rust_system_category>(offset_of_field!(
                std___cpp2rust_system_category,
                __base
            ));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = (__this).derived_ptr::<std___cpp2rust_system_category>(offset_of_field!(
                std___cpp2rust_system_category,
                __base
            ));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        name: |__this| {
            std___cpp2rust_system_category::name(LvalueRef::bind(
                (__this.const_cast()).derived_ptr::<std___cpp2rust_system_category>(
                    offset_of_field!(std___cpp2rust_system_category, __base),
                ),
            ))
        },
        message: |__this, __a0, __a1| {
            std___cpp2rust_system_category::message(
                LvalueRef::bind(
                    (__this.const_cast()).derived_ptr::<std___cpp2rust_system_category>(
                        offset_of_field!(std___cpp2rust_system_category, __base),
                    ),
                ),
                __a0,
                __a1,
            )
        },
        default_error_condition: |__this, __a0| {
            std___cpp2rust_system_category::default_error_condition(
                LvalueRef::bind(
                    (__this.const_cast()).derived_ptr::<std___cpp2rust_system_category>(
                        offset_of_field!(std___cpp2rust_system_category, __base),
                    ),
                ),
                __a0,
            )
        },
        equivalent_8: |__this, __a0, __a1| {
            std_error_category::equivalent_8(LvalueRef::bind(__this.const_cast()), __a0, __a1)
        },
        equivalent_9: |__this, __a0, __a1| {
            std_error_category::equivalent_9(LvalueRef::bind(__this.const_cast()), __a0, __a1)
        },
    };
    pub fn name_virtual(this: LvalueRef<Const<std___cpp2rust_system_category>>) -> Ptr<i8> {
        std_error_category::name_virtual(LvalueRef::bind(
            (this.const_cast()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
    pub fn message_virtual(
        this: LvalueRef<Const<std___cpp2rust_system_category>>,
        __a0: Ptr<Vec<i8>>,
        __a1: i32,
    ) {
        std_error_category::message_virtual(
            LvalueRef::bind((this.const_cast()).map_non_null(|__p| field_ptr!(__p, __base))),
            __a0,
            __a1,
        )
    }
    pub fn default_error_condition_virtual(
        this: LvalueRef<Const<std___cpp2rust_system_category>>,
        __a0: i32,
    ) -> std_error_condition {
        std_error_category::default_error_condition_virtual(
            LvalueRef::bind((this.const_cast()).map_non_null(|__p| field_ptr!(__p, __base))),
            __a0,
        )
    }
}
impl Upcast<std_error_category> for std___cpp2rust_system_category {
    fn upcast(__p: Ptr<std___cpp2rust_system_category>) -> Ptr<std_error_category> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std___cpp2rust_system_category> for std_error_category {
    fn downcast(__p: Ptr<std_error_category>) -> Ptr<std___cpp2rust_system_category> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std___cpp2rust_system_category>(offset_of_field!(
                std___cpp2rust_system_category,
                __base
            ))
        })
    }
}
impl Polymorphic for std___cpp2rust_system_category {
    fn dynamic_cast<__D: 'static>(__p: Ptr<std___cpp2rust_system_category>) -> Ptr<__D> {
        if __p.is_null() {
            return Ptr::null();
        }
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__cast;
        __f(__p.clone(), ::std::any::TypeId::of::<__D>())
            .map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap())
    }
}
impl std___cpp2rust_system_category {
    fn delete_virtual(__p: Ptr<std___cpp2rust_system_category>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std___cpp2rust_system_category {
    fn destroy_virtual(this: LvalueRef<std___cpp2rust_system_category>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std___cpp2rust_system_category {
    pub fn name(this: LvalueRef<Const<Self>>) -> Ptr<i8> {
        let this = this.const_cast();
        return Ptr::<i8>::from_string_literal(b"system");
    }
    pub fn message(this: LvalueRef<Const<Self>>, __return: Ptr<Vec<i8>>, mut code: i32) {
        let this = this.const_cast();
        __return.write({
            let mut __bytes = (libcc2rs::c_strerror((code))).to_c_bytes();
            __bytes.push(0);
            __bytes
        });
        return;
    }
    pub fn default_error_condition(
        this: LvalueRef<Const<Self>>,
        mut code: i32,
    ) -> std_error_condition {
        let this = this.const_cast();
        return {
            let __v: Value<std_error_condition> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_error_condition::constructor_2(
                __v.as_pointer(),
                code,
                LvalueRef::bind(({ generic_category_99() }).const_cast()),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
    pub fn constructor_1(this: Ptr<Self>) {
        std_error_category::constructor_1(field_ptr!(this, __base));
        field!(field!(this, __base), __vptr)
            .write(VPtr::new(&std___cpp2rust_system_category::__VTABLE_0));
    }
}
pub fn generic_category_99() -> LvalueRef<Const<std_error_category>> {
    let _ = category_102.with(|_| ());
    return LvalueRef::bind(field_ptr!(category_102.with(|v| v.as_pointer()), __base));
}
pub fn system_category_100() -> LvalueRef<Const<std_error_category>> {
    let _ = category_103.with(|_| ());
    return LvalueRef::bind(field_ptr!(category_103.with(|v| v.as_pointer()), __base));
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
#[byte_size(56)]
pub struct std_system_error {
    #[offset(0)]
    #[byte_size(40)]
    pub __base: std_runtime_error,
    #[offset(40)]
    #[byte_size(16)]
    code_: std_error_code,
}
impl std_system_error {
    const __VTABLE_0: std_exception_VTable = std_exception_VTable {
        __type: TypeInfo::of::<std_system_error>(c"St12system_error"),
        __cast: |__this, __type| {
            let __p = (__this)
                .derived_ptr::<std_runtime_error>(offset_of_field!(std_runtime_error, __base))
                .derived_ptr::<std_system_error>(offset_of_field!(std_system_error, __base));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<std_system_error>() {
                return Some(Box::new(__p.clone()));
            }
            if __type == ::std::any::TypeId::of::<std_runtime_error>() {
                return Some(Box::new(
                    (__p).map_non_null(|__p| field_ptr!(__p, __base)).clone(),
                ));
            }
            if __type == ::std::any::TypeId::of::<std_exception>() {
                return Some(Box::new(
                    (__p)
                        .map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base))
                        .clone(),
                ));
            }
            None
        },
        __delete: |__this| {
            let __p = (__this)
                .derived_ptr::<std_runtime_error>(offset_of_field!(std_runtime_error, __base))
                .derived_ptr::<std_system_error>(offset_of_field!(std_system_error, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = (__this)
                .derived_ptr::<std_runtime_error>(offset_of_field!(std_runtime_error, __base))
                .derived_ptr::<std_system_error>(offset_of_field!(std_system_error, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        what: |__this| {
            std_runtime_error::what(LvalueRef::bind(
                (__this.const_cast())
                    .derived_ptr::<std_runtime_error>(offset_of_field!(std_runtime_error, __base)),
            ))
        },
    };
}
impl Upcast<std_runtime_error> for std_system_error {
    fn upcast(__p: Ptr<std_system_error>) -> Ptr<std_runtime_error> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std_system_error> for std_runtime_error {
    fn downcast(__p: Ptr<std_runtime_error>) -> Ptr<std_system_error> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std_system_error>(offset_of_field!(std_system_error, __base))
        })
    }
}
impl Upcast<std_exception> for std_system_error {
    fn upcast(__p: Ptr<std_system_error>) -> Ptr<std_exception> {
        (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base))
    }
}
impl Downcast<std_system_error> for std_exception {
    fn downcast(__p: Ptr<std_exception>) -> Ptr<std_system_error> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std_runtime_error>(offset_of_field!(std_runtime_error, __base))
                .derived_ptr::<std_system_error>(offset_of_field!(std_system_error, __base))
        })
    }
}
impl Polymorphic for std_system_error {
    fn dynamic_cast<__D: 'static>(__p: Ptr<std_system_error>) -> Ptr<__D> {
        if __p.is_null() {
            return Ptr::null();
        }
        let __p = (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base));
        let __f = __p.with(|__s| __s.__vptr).get().__cast;
        __f(__p.clone(), ::std::any::TypeId::of::<__D>())
            .map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap())
    }
}
impl std_system_error {
    fn delete_virtual(__p: Ptr<std_system_error>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std_system_error {
    fn destroy_virtual(this: LvalueRef<std_system_error>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std_system_error {
    pub fn constructor_1(this: Ptr<Self>, code: std_error_code) {
        let code: Value<std_error_code> = Rc::new(RefCell::new(code));
        {
            temporary!(__tmp_48: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            std_runtime_error::constructor_1(
                field_ptr!(this, __base),
                LvalueRef::bind(temporary!(
                    __tmp_48,
                    ({
                        std_error_code::message(
                            LvalueRef::bind(code.as_pointer()),
                            __tmp_48.as_pointer(),
                        )
                    })
                )),
            )
        };
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(field!(this, __base), __base), __vptr)
            .write(VPtr::new(&std_system_error::__VTABLE_0));
        field!(this, code_).write((*code.borrow()).clone());
    }
    pub fn constructor_2(this: Ptr<Self>, code: std_error_code, what: LvalueRef<Const<Vec<i8>>>) {
        let what = what.const_cast();
        let code: Value<std_error_code> = Rc::new(RefCell::new(code));
        {
            temporary!(__tmp_50: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_49: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            std_runtime_error::constructor_1(
                field_ptr!(this, __base),
                LvalueRef::bind(temporary!(
                    __tmp_49 = Rc::new(RefCell::new({
                        let mut __s = ({
                            let mut r = ({ (*what.upgrade().deref()).clone() });
                            r.pop();
                            (Ptr::<i8>::from_string_literal(b": "))
                                .with_c_str(|__s| r.extend_from_slice(__s));
                            r.push(0);
                            r
                        });
                        __s.append_chars(
                            (*temporary!(
                                __tmp_50,
                                ({
                                    std_error_code::message(
                                        LvalueRef::bind(code.as_pointer()),
                                        __tmp_50.as_pointer(),
                                    )
                                })
                            )
                            .upgrade()
                            .deref())
                            .chars(),
                        );
                        __s
                    }))
                )),
            )
        };
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(field!(this, __base), __base), __vptr)
            .write(VPtr::new(&std_system_error::__VTABLE_0));
        field!(this, code_).write((*code.borrow()).clone());
    }
    pub fn constructor_3(this: Ptr<Self>, mut code: std_error_code, mut what: Ptr<i8>) {
        {
            temporary!(__tmp_51: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            std_system_error::constructor_2(
                this.clone(),
                (code).clone(),
                LvalueRef::bind(temporary!(
                    __tmp_51 = Rc::new(RefCell::new({
                        let mut __bytes = (what).to_c_bytes();
                        __bytes.push(0);
                        __bytes
                    }))
                )),
            )
        };
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(this.clone()));
            }
        });
    }
    pub fn constructor_4(
        this: Ptr<Self>,
        mut value: i32,
        category: LvalueRef<Const<std_error_category>>,
    ) {
        let category = category.const_cast();
        std_system_error::constructor_1(this.clone(), {
            let __v: Value<std_error_code> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_error_code::constructor_2(
                __v.as_pointer(),
                value,
                LvalueRef::bind((category).clone()),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        });
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(this.clone()));
            }
        });
    }
    pub fn constructor_5(
        this: Ptr<Self>,
        mut value: i32,
        category: LvalueRef<Const<std_error_category>>,
        what: LvalueRef<Const<Vec<i8>>>,
    ) {
        let category = category.const_cast();
        let what = what.const_cast();
        std_system_error::constructor_2(
            this.clone(),
            {
                let __v: Value<std_error_code> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                std_error_code::constructor_2(
                    __v.as_pointer(),
                    value,
                    LvalueRef::bind((category).clone()),
                );
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            },
            LvalueRef::bind((what).clone()),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(this.clone()));
            }
        });
    }
    pub fn constructor_6(
        this: Ptr<Self>,
        mut value: i32,
        category: LvalueRef<Const<std_error_category>>,
        mut what: Ptr<i8>,
    ) {
        let category = category.const_cast();
        {
            temporary!(__tmp_52: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            std_system_error::constructor_2(
                this.clone(),
                {
                    let __v: Value<std_error_code> =
                        Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    std_error_code::constructor_2(
                        __v.as_pointer(),
                        value,
                        LvalueRef::bind((category).clone()),
                    );
                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                },
                LvalueRef::bind(temporary!(
                    __tmp_52 = Rc::new(RefCell::new({
                        let mut __bytes = (what).to_c_bytes();
                        __bytes.push(0);
                        __bytes
                    }))
                )),
            )
        };
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(this.clone()));
            }
        });
    }
    pub fn code(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<std_error_code>> {
        let this = this.const_cast();
        return LvalueRef::bind(field_ptr!(this, code_));
    }
    pub fn constructor_8(this: Ptr<Self>, _a0: LvalueRef<Const<std_system_error>>) {
        let _a0 = _a0.const_cast();
        std_runtime_error::constructor_4(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(field!(this, __base), __base), __vptr)
            .write(VPtr::new(&std_system_error::__VTABLE_0));
        field!(this, code_).write(_a0.with(|__s| __s.code_.clone()));
    }
    pub fn constructor_9(this: Ptr<Self>, _a0: RvalueRef<std_system_error>) {
        let _a0 = _a0.as_pointer();
        std_runtime_error::constructor_5(
            field_ptr!(this, __base),
            RvalueRef::bind(field_ptr!(_a0, __base)),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(field!(this, __base), __base), __vptr)
            .write(VPtr::new(&std_system_error::__VTABLE_0));
        field!(this, code_).write({ (*_a0.upgrade().deref()).code_.clone() });
    }
}
libcc2rs::shared_static!(
    static category_102: Value<std___cpp2rust_generic_category> = {
        let __static: Value<std___cpp2rust_generic_category> = Rc::new(RefCell::new({
            let __v: Value<std___cpp2rust_generic_category> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std___cpp2rust_generic_category::constructor_1(__v.as_pointer());
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }));
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(ReferenceBinding::bind_lvalue(
                category_102.with(Value::clone).as_pointer(),
            ))
        });
        __static
    };
);
libcc2rs::shared_static!(
    static category_103: Value<std___cpp2rust_system_category> = {
        let __static: Value<std___cpp2rust_system_category> = Rc::new(RefCell::new({
            let __v: Value<std___cpp2rust_system_category> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std___cpp2rust_system_category::constructor_1(__v.as_pointer());
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }));
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(ReferenceBinding::bind_lvalue(
                category_103.with(Value::clone).as_pointer(),
            ))
        });
        __static
    };
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_key_of_map_int__long_ {}
impl std___cpp2rust_key_of_map_int__long_ {
    pub fn key(value: LvalueRef<Const<(Value<i32>, Value<i64>)>>) -> LvalueRef<Const<i32>> {
        let value = value.const_cast();
        return LvalueRef::bind((*value.upgrade().deref()).0.as_pointer());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
#[byte_size(16)]
pub struct std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__long____std_pair_const_int__long___std_allocator_std_pair_const_int__long___
{
    #[offset(0)]
    #[byte_size(8)]
    pub __node_: Ptr<std___cpp2rust_hash_node_std_pair_const_int__long__>,
    #[offset(8)]
    #[byte_size(8)]
    pub __allocator_: Ptr<CxxAllocator<(Value<i32>, Value<i64>)>>,
}
impl std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__long____std_pair_const_int__long___std_allocator_std_pair_const_int__long___ { pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } pub  fn constructor_3(this: Ptr<Self>, other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__long____std_pair_const_int__long___std_allocator_std_pair_const_int__long___ >, ) { let other = other.as_pointer(); field!(this, __node_).write(other.with(|__s| __s . __node_ .clone()) ); field!(this, __allocator_).write(other.with(|__s| __s . __allocator_ .clone()) ); field!(other, __node_) .write( Ptr::<std___cpp2rust_hash_node_std_pair_const_int__long__>::null() ) ;
field!(other, __allocator_) .write( Ptr::<CxxAllocator<(Value<i32>, Value<i64>)>>::null() ) ;
} pub fn swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__long____std_pair_const_int__long___std_allocator_std_pair_const_int__long___ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); let mut node : Ptr< std___cpp2rust_hash_node_std_pair_const_int__long__ > = this .with(|__s| __s . __node_ .clone()) ;
;
;
field!(this , __node_) .write( other.with(|__s| __s . __node_ .clone()) ) ;
field!(other, __node_) .write( (node ).clone() ) ;
let mut allocator : Ptr< CxxAllocator<(Value<i32>, Value<i64>)> > = this .with(|__s| __s . __allocator_ .clone()) ;
;
;
field!(this , __allocator_) .write( other.with(|__s| __s . __allocator_ .clone()) ) ;
field!(other, __allocator_) .write( (allocator ).clone() ) ;
} }
impl MoveAssignable for std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__long____std_pair_const_int__long___std_allocator_std_pair_const_int__long___ { fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__long____std_pair_const_int__long___std_allocator_std_pair_const_int__long___ >, ) -> LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__long____std_pair_const_int__long___std_allocator_std_pair_const_int__long___ > { let this = this.as_pointer(); let other = other.as_pointer(); object!(taken, std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__long____std_pair_const_int__long___std_allocator_std_pair_const_int__long___::constructor_3(RvalueRef::bind((other ).clone() ))); ;
;
( { std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__long____std_pair_const_int__long___std_allocator_std_pair_const_int__long___::swap ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( taken .as_pointer() ) , ) } ) ;
return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl Destructible for std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__long____std_pair_const_int__long___std_allocator_std_pair_const_int__long___ { fn destroy ( this: LvalueRef<Self> , ) { let _noexcept = ::libcc2rs::NoExcept::new(); let this = this.as_pointer(); if ! ( ( this .with(|__s| __s . __node_ .clone()) ).is_null() ) { ( { __cpp2rust_delete_81 ( LvalueRef ::bind ( this .with(|__s| __s . __allocator_ .clone()) ) , this .with(|__s| __s . __node_ .clone()) , ) } ) ;
} { let __p = this .with(|__s| __s . __allocator_ .clone()) ;
if !__p.is_null() { Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone())); __p.delete(); } } ;
} }
impl Default for std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__long____std_pair_const_int__long___std_allocator_std_pair_const_int__long___ { fn default() -> Self { { std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__long____std_pair_const_int__long___std_allocator_std_pair_const_int__long___ { __node_ : Ptr::<std___cpp2rust_hash_node_std_pair_const_int__long__>::null() , __allocator_ : Ptr::<CxxAllocator<(Value<i32>, Value<i64>)>>::null() , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
#[byte_size(32)]
pub struct std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_pair_const_int__long___false___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__long____std_pair_const_int__long___std_allocator_std_pair_const_int__long____ { #[offset(0)] #[byte_size(8)] pub position : std___cpp2rust_hash_iterator_std_pair_const_int__long___false_ , #[offset(8)] pub inserted : bool , #[offset(16)] #[byte_size(16)] pub node : std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__long____std_pair_const_int__long___std_allocator_std_pair_const_int__long___ , }
impl std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_pair_const_int__long___false___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__long____std_pair_const_int__long___std_allocator_std_pair_const_int__long____ { pub  fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_pair_const_int__long___false___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__long____std_pair_const_int__long___std_allocator_std_pair_const_int__long____ >, ) { let _a0 = _a0.as_pointer(); field!(this, position).write({ (*_a0.upgrade().deref()) . position .clone() } ); field!(this, inserted).write({ (*_a0.upgrade().deref()) . inserted  } ); std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__long____std_pair_const_int__long___std_allocator_std_pair_const_int__long___::constructor_3(field_ptr!(this, node), RvalueRef::bind(field_ptr!(_a0 , node) )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, node)));
 } }); } pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_pair_const_int__long___false___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__long____std_pair_const_int__long___std_allocator_std_pair_const_int__long____ { fn default() -> Self { { std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_pair_const_int__long___false___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__long____std_pair_const_int__long___std_allocator_std_pair_const_int__long____ { position : <std___cpp2rust_hash_iterator_std_pair_const_int__long___false_ >::default() , inserted : false , node : <std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__long____std_pair_const_int__long___std_allocator_std_pair_const_int__long___ >::default() , } } } }
pub fn __cpp2rust_check_thread_104(mut error: i32) {
    if (error != 0) {
        ::libcc2rs::throw(
            {
                let __p = Ptr::alloc(<std_system_error as ZeroInitialization>::zero_init());
                std_system_error::constructor_4(
                    __p.clone(),
                    error,
                    LvalueRef::bind(({ generic_category_99() }).const_cast()),
                );
                __p
            },
            "system_error",
            [
                ("St12system_error", |__p| Box::new(__p)),
                ("St13runtime_error", |__p| {
                    Box::new((__p).map_non_null(|__p| field_ptr!(__p, __base)))
                }),
                ("St9exception", |__p| {
                    Box::new((__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base)))
                }),
            ],
        );
    }
}
pub fn __cpp2rust_system_time_105(
    time: LvalueRef<Const<std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___ >>,
) -> libcc2rs::Timespec {
    let time = time.const_cast();
    let left: Value<std_chrono_duration_long__std_ratio_1__1000000000__> = Rc::new(RefCell::new({
        temporary!(__tmp_54: Value<std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_53: Value<std_chrono_duration_long__std_ratio_1__1000000000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(
                __tmp_53 = Rc::new(RefCell::new(
                    ({
                        temporary!(
                            __tmp_54 = Rc::new(RefCell::new(({ std_chrono_steady_clock::now() })))
                        );
                        operator_sub_39(
                            LvalueRef::bind((time).clone()),
                            LvalueRef::bind(__tmp_54.as_pointer()),
                        )
                    })
                ))
            );
            duration_cast_32(LvalueRef::bind(__tmp_53.as_pointer()))
        })
    }));
    let ns: Value<std_chrono_duration_long__std_ratio_1__1000000000__> = Rc::new(RefCell::new({
        temporary!(__tmp_56: Value<std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_55: Value<std_chrono_duration_long__std_ratio_1__1000000000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(
                __tmp_55 = Rc::new(RefCell::new(
                    ({
                        std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___::time_since_epoch ( LvalueRef::bind(temporary!(__tmp_56 = Rc::new(RefCell::new(( { std_chrono_system_clock::now ( ) } ) )))) , )
                    })
                ))
            );
            duration_cast_32(LvalueRef::bind(__tmp_55.as_pointer()))
        })
    }));
    if {
        temporary!(__tmp_57: Value<std_chrono_duration_long__std_ratio_1__1000000000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        libcc2rs::is_gt(
            ({
                temporary!(
                    __tmp_57 = Rc::new(RefCell::new(
                        ({ std_chrono_duration_long__std_ratio_1__1000000000__::zero() })
                    ))
                );
                operator_cmp_35(
                    LvalueRef::bind(left.as_pointer()),
                    LvalueRef::bind(__tmp_57.as_pointer()),
                )
            }),
        )
    } {
        std_chrono_duration_long__std_ratio_1__1000000000__::operator_add_assign(
            LvalueRef::bind(ns.as_pointer()),
            LvalueRef::bind(left.as_pointer()),
        );
    }
    let result: Value<libcc2rs::Timespec> = Rc::new(RefCell::new(Default::default()));
    let __rhs = ((({
        std_chrono_duration_long__std_ratio_1__1000000000__::count(LvalueRef::bind(ns.as_pointer()))
    }) / 1000000000_i64) as ::libc::time_t);
    (*result.borrow_mut()).tv_sec = __rhs;
    let __rhs = (({
        std_chrono_duration_long__std_ratio_1__1000000000__::count(LvalueRef::bind(ns.as_pointer()))
    }) % 1000000000_i64);
    (*result.borrow_mut()).tv_nsec = __rhs;
    return (*result.borrow()).clone();
}pub fn __cpp2rust_deadline_106 ( time: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1__ >>, ) -> std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___{
    let time = time.const_cast();
    return {
        temporary!(__tmp_58: Value<std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_59: Value<std_chrono_duration_long__std_ratio_1__1000000000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(__tmp_58 = Rc::new(RefCell::new(({ std_chrono_steady_clock::now() }))));
            temporary!(
                __tmp_59 = Rc::new(RefCell::new(
                    ({ ceil_37(LvalueRef::bind((time).clone()),) })
                ))
            );
            operator_add_38(
                LvalueRef::bind(__tmp_58.as_pointer()),
                LvalueRef::bind(__tmp_59.as_pointer()),
            )
        })
    };
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_defer_lock_t {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_try_to_lock_t {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_adopt_lock_t {}
#[derive(TypeTraits, CppRecord)]
#[byte_size(40)]
pub struct std_mutex {
    #[offset(0)]
    #[byte_size(40)]
    mutex_: PthreadMutex,
}
impl std_mutex {
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, mutex_).write(Default::default());
    }
    pub fn lock(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        ({
            __cpp2rust_check_thread_104(libcc2rs::c_pthread_mutex_lock((field_ptr!(this, mutex_))))
        });
    }
    pub fn try_lock(this: LvalueRef<Self>) -> bool {
        let this = this.as_pointer();
        return (libcc2rs::c_pthread_mutex_trylock((field_ptr!(this, mutex_))) == 0);
    }
    pub fn unlock(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        libcc2rs::c_pthread_mutex_unlock((field_ptr!(this, mutex_)));
    }
    pub fn native_handle(this: LvalueRef<Self>) -> Ptr<PthreadMutex> {
        let this = this.as_pointer();
        return (field_ptr!(this, mutex_));
    }
}
impl Destructible for std_mutex {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        libcc2rs::c_pthread_mutex_destroy((field_ptr!(this, mutex_)));
    }
}
#[derive(TypeTraits, CppRecord)]
#[byte_size(8)]
pub struct std_lock_guard_std_mutex_ {
    #[offset(0)]
    #[byte_size(8)]
    mutex_: Ptr<std_mutex>,
}
impl std_lock_guard_std_mutex_ {
    pub fn constructor_1(this: Ptr<Self>, mutex: LvalueRef<std_mutex>) {
        let mutex = mutex.as_pointer();
        field!(this, mutex_).write((mutex).clone());
        ({
            std_mutex::lock(LvalueRef::bind(
                (this.with(|__s| __s.mutex_.clone())).clone(),
            ))
        });
    }
}
impl Destructible for std_lock_guard_std_mutex_ {
    fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_pointer();
        ({
            std_mutex::unlock(LvalueRef::bind(
                (this.with(|__s| __s.mutex_.clone())).clone(),
            ))
        });
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
#[byte_size(16)]
pub struct std_unique_lock_std_mutex_ {
    #[offset(0)]
    #[byte_size(8)]
    mutex_: Ptr<std_mutex>,
    #[offset(8)]
    owns_: bool,
}
impl std_unique_lock_std_mutex_ {
    pub fn constructor_2(this: Ptr<Self>, mutex: LvalueRef<std_mutex>) {
        let mutex = mutex.as_pointer();
        field!(this, mutex_).write((mutex).clone());
        field!(this, owns_).write(false);
        ({ std_unique_lock_std_mutex_::lock(LvalueRef::bind(this.clone())) });
    }
    pub fn lock(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        ({ std_unique_lock_std_mutex_::check(LvalueRef::bind(this.clone())) });
        ({ std_mutex::lock(LvalueRef::bind(this.with(|__s| __s.mutex_.clone()))) });
        field!(this, owns_).write(true);
    }
    pub fn release(this: LvalueRef<Self>) -> Ptr<std_mutex> {
        let this = this.as_pointer();
        let mut mutex: Ptr<std_mutex> = this.with(|__s| __s.mutex_.clone());
        field!(this, mutex_).write(Ptr::<std_mutex>::null());
        field!(this, owns_).write(false);
        return mutex;
    }
    pub fn mutex(this: LvalueRef<Const<Self>>) -> Ptr<std_mutex> {
        let this = this.const_cast();
        return this.with(|__s| __s.mutex_.clone());
    }
    fn check(this: LvalueRef<Const<Self>>) {
        let this = this.const_cast();
        if (this.with(|__s| __s.mutex_.clone())).is_null() {
            ({ __cpp2rust_check_thread_104(libc::EPERM) });
        }
        if this.with(|__s| __s.owns_) {
            ({ __cpp2rust_check_thread_104(libc::EDEADLK) });
        }
    }
}
impl Destructible for std_unique_lock_std_mutex_ {
    fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_pointer();
        if this.with(|__s| __s.owns_) {
            ({ std_mutex::unlock(LvalueRef::bind(this.with(|__s| __s.mutex_.clone()))) });
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
#[byte_size(16)]
pub struct std_unique_lock_std_shared_mutex_ {
    #[offset(0)]
    #[byte_size(8)]
    mutex_: Ptr<std_shared_mutex>,
    #[offset(8)]
    owns_: bool,
}
impl std_unique_lock_std_shared_mutex_ {
    pub fn constructor_2(this: Ptr<Self>, mutex: LvalueRef<std_shared_mutex>) {
        let mutex = mutex.as_pointer();
        field!(this, mutex_).write((mutex).clone());
        field!(this, owns_).write(false);
        ({ std_unique_lock_std_shared_mutex_::lock(LvalueRef::bind(this.clone())) });
    }
    pub fn lock(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        ({ std_unique_lock_std_shared_mutex_::check(LvalueRef::bind(this.clone())) });
        ({ std_shared_mutex::lock(LvalueRef::bind(this.with(|__s| __s.mutex_.clone()))) });
        field!(this, owns_).write(true);
    }
    fn check(this: LvalueRef<Const<Self>>) {
        let this = this.const_cast();
        if (this.with(|__s| __s.mutex_.clone())).is_null() {
            ({ __cpp2rust_check_thread_104(libc::EPERM) });
        }
        if this.with(|__s| __s.owns_) {
            ({ __cpp2rust_check_thread_104(libc::EDEADLK) });
        }
    }
}
impl Destructible for std_unique_lock_std_shared_mutex_ {
    fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_pointer();
        if this.with(|__s| __s.owns_) {
            ({ std_shared_mutex::unlock(LvalueRef::bind(this.with(|__s| __s.mutex_.clone()))) });
        }
    }
}
#[derive(TypeTraits, CppRecord)]
#[byte_size(8)]
pub struct std_scoped_lock_std_mutex_ {
    #[offset(0)]
    #[byte_size(8)]
    mutex_: Ptr<std_mutex>,
}
impl std_scoped_lock_std_mutex_ {
    pub fn constructor_1(this: Ptr<Self>, mutex: LvalueRef<std_mutex>) {
        let mutex = mutex.as_pointer();
        field!(this, mutex_).write((mutex).clone());
        ({
            std_mutex::lock(LvalueRef::bind(
                (this.with(|__s| __s.mutex_.clone())).clone(),
            ))
        });
    }
}
impl Destructible for std_scoped_lock_std_mutex_ {
    fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_pointer();
        ({
            std_mutex::unlock(LvalueRef::bind(
                (this.with(|__s| __s.mutex_.clone())).clone(),
            ))
        });
    }
}
pub fn call_once_107(flag: LvalueRef<std_once_flag>, f: RvalueRef<FnPtr<fn()>>) {
    let flag = flag.as_pointer();
    let f = f.as_pointer();
    if ({
        std___cpp2rust_atomic_scalar_bool__std___cpp2rust_atomic_object_bool__::load(
            LvalueRef::bind(field_ptr!(field_ptr!(flag, done_), __base)),
            memory_order_seq_cst_22.with(|rc| *rc.borrow()),
        )
    }) {
        return;
    }
    object!(
        lock,
        std_lock_guard_std_mutex_::constructor_1(LvalueRef::bind(field_ptr!(flag, mutex_)))
    );
    if !({
        std___cpp2rust_atomic_scalar_bool__std___cpp2rust_atomic_object_bool__::load(
            LvalueRef::bind(field_ptr!(field_ptr!(flag, done_), __base)),
            memory_order_seq_cst_22.with(|rc| *rc.borrow()),
        )
    }) {
        ({ __invoke_16(RvalueRef::bind((f).clone())) });
        ({
            std___cpp2rust_atomic_scalar_bool__std___cpp2rust_atomic_object_bool__::store(
                LvalueRef::bind(field_ptr!(field_ptr!(flag, done_), __base)),
                true,
                memory_order_seq_cst_22.with(|rc| *rc.borrow()),
            )
        });
    }
}
#[derive(TypeTraits, CppRecord, Destructible)]
#[byte_size(48)]
pub struct std_once_flag {
    #[offset(0)]
    #[byte_size(40)]
    mutex_: std_mutex,
    #[offset(40)]
    #[byte_size(1)]
    done_: std_atomic_bool_,
}
impl std_once_flag {
    pub fn constructor_1(this: Ptr<Self>) {
        std_mutex::constructor_1(field_ptr!(this, mutex_));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, mutex_)));
            }
        });
        std_atomic_bool_::constructor_2(field_ptr!(this, done_), false);
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_default_delete_std___cpp2rust_thread_main_ {}
impl std_default_delete_std___cpp2rust_thread_main_ {
    pub fn operator_call(this: LvalueRef<Const<Self>>, mut p: Ptr<std___cpp2rust_thread_main>) {
        let this = this.const_cast();
        const _: () = assert!(true, "!is_void<T>::value");;
        const _: () = assert!((8usize > 0_usize), "sizeof(T) > 0");;
        {
            let __p = (p).clone();
            if !__p.is_null() {
                let __p = __p.clone();
                let __f = __p.with(|__s| __s.__vptr).get().__delete;
                __f(__p);
            }
        };
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_default_delete_std___cpp2rust_task_int__ {}
impl std_default_delete_std___cpp2rust_task_int__ {
    pub fn operator_call(this: LvalueRef<Const<Self>>, mut p: Ptr<std___cpp2rust_task_int_>) {
        let this = this.const_cast();
        const _: () = assert!(true, "!is_void<T>::value");;
        const _: () = assert!((8usize > 0_usize), "sizeof(T) > 0");;
        {
            let __p = (p).clone();
            if !__p.is_null() {
                let __p = __p.clone();
                let __f = __p.with(|__s| __s.__vptr).get().__delete;
                __f(__p);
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
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_default_delete_std___cpp2rust_task_std_basic_string_char__std_char_traits_char___std_allocator_char____
{}
impl std_default_delete_std___cpp2rust_task_std_basic_string_char__std_char_traits_char___std_allocator_char____ { pub fn operator_call ( this: LvalueRef<Const<Self>> , mut p : Ptr< std___cpp2rust_task_std_basic_string_char__std_char_traits_char___std_allocator_char___ > , ) { let this = this.const_cast(); const _: () = assert!(true, "!is_void<T>::value"); ;
;
const _: () = assert!(( 8usize > 0_usize ) , "sizeof(T) > 0"); ;
;
{ let __p = (p ).clone(); if !__p.is_null() { let __p = __p.clone(); let __f = __p.with(|__s| __s.__vptr).get().__delete; __f(__p); } } ;
} }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_default_delete_std_basic_string_char__std_char_traits_char___std_allocator_char___ {
}
impl std_default_delete_std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    pub fn operator_call(this: LvalueRef<Const<Self>>, mut p: Ptr<Vec<i8>>) {
        let this = this.const_cast();
        const _: () = assert!(true, "!is_void<T>::value");;
        const _: () = assert!((32usize > 0_usize), "sizeof(T) > 0");;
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
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___unique_ptr_data_std___cpp2rust_thread_main_ptr__std_default_delete_std___cpp2rust_thread_main___true_
{
    #[offset(0)]
    #[byte_size(8)]
    pub pointer_: Ptr<std___cpp2rust_thread_main>,
}
impl std___unique_ptr_data_std___cpp2rust_thread_main_ptr__std_default_delete_std___cpp2rust_thread_main___true_ { pub  fn constructor_2(this: Ptr<Self>, mut p: Ptr< std___cpp2rust_thread_main > , ) { field!(this, pointer_).write((p ).clone() ); } pub fn __destroy ( this: LvalueRef<Self> , mut p : Ptr< std___cpp2rust_thread_main > , ) { let this = this.as_pointer(); let deleter : Value<std_default_delete_std___cpp2rust_thread_main_ > = Rc::new(RefCell::new(<std_default_delete_std___cpp2rust_thread_main_ >::default() )) ;
;
;
std_default_delete_std___cpp2rust_thread_main_ :: operator_call ( LvalueRef::bind(deleter .as_pointer() ) , (p ).clone() , ) ;
} }
impl std___unique_ptr_data_std___cpp2rust_task_int__ptr__std_default_delete_std___cpp2rust_task_int____true_ { pub  fn constructor_4_1(this: Ptr<Self>, mut p: Ptr< std___cpp2rust_task_int_ > , _a1: LvalueRef<std___unique_ptr_data_std___cpp2rust_task_int__ptr__std_default_delete_std___cpp2rust_task_int____true_ >, _a2: TrueType , ) { let _a1 = _a1.as_pointer(); let _a2 : Value<TrueType >  = Rc::new(RefCell::new(_a2)) ;
field!(this, pointer_).write((p ).clone() ); } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___unique_ptr_data_std___cpp2rust_task_int__ptr__std_default_delete_std___cpp2rust_task_int____true_
{
    #[offset(0)]
    #[byte_size(8)]
    pub pointer_: Ptr<std___cpp2rust_task_int_>,
}
impl std___unique_ptr_data_std___cpp2rust_task_int__ptr__std_default_delete_std___cpp2rust_task_int____true_ { pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } pub  fn constructor_2(this: Ptr<Self>, mut p: Ptr< std___cpp2rust_task_int_ > , ) { field!(this, pointer_).write((p ).clone() ); } pub fn __destroy ( this: LvalueRef<Self> , mut p : Ptr< std___cpp2rust_task_int_ > , ) { let this = this.as_pointer(); let deleter : Value<std_default_delete_std___cpp2rust_task_int__ > = Rc::new(RefCell::new(<std_default_delete_std___cpp2rust_task_int__ >::default() )) ;
;
;
std_default_delete_std___cpp2rust_task_int__ :: operator_call ( LvalueRef::bind(deleter .as_pointer() ) , (p ).clone() , ) ;
} }
impl Default for std___unique_ptr_data_std___cpp2rust_task_int__ptr__std_default_delete_std___cpp2rust_task_int____true_ { fn default() -> Self { { std___unique_ptr_data_std___cpp2rust_task_int__ptr__std_default_delete_std___cpp2rust_task_int____true_ { pointer_ : Ptr::<std___cpp2rust_task_int_>::null() , } } } }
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
impl std___unique_ptr_data_std___cpp2rust_task_std_basic_string_char__std_char_traits_char___std_allocator_char____ptr__std_default_delete_std___cpp2rust_task_std_basic_string_char__std_char_traits_char___std_allocator_char______true_ { pub  fn constructor_4_1(this: Ptr<Self>, mut p: Ptr< std___cpp2rust_task_std_basic_string_char__std_char_traits_char___std_allocator_char___ > , _a1: LvalueRef<std___unique_ptr_data_std___cpp2rust_task_std_basic_string_char__std_char_traits_char___std_allocator_char____ptr__std_default_delete_std___cpp2rust_task_std_basic_string_char__std_char_traits_char___std_allocator_char______true_ >, _a2: TrueType , ) { let _a1 = _a1.as_pointer(); let _a2 : Value<TrueType >  = Rc::new(RefCell::new(_a2)) ;
field!(this, pointer_).write((p ).clone() ); } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___unique_ptr_data_std___cpp2rust_task_std_basic_string_char__std_char_traits_char___std_allocator_char____ptr__std_default_delete_std___cpp2rust_task_std_basic_string_char__std_char_traits_char___std_allocator_char______true_
{
    #[offset(0)]
    #[byte_size(8)]
    pub pointer_: Ptr<
        std___cpp2rust_task_std_basic_string_char__std_char_traits_char___std_allocator_char___,
    >,
}
impl std___unique_ptr_data_std___cpp2rust_task_std_basic_string_char__std_char_traits_char___std_allocator_char____ptr__std_default_delete_std___cpp2rust_task_std_basic_string_char__std_char_traits_char___std_allocator_char______true_ { pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } pub  fn constructor_2(this: Ptr<Self>, mut p: Ptr< std___cpp2rust_task_std_basic_string_char__std_char_traits_char___std_allocator_char___ > , ) { field!(this, pointer_).write((p ).clone() ); } pub fn __destroy ( this: LvalueRef<Self> , mut p : Ptr< std___cpp2rust_task_std_basic_string_char__std_char_traits_char___std_allocator_char___ > , ) { let this = this.as_pointer(); let deleter : Value<std_default_delete_std___cpp2rust_task_std_basic_string_char__std_char_traits_char___std_allocator_char____ > = Rc::new(RefCell::new(<std_default_delete_std___cpp2rust_task_std_basic_string_char__std_char_traits_char___std_allocator_char____ >::default() )) ;
;
;
std_default_delete_std___cpp2rust_task_std_basic_string_char__std_char_traits_char___std_allocator_char____ :: operator_call ( LvalueRef::bind(deleter .as_pointer() ) , (p ).clone() , ) ;
} }
impl Default for std___unique_ptr_data_std___cpp2rust_task_std_basic_string_char__std_char_traits_char___std_allocator_char____ptr__std_default_delete_std___cpp2rust_task_std_basic_string_char__std_char_traits_char___std_allocator_char______true_ { fn default() -> Self { { std___unique_ptr_data_std___cpp2rust_task_std_basic_string_char__std_char_traits_char___std_allocator_char____ptr__std_default_delete_std___cpp2rust_task_std_basic_string_char__std_char_traits_char___std_allocator_char______true_ { pointer_ : Ptr::<std___cpp2rust_task_std_basic_string_char__std_char_traits_char___std_allocator_char___>::null() , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___unique_ptr_data_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_default_delete_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_
{
    #[offset(0)]
    #[byte_size(8)]
    pub pointer_: Ptr<Vec<i8>>,
}
impl std___unique_ptr_data_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_default_delete_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ { pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } pub fn __destroy ( this: LvalueRef<Self> , mut p : Ptr< Vec<i8> > , ) { let this = this.as_pointer(); let deleter : Value<std_default_delete_std_basic_string_char__std_char_traits_char___std_allocator_char___ > = Rc::new(RefCell::new(<std_default_delete_std_basic_string_char__std_char_traits_char___std_allocator_char___ >::default() )) ;
;
;
std_default_delete_std_basic_string_char__std_char_traits_char___std_allocator_char___ :: operator_call ( LvalueRef::bind(deleter .as_pointer() ) , (p ).clone() , ) ;
} pub fn __reset ( this: LvalueRef<Self> , mut p : Ptr< Vec<i8> > , ) { let this = this.as_pointer(); let mut old : Ptr< Vec<i8> > = this .with(|__s| __s . pointer_ .clone()) ;
;
;
field!(this , pointer_) .write( (p ).clone() ) ;
if ! ( ( old ).is_null() ) { ( { std___unique_ptr_data_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_default_delete_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_::__destroy ( LvalueRef::bind(this.clone()) , (old ).clone() , ) } ) ;
} } }
impl Default for std___unique_ptr_data_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_default_delete_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ { fn default() -> Self { { std___unique_ptr_data_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_default_delete_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ { pointer_ : Ptr::<Vec<i8>>::null() , } } } }
impl std_unique_ptr_std___cpp2rust_thread_main__std_default_delete_std___cpp2rust_thread_main__ {
    pub fn constructor_3_1(this: Ptr<Self>, mut p: Ptr<std___cpp2rust_thread_main>) {
        std___unique_ptr_data_std___cpp2rust_thread_main_ptr__std_default_delete_std___cpp2rust_thread_main___true_::constructor_2(field_ptr!(this, data_), (p ).clone() ) ;
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_three_way_comparable]
#[derive(CppRecord)]
#[byte_size(8)]
pub struct std_unique_ptr_std___cpp2rust_thread_main__std_default_delete_std___cpp2rust_thread_main__ { #[offset(0)] #[byte_size(8)] data_ : std___unique_ptr_data_std___cpp2rust_thread_main_ptr__std_default_delete_std___cpp2rust_thread_main___true_ , }
impl std_unique_ptr_std___cpp2rust_thread_main__std_default_delete_std___cpp2rust_thread_main__ {
    pub fn operator_arrow(this: LvalueRef<Const<Self>>) -> Ptr<std___cpp2rust_thread_main> {
        let this = this.const_cast();
        return this.with(|__s| __s.data_.pointer_.clone());
    }
    pub fn get(this: LvalueRef<Const<Self>>) -> Ptr<std___cpp2rust_thread_main> {
        let this = this.const_cast();
        return this.with(|__s| __s.data_.pointer_.clone());
    }
    pub fn release(this: LvalueRef<Self>) -> Ptr<std___cpp2rust_thread_main> {
        let this = this.as_pointer();
        let mut p: Ptr<std___cpp2rust_thread_main> = this.with(|__s| __s.data_.pointer_.clone());
        field!(field!(this, data_), pointer_).write(Ptr::<std___cpp2rust_thread_main>::null());
        return p;
    }
}
impl Destructible
    for std_unique_ptr_std___cpp2rust_thread_main__std_default_delete_std___cpp2rust_thread_main__
{
    fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_pointer();
        if !((this.with(|__s| __s.data_.pointer_.clone())).is_null()) {
            ({
                std___unique_ptr_data_std___cpp2rust_thread_main_ptr__std_default_delete_std___cpp2rust_thread_main___true_::__destroy ( LvalueRef::bind(field_ptr!(this , data_) ) , this .with(|__s| __s . data_ . pointer_ .clone()) , )
            });
        }
        field!(field!(this, data_), pointer_).write(Ptr::<std___cpp2rust_thread_main>::null());
    }
}
impl std_unique_ptr_std___cpp2rust_task_int___std_default_delete_std___cpp2rust_task_int___ {
    pub fn constructor_1_1(this: Ptr<Self>) {
        field!(this, data_).write(<std___unique_ptr_data_std___cpp2rust_task_int__ptr__std_default_delete_std___cpp2rust_task_int____true_ >::default() );
    }
}
impl std_unique_ptr_std___cpp2rust_task_int___std_default_delete_std___cpp2rust_task_int___ {
    pub fn constructor_3_2(this: Ptr<Self>, mut p: Ptr<std___cpp2rust_task_int_>) {
        std___unique_ptr_data_std___cpp2rust_task_int__ptr__std_default_delete_std___cpp2rust_task_int____true_::constructor_2(field_ptr!(this, data_), (p ).clone() ) ;
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_three_way_comparable]
#[derive(CppRecord)]
#[byte_size(8)]
pub struct std_unique_ptr_std___cpp2rust_task_int___std_default_delete_std___cpp2rust_task_int___ { #[offset(0)] #[byte_size(8)] data_ : std___unique_ptr_data_std___cpp2rust_task_int__ptr__std_default_delete_std___cpp2rust_task_int____true_ , }
impl std_unique_ptr_std___cpp2rust_task_int___std_default_delete_std___cpp2rust_task_int___ {
    pub fn constructor_6(
        this: Ptr<Self>,
        other: RvalueRef<
            std_unique_ptr_std___cpp2rust_task_int___std_default_delete_std___cpp2rust_task_int___,
        >,
    ) {
        let other = other.as_pointer();
        std___unique_ptr_data_std___cpp2rust_task_int__ptr__std_default_delete_std___cpp2rust_task_int____true_::constructor_4_1(field_ptr!(this, data_), ( { std_unique_ptr_std___cpp2rust_task_int___std_default_delete_std___cpp2rust_task_int___::release ( LvalueRef::bind((other ).clone()) , ) } ) , LvalueRef::bind(field_ptr!(other , data_) ), TrueType ) ;
    }
    pub fn operator_arrow(this: LvalueRef<Const<Self>>) -> Ptr<std___cpp2rust_task_int_> {
        let this = this.const_cast();
        return this.with(|__s| __s.data_.pointer_.clone());
    }
    pub fn release(this: LvalueRef<Self>) -> Ptr<std___cpp2rust_task_int_> {
        let this = this.as_pointer();
        let mut p: Ptr<std___cpp2rust_task_int_> = this.with(|__s| __s.data_.pointer_.clone());
        field!(field!(this, data_), pointer_).write(Ptr::<std___cpp2rust_task_int_>::null());
        return p;
    }
}
impl Destructible
    for std_unique_ptr_std___cpp2rust_task_int___std_default_delete_std___cpp2rust_task_int___
{
    fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_pointer();
        if !((this.with(|__s| __s.data_.pointer_.clone())).is_null()) {
            ({
                std___unique_ptr_data_std___cpp2rust_task_int__ptr__std_default_delete_std___cpp2rust_task_int____true_::__destroy ( LvalueRef::bind(field_ptr!(this , data_) ) , this .with(|__s| __s . data_ . pointer_ .clone()) , )
            });
        }
        field!(field!(this, data_), pointer_).write(Ptr::<std___cpp2rust_task_int_>::null());
    }
}
impl std_unique_ptr_int__std_default_delete_int__ {
    pub fn constructor_1_1(this: Ptr<Self>) {
        field!(this, data_)
            .write(<std___unique_ptr_data_int_ptr__std_default_delete_int___true_>::default());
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
    pub fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<i32> {
        let this = this.const_cast();
        return LvalueRef::bind(this.with(|__s| __s.data_.pointer_.clone()));
    }
    pub fn reset(this: LvalueRef<Self>, mut p: Ptr<i32>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_pointer();
        ({
            std___unique_ptr_data_int_ptr__std_default_delete_int___true_::__reset(
                LvalueRef::bind(field_ptr!(this, data_)),
                (p).clone(),
            )
        });
    }
}
impl Destructible for std_unique_ptr_int__std_default_delete_int__ {
    fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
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
impl std_unique_ptr_std___cpp2rust_task_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_default_delete_std___cpp2rust_task_std_basic_string_char__std_char_traits_char___std_allocator_char_____ { pub  fn constructor_1_1(this: Ptr<Self>, ) { field!(this, data_).write(<std___unique_ptr_data_std___cpp2rust_task_std_basic_string_char__std_char_traits_char___std_allocator_char____ptr__std_default_delete_std___cpp2rust_task_std_basic_string_char__std_char_traits_char___std_allocator_char______true_ >::default() ); } }
impl std_unique_ptr_std___cpp2rust_task_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_default_delete_std___cpp2rust_task_std_basic_string_char__std_char_traits_char___std_allocator_char_____ { pub  fn constructor_3_2(this: Ptr<Self>, mut p: Ptr< std___cpp2rust_task_std_basic_string_char__std_char_traits_char___std_allocator_char___ > , ) { std___unique_ptr_data_std___cpp2rust_task_std_basic_string_char__std_char_traits_char___std_allocator_char____ptr__std_default_delete_std___cpp2rust_task_std_basic_string_char__std_char_traits_char___std_allocator_char______true_::constructor_2(field_ptr!(this, data_), (p ).clone() ) ;
} }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_three_way_comparable]
#[derive(CppRecord)]
#[byte_size(8)]
pub struct std_unique_ptr_std___cpp2rust_task_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_default_delete_std___cpp2rust_task_std_basic_string_char__std_char_traits_char___std_allocator_char_____ { #[offset(0)] #[byte_size(8)] data_ : std___unique_ptr_data_std___cpp2rust_task_std_basic_string_char__std_char_traits_char___std_allocator_char____ptr__std_default_delete_std___cpp2rust_task_std_basic_string_char__std_char_traits_char___std_allocator_char______true_ , }
impl std_unique_ptr_std___cpp2rust_task_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_default_delete_std___cpp2rust_task_std_basic_string_char__std_char_traits_char___std_allocator_char_____ { pub  fn constructor_6(this: Ptr<Self>, other: RvalueRef<std_unique_ptr_std___cpp2rust_task_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_default_delete_std___cpp2rust_task_std_basic_string_char__std_char_traits_char___std_allocator_char_____ >, ) { let other = other.as_pointer(); std___unique_ptr_data_std___cpp2rust_task_std_basic_string_char__std_char_traits_char___std_allocator_char____ptr__std_default_delete_std___cpp2rust_task_std_basic_string_char__std_char_traits_char___std_allocator_char______true_::constructor_4_1(field_ptr!(this, data_), ( { std_unique_ptr_std___cpp2rust_task_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_default_delete_std___cpp2rust_task_std_basic_string_char__std_char_traits_char___std_allocator_char_____::release ( LvalueRef::bind((other ).clone()) , ) } ) , LvalueRef::bind(field_ptr!(other , data_) ), TrueType ) ;
} pub fn operator_arrow ( this: LvalueRef<Const<Self>> , ) -> Ptr< std___cpp2rust_task_std_basic_string_char__std_char_traits_char___std_allocator_char___ > { let this = this.const_cast(); return this .with(|__s| __s . data_ . pointer_ .clone()) ;
} pub fn release ( this: LvalueRef<Self> , ) -> Ptr< std___cpp2rust_task_std_basic_string_char__std_char_traits_char___std_allocator_char___ > { let this = this.as_pointer(); let mut p : Ptr< std___cpp2rust_task_std_basic_string_char__std_char_traits_char___std_allocator_char___ > = this .with(|__s| __s . data_ . pointer_ .clone()) ;
;
;
field!(field!(this , data_), pointer_) .write( Ptr::<std___cpp2rust_task_std_basic_string_char__std_char_traits_char___std_allocator_char___>::null() ) ;
return p ;
} }
impl Destructible for std_unique_ptr_std___cpp2rust_task_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_default_delete_std___cpp2rust_task_std_basic_string_char__std_char_traits_char___std_allocator_char_____ { fn destroy ( this: LvalueRef<Self> , ) { let _noexcept = ::libcc2rs::NoExcept::new(); let this = this.as_pointer(); if ! ( ( this .with(|__s| __s . data_ . pointer_ .clone()) ).is_null() ) { ( { std___unique_ptr_data_std___cpp2rust_task_std_basic_string_char__std_char_traits_char___std_allocator_char____ptr__std_default_delete_std___cpp2rust_task_std_basic_string_char__std_char_traits_char___std_allocator_char______true_::__destroy ( LvalueRef::bind(field_ptr!(this , data_) ) , this .with(|__s| __s . data_ . pointer_ .clone()) , ) } ) ;
} field!(field!(this , data_), pointer_) .write( Ptr::<std___cpp2rust_task_std_basic_string_char__std_char_traits_char___std_allocator_char___>::null() ) ;
} }
impl std_unique_ptr_std_basic_string_char__std_char_traits_char___std_allocator_char____std_default_delete_std_basic_string_char__std_char_traits_char___std_allocator_char____ { pub  fn constructor_1_1(this: Ptr<Self>, ) { field!(this, data_).write(<std___unique_ptr_data_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_default_delete_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ >::default() ); } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_three_way_comparable]
#[derive(CppRecord)]
#[byte_size(8)]
pub struct std_unique_ptr_std_basic_string_char__std_char_traits_char___std_allocator_char____std_default_delete_std_basic_string_char__std_char_traits_char___std_allocator_char____ { #[offset(0)] #[byte_size(8)] data_ : std___unique_ptr_data_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_default_delete_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ , }
impl std_unique_ptr_std_basic_string_char__std_char_traits_char___std_allocator_char____std_default_delete_std_basic_string_char__std_char_traits_char___std_allocator_char____ { pub fn operator_deref ( this: LvalueRef<Const<Self>> , ) -> LvalueRef<Vec<i8> > { let this = this.const_cast(); return LvalueRef ::bind ( this .with(|__s| __s . data_ . pointer_ .clone()) ) ;
} pub fn reset ( this: LvalueRef<Self> , mut p : Ptr< Vec<i8> > , ) { let _noexcept = ::libcc2rs::NoExcept::new(); let this = this.as_pointer(); ( { std___unique_ptr_data_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_default_delete_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_::__reset ( LvalueRef::bind(field_ptr!(this , data_) ) , (p ).clone() , ) } ) ;
} }
impl Destructible for std_unique_ptr_std_basic_string_char__std_char_traits_char___std_allocator_char____std_default_delete_std_basic_string_char__std_char_traits_char___std_allocator_char____ { fn destroy ( this: LvalueRef<Self> , ) { let _noexcept = ::libcc2rs::NoExcept::new(); let this = this.as_pointer(); if ! ( ( this .with(|__s| __s . data_ . pointer_ .clone()) ).is_null() ) { ( { std___unique_ptr_data_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_default_delete_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_::__destroy ( LvalueRef::bind(field_ptr!(this , data_) ) , this .with(|__s| __s . data_ . pointer_ .clone()) , ) } ) ;
} field!(field!(this , data_), pointer_) .write( Ptr::<Vec<i8>>::null() ) ;
} }
impl std_shared_ptr_std___cpp2rust_future_state_int__ {
    pub fn constructor_3_1(this: Ptr<Self>, mut p: Ptr<std___cpp2rust_future_state_int_>) {
        field!(this, pointer_).write((p).clone());
        field!(this, block_).write(( { std_shared_ptr_std___cpp2rust_future_state_int__::__new_block_40_class_std___cpp2rust_future_state_int_ ( (p ).clone() , FalseType , ) } ) );
        ({
            std_shared_ptr_std___cpp2rust_future_state_int__::__share_this_44_class_std___cpp2rust_future_state_int_ ( LvalueRef::bind(this.clone()) , (p ).clone() , )
        });
    }
}
impl std_shared_ptr_std___cpp2rust_future_state_int__ {
    pub fn constructor_3_2(
        this: Ptr<Self>,
        mut p: Ptr< std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43___ >,
    ) {
        field!(this, pointer_).write((p).map_non_null(|__p| field_ptr!(__p, __base)));
        field!(this, block_).write(( { std_shared_ptr_std___cpp2rust_future_state_int__::__new_block_40_class_std___cpp2rust_async_state_int__class_std___cpp2rust_async_call_int__class__lambda_at_program_thread_pool_cpp_172_43____ ( (p ).clone() , FalseType , ) } ) );
        ({
            std_shared_ptr_std___cpp2rust_future_state_int__::__share_this_44_class_std___cpp2rust_async_state_int__class_std___cpp2rust_async_call_int__class__lambda_at_program_thread_pool_cpp_172_43____ ( LvalueRef::bind(this.clone()) , (p ).clone() , )
        });
    }
}
impl std_shared_ptr_std___cpp2rust_future_state_int__ {
    pub fn constructor_3_3(
        this: Ptr<Self>,
        mut p: Ptr< std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43___ >,
    ) {
        field!(this, pointer_).write((p).map_non_null(|__p| field_ptr!(__p, __base)));
        field!(this, block_).write(( { std_shared_ptr_std___cpp2rust_future_state_int__::__new_block_40_class_std___cpp2rust_deferred_state_int__class_std___cpp2rust_async_call_int__class__lambda_at_program_thread_pool_cpp_172_43____ ( (p ).clone() , FalseType , ) } ) );
        ({
            std_shared_ptr_std___cpp2rust_future_state_int__::__share_this_44_class_std___cpp2rust_deferred_state_int__class_std___cpp2rust_async_call_int__class__lambda_at_program_thread_pool_cpp_172_43____ ( LvalueRef::bind(this.clone()) , (p ).clone() , )
        });
    }
}
impl std_shared_ptr_std___cpp2rust_future_state_int__ {
    pub fn constructor_3_4(
        this: Ptr<Self>,
        mut p: Ptr< std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46___ >,
    ) {
        field!(this, pointer_).write((p).map_non_null(|__p| field_ptr!(__p, __base)));
        field!(this, block_).write(( { std_shared_ptr_std___cpp2rust_future_state_int__::__new_block_40_class_std___cpp2rust_async_state_int__class_std___cpp2rust_async_call_int__class__lambda_at_program_thread_pool_cpp_173_46____ ( (p ).clone() , FalseType , ) } ) );
        ({
            std_shared_ptr_std___cpp2rust_future_state_int__::__share_this_44_class_std___cpp2rust_async_state_int__class_std___cpp2rust_async_call_int__class__lambda_at_program_thread_pool_cpp_173_46____ ( LvalueRef::bind(this.clone()) , (p ).clone() , )
        });
    }
}
impl std_shared_ptr_std___cpp2rust_future_state_int__ {
    pub fn constructor_3_5(
        this: Ptr<Self>,
        mut p: Ptr< std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46___ >,
    ) {
        field!(this, pointer_).write((p).map_non_null(|__p| field_ptr!(__p, __base)));
        field!(this, block_).write(( { std_shared_ptr_std___cpp2rust_future_state_int__::__new_block_40_class_std___cpp2rust_deferred_state_int__class_std___cpp2rust_async_call_int__class__lambda_at_program_thread_pool_cpp_173_46____ ( (p ).clone() , FalseType , ) } ) );
        ({
            std_shared_ptr_std___cpp2rust_future_state_int__::__share_this_44_class_std___cpp2rust_deferred_state_int__class_std___cpp2rust_async_call_int__class__lambda_at_program_thread_pool_cpp_173_46____ ( LvalueRef::bind(this.clone()) , (p ).clone() , )
        });
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(CppRecord)]
#[byte_size(16)]
pub struct std_shared_ptr_std___cpp2rust_future_state_int__ {
    #[offset(0)]
    #[byte_size(8)]
    pointer_: Ptr<std___cpp2rust_future_state_int_>,
    #[offset(8)]
    #[byte_size(8)]
    block_: Ptr<std___control_block>,
}
impl std_shared_ptr_std___cpp2rust_future_state_int__ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_10(
        this: Ptr<Self>,
        other: LvalueRef<Const<std_shared_ptr_std___cpp2rust_future_state_int__>>,
    ) {
        let other = other.const_cast();
        field!(this, pointer_).write(other.with(|__s| __s.pointer_.clone()));
        field!(this, block_).write(other.with(|__s| __s.block_.clone()));
        ({ std___control_block::acquire(this.with(|__s| __s.block_.clone())) });
    }
    pub fn constructor_12(
        this: Ptr<Self>,
        other: RvalueRef<std_shared_ptr_std___cpp2rust_future_state_int__>,
    ) {
        let other = other.as_pointer();
        field!(this, pointer_).write(other.with(|__s| __s.pointer_.clone()));
        field!(this, block_).write(other.with(|__s| __s.block_.clone()));
        field!(other, pointer_).write(Ptr::<std___cpp2rust_future_state_int_>::null());
        field!(other, block_).write(Ptr::<std___control_block>::null());
    }
    pub fn swap(
        this: LvalueRef<Self>,
        other: LvalueRef<std_shared_ptr_std___cpp2rust_future_state_int__>,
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
    pub fn operator_deref(
        this: LvalueRef<Const<Self>>,
    ) -> LvalueRef<std___cpp2rust_future_state_int_> {
        let this = this.const_cast();
        return LvalueRef::bind(this.with(|__s| __s.pointer_.clone()));
    }
    pub fn operator_arrow(this: LvalueRef<Const<Self>>) -> Ptr<std___cpp2rust_future_state_int_> {
        let this = this.const_cast();
        return this.with(|__s| __s.pointer_.clone());
    }
    pub fn to_bool(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return !((this.with(|__s| __s.pointer_.clone())).is_null());
    }
    pub fn reset_26_class_std___cpp2rust_async_state_int__class_std___cpp2rust_async_call_int__class__lambda_at_program_thread_pool_cpp_172_43_____void(
        this: LvalueRef<Self>,
        mut p : Ptr< std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43___ >,
    ) {
        let this = this.as_pointer();
        {
            temporary!(__tmp_60: Value<std_shared_ptr_std___cpp2rust_future_state_int__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                std_shared_ptr_std___cpp2rust_future_state_int__::swap(
                    LvalueRef::bind(temporary!(
                        __tmp_60,
                        std_shared_ptr_std___cpp2rust_future_state_int__::constructor_3_2(
                            __tmp_60.as_pointer(),
                            (p).clone()
                        )
                    )),
                    LvalueRef::bind((this).clone()),
                )
            })
        };
    }
    pub fn reset_26_class_std___cpp2rust_deferred_state_int__class_std___cpp2rust_async_call_int__class__lambda_at_program_thread_pool_cpp_172_43_____void(
        this: LvalueRef<Self>,
        mut p : Ptr< std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43___ >,
    ) {
        let this = this.as_pointer();
        {
            temporary!(__tmp_61: Value<std_shared_ptr_std___cpp2rust_future_state_int__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                std_shared_ptr_std___cpp2rust_future_state_int__::swap(
                    LvalueRef::bind(temporary!(
                        __tmp_61,
                        std_shared_ptr_std___cpp2rust_future_state_int__::constructor_3_3(
                            __tmp_61.as_pointer(),
                            (p).clone()
                        )
                    )),
                    LvalueRef::bind((this).clone()),
                )
            })
        };
    }
    pub fn reset_26_class_std___cpp2rust_async_state_int__class_std___cpp2rust_async_call_int__class__lambda_at_program_thread_pool_cpp_173_46_____void(
        this: LvalueRef<Self>,
        mut p : Ptr< std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46___ >,
    ) {
        let this = this.as_pointer();
        {
            temporary!(__tmp_62: Value<std_shared_ptr_std___cpp2rust_future_state_int__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                std_shared_ptr_std___cpp2rust_future_state_int__::swap(
                    LvalueRef::bind(temporary!(
                        __tmp_62,
                        std_shared_ptr_std___cpp2rust_future_state_int__::constructor_3_4(
                            __tmp_62.as_pointer(),
                            (p).clone()
                        )
                    )),
                    LvalueRef::bind((this).clone()),
                )
            })
        };
    }
    pub fn reset_26_class_std___cpp2rust_deferred_state_int__class_std___cpp2rust_async_call_int__class__lambda_at_program_thread_pool_cpp_173_46_____void(
        this: LvalueRef<Self>,
        mut p : Ptr< std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46___ >,
    ) {
        let this = this.as_pointer();
        {
            temporary!(__tmp_63: Value<std_shared_ptr_std___cpp2rust_future_state_int__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                std_shared_ptr_std___cpp2rust_future_state_int__::swap(
                    LvalueRef::bind(temporary!(
                        __tmp_63,
                        std_shared_ptr_std___cpp2rust_future_state_int__::constructor_3_5(
                            __tmp_63.as_pointer(),
                            (p).clone()
                        )
                    )),
                    LvalueRef::bind((this).clone()),
                )
            })
        };
    }
    fn __new_block_40_class_std___cpp2rust_future_state_int_(
        mut p: Ptr<std___cpp2rust_future_state_int_>,
        _a1: FalseType,
    ) -> Ptr<std___control_block> {
        let _a1: Value<FalseType> = Rc::new(RefCell::new(_a1));
        const _: () = assert!(true, "!is_void<U>::value");;
        const _: () = assert!((120usize > 0_usize), "sizeof(U) > 0");;
        match ::libcc2rs::catch::<Ptr<std___control_block>>(&["..."], || {
            return ::libcc2rs::Flow::Return ( ({ let __p = Ptr::alloc(<std___pointer_block_std___cpp2rust_future_state_int__  as ZeroInitialization>::zero_init()); std___pointer_block_std___cpp2rust_future_state_int__::constructor_1(__p.clone(), (p ).clone() ) ;
__p } ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
            ::libcc2rs::Flow::Next
        }) {
            Ok(::libcc2rs::Flow::Next) => {}
            Ok(::libcc2rs::Flow::Return(__value)) => {
                return __value;
            }
            Err(__caught) => {
                {
                    let __p = (p).clone();
                    if !__p.is_null() {
                        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
                        let __f = __p.with(|__s| __s.__vptr).get().__delete;
                        __f(__p);
                    }
                };
                ::libcc2rs::rethrow();
            }
            _ => unreachable!(),
        };
        panic!("ub: non-void function does not return a value")
    }
    fn __new_block_40_class_std___cpp2rust_async_state_int__class_std___cpp2rust_async_call_int__class__lambda_at_program_thread_pool_cpp_172_43____(
        mut p : Ptr< std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43___ >,
        _a1: FalseType,
    ) -> Ptr<std___control_block> {
        let _a1: Value<FalseType> = Rc::new(RefCell::new(_a1));
        const _: () = assert!(true, "!is_void<U>::value");;
        const _: () = assert!((152usize > 0_usize), "sizeof(U) > 0");;
        match ::libcc2rs::catch::<Ptr<std___control_block>>(&["..."], || {
            return ::libcc2rs::Flow::Return ( ({ let __p = Ptr::alloc(<std___pointer_block_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____  as ZeroInitialization>::zero_init()); std___pointer_block_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____::constructor_1(__p.clone(), (p ).clone() ) ;
__p } ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
            ::libcc2rs::Flow::Next
        }) {
            Ok(::libcc2rs::Flow::Next) => {}
            Ok(::libcc2rs::Flow::Return(__value)) => {
                return __value;
            }
            Err(__caught) => {
                {
                    let __p = (p).clone();
                    if !__p.is_null() {
                        let __p =
                            (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base));
                        let __f = __p.with(|__s| __s.__vptr).get().__delete;
                        __f(__p);
                    }
                };
                ::libcc2rs::rethrow();
            }
            _ => unreachable!(),
        };
        panic!("ub: non-void function does not return a value")
    }
    fn __new_block_40_class_std___cpp2rust_deferred_state_int__class_std___cpp2rust_async_call_int__class__lambda_at_program_thread_pool_cpp_172_43____(
        mut p : Ptr< std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43___ >,
        _a1: FalseType,
    ) -> Ptr<std___control_block> {
        let _a1: Value<FalseType> = Rc::new(RefCell::new(_a1));
        const _: () = assert!(true, "!is_void<U>::value");;
        const _: () = assert!((152usize > 0_usize), "sizeof(U) > 0");;
        match ::libcc2rs::catch::<Ptr<std___control_block>>(&["..."], || {
            return ::libcc2rs::Flow::Return ( ({ let __p = Ptr::alloc(<std___pointer_block_std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____  as ZeroInitialization>::zero_init()); std___pointer_block_std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____::constructor_1(__p.clone(), (p ).clone() ) ;
__p } ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
            ::libcc2rs::Flow::Next
        }) {
            Ok(::libcc2rs::Flow::Next) => {}
            Ok(::libcc2rs::Flow::Return(__value)) => {
                return __value;
            }
            Err(__caught) => {
                {
                    let __p = (p).clone();
                    if !__p.is_null() {
                        let __p =
                            (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base));
                        let __f = __p.with(|__s| __s.__vptr).get().__delete;
                        __f(__p);
                    }
                };
                ::libcc2rs::rethrow();
            }
            _ => unreachable!(),
        };
        panic!("ub: non-void function does not return a value")
    }
    fn __new_block_40_class_std___cpp2rust_async_state_int__class_std___cpp2rust_async_call_int__class__lambda_at_program_thread_pool_cpp_173_46____(
        mut p : Ptr< std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46___ >,
        _a1: FalseType,
    ) -> Ptr<std___control_block> {
        let _a1: Value<FalseType> = Rc::new(RefCell::new(_a1));
        const _: () = assert!(true, "!is_void<U>::value");;
        const _: () = assert!((152usize > 0_usize), "sizeof(U) > 0");;
        match ::libcc2rs::catch::<Ptr<std___control_block>>(&["..."], || {
            return ::libcc2rs::Flow::Return ( ({ let __p = Ptr::alloc(<std___pointer_block_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____  as ZeroInitialization>::zero_init()); std___pointer_block_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____::constructor_1(__p.clone(), (p ).clone() ) ;
__p } ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
            ::libcc2rs::Flow::Next
        }) {
            Ok(::libcc2rs::Flow::Next) => {}
            Ok(::libcc2rs::Flow::Return(__value)) => {
                return __value;
            }
            Err(__caught) => {
                {
                    let __p = (p).clone();
                    if !__p.is_null() {
                        let __p =
                            (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base));
                        let __f = __p.with(|__s| __s.__vptr).get().__delete;
                        __f(__p);
                    }
                };
                ::libcc2rs::rethrow();
            }
            _ => unreachable!(),
        };
        panic!("ub: non-void function does not return a value")
    }
    fn __new_block_40_class_std___cpp2rust_deferred_state_int__class_std___cpp2rust_async_call_int__class__lambda_at_program_thread_pool_cpp_173_46____(
        mut p : Ptr< std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46___ >,
        _a1: FalseType,
    ) -> Ptr<std___control_block> {
        let _a1: Value<FalseType> = Rc::new(RefCell::new(_a1));
        const _: () = assert!(true, "!is_void<U>::value");;
        const _: () = assert!((152usize > 0_usize), "sizeof(U) > 0");;
        match ::libcc2rs::catch::<Ptr<std___control_block>>(&["..."], || {
            return ::libcc2rs::Flow::Return ( ({ let __p = Ptr::alloc(<std___pointer_block_std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____  as ZeroInitialization>::zero_init()); std___pointer_block_std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____::constructor_1(__p.clone(), (p ).clone() ) ;
__p } ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
            ::libcc2rs::Flow::Next
        }) {
            Ok(::libcc2rs::Flow::Next) => {}
            Ok(::libcc2rs::Flow::Return(__value)) => {
                return __value;
            }
            Err(__caught) => {
                {
                    let __p = (p).clone();
                    if !__p.is_null() {
                        let __p =
                            (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base));
                        let __f = __p.with(|__s| __s.__vptr).get().__delete;
                        __f(__p);
                    }
                };
                ::libcc2rs::rethrow();
            }
            _ => unreachable!(),
        };
        panic!("ub: non-void function does not return a value")
    }
    fn __share_43_class_std___cpp2rust_future_state_int__struct_std_integral_constant__Bool__false_(
        this: LvalueRef<Self>,
        mut _a0: Ptr<std___cpp2rust_future_state_int_>,
        _a1: FalseType,
        mut _a2: i64,
    ) {
        let this = this.as_pointer();
        let _a1: Value<FalseType> = Rc::new(RefCell::new(_a1));
    }
    fn __share_43_class_std___cpp2rust_async_state_int__class_std___cpp2rust_async_call_int__class__lambda_at_program_thread_pool_cpp_172_43_____struct_std_integral_constant__Bool__false_(
        this: LvalueRef<Self>,
        mut _a0 : Ptr< std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43___ >,
        _a1: FalseType,
        mut _a2: i64,
    ) {
        let this = this.as_pointer();
        let _a1: Value<FalseType> = Rc::new(RefCell::new(_a1));
    }
    fn __share_43_class_std___cpp2rust_deferred_state_int__class_std___cpp2rust_async_call_int__class__lambda_at_program_thread_pool_cpp_172_43_____struct_std_integral_constant__Bool__false_(
        this: LvalueRef<Self>,
        mut _a0 : Ptr< std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43___ >,
        _a1: FalseType,
        mut _a2: i64,
    ) {
        let this = this.as_pointer();
        let _a1: Value<FalseType> = Rc::new(RefCell::new(_a1));
    }
    fn __share_43_class_std___cpp2rust_async_state_int__class_std___cpp2rust_async_call_int__class__lambda_at_program_thread_pool_cpp_173_46_____struct_std_integral_constant__Bool__false_(
        this: LvalueRef<Self>,
        mut _a0 : Ptr< std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46___ >,
        _a1: FalseType,
        mut _a2: i64,
    ) {
        let this = this.as_pointer();
        let _a1: Value<FalseType> = Rc::new(RefCell::new(_a1));
    }
    fn __share_43_class_std___cpp2rust_deferred_state_int__class_std___cpp2rust_async_call_int__class__lambda_at_program_thread_pool_cpp_173_46_____struct_std_integral_constant__Bool__false_(
        this: LvalueRef<Self>,
        mut _a0 : Ptr< std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46___ >,
        _a1: FalseType,
        mut _a2: i64,
    ) {
        let this = this.as_pointer();
        let _a1: Value<FalseType> = Rc::new(RefCell::new(_a1));
    }
    fn __share_this_44_class_std___cpp2rust_future_state_int_(
        this: LvalueRef<Self>,
        mut p: Ptr<std___cpp2rust_future_state_int_>,
    ) {
        let this = this.as_pointer();
        ({
            std_shared_ptr_std___cpp2rust_future_state_int__::__share_43_class_std___cpp2rust_future_state_int__struct_std_integral_constant__Bool__false_ ( LvalueRef::bind(this.clone()) , (p ).clone() , FalseType , 0_i64 , )
        });
    }
    fn __share_this_44_class_std___cpp2rust_async_state_int__class_std___cpp2rust_async_call_int__class__lambda_at_program_thread_pool_cpp_172_43____(
        this: LvalueRef<Self>,
        mut p : Ptr< std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43___ >,
    ) {
        let this = this.as_pointer();
        ({
            std_shared_ptr_std___cpp2rust_future_state_int__::__share_43_class_std___cpp2rust_async_state_int__class_std___cpp2rust_async_call_int__class__lambda_at_program_thread_pool_cpp_172_43_____struct_std_integral_constant__Bool__false_ ( LvalueRef::bind(this.clone()) , (p ).clone() , FalseType , 0_i64 , )
        });
    }
    fn __share_this_44_class_std___cpp2rust_deferred_state_int__class_std___cpp2rust_async_call_int__class__lambda_at_program_thread_pool_cpp_172_43____(
        this: LvalueRef<Self>,
        mut p : Ptr< std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43___ >,
    ) {
        let this = this.as_pointer();
        ({
            std_shared_ptr_std___cpp2rust_future_state_int__::__share_43_class_std___cpp2rust_deferred_state_int__class_std___cpp2rust_async_call_int__class__lambda_at_program_thread_pool_cpp_172_43_____struct_std_integral_constant__Bool__false_ ( LvalueRef::bind(this.clone()) , (p ).clone() , FalseType , 0_i64 , )
        });
    }
    fn __share_this_44_class_std___cpp2rust_async_state_int__class_std___cpp2rust_async_call_int__class__lambda_at_program_thread_pool_cpp_173_46____(
        this: LvalueRef<Self>,
        mut p : Ptr< std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46___ >,
    ) {
        let this = this.as_pointer();
        ({
            std_shared_ptr_std___cpp2rust_future_state_int__::__share_43_class_std___cpp2rust_async_state_int__class_std___cpp2rust_async_call_int__class__lambda_at_program_thread_pool_cpp_173_46_____struct_std_integral_constant__Bool__false_ ( LvalueRef::bind(this.clone()) , (p ).clone() , FalseType , 0_i64 , )
        });
    }
    fn __share_this_44_class_std___cpp2rust_deferred_state_int__class_std___cpp2rust_async_call_int__class__lambda_at_program_thread_pool_cpp_173_46____(
        this: LvalueRef<Self>,
        mut p : Ptr< std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46___ >,
    ) {
        let this = this.as_pointer();
        ({
            std_shared_ptr_std___cpp2rust_future_state_int__::__share_43_class_std___cpp2rust_deferred_state_int__class_std___cpp2rust_async_call_int__class__lambda_at_program_thread_pool_cpp_173_46_____struct_std_integral_constant__Bool__false_ ( LvalueRef::bind(this.clone()) , (p ).clone() , FalseType , 0_i64 , )
        });
    }
}
impl Destructible for std_shared_ptr_std___cpp2rust_future_state_int__ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        ({ std___control_block::release(this.with(|__s| __s.block_.clone())) });
    }
}
impl CopyAssignable for std_shared_ptr_std___cpp2rust_future_state_int__ {
    fn copy_assign(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_shared_ptr_std___cpp2rust_future_state_int__>>,
    ) -> LvalueRef<std_shared_ptr_std___cpp2rust_future_state_int__> {
        let this = this.as_pointer();
        let other = other.const_cast();
        {
            temporary!(__tmp_64: Value<std_shared_ptr_std___cpp2rust_future_state_int__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                std_shared_ptr_std___cpp2rust_future_state_int__::swap(
                    LvalueRef::bind(temporary!(
                        __tmp_64,
                        std_shared_ptr_std___cpp2rust_future_state_int__::constructor_10(
                            __tmp_64.as_pointer(),
                            LvalueRef::bind((other).clone())
                        )
                    )),
                    LvalueRef::bind((this).clone()),
                )
            })
        };
        return LvalueRef::bind((this).clone());
    }
}
impl MoveAssignable for std_shared_ptr_std___cpp2rust_future_state_int__ {
    fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<std_shared_ptr_std___cpp2rust_future_state_int__>,
    ) -> LvalueRef<std_shared_ptr_std___cpp2rust_future_state_int__> {
        let this = this.as_pointer();
        let other = other.as_pointer();
        {
            temporary!(__tmp_65: Value<std_shared_ptr_std___cpp2rust_future_state_int__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                std_shared_ptr_std___cpp2rust_future_state_int__::swap(
                    LvalueRef::bind(temporary!(
                        __tmp_65,
                        std_shared_ptr_std___cpp2rust_future_state_int__::constructor_12(
                            __tmp_65.as_pointer(),
                            RvalueRef::bind((other).clone())
                        )
                    )),
                    LvalueRef::bind((this).clone()),
                )
            })
        };
        return LvalueRef::bind((this).clone());
    }
}
impl Default for std_shared_ptr_std___cpp2rust_future_state_int__ {
    fn default() -> Self {
        {
            std_shared_ptr_std___cpp2rust_future_state_int__ {
                pointer_: Ptr::<std___cpp2rust_future_state_int_>::null(),
                block_: Ptr::<std___control_block>::null(),
            }
        }
    }
}
impl std_shared_ptr_std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char____ { pub  fn constructor_3_1(this: Ptr<Self>, mut p: Ptr< std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char___ > , ) { field!(this, pointer_).write((p ).clone() ); field!(this, block_).write(( { std_shared_ptr_std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char____::__new_block_40_class_std___cpp2rust_future_state_class_std_basic_string_char___ ( (p ).clone() , FalseType , ) } ) ); ( { std_shared_ptr_std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char____::__share_this_44_class_std___cpp2rust_future_state_class_std_basic_string_char___ ( LvalueRef::bind(this.clone()) , (p ).clone() , ) } ) ;
} }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(CppRecord)]
#[byte_size(16)]
pub struct std_shared_ptr_std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char____ { #[offset(0)] #[byte_size(8)] pointer_ : Ptr< std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char___ > , #[offset(8)] #[byte_size(8)] block_ : Ptr< std___control_block > , }
impl std_shared_ptr_std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char____ { pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } pub  fn constructor_10(this: Ptr<Self>, other: LvalueRef<Const<std_shared_ptr_std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char____ >>, ) { let other = other.const_cast(); field!(this, pointer_).write(other.with(|__s| __s . pointer_ .clone()) ); field!(this, block_).write(other.with(|__s| __s . block_ .clone()) ); ( { std___control_block::acquire ( this .with(|__s| __s . block_ .clone()) , ) } ) ;
} pub  fn constructor_12(this: Ptr<Self>, other: RvalueRef<std_shared_ptr_std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char____ >, ) { let other = other.as_pointer(); field!(this, pointer_).write(other.with(|__s| __s . pointer_ .clone()) ); field!(this, block_).write(other.with(|__s| __s . block_ .clone()) ); field!(other, pointer_) .write( Ptr::<std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char___>::null() ) ;
field!(other, block_) .write( Ptr::<std___control_block>::null() ) ;
} pub fn swap ( this: LvalueRef<Self> , other: LvalueRef<std_shared_ptr_std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char____ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); swap((field_ptr!(this , pointer_) ).bind_lvalue(), (field_ptr!(other , pointer_) ).bind_lvalue()) ;
swap((field_ptr!(this , block_) ).bind_lvalue(), (field_ptr!(other , block_) ).bind_lvalue()) ;
} pub fn operator_deref ( this: LvalueRef<Const<Self>> , ) -> LvalueRef<std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char___ > { let this = this.const_cast(); return LvalueRef ::bind ( this .with(|__s| __s . pointer_ .clone()) ) ;
} pub fn operator_arrow ( this: LvalueRef<Const<Self>> , ) -> Ptr< std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char___ > { let this = this.const_cast(); return this .with(|__s| __s . pointer_ .clone()) ;
} pub fn to_bool ( this: LvalueRef<Const<Self>> , ) -> bool { let this = this.const_cast(); return ! ( ( this .with(|__s| __s . pointer_ .clone()) ).is_null() ) ;
} fn __new_block_40_class_std___cpp2rust_future_state_class_std_basic_string_char___ ( mut p : Ptr< std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char___ > , _a1 : FalseType , ) -> Ptr< std___control_block > { let _a1 : Value<FalseType >  = Rc::new(RefCell::new(_a1)) ;
const _: () = assert!(true, "!is_void<U>::value"); ;
;
const _: () = assert!(( 120usize > 0_usize ) , "sizeof(U) > 0"); ;
;
match ::libcc2rs::catch::<Ptr< std___control_block > >(&["...", ], ||  { return ::libcc2rs::Flow::Return ( ({ let __p = Ptr::alloc(<std___pointer_block_std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char____  as ZeroInitialization>::zero_init()); std___pointer_block_std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char____::constructor_1(__p.clone(), (p ).clone() ) ;
__p } ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
; ::libcc2rs::Flow::Next }) { Ok(::libcc2rs::Flow::Next) => {} Ok(::libcc2rs::Flow::Return(__value)) => { return __value ;
} Err(__caught) => { { { let __p = (p ).clone(); if !__p.is_null() { let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base)); let __f = __p.with(|__s| __s.__vptr).get().__delete; __f(__p); } } ;
::libcc2rs::rethrow() ;
} } _ => unreachable!(), } ;
panic!("ub: non-void function does not return a value") } fn __share_43_class_std___cpp2rust_future_state_class_std_basic_string_char____struct_std_integral_constant__Bool__false_ ( this: LvalueRef<Self> , mut _a0 : Ptr< std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char___ > , _a1 : FalseType , mut _a2 : i64 , ) { let this = this.as_pointer(); let _a1 : Value<FalseType >  = Rc::new(RefCell::new(_a1)) ;
} fn __share_this_44_class_std___cpp2rust_future_state_class_std_basic_string_char___ ( this: LvalueRef<Self> , mut p : Ptr< std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char___ > , ) { let this = this.as_pointer(); ( { std_shared_ptr_std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char____::__share_43_class_std___cpp2rust_future_state_class_std_basic_string_char____struct_std_integral_constant__Bool__false_ ( LvalueRef::bind(this.clone()) , (p ).clone() , FalseType , 0_i64 , ) } ) ;
} }
impl Destructible for std_shared_ptr_std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char____ { fn destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); ( { std___control_block::release ( this .with(|__s| __s . block_ .clone()) , ) } ) ;
} }
impl CopyAssignable for std_shared_ptr_std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char____ { fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std_shared_ptr_std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char____ >>, ) -> LvalueRef<std_shared_ptr_std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char____ > { let this = this.as_pointer(); let other = other.const_cast(); { temporary!(__tmp_66: Value<std_shared_ptr_std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char____ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( { std_shared_ptr_std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char____::swap ( LvalueRef::bind(temporary!(__tmp_66, std_shared_ptr_std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char____::constructor_10(__tmp_66.as_pointer(), LvalueRef::bind((other ).clone() )) )) , LvalueRef ::bind ( (this ).clone() ) , ) } ) } ;
return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl MoveAssignable for std_shared_ptr_std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char____ { fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std_shared_ptr_std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char____ >, ) -> LvalueRef<std_shared_ptr_std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char____ > { let this = this.as_pointer(); let other = other.as_pointer(); { temporary!(__tmp_67: Value<std_shared_ptr_std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char____ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( { std_shared_ptr_std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char____::swap ( LvalueRef::bind(temporary!(__tmp_67, std_shared_ptr_std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char____::constructor_12(__tmp_67.as_pointer(), RvalueRef::bind((other ).clone() )) )) , LvalueRef ::bind ( (this ).clone() ) , ) } ) } ;
return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl Default for std_shared_ptr_std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char____ { fn default() -> Self { { std_shared_ptr_std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char____ { pointer_ : Ptr::<std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char___>::null() , block_ : Ptr::<std___control_block>::null() , } } } }
impl std_shared_ptr_std_packaged_task_int_____ {
    pub fn constructor_3_1(this: Ptr<Self>, mut p: Ptr<std_packaged_task_int____>) {
        field!(this, pointer_).write((p).clone());
        field!(this, block_).write(( { std_shared_ptr_std_packaged_task_int_____::__new_block_40_class_std_packaged_task_int__void__ ( (p ).clone() , FalseType , ) } ) );
        ({
            std_shared_ptr_std_packaged_task_int_____::__share_this_44_class_std_packaged_task_int__void__ ( LvalueRef::bind(this.clone()) , (p ).clone() , )
        });
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(CppRecord)]
#[byte_size(16)]
pub struct std_shared_ptr_std_packaged_task_int_____ {
    #[offset(0)]
    #[byte_size(8)]
    pointer_: Ptr<std_packaged_task_int____>,
    #[offset(8)]
    #[byte_size(8)]
    block_: Ptr<std___control_block>,
}
impl std_shared_ptr_std_packaged_task_int_____ {
    pub fn constructor_10(
        this: Ptr<Self>,
        other: LvalueRef<Const<std_shared_ptr_std_packaged_task_int_____>>,
    ) {
        let other = other.const_cast();
        field!(this, pointer_).write(other.with(|__s| __s.pointer_.clone()));
        field!(this, block_).write(other.with(|__s| __s.block_.clone()));
        ({ std___control_block::acquire(this.with(|__s| __s.block_.clone())) });
    }
    pub fn constructor_12(
        this: Ptr<Self>,
        other: RvalueRef<std_shared_ptr_std_packaged_task_int_____>,
    ) {
        let other = other.as_pointer();
        field!(this, pointer_).write(other.with(|__s| __s.pointer_.clone()));
        field!(this, block_).write(other.with(|__s| __s.block_.clone()));
        field!(other, pointer_).write(Ptr::<std_packaged_task_int____>::null());
        field!(other, block_).write(Ptr::<std___control_block>::null());
    }
    pub fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<std_packaged_task_int____> {
        let this = this.const_cast();
        return LvalueRef::bind(this.with(|__s| __s.pointer_.clone()));
    }
    pub fn operator_arrow(this: LvalueRef<Const<Self>>) -> Ptr<std_packaged_task_int____> {
        let this = this.const_cast();
        return this.with(|__s| __s.pointer_.clone());
    }
    fn __new_block_40_class_std_packaged_task_int__void__(
        mut p: Ptr<std_packaged_task_int____>,
        _a1: FalseType,
    ) -> Ptr<std___control_block> {
        let _a1: Value<FalseType> = Rc::new(RefCell::new(_a1));
        const _: () = assert!(true, "!is_void<U>::value");;
        const _: () = assert!((24usize > 0_usize), "sizeof(U) > 0");;
        match ::libcc2rs::catch::<Ptr<std___control_block>>(&["..."], || {
            return ::libcc2rs::Flow::Return ( ({ let __p = Ptr::alloc(<std___pointer_block_std_packaged_task_int_____  as ZeroInitialization>::zero_init()); std___pointer_block_std_packaged_task_int_____::constructor_1(__p.clone(), (p ).clone() ) ;
__p } ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
            ::libcc2rs::Flow::Next
        }) {
            Ok(::libcc2rs::Flow::Next) => {}
            Ok(::libcc2rs::Flow::Return(__value)) => {
                return __value;
            }
            Err(__caught) => {
                {
                    let __p = p;
                    if !__p.is_null() {
                        Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
                        __p.delete();
                    }
                };
                ::libcc2rs::rethrow();
            }
            _ => unreachable!(),
        };
        panic!("ub: non-void function does not return a value")
    }
    fn __share_43_class_std_packaged_task_int__void___struct_std_integral_constant__Bool__false_(
        this: LvalueRef<Self>,
        mut _a0: Ptr<std_packaged_task_int____>,
        _a1: FalseType,
        mut _a2: i64,
    ) {
        let this = this.as_pointer();
        let _a1: Value<FalseType> = Rc::new(RefCell::new(_a1));
    }
    fn __share_this_44_class_std_packaged_task_int__void__(
        this: LvalueRef<Self>,
        mut p: Ptr<std_packaged_task_int____>,
    ) {
        let this = this.as_pointer();
        ({
            std_shared_ptr_std_packaged_task_int_____::__share_43_class_std_packaged_task_int__void___struct_std_integral_constant__Bool__false_ ( LvalueRef::bind(this.clone()) , (p ).clone() , FalseType , 0_i64 , )
        });
    }
}
impl Destructible for std_shared_ptr_std_packaged_task_int_____ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        ({ std___control_block::release(this.with(|__s| __s.block_.clone())) });
    }
}
impl std_shared_ptr_std_packaged_task_std_basic_string_char__std_char_traits_char___std_allocator_char_______ { pub  fn constructor_3_1(this: Ptr<Self>, mut p: Ptr< std_packaged_task_std_basic_string_char__std_char_traits_char___std_allocator_char______ > , ) { field!(this, pointer_).write((p ).clone() ); field!(this, block_).write(( { std_shared_ptr_std_packaged_task_std_basic_string_char__std_char_traits_char___std_allocator_char_______::__new_block_40_class_std_packaged_task_class_std_basic_string_char___void__ ( (p ).clone() , FalseType , ) } ) ); ( { std_shared_ptr_std_packaged_task_std_basic_string_char__std_char_traits_char___std_allocator_char_______::__share_this_44_class_std_packaged_task_class_std_basic_string_char___void__ ( LvalueRef::bind(this.clone()) , (p ).clone() , ) } ) ;
} }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(CppRecord)]
#[byte_size(16)]
pub struct std_shared_ptr_std_packaged_task_std_basic_string_char__std_char_traits_char___std_allocator_char_______
{
    #[offset(0)]
    #[byte_size(8)]
    pointer_: Ptr<
        std_packaged_task_std_basic_string_char__std_char_traits_char___std_allocator_char______,
    >,
    #[offset(8)]
    #[byte_size(8)]
    block_: Ptr<std___control_block>,
}
impl std_shared_ptr_std_packaged_task_std_basic_string_char__std_char_traits_char___std_allocator_char_______ { pub  fn constructor_10(this: Ptr<Self>, other: LvalueRef<Const<std_shared_ptr_std_packaged_task_std_basic_string_char__std_char_traits_char___std_allocator_char_______ >>, ) { let other = other.const_cast(); field!(this, pointer_).write(other.with(|__s| __s . pointer_ .clone()) ); field!(this, block_).write(other.with(|__s| __s . block_ .clone()) ); ( { std___control_block::acquire ( this .with(|__s| __s . block_ .clone()) , ) } ) ;
} pub  fn constructor_12(this: Ptr<Self>, other: RvalueRef<std_shared_ptr_std_packaged_task_std_basic_string_char__std_char_traits_char___std_allocator_char_______ >, ) { let other = other.as_pointer(); field!(this, pointer_).write(other.with(|__s| __s . pointer_ .clone()) ); field!(this, block_).write(other.with(|__s| __s . block_ .clone()) ); field!(other, pointer_) .write( Ptr::<std_packaged_task_std_basic_string_char__std_char_traits_char___std_allocator_char______>::null() ) ;
field!(other, block_) .write( Ptr::<std___control_block>::null() ) ;
} pub fn operator_deref ( this: LvalueRef<Const<Self>> , ) -> LvalueRef<std_packaged_task_std_basic_string_char__std_char_traits_char___std_allocator_char______ > { let this = this.const_cast(); return LvalueRef ::bind ( this .with(|__s| __s . pointer_ .clone()) ) ;
} pub fn operator_arrow ( this: LvalueRef<Const<Self>> , ) -> Ptr< std_packaged_task_std_basic_string_char__std_char_traits_char___std_allocator_char______ > { let this = this.const_cast(); return this .with(|__s| __s . pointer_ .clone()) ;
} fn __new_block_40_class_std_packaged_task_class_std_basic_string_char___void__ ( mut p : Ptr< std_packaged_task_std_basic_string_char__std_char_traits_char___std_allocator_char______ > , _a1 : FalseType , ) -> Ptr< std___control_block > { let _a1 : Value<FalseType >  = Rc::new(RefCell::new(_a1)) ;
const _: () = assert!(true, "!is_void<U>::value"); ;
;
const _: () = assert!(( 24usize > 0_usize ) , "sizeof(U) > 0"); ;
;
match ::libcc2rs::catch::<Ptr< std___control_block > >(&["...", ], ||  { return ::libcc2rs::Flow::Return ( ({ let __p = Ptr::alloc(<std___pointer_block_std_packaged_task_std_basic_string_char__std_char_traits_char___std_allocator_char_______  as ZeroInitialization>::zero_init()); std___pointer_block_std_packaged_task_std_basic_string_char__std_char_traits_char___std_allocator_char_______::constructor_1(__p.clone(), (p ).clone() ) ;
__p } ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
; ::libcc2rs::Flow::Next }) { Ok(::libcc2rs::Flow::Next) => {} Ok(::libcc2rs::Flow::Return(__value)) => { return __value ;
} Err(__caught) => { { { let __p = p ;
if !__p.is_null() { Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone())); __p.delete(); } } ;
::libcc2rs::rethrow() ;
} } _ => unreachable!(), } ;
panic!("ub: non-void function does not return a value") } fn __share_43_class_std_packaged_task_class_std_basic_string_char___void___struct_std_integral_constant__Bool__false_ ( this: LvalueRef<Self> , mut _a0 : Ptr< std_packaged_task_std_basic_string_char__std_char_traits_char___std_allocator_char______ > , _a1 : FalseType , mut _a2 : i64 , ) { let this = this.as_pointer(); let _a1 : Value<FalseType >  = Rc::new(RefCell::new(_a1)) ;
} fn __share_this_44_class_std_packaged_task_class_std_basic_string_char___void__ ( this: LvalueRef<Self> , mut p : Ptr< std_packaged_task_std_basic_string_char__std_char_traits_char___std_allocator_char______ > , ) { let this = this.as_pointer(); ( { std_shared_ptr_std_packaged_task_std_basic_string_char__std_char_traits_char___std_allocator_char_______::__share_43_class_std_packaged_task_class_std_basic_string_char___void___struct_std_integral_constant__Bool__false_ ( LvalueRef::bind(this.clone()) , (p ).clone() , FalseType , 0_i64 , ) } ) ;
} }
impl Destructible for std_shared_ptr_std_packaged_task_std_basic_string_char__std_char_traits_char___std_allocator_char_______ { fn destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); ( { std___control_block::release ( this .with(|__s| __s . block_ .clone()) , ) } ) ;
} }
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
            if __type == ::std::any::TypeId::of::<std___control_block>() {
                return Some(Box::new(__p.clone()));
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
impl Polymorphic for std___control_block {
    fn dynamic_cast<__D: 'static>(__p: Ptr<std___control_block>) -> Ptr<__D> {
        if __p.is_null() {
            return Ptr::null();
        }
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__cast;
        __f(__p.clone(), ::std::any::TypeId::of::<__D>())
            .map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap())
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
            field!(block, uses).write((block.with(|__s| __s.uses) + 1_i64));
        }
    }
    pub fn release(mut block: Ptr<std___control_block>) {
        if !((block).is_null()) {
            field!(block, uses).write((block.with(|__s| __s.uses) - 1_i64));
            if (block.with(|__s| __s.uses) == 0_i64) {
                ({ std___control_block::dispose_virtual(LvalueRef::bind((block).clone())) });
                ({ std___control_block::release_weak((block).clone()) });
            }
        }
    }
    pub fn acquire_weak(mut block: Ptr<std___control_block>) {
        if !((block).is_null()) {
            field!(block, weak_uses).write((block.with(|__s| __s.weak_uses) + 1_i64));
        }
    }
    pub fn release_weak(mut block: Ptr<std___control_block>) {
        if !((block).is_null()) {
            field!(block, weak_uses).write((block.with(|__s| __s.weak_uses) - 1_i64));
            if (block.with(|__s| __s.weak_uses) == 0_i64) {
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
        field!(this, uses).write(_a0.with(|__s| __s.uses));
        field!(this, weak_uses).write(_a0.with(|__s| __s.weak_uses));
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
pub struct std___pointer_block_std___cpp2rust_future_state_int__ {
    #[offset(0)]
    #[byte_size(24)]
    pub __base: std___control_block,
    #[offset(24)]
    #[byte_size(8)]
    pointer_: Ptr<std___cpp2rust_future_state_int_>,
}
impl std___pointer_block_std___cpp2rust_future_state_int__ {
    const __VTABLE_0: std___control_block_VTable = std___control_block_VTable {
        __type: TypeInfo::of::<std___pointer_block_std___cpp2rust_future_state_int__>(
            c"St15__pointer_blockISt23__cpp2rust_future_stateIiEE",
        ),
        __cast: |__this, __type| {
            let __p = (__this)
                .derived_ptr::<std___pointer_block_std___cpp2rust_future_state_int__>(
                    offset_of_field!(
                        std___pointer_block_std___cpp2rust_future_state_int__,
                        __base
                    ),
                );
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type
                == ::std::any::TypeId::of::<std___pointer_block_std___cpp2rust_future_state_int__>()
            {
                return Some(Box::new(__p.clone()));
            }
            if __type == ::std::any::TypeId::of::<std___control_block>() {
                return Some(Box::new(
                    (__p).map_non_null(|__p| field_ptr!(__p, __base)).clone(),
                ));
            }
            None
        },
        __delete: |__this| {
            let __p = (__this)
                .derived_ptr::<std___pointer_block_std___cpp2rust_future_state_int__>(
                    offset_of_field!(
                        std___pointer_block_std___cpp2rust_future_state_int__,
                        __base
                    ),
                );
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = (__this)
                .derived_ptr::<std___pointer_block_std___cpp2rust_future_state_int__>(
                    offset_of_field!(
                        std___pointer_block_std___cpp2rust_future_state_int__,
                        __base
                    ),
                );
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        dispose: |__this| {
            std___pointer_block_std___cpp2rust_future_state_int__::dispose(LvalueRef::bind(
                (__this.as_pointer())
                    .derived_ptr::<std___pointer_block_std___cpp2rust_future_state_int__>(
                        offset_of_field!(
                            std___pointer_block_std___cpp2rust_future_state_int__,
                            __base
                        ),
                    ),
            ))
        },
        deleter: |__this, __a0| {
            std___control_block::deleter(LvalueRef::bind(__this.as_pointer()), __a0)
        },
    };
    pub fn dispose_virtual(this: LvalueRef<std___pointer_block_std___cpp2rust_future_state_int__>) {
        std___control_block::dispose_virtual(LvalueRef::bind(
            (this.as_pointer()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
}
impl Upcast<std___control_block> for std___pointer_block_std___cpp2rust_future_state_int__ {
    fn upcast(
        __p: Ptr<std___pointer_block_std___cpp2rust_future_state_int__>,
    ) -> Ptr<std___control_block> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std___pointer_block_std___cpp2rust_future_state_int__> for std___control_block {
    fn downcast(
        __p: Ptr<std___control_block>,
    ) -> Ptr<std___pointer_block_std___cpp2rust_future_state_int__> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std___pointer_block_std___cpp2rust_future_state_int__>(
                offset_of_field!(
                    std___pointer_block_std___cpp2rust_future_state_int__,
                    __base
                ),
            )
        })
    }
}
impl Polymorphic for std___pointer_block_std___cpp2rust_future_state_int__ {
    fn dynamic_cast<__D: 'static>(
        __p: Ptr<std___pointer_block_std___cpp2rust_future_state_int__>,
    ) -> Ptr<__D> {
        if __p.is_null() {
            return Ptr::null();
        }
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__cast;
        __f(__p.clone(), ::std::any::TypeId::of::<__D>())
            .map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap())
    }
}
impl std___pointer_block_std___cpp2rust_future_state_int__ {
    fn delete_virtual(__p: Ptr<std___pointer_block_std___cpp2rust_future_state_int__>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std___pointer_block_std___cpp2rust_future_state_int__ {
    fn destroy_virtual(this: LvalueRef<std___pointer_block_std___cpp2rust_future_state_int__>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std___pointer_block_std___cpp2rust_future_state_int__ {
    pub fn constructor_1(this: Ptr<Self>, mut p: Ptr<std___cpp2rust_future_state_int_>) {
        std___control_block::constructor_1(field_ptr!(this, __base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(this, __base), __vptr).write(VPtr::new(
            &std___pointer_block_std___cpp2rust_future_state_int__::__VTABLE_0,
        ));
        field!(this, pointer_).write((p).clone());
    }
    pub fn dispose(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            let __p = this.with(|__s| __s.pointer_.clone());
            if !__p.is_null() {
                let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
                let __f = __p.with(|__s| __s.__vptr).get().__delete;
                __f(__p);
            }
        };
    }
    pub fn constructor_3(
        this: Ptr<Self>,
        _a0: LvalueRef<Const<std___pointer_block_std___cpp2rust_future_state_int__>>,
    ) {
        let _a0 = _a0.const_cast();
        std___control_block::constructor_3(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(this, __base), __vptr).write(VPtr::new(
            &std___pointer_block_std___cpp2rust_future_state_int__::__VTABLE_0,
        ));
        field!(this, pointer_).write(_a0.with(|__s| __s.pointer_.clone()));
    }
    pub fn constructor_4(
        this: Ptr<Self>,
        _a0: RvalueRef<std___pointer_block_std___cpp2rust_future_state_int__>,
    ) {
        let _a0 = _a0.as_pointer();
        std___control_block::constructor_3(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(this, __base), __vptr).write(VPtr::new(
            &std___pointer_block_std___cpp2rust_future_state_int__::__VTABLE_0,
        ));
        field!(this, pointer_).write({ (*_a0.upgrade().deref()).pointer_.clone() });
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
#[byte_size(32)]
pub struct std___pointer_block_std_packaged_task_int_____ {
    #[offset(0)]
    #[byte_size(24)]
    pub __base: std___control_block,
    #[offset(24)]
    #[byte_size(8)]
    pointer_: Ptr<std_packaged_task_int____>,
}
impl std___pointer_block_std_packaged_task_int_____ {
    const __VTABLE_0: std___control_block_VTable = std___control_block_VTable {
        __type: TypeInfo::of::<std___pointer_block_std_packaged_task_int_____>(
            c"St15__pointer_blockISt13packaged_taskIFivEEE",
        ),
        __cast: |__this, __type| {
            let __p = (__this).derived_ptr::<std___pointer_block_std_packaged_task_int_____>(
                offset_of_field!(std___pointer_block_std_packaged_task_int_____, __base),
            );
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<std___pointer_block_std_packaged_task_int_____>()
            {
                return Some(Box::new(__p.clone()));
            }
            if __type == ::std::any::TypeId::of::<std___control_block>() {
                return Some(Box::new(
                    (__p).map_non_null(|__p| field_ptr!(__p, __base)).clone(),
                ));
            }
            None
        },
        __delete: |__this| {
            let __p = (__this).derived_ptr::<std___pointer_block_std_packaged_task_int_____>(
                offset_of_field!(std___pointer_block_std_packaged_task_int_____, __base),
            );
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = (__this).derived_ptr::<std___pointer_block_std_packaged_task_int_____>(
                offset_of_field!(std___pointer_block_std_packaged_task_int_____, __base),
            );
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        dispose: |__this| {
            std___pointer_block_std_packaged_task_int_____::dispose(LvalueRef::bind(
                (__this.as_pointer())
                    .derived_ptr::<std___pointer_block_std_packaged_task_int_____>(
                        offset_of_field!(std___pointer_block_std_packaged_task_int_____, __base),
                    ),
            ))
        },
        deleter: |__this, __a0| {
            std___control_block::deleter(LvalueRef::bind(__this.as_pointer()), __a0)
        },
    };
    pub fn dispose_virtual(this: LvalueRef<std___pointer_block_std_packaged_task_int_____>) {
        std___control_block::dispose_virtual(LvalueRef::bind(
            (this.as_pointer()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
}
impl Upcast<std___control_block> for std___pointer_block_std_packaged_task_int_____ {
    fn upcast(
        __p: Ptr<std___pointer_block_std_packaged_task_int_____>,
    ) -> Ptr<std___control_block> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std___pointer_block_std_packaged_task_int_____> for std___control_block {
    fn downcast(
        __p: Ptr<std___control_block>,
    ) -> Ptr<std___pointer_block_std_packaged_task_int_____> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std___pointer_block_std_packaged_task_int_____>(offset_of_field!(
                std___pointer_block_std_packaged_task_int_____,
                __base
            ))
        })
    }
}
impl Polymorphic for std___pointer_block_std_packaged_task_int_____ {
    fn dynamic_cast<__D: 'static>(
        __p: Ptr<std___pointer_block_std_packaged_task_int_____>,
    ) -> Ptr<__D> {
        if __p.is_null() {
            return Ptr::null();
        }
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__cast;
        __f(__p.clone(), ::std::any::TypeId::of::<__D>())
            .map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap())
    }
}
impl std___pointer_block_std_packaged_task_int_____ {
    fn delete_virtual(__p: Ptr<std___pointer_block_std_packaged_task_int_____>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std___pointer_block_std_packaged_task_int_____ {
    fn destroy_virtual(this: LvalueRef<std___pointer_block_std_packaged_task_int_____>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std___pointer_block_std_packaged_task_int_____ {
    pub fn constructor_1(this: Ptr<Self>, mut p: Ptr<std_packaged_task_int____>) {
        std___control_block::constructor_1(field_ptr!(this, __base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(this, __base), __vptr).write(VPtr::new(
            &std___pointer_block_std_packaged_task_int_____::__VTABLE_0,
        ));
        field!(this, pointer_).write((p).clone());
    }
    pub fn dispose(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            let __p = this.with(|__s| __s.pointer_.clone());
            if !__p.is_null() {
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
                __p.delete();
            }
        };
    }
    pub fn constructor_3(
        this: Ptr<Self>,
        _a0: LvalueRef<Const<std___pointer_block_std_packaged_task_int_____>>,
    ) {
        let _a0 = _a0.const_cast();
        std___control_block::constructor_3(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(this, __base), __vptr).write(VPtr::new(
            &std___pointer_block_std_packaged_task_int_____::__VTABLE_0,
        ));
        field!(this, pointer_).write(_a0.with(|__s| __s.pointer_.clone()));
    }
    pub fn constructor_4(
        this: Ptr<Self>,
        _a0: RvalueRef<std___pointer_block_std_packaged_task_int_____>,
    ) {
        let _a0 = _a0.as_pointer();
        std___control_block::constructor_3(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(this, __base), __vptr).write(VPtr::new(
            &std___pointer_block_std_packaged_task_int_____::__VTABLE_0,
        ));
        field!(this, pointer_).write({ (*_a0.upgrade().deref()).pointer_.clone() });
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
#[byte_size(32)]
pub struct std___pointer_block_std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char____ { #[offset(0)] #[byte_size(24)] pub __base : std___control_block , #[offset(24)] #[byte_size(8)] pointer_ : Ptr< std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char___ > , }
impl std___pointer_block_std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char____ { const __VTABLE_0: std___control_block_VTable = std___control_block_VTable {__type: TypeInfo::of::<std___pointer_block_std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char____>(c"St15__pointer_blockISt23__cpp2rust_future_stateINSt7__cxx1112basic_stringIcSt11char_traitsIcESaIcEEEEE"),__cast: |__this, __type|  { let __p = (__this).derived_ptr::<std___pointer_block_std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char____>(offset_of_field!(std___pointer_block_std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char____, __base)); if __type == ::std::any::TypeId::of::<()>() { return Some(Box::new(__p.to_any().clone())); }if __type == ::std::any::TypeId::of::<std___pointer_block_std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char____>() { return Some(Box::new(__p.clone())); }if __type == ::std::any::TypeId::of::<std___control_block>() { return Some(Box::new((__p).map_non_null(|__p| field_ptr!(__p, __base)).clone())); } None },__delete: |__this|  { let __p = (__this).derived_ptr::<std___pointer_block_std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char____>(offset_of_field!(std___pointer_block_std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char____, __base)); Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));__p.delete(); },__destroy: |__this|  { let __p = (__this).derived_ptr::<std___pointer_block_std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char____>(offset_of_field!(std___pointer_block_std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char____, __base)); Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) },dispose: |__this, |  { std___pointer_block_std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char____::dispose(LvalueRef::bind((__this.as_pointer()).derived_ptr::<std___pointer_block_std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char____>(offset_of_field!(std___pointer_block_std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char____, __base))), ) },deleter: |__this, __a0,|  { std___control_block::deleter(LvalueRef::bind(__this.as_pointer()), __a0,) },}; pub  fn dispose_virtual(this: LvalueRef<std___pointer_block_std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char____>, ) { std___control_block::dispose_virtual(LvalueRef::bind((this.as_pointer()).map_non_null(|__p| field_ptr!(__p, __base))), ) } }
impl Upcast<std___control_block> for std___pointer_block_std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char____ {  fn upcast(__p: Ptr< std___pointer_block_std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char____ > ) -> Ptr< std___control_block >  { (__p).map_non_null(|__p| field_ptr!(__p, __base)) } }
impl Downcast<std___pointer_block_std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char____> for std___control_block {  fn downcast(__p: Ptr< std___control_block > ) -> Ptr< std___pointer_block_std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char____ >  { (__p).map_non_null(|__p| __p.derived_ptr::<std___pointer_block_std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char____>(offset_of_field!(std___pointer_block_std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char____, __base))) } }
impl Polymorphic for std___pointer_block_std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char____ {  fn dynamic_cast<__D: 'static>(__p: Ptr< std___pointer_block_std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char____ > ) -> Ptr<__D> { if __p.is_null() { return Ptr::null(); } let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base)); let __f = __p.with(|__s| __s.__vptr).get().__cast; __f(__p.clone(), ::std::any::TypeId::of::<__D>()).map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap()) } }
impl std___pointer_block_std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char____ {  fn delete_virtual(__p: Ptr< std___pointer_block_std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char____ > ) { let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base)); let __f = __p.with(|__s| __s.__vptr).get().__delete; __f(__p); } }
impl std___pointer_block_std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char____ {  fn destroy_virtual(this: LvalueRef<std___pointer_block_std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char____>) { let __p = this.as_pointer(); let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base)); let __f = __p.with(|__s| __s.__vptr).get().__destroy; __f(__p); } }
impl std___pointer_block_std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char____ { pub  fn constructor_1(this: Ptr<Self>, mut p: Ptr< std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char___ > , ) { std___control_block::constructor_1(field_ptr!(this, __base)) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
 } }); field!(field!(this, __base), __vptr).write(VPtr::new(&std___pointer_block_std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char____::__VTABLE_0)); field!(this, pointer_).write((p ).clone() ); } pub fn dispose ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); { let __p = this .with(|__s| __s . pointer_ .clone()) ; if !__p.is_null() { let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base)); let __f = __p.with(|__s| __s.__vptr).get().__delete; __f(__p); } } ;
} pub  fn constructor_3(this: Ptr<Self>, _a0: LvalueRef<Const<std___pointer_block_std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char____ >>, ) { let _a0 = _a0.const_cast(); std___control_block::constructor_3(field_ptr!(this, __base), LvalueRef::bind(field_ptr!(_a0 , __base) )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
 } }); field!(field!(this, __base), __vptr).write(VPtr::new(&std___pointer_block_std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char____::__VTABLE_0)); field!(this, pointer_).write(_a0.with(|__s| __s . pointer_ .clone()) ); } pub  fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<std___pointer_block_std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char____ >, ) { let _a0 = _a0.as_pointer(); std___control_block::constructor_3(field_ptr!(this, __base), LvalueRef::bind(field_ptr!(_a0 , __base) )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
 } }); field!(field!(this, __base), __vptr).write(VPtr::new(&std___pointer_block_std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char____::__VTABLE_0)); field!(this, pointer_).write({ (*_a0.upgrade().deref()) . pointer_ .clone() } ); } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
#[byte_size(32)]
pub struct std___pointer_block_std_packaged_task_std_basic_string_char__std_char_traits_char___std_allocator_char_______
{
    #[offset(0)]
    #[byte_size(24)]
    pub __base: std___control_block,
    #[offset(24)]
    #[byte_size(8)]
    pointer_: Ptr<
        std_packaged_task_std_basic_string_char__std_char_traits_char___std_allocator_char______,
    >,
}
impl std___pointer_block_std_packaged_task_std_basic_string_char__std_char_traits_char___std_allocator_char_______ { const __VTABLE_0: std___control_block_VTable = std___control_block_VTable {__type: TypeInfo::of::<std___pointer_block_std_packaged_task_std_basic_string_char__std_char_traits_char___std_allocator_char_______>(c"St15__pointer_blockISt13packaged_taskIFNSt7__cxx1112basic_stringIcSt11char_traitsIcESaIcEEEvEEE"),__cast: |__this, __type|  { let __p = (__this).derived_ptr::<std___pointer_block_std_packaged_task_std_basic_string_char__std_char_traits_char___std_allocator_char_______>(offset_of_field!(std___pointer_block_std_packaged_task_std_basic_string_char__std_char_traits_char___std_allocator_char_______, __base)); if __type == ::std::any::TypeId::of::<()>() { return Some(Box::new(__p.to_any().clone())); }if __type == ::std::any::TypeId::of::<std___pointer_block_std_packaged_task_std_basic_string_char__std_char_traits_char___std_allocator_char_______>() { return Some(Box::new(__p.clone())); }if __type == ::std::any::TypeId::of::<std___control_block>() { return Some(Box::new((__p).map_non_null(|__p| field_ptr!(__p, __base)).clone())); } None },__delete: |__this|  { let __p = (__this).derived_ptr::<std___pointer_block_std_packaged_task_std_basic_string_char__std_char_traits_char___std_allocator_char_______>(offset_of_field!(std___pointer_block_std_packaged_task_std_basic_string_char__std_char_traits_char___std_allocator_char_______, __base)); Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));__p.delete(); },__destroy: |__this|  { let __p = (__this).derived_ptr::<std___pointer_block_std_packaged_task_std_basic_string_char__std_char_traits_char___std_allocator_char_______>(offset_of_field!(std___pointer_block_std_packaged_task_std_basic_string_char__std_char_traits_char___std_allocator_char_______, __base)); Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) },dispose: |__this, |  { std___pointer_block_std_packaged_task_std_basic_string_char__std_char_traits_char___std_allocator_char_______::dispose(LvalueRef::bind((__this.as_pointer()).derived_ptr::<std___pointer_block_std_packaged_task_std_basic_string_char__std_char_traits_char___std_allocator_char_______>(offset_of_field!(std___pointer_block_std_packaged_task_std_basic_string_char__std_char_traits_char___std_allocator_char_______, __base))), ) },deleter: |__this, __a0,|  { std___control_block::deleter(LvalueRef::bind(__this.as_pointer()), __a0,) },}; pub  fn dispose_virtual(this: LvalueRef<std___pointer_block_std_packaged_task_std_basic_string_char__std_char_traits_char___std_allocator_char_______>, ) { std___control_block::dispose_virtual(LvalueRef::bind((this.as_pointer()).map_non_null(|__p| field_ptr!(__p, __base))), ) } }
impl Upcast<std___control_block> for std___pointer_block_std_packaged_task_std_basic_string_char__std_char_traits_char___std_allocator_char_______ {  fn upcast(__p: Ptr< std___pointer_block_std_packaged_task_std_basic_string_char__std_char_traits_char___std_allocator_char_______ > ) -> Ptr< std___control_block >  { (__p).map_non_null(|__p| field_ptr!(__p, __base)) } }
impl Downcast<std___pointer_block_std_packaged_task_std_basic_string_char__std_char_traits_char___std_allocator_char_______> for std___control_block {  fn downcast(__p: Ptr< std___control_block > ) -> Ptr< std___pointer_block_std_packaged_task_std_basic_string_char__std_char_traits_char___std_allocator_char_______ >  { (__p).map_non_null(|__p| __p.derived_ptr::<std___pointer_block_std_packaged_task_std_basic_string_char__std_char_traits_char___std_allocator_char_______>(offset_of_field!(std___pointer_block_std_packaged_task_std_basic_string_char__std_char_traits_char___std_allocator_char_______, __base))) } }
impl Polymorphic for std___pointer_block_std_packaged_task_std_basic_string_char__std_char_traits_char___std_allocator_char_______ {  fn dynamic_cast<__D: 'static>(__p: Ptr< std___pointer_block_std_packaged_task_std_basic_string_char__std_char_traits_char___std_allocator_char_______ > ) -> Ptr<__D> { if __p.is_null() { return Ptr::null(); } let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base)); let __f = __p.with(|__s| __s.__vptr).get().__cast; __f(__p.clone(), ::std::any::TypeId::of::<__D>()).map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap()) } }
impl std___pointer_block_std_packaged_task_std_basic_string_char__std_char_traits_char___std_allocator_char_______ {  fn delete_virtual(__p: Ptr< std___pointer_block_std_packaged_task_std_basic_string_char__std_char_traits_char___std_allocator_char_______ > ) { let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base)); let __f = __p.with(|__s| __s.__vptr).get().__delete; __f(__p); } }
impl std___pointer_block_std_packaged_task_std_basic_string_char__std_char_traits_char___std_allocator_char_______ {  fn destroy_virtual(this: LvalueRef<std___pointer_block_std_packaged_task_std_basic_string_char__std_char_traits_char___std_allocator_char_______>) { let __p = this.as_pointer(); let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base)); let __f = __p.with(|__s| __s.__vptr).get().__destroy; __f(__p); } }
impl std___pointer_block_std_packaged_task_std_basic_string_char__std_char_traits_char___std_allocator_char_______ { pub  fn constructor_1(this: Ptr<Self>, mut p: Ptr< std_packaged_task_std_basic_string_char__std_char_traits_char___std_allocator_char______ > , ) { std___control_block::constructor_1(field_ptr!(this, __base)) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
 } }); field!(field!(this, __base), __vptr).write(VPtr::new(&std___pointer_block_std_packaged_task_std_basic_string_char__std_char_traits_char___std_allocator_char_______::__VTABLE_0)); field!(this, pointer_).write((p ).clone() ); } pub fn dispose ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); { let __p = this .with(|__s| __s . pointer_ .clone()) ;
if !__p.is_null() { Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone())); __p.delete(); } } ;
} pub  fn constructor_3(this: Ptr<Self>, _a0: LvalueRef<Const<std___pointer_block_std_packaged_task_std_basic_string_char__std_char_traits_char___std_allocator_char_______ >>, ) { let _a0 = _a0.const_cast(); std___control_block::constructor_3(field_ptr!(this, __base), LvalueRef::bind(field_ptr!(_a0 , __base) )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
 } }); field!(field!(this, __base), __vptr).write(VPtr::new(&std___pointer_block_std_packaged_task_std_basic_string_char__std_char_traits_char___std_allocator_char_______::__VTABLE_0)); field!(this, pointer_).write(_a0.with(|__s| __s . pointer_ .clone()) ); } pub  fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<std___pointer_block_std_packaged_task_std_basic_string_char__std_char_traits_char___std_allocator_char_______ >, ) { let _a0 = _a0.as_pointer(); std___control_block::constructor_3(field_ptr!(this, __base), LvalueRef::bind(field_ptr!(_a0 , __base) )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
 } }); field!(field!(this, __base), __vptr).write(VPtr::new(&std___pointer_block_std_packaged_task_std_basic_string_char__std_char_traits_char___std_allocator_char_______::__VTABLE_0)); field!(this, pointer_).write({ (*_a0.upgrade().deref()) . pointer_ .clone() } ); } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
#[byte_size(32)]
pub struct std___pointer_block_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____ { #[offset(0)] #[byte_size(24)] pub __base : std___control_block , #[offset(24)] #[byte_size(8)] pointer_ : Ptr< std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43___ > , }
impl std___pointer_block_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____ { const __VTABLE_0: std___control_block_VTable = std___control_block_VTable {__type: TypeInfo::of::<std___pointer_block_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____>(c"St15__pointer_blockISt22__cpp2rust_async_stateIiSt21__cpp2rust_async_callIiZ4mainE3$_0JEEEE"),__cast: |__this, __type|  { let __p = (__this).derived_ptr::<std___pointer_block_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____>(offset_of_field!(std___pointer_block_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____, __base)); if __type == ::std::any::TypeId::of::<()>() { return Some(Box::new(__p.to_any().clone())); }if __type == ::std::any::TypeId::of::<std___pointer_block_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____>() { return Some(Box::new(__p.clone())); }if __type == ::std::any::TypeId::of::<std___control_block>() { return Some(Box::new((__p).map_non_null(|__p| field_ptr!(__p, __base)).clone())); } None },__delete: |__this|  { let __p = (__this).derived_ptr::<std___pointer_block_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____>(offset_of_field!(std___pointer_block_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____, __base)); Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));__p.delete(); },__destroy: |__this|  { let __p = (__this).derived_ptr::<std___pointer_block_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____>(offset_of_field!(std___pointer_block_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____, __base)); Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) },dispose: |__this, |  { std___pointer_block_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____::dispose(LvalueRef::bind((__this.as_pointer()).derived_ptr::<std___pointer_block_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____>(offset_of_field!(std___pointer_block_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____, __base))), ) },deleter: |__this, __a0,|  { std___control_block::deleter(LvalueRef::bind(__this.as_pointer()), __a0,) },}; pub  fn dispose_virtual(this: LvalueRef<std___pointer_block_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____>, ) { std___control_block::dispose_virtual(LvalueRef::bind((this.as_pointer()).map_non_null(|__p| field_ptr!(__p, __base))), ) } }
impl Upcast<std___control_block> for std___pointer_block_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____ {  fn upcast(__p: Ptr< std___pointer_block_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____ > ) -> Ptr< std___control_block >  { (__p).map_non_null(|__p| field_ptr!(__p, __base)) } }
impl Downcast<std___pointer_block_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____> for std___control_block {  fn downcast(__p: Ptr< std___control_block > ) -> Ptr< std___pointer_block_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____ >  { (__p).map_non_null(|__p| __p.derived_ptr::<std___pointer_block_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____>(offset_of_field!(std___pointer_block_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____, __base))) } }
impl Polymorphic for std___pointer_block_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____ {  fn dynamic_cast<__D: 'static>(__p: Ptr< std___pointer_block_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____ > ) -> Ptr<__D> { if __p.is_null() { return Ptr::null(); } let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base)); let __f = __p.with(|__s| __s.__vptr).get().__cast; __f(__p.clone(), ::std::any::TypeId::of::<__D>()).map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap()) } }
impl std___pointer_block_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____ {  fn delete_virtual(__p: Ptr< std___pointer_block_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____ > ) { let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base)); let __f = __p.with(|__s| __s.__vptr).get().__delete; __f(__p); } }
impl std___pointer_block_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____ {  fn destroy_virtual(this: LvalueRef<std___pointer_block_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____>) { let __p = this.as_pointer(); let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base)); let __f = __p.with(|__s| __s.__vptr).get().__destroy; __f(__p); } }
impl std___pointer_block_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____ { pub  fn constructor_1(this: Ptr<Self>, mut p: Ptr< std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43___ > , ) { std___control_block::constructor_1(field_ptr!(this, __base)) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
 } }); field!(field!(this, __base), __vptr).write(VPtr::new(&std___pointer_block_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____::__VTABLE_0)); field!(this, pointer_).write((p ).clone() ); } pub fn dispose ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); { let __p = this .with(|__s| __s . pointer_ .clone()) ; if !__p.is_null() { let __p = (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base)); let __f = __p.with(|__s| __s.__vptr).get().__delete; __f(__p); } } ;
} pub  fn constructor_3(this: Ptr<Self>, _a0: LvalueRef<Const<std___pointer_block_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____ >>, ) { let _a0 = _a0.const_cast(); std___control_block::constructor_3(field_ptr!(this, __base), LvalueRef::bind(field_ptr!(_a0 , __base) )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
 } }); field!(field!(this, __base), __vptr).write(VPtr::new(&std___pointer_block_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____::__VTABLE_0)); field!(this, pointer_).write(_a0.with(|__s| __s . pointer_ .clone()) ); } pub  fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<std___pointer_block_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____ >, ) { let _a0 = _a0.as_pointer(); std___control_block::constructor_3(field_ptr!(this, __base), LvalueRef::bind(field_ptr!(_a0 , __base) )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
 } }); field!(field!(this, __base), __vptr).write(VPtr::new(&std___pointer_block_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____::__VTABLE_0)); field!(this, pointer_).write({ (*_a0.upgrade().deref()) . pointer_ .clone() } ); } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
#[byte_size(32)]
pub struct std___pointer_block_std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____ { #[offset(0)] #[byte_size(24)] pub __base : std___control_block , #[offset(24)] #[byte_size(8)] pointer_ : Ptr< std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43___ > , }
impl std___pointer_block_std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____ { const __VTABLE_0: std___control_block_VTable = std___control_block_VTable {__type: TypeInfo::of::<std___pointer_block_std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____>(c"St15__pointer_blockISt25__cpp2rust_deferred_stateIiSt21__cpp2rust_async_callIiZ4mainE3$_0JEEEE"),__cast: |__this, __type|  { let __p = (__this).derived_ptr::<std___pointer_block_std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____>(offset_of_field!(std___pointer_block_std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____, __base)); if __type == ::std::any::TypeId::of::<()>() { return Some(Box::new(__p.to_any().clone())); }if __type == ::std::any::TypeId::of::<std___pointer_block_std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____>() { return Some(Box::new(__p.clone())); }if __type == ::std::any::TypeId::of::<std___control_block>() { return Some(Box::new((__p).map_non_null(|__p| field_ptr!(__p, __base)).clone())); } None },__delete: |__this|  { let __p = (__this).derived_ptr::<std___pointer_block_std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____>(offset_of_field!(std___pointer_block_std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____, __base)); Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));__p.delete(); },__destroy: |__this|  { let __p = (__this).derived_ptr::<std___pointer_block_std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____>(offset_of_field!(std___pointer_block_std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____, __base)); Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) },dispose: |__this, |  { std___pointer_block_std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____::dispose(LvalueRef::bind((__this.as_pointer()).derived_ptr::<std___pointer_block_std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____>(offset_of_field!(std___pointer_block_std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____, __base))), ) },deleter: |__this, __a0,|  { std___control_block::deleter(LvalueRef::bind(__this.as_pointer()), __a0,) },}; pub  fn dispose_virtual(this: LvalueRef<std___pointer_block_std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____>, ) { std___control_block::dispose_virtual(LvalueRef::bind((this.as_pointer()).map_non_null(|__p| field_ptr!(__p, __base))), ) } }
impl Upcast<std___control_block> for std___pointer_block_std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____ {  fn upcast(__p: Ptr< std___pointer_block_std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____ > ) -> Ptr< std___control_block >  { (__p).map_non_null(|__p| field_ptr!(__p, __base)) } }
impl Downcast<std___pointer_block_std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____> for std___control_block {  fn downcast(__p: Ptr< std___control_block > ) -> Ptr< std___pointer_block_std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____ >  { (__p).map_non_null(|__p| __p.derived_ptr::<std___pointer_block_std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____>(offset_of_field!(std___pointer_block_std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____, __base))) } }
impl Polymorphic for std___pointer_block_std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____ {  fn dynamic_cast<__D: 'static>(__p: Ptr< std___pointer_block_std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____ > ) -> Ptr<__D> { if __p.is_null() { return Ptr::null(); } let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base)); let __f = __p.with(|__s| __s.__vptr).get().__cast; __f(__p.clone(), ::std::any::TypeId::of::<__D>()).map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap()) } }
impl std___pointer_block_std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____ {  fn delete_virtual(__p: Ptr< std___pointer_block_std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____ > ) { let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base)); let __f = __p.with(|__s| __s.__vptr).get().__delete; __f(__p); } }
impl std___pointer_block_std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____ {  fn destroy_virtual(this: LvalueRef<std___pointer_block_std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____>) { let __p = this.as_pointer(); let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base)); let __f = __p.with(|__s| __s.__vptr).get().__destroy; __f(__p); } }
impl std___pointer_block_std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____ { pub  fn constructor_1(this: Ptr<Self>, mut p: Ptr< std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43___ > , ) { std___control_block::constructor_1(field_ptr!(this, __base)) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
 } }); field!(field!(this, __base), __vptr).write(VPtr::new(&std___pointer_block_std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____::__VTABLE_0)); field!(this, pointer_).write((p ).clone() ); } pub fn dispose ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); { let __p = this .with(|__s| __s . pointer_ .clone()) ; if !__p.is_null() { let __p = (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base)); let __f = __p.with(|__s| __s.__vptr).get().__delete; __f(__p); } } ;
} pub  fn constructor_3(this: Ptr<Self>, _a0: LvalueRef<Const<std___pointer_block_std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____ >>, ) { let _a0 = _a0.const_cast(); std___control_block::constructor_3(field_ptr!(this, __base), LvalueRef::bind(field_ptr!(_a0 , __base) )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
 } }); field!(field!(this, __base), __vptr).write(VPtr::new(&std___pointer_block_std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____::__VTABLE_0)); field!(this, pointer_).write(_a0.with(|__s| __s . pointer_ .clone()) ); } pub  fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<std___pointer_block_std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____ >, ) { let _a0 = _a0.as_pointer(); std___control_block::constructor_3(field_ptr!(this, __base), LvalueRef::bind(field_ptr!(_a0 , __base) )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
 } }); field!(field!(this, __base), __vptr).write(VPtr::new(&std___pointer_block_std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____::__VTABLE_0)); field!(this, pointer_).write({ (*_a0.upgrade().deref()) . pointer_ .clone() } ); } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
#[byte_size(32)]
pub struct std___pointer_block_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____ { #[offset(0)] #[byte_size(24)] pub __base : std___control_block , #[offset(24)] #[byte_size(8)] pointer_ : Ptr< std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46___ > , }
impl std___pointer_block_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____ { const __VTABLE_0: std___control_block_VTable = std___control_block_VTable {__type: TypeInfo::of::<std___pointer_block_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____>(c"St15__pointer_blockISt22__cpp2rust_async_stateIiSt21__cpp2rust_async_callIiZ4mainE3$_0JEEEE"),__cast: |__this, __type|  { let __p = (__this).derived_ptr::<std___pointer_block_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____>(offset_of_field!(std___pointer_block_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____, __base)); if __type == ::std::any::TypeId::of::<()>() { return Some(Box::new(__p.to_any().clone())); }if __type == ::std::any::TypeId::of::<std___pointer_block_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____>() { return Some(Box::new(__p.clone())); }if __type == ::std::any::TypeId::of::<std___control_block>() { return Some(Box::new((__p).map_non_null(|__p| field_ptr!(__p, __base)).clone())); } None },__delete: |__this|  { let __p = (__this).derived_ptr::<std___pointer_block_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____>(offset_of_field!(std___pointer_block_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____, __base)); Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));__p.delete(); },__destroy: |__this|  { let __p = (__this).derived_ptr::<std___pointer_block_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____>(offset_of_field!(std___pointer_block_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____, __base)); Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) },dispose: |__this, |  { std___pointer_block_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____::dispose(LvalueRef::bind((__this.as_pointer()).derived_ptr::<std___pointer_block_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____>(offset_of_field!(std___pointer_block_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____, __base))), ) },deleter: |__this, __a0,|  { std___control_block::deleter(LvalueRef::bind(__this.as_pointer()), __a0,) },}; pub  fn dispose_virtual(this: LvalueRef<std___pointer_block_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____>, ) { std___control_block::dispose_virtual(LvalueRef::bind((this.as_pointer()).map_non_null(|__p| field_ptr!(__p, __base))), ) } }
impl Upcast<std___control_block> for std___pointer_block_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____ {  fn upcast(__p: Ptr< std___pointer_block_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____ > ) -> Ptr< std___control_block >  { (__p).map_non_null(|__p| field_ptr!(__p, __base)) } }
impl Downcast<std___pointer_block_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____> for std___control_block {  fn downcast(__p: Ptr< std___control_block > ) -> Ptr< std___pointer_block_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____ >  { (__p).map_non_null(|__p| __p.derived_ptr::<std___pointer_block_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____>(offset_of_field!(std___pointer_block_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____, __base))) } }
impl Polymorphic for std___pointer_block_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____ {  fn dynamic_cast<__D: 'static>(__p: Ptr< std___pointer_block_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____ > ) -> Ptr<__D> { if __p.is_null() { return Ptr::null(); } let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base)); let __f = __p.with(|__s| __s.__vptr).get().__cast; __f(__p.clone(), ::std::any::TypeId::of::<__D>()).map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap()) } }
impl std___pointer_block_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____ {  fn delete_virtual(__p: Ptr< std___pointer_block_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____ > ) { let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base)); let __f = __p.with(|__s| __s.__vptr).get().__delete; __f(__p); } }
impl std___pointer_block_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____ {  fn destroy_virtual(this: LvalueRef<std___pointer_block_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____>) { let __p = this.as_pointer(); let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base)); let __f = __p.with(|__s| __s.__vptr).get().__destroy; __f(__p); } }
impl std___pointer_block_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____ { pub  fn constructor_1(this: Ptr<Self>, mut p: Ptr< std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46___ > , ) { std___control_block::constructor_1(field_ptr!(this, __base)) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
 } }); field!(field!(this, __base), __vptr).write(VPtr::new(&std___pointer_block_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____::__VTABLE_0)); field!(this, pointer_).write((p ).clone() ); } pub fn dispose ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); { let __p = this .with(|__s| __s . pointer_ .clone()) ; if !__p.is_null() { let __p = (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base)); let __f = __p.with(|__s| __s.__vptr).get().__delete; __f(__p); } } ;
} pub  fn constructor_3(this: Ptr<Self>, _a0: LvalueRef<Const<std___pointer_block_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____ >>, ) { let _a0 = _a0.const_cast(); std___control_block::constructor_3(field_ptr!(this, __base), LvalueRef::bind(field_ptr!(_a0 , __base) )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
 } }); field!(field!(this, __base), __vptr).write(VPtr::new(&std___pointer_block_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____::__VTABLE_0)); field!(this, pointer_).write(_a0.with(|__s| __s . pointer_ .clone()) ); } pub  fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<std___pointer_block_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____ >, ) { let _a0 = _a0.as_pointer(); std___control_block::constructor_3(field_ptr!(this, __base), LvalueRef::bind(field_ptr!(_a0 , __base) )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
 } }); field!(field!(this, __base), __vptr).write(VPtr::new(&std___pointer_block_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____::__VTABLE_0)); field!(this, pointer_).write({ (*_a0.upgrade().deref()) . pointer_ .clone() } ); } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
#[byte_size(32)]
pub struct std___pointer_block_std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____ { #[offset(0)] #[byte_size(24)] pub __base : std___control_block , #[offset(24)] #[byte_size(8)] pointer_ : Ptr< std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46___ > , }
impl std___pointer_block_std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____ { const __VTABLE_0: std___control_block_VTable = std___control_block_VTable {__type: TypeInfo::of::<std___pointer_block_std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____>(c"St15__pointer_blockISt25__cpp2rust_deferred_stateIiSt21__cpp2rust_async_callIiZ4mainE3$_0JEEEE"),__cast: |__this, __type|  { let __p = (__this).derived_ptr::<std___pointer_block_std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____>(offset_of_field!(std___pointer_block_std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____, __base)); if __type == ::std::any::TypeId::of::<()>() { return Some(Box::new(__p.to_any().clone())); }if __type == ::std::any::TypeId::of::<std___pointer_block_std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____>() { return Some(Box::new(__p.clone())); }if __type == ::std::any::TypeId::of::<std___control_block>() { return Some(Box::new((__p).map_non_null(|__p| field_ptr!(__p, __base)).clone())); } None },__delete: |__this|  { let __p = (__this).derived_ptr::<std___pointer_block_std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____>(offset_of_field!(std___pointer_block_std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____, __base)); Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));__p.delete(); },__destroy: |__this|  { let __p = (__this).derived_ptr::<std___pointer_block_std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____>(offset_of_field!(std___pointer_block_std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____, __base)); Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) },dispose: |__this, |  { std___pointer_block_std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____::dispose(LvalueRef::bind((__this.as_pointer()).derived_ptr::<std___pointer_block_std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____>(offset_of_field!(std___pointer_block_std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____, __base))), ) },deleter: |__this, __a0,|  { std___control_block::deleter(LvalueRef::bind(__this.as_pointer()), __a0,) },}; pub  fn dispose_virtual(this: LvalueRef<std___pointer_block_std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____>, ) { std___control_block::dispose_virtual(LvalueRef::bind((this.as_pointer()).map_non_null(|__p| field_ptr!(__p, __base))), ) } }
impl Upcast<std___control_block> for std___pointer_block_std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____ {  fn upcast(__p: Ptr< std___pointer_block_std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____ > ) -> Ptr< std___control_block >  { (__p).map_non_null(|__p| field_ptr!(__p, __base)) } }
impl Downcast<std___pointer_block_std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____> for std___control_block {  fn downcast(__p: Ptr< std___control_block > ) -> Ptr< std___pointer_block_std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____ >  { (__p).map_non_null(|__p| __p.derived_ptr::<std___pointer_block_std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____>(offset_of_field!(std___pointer_block_std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____, __base))) } }
impl Polymorphic for std___pointer_block_std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____ {  fn dynamic_cast<__D: 'static>(__p: Ptr< std___pointer_block_std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____ > ) -> Ptr<__D> { if __p.is_null() { return Ptr::null(); } let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base)); let __f = __p.with(|__s| __s.__vptr).get().__cast; __f(__p.clone(), ::std::any::TypeId::of::<__D>()).map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap()) } }
impl std___pointer_block_std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____ {  fn delete_virtual(__p: Ptr< std___pointer_block_std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____ > ) { let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base)); let __f = __p.with(|__s| __s.__vptr).get().__delete; __f(__p); } }
impl std___pointer_block_std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____ {  fn destroy_virtual(this: LvalueRef<std___pointer_block_std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____>) { let __p = this.as_pointer(); let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base)); let __f = __p.with(|__s| __s.__vptr).get().__destroy; __f(__p); } }
impl std___pointer_block_std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____ { pub  fn constructor_1(this: Ptr<Self>, mut p: Ptr< std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46___ > , ) { std___control_block::constructor_1(field_ptr!(this, __base)) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
 } }); field!(field!(this, __base), __vptr).write(VPtr::new(&std___pointer_block_std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____::__VTABLE_0)); field!(this, pointer_).write((p ).clone() ); } pub fn dispose ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); { let __p = this .with(|__s| __s . pointer_ .clone()) ; if !__p.is_null() { let __p = (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base)); let __f = __p.with(|__s| __s.__vptr).get().__delete; __f(__p); } } ;
} pub  fn constructor_3(this: Ptr<Self>, _a0: LvalueRef<Const<std___pointer_block_std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____ >>, ) { let _a0 = _a0.const_cast(); std___control_block::constructor_3(field_ptr!(this, __base), LvalueRef::bind(field_ptr!(_a0 , __base) )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
 } }); field!(field!(this, __base), __vptr).write(VPtr::new(&std___pointer_block_std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____::__VTABLE_0)); field!(this, pointer_).write(_a0.with(|__s| __s . pointer_ .clone()) ); } pub  fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<std___pointer_block_std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____ >, ) { let _a0 = _a0.as_pointer(); std___control_block::constructor_3(field_ptr!(this, __base), LvalueRef::bind(field_ptr!(_a0 , __base) )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
 } }); field!(field!(this, __base), __vptr).write(VPtr::new(&std___pointer_block_std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____::__VTABLE_0)); field!(this, pointer_).write({ (*_a0.upgrade().deref()) . pointer_ .clone() } ); } }
impl std_shared_ptr_std___cpp2rust_future_state_int__ {}
impl std_shared_ptr_std___cpp2rust_future_state_int__ {}
impl std_shared_ptr_std___cpp2rust_future_state_int__ {}
impl std_shared_ptr_std___cpp2rust_future_state_int__ {}
impl std_shared_ptr_std___cpp2rust_future_state_int__ {}
impl std_shared_ptr_std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char____ { }
impl std_shared_ptr_std_packaged_task_int_____ {}
impl std_shared_ptr_std_packaged_task_std_basic_string_char__std_char_traits_char___std_allocator_char_______ { }
pub fn make_shared_108(
    __return: Ptr<std_shared_ptr_std_packaged_task_int_____>,
    args: RvalueRef<std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_129_29___int__int_>,
) {
    let args = args.as_pointer();
    let mut p: Ptr<std_packaged_task_int____> = {
        let __p = Ptr::alloc(<std_packaged_task_int____ as ZeroInitialization>::zero_init());
        std_packaged_task_int____::constructor_2_1(__p.clone(), RvalueRef::bind((args).clone()));
        __p
    };
    std_shared_ptr_std_packaged_task_int_____::constructor_3_1(__return.clone(), (p).clone());
    return;
}
pub fn make_shared_109(__return: Ptr<std_shared_ptr_std___cpp2rust_future_state_int__>) {
    let mut p: Ptr<std___cpp2rust_future_state_int_> = {
        let __p = Ptr::alloc(<std___cpp2rust_future_state_int_ as ZeroInitialization>::zero_init());
        std___cpp2rust_future_state_int_::constructor_1(__p.clone());
        __p
    };
    std_shared_ptr_std___cpp2rust_future_state_int__::constructor_3_1(
        __return.clone(),
        (p).clone(),
    );
    return;
}
pub fn make_shared_110(
    __return: Ptr< std_shared_ptr_std_packaged_task_std_basic_string_char__std_char_traits_char___std_allocator_char_______ >,
    args: RvalueRef<std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_135_18__>,
) {
    let args = args.as_pointer();
    let mut p: Ptr<
        std_packaged_task_std_basic_string_char__std_char_traits_char___std_allocator_char______,
    > = {
        let __p = Ptr::alloc(<std_packaged_task_std_basic_string_char__std_char_traits_char___std_allocator_char______  as ZeroInitialization>::zero_init());
        std_packaged_task_std_basic_string_char__std_char_traits_char___std_allocator_char______::constructor_2_1(__p.clone(), RvalueRef::bind((args ).clone() )) ;
        __p
    };
    std_shared_ptr_std_packaged_task_std_basic_string_char__std_char_traits_char___std_allocator_char_______::constructor_3_1(__return.clone(), (p ).clone() ) ;
    return;
}
pub fn make_shared_111(
    __return: Ptr< std_shared_ptr_std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char____ >,
) {
    let mut p : Ptr< std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char___ > = { let __p = Ptr::alloc(<std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char___  as ZeroInitialization>::zero_init()); std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char___::constructor_1(__p.clone()) ;
__p } ;
    std_shared_ptr_std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char____::constructor_3_1(__return.clone(), (p ).clone() ) ;
    return;
}
pub fn make_shared_112(
    __return: Ptr< std_shared_ptr_std_packaged_task_std_basic_string_char__std_char_traits_char___std_allocator_char_______ >,
    args: RvalueRef<std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_142_18___const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char___ >,
) {
    let args = args.as_pointer();
    let mut p: Ptr<
        std_packaged_task_std_basic_string_char__std_char_traits_char___std_allocator_char______,
    > = {
        let __p = Ptr::alloc(<std_packaged_task_std_basic_string_char__std_char_traits_char___std_allocator_char______  as ZeroInitialization>::zero_init());
        std_packaged_task_std_basic_string_char__std_char_traits_char___std_allocator_char______::constructor_2_2(__p.clone(), RvalueRef::bind((args ).clone() )) ;
        __p
    };
    std_shared_ptr_std_packaged_task_std_basic_string_char__std_char_traits_char___std_allocator_char_______::constructor_3_1(__return.clone(), (p ).clone() ) ;
    return;
}
pub fn operator_eq_113(
    p: LvalueRef<Const<std_shared_ptr_std___cpp2rust_future_state_int__>>,
    mut _a1: AnyPtr,
) -> bool {
    let p = p.const_cast();
    return !({
        std_shared_ptr_std___cpp2rust_future_state_int__::to_bool(LvalueRef::bind((p).clone()))
    });
}
pub fn operator_eq_114(
    p: LvalueRef<Const<std_shared_ptr_std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char____ >>,
    mut _a1: AnyPtr,
) -> bool {
    let p = p.const_cast();
    return !({
        std_shared_ptr_std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char____::to_bool ( LvalueRef::bind((p ).clone()) , )
    });
}
#[derive(TypeTraits, CppRecord, Destructible, Memberwise, MoveAssignable)]
#[virtual_delete]
#[memberwise(copy_assign)]
#[byte_size(8)]
pub struct std___cpp2rust_thread_main {
    #[offset(0)]
    #[byte_size(8)]
    pub __vptr: VPtr<std___cpp2rust_thread_main_VTable>,
}
pub struct std___cpp2rust_thread_main_VTable {
    pub __type: TypeInfo,
    pub __cast:
        fn(Ptr<std___cpp2rust_thread_main>, ::std::any::TypeId) -> Option<Box<dyn ::std::any::Any>>,
    pub __delete: fn(Ptr<std___cpp2rust_thread_main>),
    pub __destroy: fn(Ptr<std___cpp2rust_thread_main>),
    pub run: fn(LvalueRef<std___cpp2rust_thread_main>),
}
impl std___cpp2rust_thread_main {
    const __VTABLE_0: std___cpp2rust_thread_main_VTable = std___cpp2rust_thread_main_VTable {
        __type: TypeInfo::of::<std___cpp2rust_thread_main>(c"St22__cpp2rust_thread_main"),
        __cast: |__this, __type| {
            let __p = __this;
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<std___cpp2rust_thread_main>() {
                return Some(Box::new(__p.clone()));
            }
            None
        },
        __delete: |_| pure_virtual_call(),
        __destroy: |_| pure_virtual_call(),
        run: |__this| pure_virtual_call(),
    };
    pub fn run_virtual(this: LvalueRef<std___cpp2rust_thread_main>) {
        let __f = this.as_pointer().with(|__s| __s.__vptr).get().run;
        __f(this)
    }
}
impl Polymorphic for std___cpp2rust_thread_main {
    fn dynamic_cast<__D: 'static>(__p: Ptr<std___cpp2rust_thread_main>) -> Ptr<__D> {
        if __p.is_null() {
            return Ptr::null();
        }
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__cast;
        __f(__p.clone(), ::std::any::TypeId::of::<__D>())
            .map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap())
    }
}
impl std___cpp2rust_thread_main {
    fn delete_virtual(__p: Ptr<std___cpp2rust_thread_main>) {
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std___cpp2rust_thread_main {
    fn destroy_virtual(this: LvalueRef<std___cpp2rust_thread_main>) {
        let __p = this.as_pointer();
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std___cpp2rust_thread_main {
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, __vptr).write(VPtr::new(&std___cpp2rust_thread_main::__VTABLE_0));
    }
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<std___cpp2rust_thread_main>>) {
        let _a0 = _a0.const_cast();
        field!(this, __vptr).write(VPtr::new(&std___cpp2rust_thread_main::__VTABLE_0));
    }
}
impl std___cpp2rust_thread_call__lambda_at_program_thread_pool_cpp_33_24__ {
    pub fn constructor_1_1(this: Ptr<Self>, f: RvalueRef<FnPtr<fn()>>) {
        let f = f.as_pointer();
        std___cpp2rust_thread_main::constructor_1(field_ptr!(this, __base));
        field!(field!(this, __base), __vptr).write(VPtr::new(
            &std___cpp2rust_thread_call__lambda_at_program_thread_pool_cpp_33_24__::__VTABLE_0,
        ));
        field!(this, f_).write((*f.upgrade().deref()).move_from());
        field!(this, args_).write(<std_tuple__>::default());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible)]
#[virtual_delete]
#[byte_size(24)]
pub struct std___cpp2rust_thread_call__lambda_at_program_thread_pool_cpp_33_24__ {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std___cpp2rust_thread_main,
    #[offset(8)]
    #[byte_size(8)]
    f_: FnPtr<fn()>,
    #[offset(16)]
    #[byte_size(1)]
    args_: std_tuple__,
}
impl std___cpp2rust_thread_call__lambda_at_program_thread_pool_cpp_33_24__ {
    const __VTABLE_0: std___cpp2rust_thread_main_VTable = std___cpp2rust_thread_main_VTable {
        __type: TypeInfo::of::<std___cpp2rust_thread_call__lambda_at_program_thread_pool_cpp_33_24__>(
            c"St22__cpp2rust_thread_callIZN4PoolC1EjEUlvE_JEE",
        ),
        __cast: |__this, __type| {
            let __p = (__this).derived_ptr::<std___cpp2rust_thread_call__lambda_at_program_thread_pool_cpp_33_24__>(offset_of_field!(std___cpp2rust_thread_call__lambda_at_program_thread_pool_cpp_33_24__, __base));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type
                == ::std::any::TypeId::of::<
                    std___cpp2rust_thread_call__lambda_at_program_thread_pool_cpp_33_24__,
                >()
            {
                return Some(Box::new(__p.clone()));
            }
            if __type == ::std::any::TypeId::of::<std___cpp2rust_thread_main>() {
                return Some(Box::new(
                    (__p).map_non_null(|__p| field_ptr!(__p, __base)).clone(),
                ));
            }
            None
        },
        __delete: |__this| {
            let __p = (__this).derived_ptr::<std___cpp2rust_thread_call__lambda_at_program_thread_pool_cpp_33_24__>(offset_of_field!(std___cpp2rust_thread_call__lambda_at_program_thread_pool_cpp_33_24__, __base));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = (__this).derived_ptr::<std___cpp2rust_thread_call__lambda_at_program_thread_pool_cpp_33_24__>(offset_of_field!(std___cpp2rust_thread_call__lambda_at_program_thread_pool_cpp_33_24__, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        run: |__this| {
            std___cpp2rust_thread_call__lambda_at_program_thread_pool_cpp_33_24__::run(LvalueRef::bind((__this.as_pointer()).derived_ptr::<std___cpp2rust_thread_call__lambda_at_program_thread_pool_cpp_33_24__>(offset_of_field!(std___cpp2rust_thread_call__lambda_at_program_thread_pool_cpp_33_24__, __base))), )
        },
    };
    pub fn run_virtual(
        this: LvalueRef<std___cpp2rust_thread_call__lambda_at_program_thread_pool_cpp_33_24__>,
    ) {
        std___cpp2rust_thread_main::run_virtual(LvalueRef::bind(
            (this.as_pointer()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
}
impl Upcast<std___cpp2rust_thread_main>
    for std___cpp2rust_thread_call__lambda_at_program_thread_pool_cpp_33_24__
{
    fn upcast(
        __p: Ptr<std___cpp2rust_thread_call__lambda_at_program_thread_pool_cpp_33_24__>,
    ) -> Ptr<std___cpp2rust_thread_main> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std___cpp2rust_thread_call__lambda_at_program_thread_pool_cpp_33_24__>
    for std___cpp2rust_thread_main
{
    fn downcast(
        __p: Ptr<std___cpp2rust_thread_main>,
    ) -> Ptr<std___cpp2rust_thread_call__lambda_at_program_thread_pool_cpp_33_24__> {
        (__p).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_thread_call__lambda_at_program_thread_pool_cpp_33_24__>(offset_of_field!(std___cpp2rust_thread_call__lambda_at_program_thread_pool_cpp_33_24__, __base)))
    }
}
impl Polymorphic for std___cpp2rust_thread_call__lambda_at_program_thread_pool_cpp_33_24__ {
    fn dynamic_cast<__D: 'static>(
        __p: Ptr<std___cpp2rust_thread_call__lambda_at_program_thread_pool_cpp_33_24__>,
    ) -> Ptr<__D> {
        if __p.is_null() {
            return Ptr::null();
        }
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__cast;
        __f(__p.clone(), ::std::any::TypeId::of::<__D>())
            .map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap())
    }
}
impl std___cpp2rust_thread_call__lambda_at_program_thread_pool_cpp_33_24__ {
    fn delete_virtual(
        __p: Ptr<std___cpp2rust_thread_call__lambda_at_program_thread_pool_cpp_33_24__>,
    ) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std___cpp2rust_thread_call__lambda_at_program_thread_pool_cpp_33_24__ {
    fn destroy_virtual(
        this: LvalueRef<std___cpp2rust_thread_call__lambda_at_program_thread_pool_cpp_33_24__>,
    ) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std___cpp2rust_thread_call__lambda_at_program_thread_pool_cpp_33_24__ {
    pub fn run(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        ({
            std___cpp2rust_thread_call__lambda_at_program_thread_pool_cpp_33_24__::call_3(
                LvalueRef::bind(this.clone()),
                <std___cpp2rust_indices__>::default(),
            )
        });
    }
    pub fn constructor_3(
        this: Ptr<Self>,
        _a0: LvalueRef<
            Const<std___cpp2rust_thread_call__lambda_at_program_thread_pool_cpp_33_24__>,
        >,
    ) {
        let _a0 = _a0.const_cast();
        std___cpp2rust_thread_main::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(
            &std___cpp2rust_thread_call__lambda_at_program_thread_pool_cpp_33_24__::__VTABLE_0,
        ));
        field!(this, f_).write((*_a0.upgrade().deref()).f_.copy_from());
        field!(this, args_).write(_a0.with(|__s| __s.args_));
    }
    pub fn constructor_4(
        this: Ptr<Self>,
        _a0: RvalueRef<std___cpp2rust_thread_call__lambda_at_program_thread_pool_cpp_33_24__>,
    ) {
        let _a0 = _a0.as_pointer();
        std___cpp2rust_thread_main::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(
            &std___cpp2rust_thread_call__lambda_at_program_thread_pool_cpp_33_24__::__VTABLE_0,
        ));
        field!(this, f_).write((*_a0.upgrade().deref()).f_.move_from());
        field!(this, args_).write({ (*_a0.upgrade().deref()).args_ });
    }
    fn call_3(this: LvalueRef<Self>, mut _a0: std___cpp2rust_indices__) {
        let this = this.as_pointer();
        ({ __invoke_3(RvalueRef::bind(field_ptr!(this, f_))) });
    }
}
impl std___cpp2rust_thread_call__lambda_at_program_thread_pool_cpp_147_20__ {
    pub fn constructor_1_1(this: Ptr<Self>, f: RvalueRef<FnPtr<fn()>>) {
        let f = f.as_pointer();
        std___cpp2rust_thread_main::constructor_1(field_ptr!(this, __base));
        field!(field!(this, __base), __vptr).write(VPtr::new(
            &std___cpp2rust_thread_call__lambda_at_program_thread_pool_cpp_147_20__::__VTABLE_0,
        ));
        field!(this, f_).write((*f.upgrade().deref()).move_from());
        field!(this, args_).write(<std_tuple__>::default());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible)]
#[virtual_delete]
#[byte_size(24)]
pub struct std___cpp2rust_thread_call__lambda_at_program_thread_pool_cpp_147_20__ {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std___cpp2rust_thread_main,
    #[offset(8)]
    #[byte_size(8)]
    f_: FnPtr<fn()>,
    #[offset(16)]
    #[byte_size(1)]
    args_: std_tuple__,
}
impl std___cpp2rust_thread_call__lambda_at_program_thread_pool_cpp_147_20__ {
    const __VTABLE_0: std___cpp2rust_thread_main_VTable = std___cpp2rust_thread_main_VTable {
        __type: TypeInfo::of::<
            std___cpp2rust_thread_call__lambda_at_program_thread_pool_cpp_147_20__,
        >(c"St22__cpp2rust_thread_callIZ4mainE3$_0JEE"),
        __cast: |__this, __type| {
            let __p = (__this).derived_ptr::<std___cpp2rust_thread_call__lambda_at_program_thread_pool_cpp_147_20__>(offset_of_field!(std___cpp2rust_thread_call__lambda_at_program_thread_pool_cpp_147_20__, __base));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type
                == ::std::any::TypeId::of::<
                    std___cpp2rust_thread_call__lambda_at_program_thread_pool_cpp_147_20__,
                >()
            {
                return Some(Box::new(__p.clone()));
            }
            if __type == ::std::any::TypeId::of::<std___cpp2rust_thread_main>() {
                return Some(Box::new(
                    (__p).map_non_null(|__p| field_ptr!(__p, __base)).clone(),
                ));
            }
            None
        },
        __delete: |__this| {
            let __p = (__this).derived_ptr::<std___cpp2rust_thread_call__lambda_at_program_thread_pool_cpp_147_20__>(offset_of_field!(std___cpp2rust_thread_call__lambda_at_program_thread_pool_cpp_147_20__, __base));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = (__this).derived_ptr::<std___cpp2rust_thread_call__lambda_at_program_thread_pool_cpp_147_20__>(offset_of_field!(std___cpp2rust_thread_call__lambda_at_program_thread_pool_cpp_147_20__, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        run: |__this| {
            std___cpp2rust_thread_call__lambda_at_program_thread_pool_cpp_147_20__::run(LvalueRef::bind((__this.as_pointer()).derived_ptr::<std___cpp2rust_thread_call__lambda_at_program_thread_pool_cpp_147_20__>(offset_of_field!(std___cpp2rust_thread_call__lambda_at_program_thread_pool_cpp_147_20__, __base))), )
        },
    };
    pub fn run_virtual(
        this: LvalueRef<std___cpp2rust_thread_call__lambda_at_program_thread_pool_cpp_147_20__>,
    ) {
        std___cpp2rust_thread_main::run_virtual(LvalueRef::bind(
            (this.as_pointer()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
}
impl Upcast<std___cpp2rust_thread_main>
    for std___cpp2rust_thread_call__lambda_at_program_thread_pool_cpp_147_20__
{
    fn upcast(
        __p: Ptr<std___cpp2rust_thread_call__lambda_at_program_thread_pool_cpp_147_20__>,
    ) -> Ptr<std___cpp2rust_thread_main> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std___cpp2rust_thread_call__lambda_at_program_thread_pool_cpp_147_20__>
    for std___cpp2rust_thread_main
{
    fn downcast(
        __p: Ptr<std___cpp2rust_thread_main>,
    ) -> Ptr<std___cpp2rust_thread_call__lambda_at_program_thread_pool_cpp_147_20__> {
        (__p).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_thread_call__lambda_at_program_thread_pool_cpp_147_20__>(offset_of_field!(std___cpp2rust_thread_call__lambda_at_program_thread_pool_cpp_147_20__, __base)))
    }
}
impl Polymorphic for std___cpp2rust_thread_call__lambda_at_program_thread_pool_cpp_147_20__ {
    fn dynamic_cast<__D: 'static>(
        __p: Ptr<std___cpp2rust_thread_call__lambda_at_program_thread_pool_cpp_147_20__>,
    ) -> Ptr<__D> {
        if __p.is_null() {
            return Ptr::null();
        }
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__cast;
        __f(__p.clone(), ::std::any::TypeId::of::<__D>())
            .map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap())
    }
}
impl std___cpp2rust_thread_call__lambda_at_program_thread_pool_cpp_147_20__ {
    fn delete_virtual(
        __p: Ptr<std___cpp2rust_thread_call__lambda_at_program_thread_pool_cpp_147_20__>,
    ) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std___cpp2rust_thread_call__lambda_at_program_thread_pool_cpp_147_20__ {
    fn destroy_virtual(
        this: LvalueRef<std___cpp2rust_thread_call__lambda_at_program_thread_pool_cpp_147_20__>,
    ) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std___cpp2rust_thread_call__lambda_at_program_thread_pool_cpp_147_20__ {
    pub fn run(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        ({
            std___cpp2rust_thread_call__lambda_at_program_thread_pool_cpp_147_20__::call_3(
                LvalueRef::bind(this.clone()),
                <std___cpp2rust_indices__>::default(),
            )
        });
    }
    pub fn constructor_3(
        this: Ptr<Self>,
        _a0: LvalueRef<
            Const<std___cpp2rust_thread_call__lambda_at_program_thread_pool_cpp_147_20__>,
        >,
    ) {
        let _a0 = _a0.const_cast();
        std___cpp2rust_thread_main::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(
            &std___cpp2rust_thread_call__lambda_at_program_thread_pool_cpp_147_20__::__VTABLE_0,
        ));
        field!(this, f_).write((*_a0.upgrade().deref()).f_.copy_from());
        field!(this, args_).write(_a0.with(|__s| __s.args_));
    }
    pub fn constructor_4(
        this: Ptr<Self>,
        _a0: RvalueRef<std___cpp2rust_thread_call__lambda_at_program_thread_pool_cpp_147_20__>,
    ) {
        let _a0 = _a0.as_pointer();
        std___cpp2rust_thread_main::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(
            &std___cpp2rust_thread_call__lambda_at_program_thread_pool_cpp_147_20__::__VTABLE_0,
        ));
        field!(this, f_).write((*_a0.upgrade().deref()).f_.move_from());
        field!(this, args_).write({ (*_a0.upgrade().deref()).args_ });
    }
    fn call_3(this: LvalueRef<Self>, mut _a0: std___cpp2rust_indices__) {
        let this = this.as_pointer();
        ({ __invoke_10(RvalueRef::bind(field_ptr!(this, f_))) });
    }
}
impl std___cpp2rust_thread_call__lambda_at_program_thread_pool_cpp_163_21__ {
    pub fn constructor_1_1(this: Ptr<Self>, f: RvalueRef<FnPtr<fn()>>) {
        let f = f.as_pointer();
        std___cpp2rust_thread_main::constructor_1(field_ptr!(this, __base));
        field!(field!(this, __base), __vptr).write(VPtr::new(
            &std___cpp2rust_thread_call__lambda_at_program_thread_pool_cpp_163_21__::__VTABLE_0,
        ));
        field!(this, f_).write((*f.upgrade().deref()).move_from());
        field!(this, args_).write(<std_tuple__>::default());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible)]
#[virtual_delete]
#[byte_size(40)]
pub struct std___cpp2rust_thread_call__lambda_at_program_thread_pool_cpp_163_21__ {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std___cpp2rust_thread_main,
    #[offset(8)]
    #[byte_size(24)]
    f_: FnPtr<fn()>,
    #[offset(32)]
    #[byte_size(1)]
    args_: std_tuple__,
}
impl std___cpp2rust_thread_call__lambda_at_program_thread_pool_cpp_163_21__ {
    const __VTABLE_0: std___cpp2rust_thread_main_VTable = std___cpp2rust_thread_main_VTable {
        __type: TypeInfo::of::<
            std___cpp2rust_thread_call__lambda_at_program_thread_pool_cpp_163_21__,
        >(c"St22__cpp2rust_thread_callIZ4mainE3$_0JEE"),
        __cast: |__this, __type| {
            let __p = (__this).derived_ptr::<std___cpp2rust_thread_call__lambda_at_program_thread_pool_cpp_163_21__>(offset_of_field!(std___cpp2rust_thread_call__lambda_at_program_thread_pool_cpp_163_21__, __base));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type
                == ::std::any::TypeId::of::<
                    std___cpp2rust_thread_call__lambda_at_program_thread_pool_cpp_163_21__,
                >()
            {
                return Some(Box::new(__p.clone()));
            }
            if __type == ::std::any::TypeId::of::<std___cpp2rust_thread_main>() {
                return Some(Box::new(
                    (__p).map_non_null(|__p| field_ptr!(__p, __base)).clone(),
                ));
            }
            None
        },
        __delete: |__this| {
            let __p = (__this).derived_ptr::<std___cpp2rust_thread_call__lambda_at_program_thread_pool_cpp_163_21__>(offset_of_field!(std___cpp2rust_thread_call__lambda_at_program_thread_pool_cpp_163_21__, __base));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = (__this).derived_ptr::<std___cpp2rust_thread_call__lambda_at_program_thread_pool_cpp_163_21__>(offset_of_field!(std___cpp2rust_thread_call__lambda_at_program_thread_pool_cpp_163_21__, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        run: |__this| {
            std___cpp2rust_thread_call__lambda_at_program_thread_pool_cpp_163_21__::run(LvalueRef::bind((__this.as_pointer()).derived_ptr::<std___cpp2rust_thread_call__lambda_at_program_thread_pool_cpp_163_21__>(offset_of_field!(std___cpp2rust_thread_call__lambda_at_program_thread_pool_cpp_163_21__, __base))), )
        },
    };
    pub fn run_virtual(
        this: LvalueRef<std___cpp2rust_thread_call__lambda_at_program_thread_pool_cpp_163_21__>,
    ) {
        std___cpp2rust_thread_main::run_virtual(LvalueRef::bind(
            (this.as_pointer()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
}
impl Upcast<std___cpp2rust_thread_main>
    for std___cpp2rust_thread_call__lambda_at_program_thread_pool_cpp_163_21__
{
    fn upcast(
        __p: Ptr<std___cpp2rust_thread_call__lambda_at_program_thread_pool_cpp_163_21__>,
    ) -> Ptr<std___cpp2rust_thread_main> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std___cpp2rust_thread_call__lambda_at_program_thread_pool_cpp_163_21__>
    for std___cpp2rust_thread_main
{
    fn downcast(
        __p: Ptr<std___cpp2rust_thread_main>,
    ) -> Ptr<std___cpp2rust_thread_call__lambda_at_program_thread_pool_cpp_163_21__> {
        (__p).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_thread_call__lambda_at_program_thread_pool_cpp_163_21__>(offset_of_field!(std___cpp2rust_thread_call__lambda_at_program_thread_pool_cpp_163_21__, __base)))
    }
}
impl Polymorphic for std___cpp2rust_thread_call__lambda_at_program_thread_pool_cpp_163_21__ {
    fn dynamic_cast<__D: 'static>(
        __p: Ptr<std___cpp2rust_thread_call__lambda_at_program_thread_pool_cpp_163_21__>,
    ) -> Ptr<__D> {
        if __p.is_null() {
            return Ptr::null();
        }
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__cast;
        __f(__p.clone(), ::std::any::TypeId::of::<__D>())
            .map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap())
    }
}
impl std___cpp2rust_thread_call__lambda_at_program_thread_pool_cpp_163_21__ {
    fn delete_virtual(
        __p: Ptr<std___cpp2rust_thread_call__lambda_at_program_thread_pool_cpp_163_21__>,
    ) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std___cpp2rust_thread_call__lambda_at_program_thread_pool_cpp_163_21__ {
    fn destroy_virtual(
        this: LvalueRef<std___cpp2rust_thread_call__lambda_at_program_thread_pool_cpp_163_21__>,
    ) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std___cpp2rust_thread_call__lambda_at_program_thread_pool_cpp_163_21__ {
    pub fn run(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        ({
            std___cpp2rust_thread_call__lambda_at_program_thread_pool_cpp_163_21__::call_3(
                LvalueRef::bind(this.clone()),
                <std___cpp2rust_indices__>::default(),
            )
        });
    }
    pub fn constructor_3(
        this: Ptr<Self>,
        _a0: LvalueRef<
            Const<std___cpp2rust_thread_call__lambda_at_program_thread_pool_cpp_163_21__>,
        >,
    ) {
        let _a0 = _a0.const_cast();
        std___cpp2rust_thread_main::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(
            &std___cpp2rust_thread_call__lambda_at_program_thread_pool_cpp_163_21__::__VTABLE_0,
        ));
        field!(this, f_).write((*_a0.upgrade().deref()).f_.copy_from());
        field!(this, args_).write(_a0.with(|__s| __s.args_));
    }
    pub fn constructor_4(
        this: Ptr<Self>,
        _a0: RvalueRef<std___cpp2rust_thread_call__lambda_at_program_thread_pool_cpp_163_21__>,
    ) {
        let _a0 = _a0.as_pointer();
        std___cpp2rust_thread_main::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(
            &std___cpp2rust_thread_call__lambda_at_program_thread_pool_cpp_163_21__::__VTABLE_0,
        ));
        field!(this, f_).write((*_a0.upgrade().deref()).f_.move_from());
        field!(this, args_).write({ (*_a0.upgrade().deref()).args_ });
    }
    fn call_3(this: LvalueRef<Self>, mut _a0: std___cpp2rust_indices__) {
        let this = this.as_pointer();
        ({ __invoke_11(RvalueRef::bind(field_ptr!(this, f_))) });
    }
}
impl std___cpp2rust_thread_call_void__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____ptr_____std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____ptr_ { pub  fn constructor_1_1(this: Ptr<Self>, f: RvalueRef<MemberFunctionPointer< FnPtr<fn(LvalueRef<std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43___ >,)> > >, values: RvalueRef<Ptr< std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43___ > >, ) { let f = f.as_pointer(); let values = values.as_pointer(); std___cpp2rust_thread_main::constructor_1(field_ptr!(this, __base)) ;
field!(field!(this, __base), __vptr).write(VPtr::new(&std___cpp2rust_thread_call_void__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____ptr_____std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____ptr_::__VTABLE_0)); field!(this, f_).write((f.read()) ); std_tuple_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____ptr_::constructor_3_1(field_ptr!(this, args_), RvalueRef::bind((values ).clone() )) ;
} }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
#[byte_size(32)]
pub struct std___cpp2rust_thread_call_void__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____ptr_____std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____ptr_ { #[offset(0)] #[byte_size(8)] pub __base : std___cpp2rust_thread_main , #[offset(8)] #[byte_size(16)] f_ : MemberFunctionPointer< FnPtr<fn(LvalueRef<std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43___ >,)> > , #[offset(24)] #[byte_size(8)] args_ : std_tuple_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____ptr_ , }
impl std___cpp2rust_thread_call_void__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____ptr_____std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____ptr_ { const __VTABLE_0: std___cpp2rust_thread_main_VTable = std___cpp2rust_thread_main_VTable {__type: TypeInfo::of::<std___cpp2rust_thread_call_void__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____ptr_____std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____ptr_>(c"St22__cpp2rust_thread_callIMSt22__cpp2rust_async_stateIiSt21__cpp2rust_async_callIiZ4mainE3$_0JEEEFvvEJPS4_EE"),__cast: |__this, __type|  { let __p = (__this).derived_ptr::<std___cpp2rust_thread_call_void__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____ptr_____std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____ptr_>(offset_of_field!(std___cpp2rust_thread_call_void__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____ptr_____std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____ptr_, __base)); if __type == ::std::any::TypeId::of::<()>() { return Some(Box::new(__p.to_any().clone())); }if __type == ::std::any::TypeId::of::<std___cpp2rust_thread_call_void__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____ptr_____std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____ptr_>() { return Some(Box::new(__p.clone())); }if __type == ::std::any::TypeId::of::<std___cpp2rust_thread_main>() { return Some(Box::new((__p).map_non_null(|__p| field_ptr!(__p, __base)).clone())); } None },__delete: |__this|  { let __p = (__this).derived_ptr::<std___cpp2rust_thread_call_void__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____ptr_____std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____ptr_>(offset_of_field!(std___cpp2rust_thread_call_void__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____ptr_____std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____ptr_, __base)); __p.delete(); },__destroy: |__this|  { let __p = (__this).derived_ptr::<std___cpp2rust_thread_call_void__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____ptr_____std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____ptr_>(offset_of_field!(std___cpp2rust_thread_call_void__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____ptr_____std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____ptr_, __base)); Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) },run: |__this, |  { std___cpp2rust_thread_call_void__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____ptr_____std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____ptr_::run(LvalueRef::bind((__this.as_pointer()).derived_ptr::<std___cpp2rust_thread_call_void__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____ptr_____std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____ptr_>(offset_of_field!(std___cpp2rust_thread_call_void__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____ptr_____std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____ptr_, __base))), ) },}; pub  fn run_virtual(this: LvalueRef<std___cpp2rust_thread_call_void__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____ptr_____std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____ptr_>, ) { std___cpp2rust_thread_main::run_virtual(LvalueRef::bind((this.as_pointer()).map_non_null(|__p| field_ptr!(__p, __base))), ) } }
impl Upcast<std___cpp2rust_thread_main> for std___cpp2rust_thread_call_void__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____ptr_____std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____ptr_ {  fn upcast(__p: Ptr< std___cpp2rust_thread_call_void__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____ptr_____std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____ptr_ > ) -> Ptr< std___cpp2rust_thread_main >  { (__p).map_non_null(|__p| field_ptr!(__p, __base)) } }
impl Downcast<std___cpp2rust_thread_call_void__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____ptr_____std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____ptr_> for std___cpp2rust_thread_main {  fn downcast(__p: Ptr< std___cpp2rust_thread_main > ) -> Ptr< std___cpp2rust_thread_call_void__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____ptr_____std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____ptr_ >  { (__p).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_thread_call_void__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____ptr_____std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____ptr_>(offset_of_field!(std___cpp2rust_thread_call_void__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____ptr_____std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____ptr_, __base))) } }
impl Polymorphic for std___cpp2rust_thread_call_void__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____ptr_____std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____ptr_ {  fn dynamic_cast<__D: 'static>(__p: Ptr< std___cpp2rust_thread_call_void__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____ptr_____std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____ptr_ > ) -> Ptr<__D> { if __p.is_null() { return Ptr::null(); } let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base)); let __f = __p.with(|__s| __s.__vptr).get().__cast; __f(__p.clone(), ::std::any::TypeId::of::<__D>()).map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap()) } }
impl std___cpp2rust_thread_call_void__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____ptr_____std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____ptr_ {  fn delete_virtual(__p: Ptr< std___cpp2rust_thread_call_void__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____ptr_____std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____ptr_ > ) { let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base)); let __f = __p.with(|__s| __s.__vptr).get().__delete; __f(__p); } }
impl std___cpp2rust_thread_call_void__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____ptr_____std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____ptr_ {  fn destroy_virtual(this: LvalueRef<std___cpp2rust_thread_call_void__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____ptr_____std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____ptr_>) { let __p = this.as_pointer(); let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base)); let __f = __p.with(|__s| __s.__vptr).get().__destroy; __f(__p); } }
impl std___cpp2rust_thread_call_void__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____ptr_____std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____ptr_ { pub fn run ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); ( { std___cpp2rust_thread_call_void__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____ptr_____std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____ptr_::call_3_0 ( LvalueRef::bind(this.clone()) , <std___cpp2rust_indices_0_ >::default() , ) } ) ;
} pub  fn constructor_3(this: Ptr<Self>, _a0: LvalueRef<Const<std___cpp2rust_thread_call_void__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____ptr_____std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____ptr_ >>, ) { let _a0 = _a0.const_cast(); std___cpp2rust_thread_main::constructor_2(field_ptr!(this, __base), LvalueRef::bind(field_ptr!(_a0 , __base) )) ;
field!(field!(this, __base), __vptr).write(VPtr::new(&std___cpp2rust_thread_call_void__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____ptr_____std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____ptr_::__VTABLE_0)); field!(this, f_).write(_a0.with(|__s| __s . f_ .clone()) ); field!(this, args_).write(_a0.with(|__s| __s . args_ .clone()) ); } pub  fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<std___cpp2rust_thread_call_void__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____ptr_____std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____ptr_ >, ) { let _a0 = _a0.as_pointer(); std___cpp2rust_thread_main::constructor_2(field_ptr!(this, __base), LvalueRef::bind(field_ptr!(_a0 , __base) )) ;
field!(field!(this, __base), __vptr).write(VPtr::new(&std___cpp2rust_thread_call_void__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____ptr_____std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____ptr_::__VTABLE_0)); field!(this, f_).write({ (*_a0.upgrade().deref()) . f_ .clone() } ); field!(this, args_).write({ (*_a0.upgrade().deref()) . args_ .clone() } ); } fn call_3_0 ( this: LvalueRef<Self> , mut _a0 : std___cpp2rust_indices_0_ , ) { let this = this.as_pointer(); ( { __invoke_13 ( RvalueRef ::bind ( field_ptr!(this , f_) ) , RvalueRef ::bind ( (( { get_60 ( LvalueRef ::bind ( field_ptr!(this , args_) ) , ) } ) ).as_pointer() ) , ) } ) ;
} }
impl std___cpp2rust_thread_call_void__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____ptr_____std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____ptr_ { pub  fn constructor_1_1(this: Ptr<Self>, f: RvalueRef<MemberFunctionPointer< FnPtr<fn(LvalueRef<std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46___ >,)> > >, values: RvalueRef<Ptr< std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46___ > >, ) { let f = f.as_pointer(); let values = values.as_pointer(); std___cpp2rust_thread_main::constructor_1(field_ptr!(this, __base)) ;
field!(field!(this, __base), __vptr).write(VPtr::new(&std___cpp2rust_thread_call_void__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____ptr_____std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____ptr_::__VTABLE_0)); field!(this, f_).write((f.read()) ); std_tuple_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____ptr_::constructor_3_1(field_ptr!(this, args_), RvalueRef::bind((values ).clone() )) ;
} }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
#[byte_size(32)]
pub struct std___cpp2rust_thread_call_void__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____ptr_____std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____ptr_ { #[offset(0)] #[byte_size(8)] pub __base : std___cpp2rust_thread_main , #[offset(8)] #[byte_size(16)] f_ : MemberFunctionPointer< FnPtr<fn(LvalueRef<std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46___ >,)> > , #[offset(24)] #[byte_size(8)] args_ : std_tuple_std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____ptr_ , }
impl std___cpp2rust_thread_call_void__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____ptr_____std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____ptr_ { const __VTABLE_0: std___cpp2rust_thread_main_VTable = std___cpp2rust_thread_main_VTable {__type: TypeInfo::of::<std___cpp2rust_thread_call_void__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____ptr_____std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____ptr_>(c"St22__cpp2rust_thread_callIMSt22__cpp2rust_async_stateIiSt21__cpp2rust_async_callIiZ4mainE3$_0JEEEFvvEJPS4_EE"),__cast: |__this, __type|  { let __p = (__this).derived_ptr::<std___cpp2rust_thread_call_void__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____ptr_____std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____ptr_>(offset_of_field!(std___cpp2rust_thread_call_void__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____ptr_____std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____ptr_, __base)); if __type == ::std::any::TypeId::of::<()>() { return Some(Box::new(__p.to_any().clone())); }if __type == ::std::any::TypeId::of::<std___cpp2rust_thread_call_void__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____ptr_____std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____ptr_>() { return Some(Box::new(__p.clone())); }if __type == ::std::any::TypeId::of::<std___cpp2rust_thread_main>() { return Some(Box::new((__p).map_non_null(|__p| field_ptr!(__p, __base)).clone())); } None },__delete: |__this|  { let __p = (__this).derived_ptr::<std___cpp2rust_thread_call_void__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____ptr_____std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____ptr_>(offset_of_field!(std___cpp2rust_thread_call_void__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____ptr_____std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____ptr_, __base)); __p.delete(); },__destroy: |__this|  { let __p = (__this).derived_ptr::<std___cpp2rust_thread_call_void__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____ptr_____std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____ptr_>(offset_of_field!(std___cpp2rust_thread_call_void__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____ptr_____std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____ptr_, __base)); Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) },run: |__this, |  { std___cpp2rust_thread_call_void__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____ptr_____std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____ptr_::run(LvalueRef::bind((__this.as_pointer()).derived_ptr::<std___cpp2rust_thread_call_void__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____ptr_____std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____ptr_>(offset_of_field!(std___cpp2rust_thread_call_void__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____ptr_____std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____ptr_, __base))), ) },}; pub  fn run_virtual(this: LvalueRef<std___cpp2rust_thread_call_void__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____ptr_____std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____ptr_>, ) { std___cpp2rust_thread_main::run_virtual(LvalueRef::bind((this.as_pointer()).map_non_null(|__p| field_ptr!(__p, __base))), ) } }
impl Upcast<std___cpp2rust_thread_main> for std___cpp2rust_thread_call_void__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____ptr_____std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____ptr_ {  fn upcast(__p: Ptr< std___cpp2rust_thread_call_void__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____ptr_____std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____ptr_ > ) -> Ptr< std___cpp2rust_thread_main >  { (__p).map_non_null(|__p| field_ptr!(__p, __base)) } }
impl Downcast<std___cpp2rust_thread_call_void__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____ptr_____std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____ptr_> for std___cpp2rust_thread_main {  fn downcast(__p: Ptr< std___cpp2rust_thread_main > ) -> Ptr< std___cpp2rust_thread_call_void__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____ptr_____std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____ptr_ >  { (__p).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_thread_call_void__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____ptr_____std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____ptr_>(offset_of_field!(std___cpp2rust_thread_call_void__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____ptr_____std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____ptr_, __base))) } }
impl Polymorphic for std___cpp2rust_thread_call_void__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____ptr_____std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____ptr_ {  fn dynamic_cast<__D: 'static>(__p: Ptr< std___cpp2rust_thread_call_void__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____ptr_____std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____ptr_ > ) -> Ptr<__D> { if __p.is_null() { return Ptr::null(); } let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base)); let __f = __p.with(|__s| __s.__vptr).get().__cast; __f(__p.clone(), ::std::any::TypeId::of::<__D>()).map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap()) } }
impl std___cpp2rust_thread_call_void__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____ptr_____std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____ptr_ {  fn delete_virtual(__p: Ptr< std___cpp2rust_thread_call_void__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____ptr_____std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____ptr_ > ) { let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base)); let __f = __p.with(|__s| __s.__vptr).get().__delete; __f(__p); } }
impl std___cpp2rust_thread_call_void__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____ptr_____std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____ptr_ {  fn destroy_virtual(this: LvalueRef<std___cpp2rust_thread_call_void__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____ptr_____std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____ptr_>) { let __p = this.as_pointer(); let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base)); let __f = __p.with(|__s| __s.__vptr).get().__destroy; __f(__p); } }
impl std___cpp2rust_thread_call_void__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____ptr_____std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____ptr_ { pub fn run ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); ( { std___cpp2rust_thread_call_void__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____ptr_____std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____ptr_::call_3_0 ( LvalueRef::bind(this.clone()) , <std___cpp2rust_indices_0_ >::default() , ) } ) ;
} pub  fn constructor_3(this: Ptr<Self>, _a0: LvalueRef<Const<std___cpp2rust_thread_call_void__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____ptr_____std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____ptr_ >>, ) { let _a0 = _a0.const_cast(); std___cpp2rust_thread_main::constructor_2(field_ptr!(this, __base), LvalueRef::bind(field_ptr!(_a0 , __base) )) ;
field!(field!(this, __base), __vptr).write(VPtr::new(&std___cpp2rust_thread_call_void__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____ptr_____std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____ptr_::__VTABLE_0)); field!(this, f_).write(_a0.with(|__s| __s . f_ .clone()) ); field!(this, args_).write(_a0.with(|__s| __s . args_ .clone()) ); } pub  fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<std___cpp2rust_thread_call_void__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____ptr_____std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____ptr_ >, ) { let _a0 = _a0.as_pointer(); std___cpp2rust_thread_main::constructor_2(field_ptr!(this, __base), LvalueRef::bind(field_ptr!(_a0 , __base) )) ;
field!(field!(this, __base), __vptr).write(VPtr::new(&std___cpp2rust_thread_call_void__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____ptr_____std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____ptr_::__VTABLE_0)); field!(this, f_).write({ (*_a0.upgrade().deref()) . f_ .clone() } ); field!(this, args_).write({ (*_a0.upgrade().deref()) . args_ .clone() } ); } fn call_3_0 ( this: LvalueRef<Self> , mut _a0 : std___cpp2rust_indices_0_ , ) { let this = this.as_pointer(); ( { __invoke_15 ( RvalueRef ::bind ( field_ptr!(this , f_) ) , RvalueRef ::bind ( (( { get_61 ( LvalueRef ::bind ( field_ptr!(this , args_) ) , ) } ) ).as_pointer() ) , ) } ) ;
} }
impl std___cpp2rust_thread_call__lambda_at_program_thread_pool_cpp_185_15__ {
    pub fn constructor_1_1(this: Ptr<Self>, f: RvalueRef<FnPtr<fn()>>) {
        let f = f.as_pointer();
        std___cpp2rust_thread_main::constructor_1(field_ptr!(this, __base));
        field!(field!(this, __base), __vptr).write(VPtr::new(
            &std___cpp2rust_thread_call__lambda_at_program_thread_pool_cpp_185_15__::__VTABLE_0,
        ));
        field!(this, f_).write((*f.upgrade().deref()).move_from());
        field!(this, args_).write(<std_tuple__>::default());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
#[byte_size(16)]
pub struct std___cpp2rust_thread_call__lambda_at_program_thread_pool_cpp_185_15__ {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std___cpp2rust_thread_main,
    #[offset(8)]
    #[byte_size(1)]
    f_: FnPtr<fn()>,
    #[offset(9)]
    #[byte_size(1)]
    args_: std_tuple__,
}
impl std___cpp2rust_thread_call__lambda_at_program_thread_pool_cpp_185_15__ {
    const __VTABLE_0: std___cpp2rust_thread_main_VTable = std___cpp2rust_thread_main_VTable {
        __type: TypeInfo::of::<
            std___cpp2rust_thread_call__lambda_at_program_thread_pool_cpp_185_15__,
        >(c"St22__cpp2rust_thread_callIZ4mainE3$_0JEE"),
        __cast: |__this, __type| {
            let __p = (__this).derived_ptr::<std___cpp2rust_thread_call__lambda_at_program_thread_pool_cpp_185_15__>(offset_of_field!(std___cpp2rust_thread_call__lambda_at_program_thread_pool_cpp_185_15__, __base));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type
                == ::std::any::TypeId::of::<
                    std___cpp2rust_thread_call__lambda_at_program_thread_pool_cpp_185_15__,
                >()
            {
                return Some(Box::new(__p.clone()));
            }
            if __type == ::std::any::TypeId::of::<std___cpp2rust_thread_main>() {
                return Some(Box::new(
                    (__p).map_non_null(|__p| field_ptr!(__p, __base)).clone(),
                ));
            }
            None
        },
        __delete: |__this| {
            let __p = (__this).derived_ptr::<std___cpp2rust_thread_call__lambda_at_program_thread_pool_cpp_185_15__>(offset_of_field!(std___cpp2rust_thread_call__lambda_at_program_thread_pool_cpp_185_15__, __base));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = (__this).derived_ptr::<std___cpp2rust_thread_call__lambda_at_program_thread_pool_cpp_185_15__>(offset_of_field!(std___cpp2rust_thread_call__lambda_at_program_thread_pool_cpp_185_15__, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        run: |__this| {
            std___cpp2rust_thread_call__lambda_at_program_thread_pool_cpp_185_15__::run(LvalueRef::bind((__this.as_pointer()).derived_ptr::<std___cpp2rust_thread_call__lambda_at_program_thread_pool_cpp_185_15__>(offset_of_field!(std___cpp2rust_thread_call__lambda_at_program_thread_pool_cpp_185_15__, __base))), )
        },
    };
    pub fn run_virtual(
        this: LvalueRef<std___cpp2rust_thread_call__lambda_at_program_thread_pool_cpp_185_15__>,
    ) {
        std___cpp2rust_thread_main::run_virtual(LvalueRef::bind(
            (this.as_pointer()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
}
impl Upcast<std___cpp2rust_thread_main>
    for std___cpp2rust_thread_call__lambda_at_program_thread_pool_cpp_185_15__
{
    fn upcast(
        __p: Ptr<std___cpp2rust_thread_call__lambda_at_program_thread_pool_cpp_185_15__>,
    ) -> Ptr<std___cpp2rust_thread_main> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std___cpp2rust_thread_call__lambda_at_program_thread_pool_cpp_185_15__>
    for std___cpp2rust_thread_main
{
    fn downcast(
        __p: Ptr<std___cpp2rust_thread_main>,
    ) -> Ptr<std___cpp2rust_thread_call__lambda_at_program_thread_pool_cpp_185_15__> {
        (__p).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_thread_call__lambda_at_program_thread_pool_cpp_185_15__>(offset_of_field!(std___cpp2rust_thread_call__lambda_at_program_thread_pool_cpp_185_15__, __base)))
    }
}
impl Polymorphic for std___cpp2rust_thread_call__lambda_at_program_thread_pool_cpp_185_15__ {
    fn dynamic_cast<__D: 'static>(
        __p: Ptr<std___cpp2rust_thread_call__lambda_at_program_thread_pool_cpp_185_15__>,
    ) -> Ptr<__D> {
        if __p.is_null() {
            return Ptr::null();
        }
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__cast;
        __f(__p.clone(), ::std::any::TypeId::of::<__D>())
            .map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap())
    }
}
impl std___cpp2rust_thread_call__lambda_at_program_thread_pool_cpp_185_15__ {
    fn delete_virtual(
        __p: Ptr<std___cpp2rust_thread_call__lambda_at_program_thread_pool_cpp_185_15__>,
    ) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std___cpp2rust_thread_call__lambda_at_program_thread_pool_cpp_185_15__ {
    fn destroy_virtual(
        this: LvalueRef<std___cpp2rust_thread_call__lambda_at_program_thread_pool_cpp_185_15__>,
    ) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std___cpp2rust_thread_call__lambda_at_program_thread_pool_cpp_185_15__ {
    pub fn run(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        ({
            std___cpp2rust_thread_call__lambda_at_program_thread_pool_cpp_185_15__::call_3(
                LvalueRef::bind(this.clone()),
                <std___cpp2rust_indices__>::default(),
            )
        });
    }
    pub fn constructor_3(
        this: Ptr<Self>,
        _a0: LvalueRef<
            Const<std___cpp2rust_thread_call__lambda_at_program_thread_pool_cpp_185_15__>,
        >,
    ) {
        let _a0 = _a0.const_cast();
        std___cpp2rust_thread_main::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(
            &std___cpp2rust_thread_call__lambda_at_program_thread_pool_cpp_185_15__::__VTABLE_0,
        ));
        field!(this, f_).write((*_a0.upgrade().deref()).f_.copy_from());
        field!(this, args_).write(_a0.with(|__s| __s.args_));
    }
    pub fn constructor_4(
        this: Ptr<Self>,
        _a0: RvalueRef<std___cpp2rust_thread_call__lambda_at_program_thread_pool_cpp_185_15__>,
    ) {
        let _a0 = _a0.as_pointer();
        std___cpp2rust_thread_main::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(
            &std___cpp2rust_thread_call__lambda_at_program_thread_pool_cpp_185_15__::__VTABLE_0,
        ));
        field!(this, f_).write((*_a0.upgrade().deref()).f_.move_from());
        field!(this, args_).write({ (*_a0.upgrade().deref()).args_ });
    }
    fn call_3(this: LvalueRef<Self>, mut _a0: std___cpp2rust_indices__) {
        let this = this.as_pointer();
        ({ __invoke_17(RvalueRef::bind(field_ptr!(this, f_))) });
    }
}
pub fn __cpp2rust_run_thread_115(mut main: AnyPtr) -> AnyPtr {
    object!(owner, std_unique_ptr_std___cpp2rust_thread_main__std_default_delete_std___cpp2rust_thread_main__::constructor_3_1(main .reinterpret_cast::<std___cpp2rust_thread_main>() ));
    ({
        std___cpp2rust_thread_main::run_virtual(LvalueRef::bind(
            ({
                std_unique_ptr_std___cpp2rust_thread_main__std_default_delete_std___cpp2rust_thread_main__ :: operator_arrow ( LvalueRef::bind(owner .as_pointer() ) , )
            }),
        ))
    });
    return AnyPtr::default();
}
impl std_thread {
    pub fn constructor_2_1(this: Ptr<Self>, f: RvalueRef<FnPtr<fn()>>) {
        let f = f.as_pointer();
        field!(this, id_).write(<std_thread_id>::default());
        object!(main, std_unique_ptr_std___cpp2rust_thread_main__std_default_delete_std___cpp2rust_thread_main__::constructor_3_1(({ let __p = Ptr::alloc(<std___cpp2rust_thread_call__lambda_at_program_thread_pool_cpp_33_24__  as ZeroInitialization>::zero_init()); std___cpp2rust_thread_call__lambda_at_program_thread_pool_cpp_33_24__::constructor_1_1(__p.clone(), RvalueRef::bind((f ).clone() )) ;
__p } ).map_non_null(|__p| field_ptr!(__p, __base)) ));
        ({
            __cpp2rust_check_thread_104 ( libcc2rs::c_pthread_create((( field_ptr!(field_ptr!(this , id_) , thread_) ) ), (Ptr::<PthreadAttr>::null() ), (FnPtr::<fn(AnyPtr ,) -> AnyPtr >::new(__cpp2rust_run_thread_115) ), ((( { std_unique_ptr_std___cpp2rust_thread_main__std_default_delete_std___cpp2rust_thread_main__::get ( LvalueRef::bind(main .as_pointer() ) , ) } ) ).to_any() )) , )
        });
        ({
            std_unique_ptr_std___cpp2rust_thread_main__std_default_delete_std___cpp2rust_thread_main__::release ( LvalueRef::bind(main .as_pointer() ) , )
        });
    }
}
impl std_thread {
    pub fn constructor_2_2(this: Ptr<Self>, f: RvalueRef<FnPtr<fn()>>) {
        let f = f.as_pointer();
        field!(this, id_).write(<std_thread_id>::default());
        object!(main, std_unique_ptr_std___cpp2rust_thread_main__std_default_delete_std___cpp2rust_thread_main__::constructor_3_1(({ let __p = Ptr::alloc(<std___cpp2rust_thread_call__lambda_at_program_thread_pool_cpp_147_20__  as ZeroInitialization>::zero_init()); std___cpp2rust_thread_call__lambda_at_program_thread_pool_cpp_147_20__::constructor_1_1(__p.clone(), RvalueRef::bind((f ).clone() )) ;
__p } ).map_non_null(|__p| field_ptr!(__p, __base)) ));
        ({
            __cpp2rust_check_thread_104 ( libcc2rs::c_pthread_create((( field_ptr!(field_ptr!(this , id_) , thread_) ) ), (Ptr::<PthreadAttr>::null() ), (FnPtr::<fn(AnyPtr ,) -> AnyPtr >::new(__cpp2rust_run_thread_115) ), ((( { std_unique_ptr_std___cpp2rust_thread_main__std_default_delete_std___cpp2rust_thread_main__::get ( LvalueRef::bind(main .as_pointer() ) , ) } ) ).to_any() )) , )
        });
        ({
            std_unique_ptr_std___cpp2rust_thread_main__std_default_delete_std___cpp2rust_thread_main__::release ( LvalueRef::bind(main .as_pointer() ) , )
        });
    }
}
impl std_thread {
    pub fn constructor_2_3(this: Ptr<Self>, f: RvalueRef<FnPtr<fn()>>) {
        let f = f.as_pointer();
        field!(this, id_).write(<std_thread_id>::default());
        object!(main, std_unique_ptr_std___cpp2rust_thread_main__std_default_delete_std___cpp2rust_thread_main__::constructor_3_1(({ let __p = Ptr::alloc(<std___cpp2rust_thread_call__lambda_at_program_thread_pool_cpp_163_21__  as ZeroInitialization>::zero_init()); std___cpp2rust_thread_call__lambda_at_program_thread_pool_cpp_163_21__::constructor_1_1(__p.clone(), RvalueRef::bind((f ).clone() )) ;
__p } ).map_non_null(|__p| field_ptr!(__p, __base)) ));
        ({
            __cpp2rust_check_thread_104 ( libcc2rs::c_pthread_create((( field_ptr!(field_ptr!(this , id_) , thread_) ) ), (Ptr::<PthreadAttr>::null() ), (FnPtr::<fn(AnyPtr ,) -> AnyPtr >::new(__cpp2rust_run_thread_115) ), ((( { std_unique_ptr_std___cpp2rust_thread_main__std_default_delete_std___cpp2rust_thread_main__::get ( LvalueRef::bind(main .as_pointer() ) , ) } ) ).to_any() )) , )
        });
        ({
            std_unique_ptr_std___cpp2rust_thread_main__std_default_delete_std___cpp2rust_thread_main__::release ( LvalueRef::bind(main .as_pointer() ) , )
        });
    }
}
impl std_thread {
    pub fn constructor_2_4(this: Ptr<Self>, f: RvalueRef<FnPtr<fn()>>) {
        let f = f.as_pointer();
        field!(this, id_).write(<std_thread_id>::default());
        object!(main, std_unique_ptr_std___cpp2rust_thread_main__std_default_delete_std___cpp2rust_thread_main__::constructor_3_1(({ let __p = Ptr::alloc(<std___cpp2rust_thread_call__lambda_at_program_thread_pool_cpp_185_15__  as ZeroInitialization>::zero_init()); std___cpp2rust_thread_call__lambda_at_program_thread_pool_cpp_185_15__::constructor_1_1(__p.clone(), RvalueRef::bind((f ).clone() )) ;
__p } ).map_non_null(|__p| field_ptr!(__p, __base)) ));
        ({
            __cpp2rust_check_thread_104 ( libcc2rs::c_pthread_create((( field_ptr!(field_ptr!(this , id_) , thread_) ) ), (Ptr::<PthreadAttr>::null() ), (FnPtr::<fn(AnyPtr ,) -> AnyPtr >::new(__cpp2rust_run_thread_115) ), ((( { std_unique_ptr_std___cpp2rust_thread_main__std_default_delete_std___cpp2rust_thread_main__::get ( LvalueRef::bind(main .as_pointer() ) , ) } ) ).to_any() )) , )
        });
        ({
            std_unique_ptr_std___cpp2rust_thread_main__std_default_delete_std___cpp2rust_thread_main__::release ( LvalueRef::bind(main .as_pointer() ) , )
        });
    }
}
impl std_thread {
    pub fn constructor_2_5(
        this: Ptr<Self>,
        f: RvalueRef<MemberFunctionPointer< FnPtr<fn(LvalueRef<std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43___ >,)> > >,
        args: RvalueRef<Ptr< std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43___ > >,
    ) {
        let f = f.as_pointer();
        let args = args.as_pointer();
        field!(this, id_).write(<std_thread_id>::default());
        object!(main, std_unique_ptr_std___cpp2rust_thread_main__std_default_delete_std___cpp2rust_thread_main__::constructor_3_1(({ let __p = Ptr::alloc(<std___cpp2rust_thread_call_void__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____ptr_____std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____ptr_  as ZeroInitialization>::zero_init()); std___cpp2rust_thread_call_void__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____ptr_____std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43____ptr_::constructor_1_1(__p.clone(), RvalueRef::bind((f ).clone() ), RvalueRef::bind((args ).clone() )) ;
__p } ).map_non_null(|__p| field_ptr!(__p, __base)) ));
        ({
            __cpp2rust_check_thread_104 ( libcc2rs::c_pthread_create((( field_ptr!(field_ptr!(this , id_) , thread_) ) ), (Ptr::<PthreadAttr>::null() ), (FnPtr::<fn(AnyPtr ,) -> AnyPtr >::new(__cpp2rust_run_thread_115) ), ((( { std_unique_ptr_std___cpp2rust_thread_main__std_default_delete_std___cpp2rust_thread_main__::get ( LvalueRef::bind(main .as_pointer() ) , ) } ) ).to_any() )) , )
        });
        ({
            std_unique_ptr_std___cpp2rust_thread_main__std_default_delete_std___cpp2rust_thread_main__::release ( LvalueRef::bind(main .as_pointer() ) , )
        });
    }
}
impl std_thread {
    pub fn constructor_2_6(
        this: Ptr<Self>,
        f: RvalueRef<MemberFunctionPointer< FnPtr<fn(LvalueRef<std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46___ >,)> > >,
        args: RvalueRef<Ptr< std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46___ > >,
    ) {
        let f = f.as_pointer();
        let args = args.as_pointer();
        field!(this, id_).write(<std_thread_id>::default());
        object!(main, std_unique_ptr_std___cpp2rust_thread_main__std_default_delete_std___cpp2rust_thread_main__::constructor_3_1(({ let __p = Ptr::alloc(<std___cpp2rust_thread_call_void__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____ptr_____std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____ptr_  as ZeroInitialization>::zero_init()); std___cpp2rust_thread_call_void__std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____ptr_____std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46____ptr_::constructor_1_1(__p.clone(), RvalueRef::bind((f ).clone() ), RvalueRef::bind((args ).clone() )) ;
__p } ).map_non_null(|__p| field_ptr!(__p, __base)) ));
        ({
            __cpp2rust_check_thread_104 ( libcc2rs::c_pthread_create((( field_ptr!(field_ptr!(this , id_) , thread_) ) ), (Ptr::<PthreadAttr>::null() ), (FnPtr::<fn(AnyPtr ,) -> AnyPtr >::new(__cpp2rust_run_thread_115) ), ((( { std_unique_ptr_std___cpp2rust_thread_main__std_default_delete_std___cpp2rust_thread_main__::get ( LvalueRef::bind(main .as_pointer() ) , ) } ) ).to_any() )) , )
        });
        ({
            std_unique_ptr_std___cpp2rust_thread_main__std_default_delete_std___cpp2rust_thread_main__::release ( LvalueRef::bind(main .as_pointer() ) , )
        });
    }
}
pub fn operator_eq_116(mut a: std_thread_id, mut b: std_thread_id) -> bool {
    return (a.thread_ == b.thread_);
}
pub fn operator_cmp_117(mut a: std_thread_id, mut b: std_thread_id) -> libcc2rs::StrongOrdering {
    return libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(&(a.thread_), &(b.thread_)));
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_thread_id {
    #[offset(0)]
    thread_: u64,
}
impl std_thread_id {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_2(this: Ptr<Self>, mut thread: u64) {
        field!(this, thread_).write(thread);
    }
}
impl Default for std_thread_id {
    fn default() -> Self {
        { std_thread_id { thread_: 0_u64 } }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
#[byte_size(8)]
pub struct std_thread {
    #[offset(0)]
    #[byte_size(8)]
    id_: std_thread_id,
}
impl std_thread {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_4(this: Ptr<Self>, other: RvalueRef<std_thread>) {
        let other = other.as_pointer();
        field!(this, id_).write(<std_thread_id>::default());
        ({
            std_thread::swap(
                LvalueRef::bind(this.clone()),
                LvalueRef::bind((other).clone()),
            )
        });
    }
    pub fn swap(this: LvalueRef<Self>, other: LvalueRef<std_thread>) {
        let this = this.as_pointer();
        let other = other.as_pointer();
        swap(
            (field_ptr!(this, id_)).bind_lvalue(),
            (field_ptr!(other, id_)).bind_lvalue(),
        );
    }
    pub fn joinable(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return !({ operator_eq_116(this.with(|__s| __s.id_), <std_thread_id>::default()) });
    }
    pub fn join(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        ({
            __cpp2rust_check_thread_104(
                if ({ std_thread::joinable(LvalueRef::bind(this.clone())) }) {
                    libcc2rs::c_pthread_join(
                        (this.with(|__s| __s.id_.thread_)),
                        (Ptr::<AnyPtr>::null()),
                    )
                } else {
                    libc::EINVAL
                },
            )
        });
        let __rhs = <std_thread_id>::default();
        field!(this, id_).write(__rhs);
    }
    pub fn detach(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        ({
            __cpp2rust_check_thread_104(
                if ({ std_thread::joinable(LvalueRef::bind(this.clone())) }) {
                    libcc2rs::c_pthread_detach((this.with(|__s| __s.id_.thread_)))
                } else {
                    libc::EINVAL
                },
            )
        });
        let __rhs = <std_thread_id>::default();
        field!(this, id_).write(__rhs);
    }
    pub fn get_id(this: LvalueRef<Const<Self>>) -> std_thread_id {
        let this = this.const_cast();
        return this.with(|__s| __s.id_);
    }
    pub fn native_handle(this: LvalueRef<Self>) -> u64 {
        let this = this.as_pointer();
        return this.with(|__s| __s.id_.thread_);
    }
    pub fn hardware_concurrency() -> u32 {
        return ((libcc2rs::c_sysconf(((84_u32) as i32))) as u32);
    }
}
impl Destructible for std_thread {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        if ({ std_thread::joinable(LvalueRef::bind(this.clone())) }) {
            libcc2rs::terminate();
        }
    }
}
impl MoveAssignable for std_thread {
    fn move_assign(this: LvalueRef<Self>, other: RvalueRef<std_thread>) -> LvalueRef<std_thread> {
        let this = this.as_pointer();
        let other = other.as_pointer();
        if ({ std_thread::joinable(LvalueRef::bind(this.clone())) }) {
            libcc2rs::terminate();
        }
        ({
            std_thread::swap(
                LvalueRef::bind(this.clone()),
                LvalueRef::bind((other).clone()),
            )
        });
        return LvalueRef::bind((this).clone());
    }
}
impl Default for std_thread {
    fn default() -> Self {
        {
            std_thread {
                id_: <std_thread_id>::default(),
            }
        }
    }
}
pub type std_cv_status = i32;
pub const std_cv_status_no_timeout: std_cv_status = 0;
pub const std_cv_status_timeout: std_cv_status = 1;
#[derive(TypeTraits, CppRecord)]
#[byte_size(48)]
pub struct std_condition_variable {
    #[offset(0)]
    #[byte_size(48)]
    cond_: PthreadCond,
}
impl std_condition_variable {
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, cond_).write(Default::default());
    }
    pub fn notify_one(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        libcc2rs::c_pthread_cond_signal((field_ptr!(this, cond_)));
    }
    pub fn notify_all(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        libcc2rs::c_pthread_cond_broadcast((field_ptr!(this, cond_)));
    }
    pub fn wait(this: LvalueRef<Self>, lock: LvalueRef<std_unique_lock_std_mutex_>) {
        let this = this.as_pointer();
        let lock = lock.as_pointer();
        libcc2rs::c_pthread_cond_wait(
            (field_ptr!(this, cond_)),
            ({
                std_mutex::native_handle(LvalueRef::bind(
                    ({ std_unique_lock_std_mutex_::mutex(LvalueRef::bind((lock).clone())) }),
                ))
            }),
        );
    }
    pub fn native_handle(this: LvalueRef<Self>) -> Ptr<PthreadCond> {
        let this = this.as_pointer();
        return (field_ptr!(this, cond_));
    }
    pub fn wait_8_class__lambda_at_program_thread_pool_cpp_38_25_(
        this: LvalueRef<Self>,
        lock: LvalueRef<std_unique_lock_std_mutex_>,
        predicate: FnPtr<fn() -> bool>,
    ) {
        let this = this.as_pointer();
        let lock = lock.as_pointer();
        let predicate: Value<FnPtr<fn() -> bool>> = Rc::new(RefCell::new(predicate));
        'loop_: while !({ (*predicate.borrow()).call() }) {
            ({
                std_condition_variable::wait(
                    LvalueRef::bind(this.clone()),
                    LvalueRef::bind((lock).clone()),
                )
            });
        }
    }
    pub fn wait_8_class__lambda_at_program_thread_pool_cpp_92_17_(
        this: LvalueRef<Self>,
        lock: LvalueRef<std_unique_lock_std_mutex_>,
        predicate: FnPtr<fn() -> bool>,
    ) {
        let this = this.as_pointer();
        let lock = lock.as_pointer();
        let predicate: Value<FnPtr<fn() -> bool>> = Rc::new(RefCell::new(predicate));
        'loop_: while !({ (*predicate.borrow()).call() }) {
            ({
                std_condition_variable::wait(
                    LvalueRef::bind(this.clone()),
                    LvalueRef::bind((lock).clone()),
                )
            });
        }
    }
    pub fn wait_until_9_struct_std_chrono_steady_clock_class_std_chrono_duration_long__struct_std_ratio_1__1000000000___(
        this: LvalueRef<Self>,
        lock: LvalueRef<std_unique_lock_std_mutex_>,
        time: LvalueRef<Const<std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___ >>,
    ) -> std_cv_status {
        let this = this.as_pointer();
        let lock = lock.as_pointer();
        let time = time.const_cast();
        let end: Value<libcc2rs::Timespec> = Rc::new(RefCell::new(
            ({ __cpp2rust_system_time_105(LvalueRef::bind((time).clone())) }),
        ));
        libcc2rs::c_pthread_cond_timedwait(
            (field_ptr!(this, cond_)),
            ({
                std_mutex::native_handle(LvalueRef::bind(
                    ({ std_unique_lock_std_mutex_::mutex(LvalueRef::bind((lock).clone())) }),
                ))
            }),
            (end.as_pointer()),
        );
        return if {
            temporary!(__tmp_68: Value<std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            libcc2rs::is_lt(
                ({
                    temporary!(
                        __tmp_68 = Rc::new(RefCell::new(({ std_chrono_steady_clock::now() })))
                    );
                    operator_cmp_40(
                        LvalueRef::bind(__tmp_68.as_pointer()),
                        LvalueRef::bind((time).clone()),
                    )
                }),
            )
        } {
            std_cv_status_no_timeout
        } else {
            std_cv_status_timeout
        };
    }
}
impl Destructible for std_condition_variable {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        0;
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
#[byte_size(8)]
pub struct std_bad_function_call {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std_exception,
}
impl std_bad_function_call {
    const __VTABLE_0: std_exception_VTable = std_exception_VTable {
        __type: TypeInfo::of::<std_bad_function_call>(c"St17bad_function_call"),
        __cast: |__this, __type| {
            let __p = (__this).derived_ptr::<std_bad_function_call>(offset_of_field!(
                std_bad_function_call,
                __base
            ));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<std_bad_function_call>() {
                return Some(Box::new(__p.clone()));
            }
            if __type == ::std::any::TypeId::of::<std_exception>() {
                return Some(Box::new(
                    (__p).map_non_null(|__p| field_ptr!(__p, __base)).clone(),
                ));
            }
            None
        },
        __delete: |__this| {
            let __p = (__this).derived_ptr::<std_bad_function_call>(offset_of_field!(
                std_bad_function_call,
                __base
            ));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = (__this).derived_ptr::<std_bad_function_call>(offset_of_field!(
                std_bad_function_call,
                __base
            ));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        what: |__this| {
            std_bad_function_call::what(LvalueRef::bind(
                (__this.const_cast()).derived_ptr::<std_bad_function_call>(offset_of_field!(
                    std_bad_function_call,
                    __base
                )),
            ))
        },
    };
    pub fn what_virtual(this: LvalueRef<Const<std_bad_function_call>>) -> Ptr<i8> {
        std_exception::what_virtual(LvalueRef::bind(
            (this.const_cast()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
}
impl Upcast<std_exception> for std_bad_function_call {
    fn upcast(__p: Ptr<std_bad_function_call>) -> Ptr<std_exception> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std_bad_function_call> for std_exception {
    fn downcast(__p: Ptr<std_exception>) -> Ptr<std_bad_function_call> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std_bad_function_call>(offset_of_field!(
                std_bad_function_call,
                __base
            ))
        })
    }
}
impl Polymorphic for std_bad_function_call {
    fn dynamic_cast<__D: 'static>(__p: Ptr<std_bad_function_call>) -> Ptr<__D> {
        if __p.is_null() {
            return Ptr::null();
        }
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__cast;
        __f(__p.clone(), ::std::any::TypeId::of::<__D>())
            .map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap())
    }
}
impl std_bad_function_call {
    fn delete_virtual(__p: Ptr<std_bad_function_call>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std_bad_function_call {
    fn destroy_virtual(this: LvalueRef<std_bad_function_call>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std_bad_function_call {
    pub fn what(this: LvalueRef<Const<Self>>) -> Ptr<i8> {
        let this = this.const_cast();
        return Ptr::<i8>::from_string_literal(b"bad_function_call");
    }
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<std_bad_function_call>>) {
        let _a0 = _a0.const_cast();
        std_exception::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(this, __base), __vptr).write(VPtr::new(&std_bad_function_call::__VTABLE_0));
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<std_bad_function_call>) {
        let _a0 = _a0.as_pointer();
        std_exception::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(this, __base), __vptr).write(VPtr::new(&std_bad_function_call::__VTABLE_0));
    }
    pub fn constructor_1(this: Ptr<Self>) {
        std_exception::constructor_1(field_ptr!(this, __base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(this, __base), __vptr).write(VPtr::new(&std_bad_function_call::__VTABLE_0));
    }
}
impl std_function_void____ {
    pub fn constructor_5_1(this: Ptr<Self>, f: RvalueRef<FnPtr<fn()>>) {
        let f = f.as_pointer();
        field!(this, callable_).write(
            ({
                std_function_void____::make_17_class__lambda_at_program_thread_pool_cpp_58_18_(
                    RvalueRef::bind((f).clone()),
                )
            }),
        );
    }
}
impl std_function_void____ {
    pub fn constructor_5_2(this: Ptr<Self>, f: RvalueRef<FnPtr<fn()>>) {
        let f = f.as_pointer();
        field!(this, callable_).write(
            ({
                std_function_void____::make_17_class__lambda_at_program_thread_pool_cpp_58_18__2(
                    RvalueRef::bind((f).clone()),
                )
            }),
        );
    }
}
impl std_function_void____ {
    pub fn constructor_5_3(this: Ptr<Self>, f: RvalueRef<FnPtr<fn()>>) {
        let f = f.as_pointer();
        field!(this, callable_).write(
            ({
                std_function_void____::make_17_class__lambda_at_program_thread_pool_cpp_58_18__3(
                    RvalueRef::bind((f).clone()),
                )
            }),
        );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord)]
#[byte_size(8)]
pub struct std_function_void____ {
    #[offset(0)]
    #[byte_size(8)]
    callable_: Ptr<std___cpp2rust_callable_base_void_>,
}
impl std_function_void____ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_3(this: Ptr<Self>, other: LvalueRef<Const<std_function_void____>>) {
        let other = other.const_cast();
        field!(this, callable_).write(Ptr::<std___cpp2rust_callable_base_void_>::null());
        if !((other.with(|__s| __s.callable_.clone())).is_null()) {
            let __rhs = ({
                std___cpp2rust_callable_base_void_::clone_virtual(LvalueRef::bind(
                    other.with(|__s| __s.callable_.clone()),
                ))
            });
            field!(this, callable_).write(__rhs);
        }
    }
    pub fn constructor_4(this: Ptr<Self>, other: RvalueRef<std_function_void____>) {
        let other = other.as_pointer();
        field!(this, callable_).write(other.with(|__s| __s.callable_.clone()));
        field!(other, callable_).write(Ptr::<std___cpp2rust_callable_base_void_>::null());
    }
    pub fn operator_call(this: LvalueRef<Const<Self>>) {
        let this = this.const_cast();
        if (this.with(|__s| __s.callable_.clone())).is_null() {
            ({ throwing___throw_bad_function_call_118() });
        }
        ({
            std___cpp2rust_callable_base_void_::call_virtual(LvalueRef::bind(
                this.with(|__s| __s.callable_.clone()),
            ))
        });
        return;
    }
    fn make_17_class__lambda_at_program_thread_pool_cpp_58_18_(
        f: RvalueRef<FnPtr<fn()>>,
    ) -> Ptr<std___cpp2rust_callable_base_void_> {
        let f = f.as_pointer();
        {}
        return ({ let __p = Ptr::alloc(<std___cpp2rust_callable__lambda_at_program_thread_pool_cpp_58_18___void_  as ZeroInitialization>::zero_init()); std___cpp2rust_callable__lambda_at_program_thread_pool_cpp_58_18___void_::constructor_2(__p.clone(), RvalueRef::bind((f ).clone() )) ;
__p } ).map_non_null(|__p| field_ptr!(__p, __base)) ;
    }
    fn make_17_class__lambda_at_program_thread_pool_cpp_58_18__2(
        f: RvalueRef<FnPtr<fn()>>,
    ) -> Ptr<std___cpp2rust_callable_base_void_> {
        let f = f.as_pointer();
        {}
        return ({ let __p = Ptr::alloc(<std___cpp2rust_callable__lambda_at_program_thread_pool_cpp_58_18___void__2  as ZeroInitialization>::zero_init()); std___cpp2rust_callable__lambda_at_program_thread_pool_cpp_58_18___void__2::constructor_2(__p.clone(), RvalueRef::bind((f ).clone() )) ;
__p } ).map_non_null(|__p| field_ptr!(__p, __base)) ;
    }
    fn make_17_class__lambda_at_program_thread_pool_cpp_58_18__3(
        f: RvalueRef<FnPtr<fn()>>,
    ) -> Ptr<std___cpp2rust_callable_base_void_> {
        let f = f.as_pointer();
        {}
        return ({ let __p = Ptr::alloc(<std___cpp2rust_callable__lambda_at_program_thread_pool_cpp_58_18___void__3  as ZeroInitialization>::zero_init()); std___cpp2rust_callable__lambda_at_program_thread_pool_cpp_58_18___void__3::constructor_2(__p.clone(), RvalueRef::bind((f ).clone() )) ;
__p } ).map_non_null(|__p| field_ptr!(__p, __base)) ;
    }
}
impl Destructible for std_function_void____ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            let __p = this.with(|__s| __s.callable_.clone());
            if !__p.is_null() {
                let __p = __p.clone();
                let __f = __p.with(|__s| __s.__vptr).get().__delete;
                __f(__p);
            }
        };
    }
}
impl CopyAssignable for std_function_void____ {
    fn copy_assign(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_function_void____>>,
    ) -> LvalueRef<std_function_void____> {
        let this = this.as_pointer();
        let other = other.const_cast();
        if (this != (other)) {
            {
                let __p = this.with(|__s| __s.callable_.clone());
                if !__p.is_null() {
                    let __p = __p.clone();
                    let __f = __p.with(|__s| __s.__vptr).get().__delete;
                    __f(__p);
                }
            };
            field!(this, callable_).write(Ptr::<std___cpp2rust_callable_base_void_>::null());
            if !((other.with(|__s| __s.callable_.clone())).is_null()) {
                let __rhs = ({
                    std___cpp2rust_callable_base_void_::clone_virtual(LvalueRef::bind(
                        other.with(|__s| __s.callable_.clone()),
                    ))
                });
                field!(this, callable_).write(__rhs);
            }
        }
        return LvalueRef::bind((this).clone());
    }
}
impl MoveAssignable for std_function_void____ {
    fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<std_function_void____>,
    ) -> LvalueRef<std_function_void____> {
        let this = this.as_pointer();
        let other = other.as_pointer();
        if (this != (other)) {
            {
                let __p = this.with(|__s| __s.callable_.clone());
                if !__p.is_null() {
                    let __p = __p.clone();
                    let __f = __p.with(|__s| __s.__vptr).get().__delete;
                    __f(__p);
                }
            };
            field!(this, callable_).write(other.with(|__s| __s.callable_.clone()));
            field!(other, callable_).write(Ptr::<std___cpp2rust_callable_base_void_>::null());
        }
        return LvalueRef::bind((this).clone());
    }
}
impl Default for std_function_void____ {
    fn default() -> Self {
        {
            std_function_void____ {
                callable_: Ptr::<std___cpp2rust_callable_base_void_>::null(),
            }
        }
    }
}
#[derive(TypeTraits, CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(8)]
pub struct std___cpp2rust_callable_base_void_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __vptr: VPtr<std___cpp2rust_callable_base_void__VTable>,
}
pub struct std___cpp2rust_callable_base_void__VTable {
    pub __type: TypeInfo,
    pub __cast: fn(
        Ptr<std___cpp2rust_callable_base_void_>,
        ::std::any::TypeId,
    ) -> Option<Box<dyn ::std::any::Any>>,
    pub __delete: fn(Ptr<std___cpp2rust_callable_base_void_>),
    pub __destroy: fn(Ptr<std___cpp2rust_callable_base_void_>),
    pub call: fn(LvalueRef<std___cpp2rust_callable_base_void_>),
    pub clone: fn(
        LvalueRef<Const<std___cpp2rust_callable_base_void_>>,
    ) -> Ptr<std___cpp2rust_callable_base_void_>,
    pub type_:
        fn(LvalueRef<Const<std___cpp2rust_callable_base_void_>>) -> LvalueRef<Const<std_type_info>>,
}
impl std___cpp2rust_callable_base_void_ {
    const __VTABLE_0: std___cpp2rust_callable_base_void__VTable =
        std___cpp2rust_callable_base_void__VTable {
            __type: TypeInfo::of::<std___cpp2rust_callable_base_void_>(
                c"St24__cpp2rust_callable_baseIvJEE",
            ),
            __cast: |__this, __type| {
                let __p = __this;
                if __type == ::std::any::TypeId::of::<()>() {
                    return Some(Box::new(__p.to_any().clone()));
                }
                if __type == ::std::any::TypeId::of::<std___cpp2rust_callable_base_void_>() {
                    return Some(Box::new(__p.clone()));
                }
                None
            },
            __delete: |_| pure_virtual_call(),
            __destroy: |_| pure_virtual_call(),
            call: |__this| pure_virtual_call(),
            clone: |__this| pure_virtual_call(),
            type_: |__this| pure_virtual_call(),
        };
    pub fn call_virtual(this: LvalueRef<std___cpp2rust_callable_base_void_>) {
        let __f = this.as_pointer().with(|__s| __s.__vptr).get().call;
        __f(this)
    }
    pub fn clone_virtual(
        this: LvalueRef<Const<std___cpp2rust_callable_base_void_>>,
    ) -> Ptr<std___cpp2rust_callable_base_void_> {
        let __f = this.const_cast().with(|__s| __s.__vptr).get().clone;
        __f(this)
    }
    pub fn type__virtual(
        this: LvalueRef<Const<std___cpp2rust_callable_base_void_>>,
    ) -> LvalueRef<Const<std_type_info>> {
        let __f = this.const_cast().with(|__s| __s.__vptr).get().type_;
        __f(this)
    }
}
impl Polymorphic for std___cpp2rust_callable_base_void_ {
    fn dynamic_cast<__D: 'static>(__p: Ptr<std___cpp2rust_callable_base_void_>) -> Ptr<__D> {
        if __p.is_null() {
            return Ptr::null();
        }
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__cast;
        __f(__p.clone(), ::std::any::TypeId::of::<__D>())
            .map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap())
    }
}
impl std___cpp2rust_callable_base_void_ {
    fn delete_virtual(__p: Ptr<std___cpp2rust_callable_base_void_>) {
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std___cpp2rust_callable_base_void_ {
    fn destroy_virtual(this: LvalueRef<std___cpp2rust_callable_base_void_>) {
        let __p = this.as_pointer();
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std___cpp2rust_callable_base_void_ {
    pub fn constructor_2(
        this: Ptr<Self>,
        _a0: LvalueRef<Const<std___cpp2rust_callable_base_void_>>,
    ) {
        let _a0 = _a0.const_cast();
        field!(this, __vptr).write(VPtr::new(&std___cpp2rust_callable_base_void_::__VTABLE_0));
    }
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, __vptr).write(VPtr::new(&std___cpp2rust_callable_base_void_::__VTABLE_0));
    }
}
impl Destructible for std___cpp2rust_callable_base_void_ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        field!(this, __vptr).write(VPtr::new(&std___cpp2rust_callable_base_void_::__VTABLE_0));
    }
    fn delete_object(this: Ptr<Self>) {
        Self::delete_virtual(this)
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible)]
#[virtual_delete]
#[byte_size(24)]
pub struct std___cpp2rust_callable__lambda_at_program_thread_pool_cpp_58_18___void_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std___cpp2rust_callable_base_void_,
    #[offset(8)]
    #[byte_size(16)]
    f_: FnPtr<fn()>,
}
impl std___cpp2rust_callable__lambda_at_program_thread_pool_cpp_58_18___void_ {
    const __VTABLE_0: std___cpp2rust_callable_base_void__VTable = std___cpp2rust_callable_base_void__VTable {__type: TypeInfo::of::<std___cpp2rust_callable__lambda_at_program_thread_pool_cpp_58_18___void_>(c"St19__cpp2rust_callableIZN4Pool6submitIZ4mainE3$_0JRiiEEESt6futureINSt13invoke_resultIT_JDpT0_EE4typeEEOS6_DpOS7_EUlvE_vJEE"),__cast: |__this, __type|  { let __p = (__this).derived_ptr::<std___cpp2rust_callable__lambda_at_program_thread_pool_cpp_58_18___void_>(offset_of_field!(std___cpp2rust_callable__lambda_at_program_thread_pool_cpp_58_18___void_, __base)); if __type == ::std::any::TypeId::of::<()>() { return Some(Box::new(__p.to_any().clone())); }if __type == ::std::any::TypeId::of::<std___cpp2rust_callable__lambda_at_program_thread_pool_cpp_58_18___void_>() { return Some(Box::new(__p.clone())); }if __type == ::std::any::TypeId::of::<std___cpp2rust_callable_base_void_>() { return Some(Box::new((__p).map_non_null(|__p| field_ptr!(__p, __base)).clone())); } None },__delete: |__this|  { let __p = (__this).derived_ptr::<std___cpp2rust_callable__lambda_at_program_thread_pool_cpp_58_18___void_>(offset_of_field!(std___cpp2rust_callable__lambda_at_program_thread_pool_cpp_58_18___void_, __base)); Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));__p.delete(); },__destroy: |__this|  { let __p = (__this).derived_ptr::<std___cpp2rust_callable__lambda_at_program_thread_pool_cpp_58_18___void_>(offset_of_field!(std___cpp2rust_callable__lambda_at_program_thread_pool_cpp_58_18___void_, __base)); Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) },call: |__this, |  { std___cpp2rust_callable__lambda_at_program_thread_pool_cpp_58_18___void_::call(LvalueRef::bind((__this.as_pointer()).derived_ptr::<std___cpp2rust_callable__lambda_at_program_thread_pool_cpp_58_18___void_>(offset_of_field!(std___cpp2rust_callable__lambda_at_program_thread_pool_cpp_58_18___void_, __base))), ) },clone: |__this, |  { std___cpp2rust_callable__lambda_at_program_thread_pool_cpp_58_18___void_::clone(LvalueRef::bind((__this.const_cast()).derived_ptr::<std___cpp2rust_callable__lambda_at_program_thread_pool_cpp_58_18___void_>(offset_of_field!(std___cpp2rust_callable__lambda_at_program_thread_pool_cpp_58_18___void_, __base))), ) },type_: |__this, |  { std___cpp2rust_callable__lambda_at_program_thread_pool_cpp_58_18___void_::type_(LvalueRef::bind((__this.const_cast()).derived_ptr::<std___cpp2rust_callable__lambda_at_program_thread_pool_cpp_58_18___void_>(offset_of_field!(std___cpp2rust_callable__lambda_at_program_thread_pool_cpp_58_18___void_, __base))), ) },};
    pub fn call_virtual(
        this: LvalueRef<std___cpp2rust_callable__lambda_at_program_thread_pool_cpp_58_18___void_>,
    ) {
        std___cpp2rust_callable_base_void_::call_virtual(LvalueRef::bind(
            (this.as_pointer()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
    pub fn clone_virtual(
        this: LvalueRef<
            Const<std___cpp2rust_callable__lambda_at_program_thread_pool_cpp_58_18___void_>,
        >,
    ) -> Ptr<std___cpp2rust_callable_base_void_> {
        std___cpp2rust_callable_base_void_::clone_virtual(LvalueRef::bind(
            (this.const_cast()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
    pub fn type__virtual(
        this: LvalueRef<
            Const<std___cpp2rust_callable__lambda_at_program_thread_pool_cpp_58_18___void_>,
        >,
    ) -> LvalueRef<Const<std_type_info>> {
        std___cpp2rust_callable_base_void_::type__virtual(LvalueRef::bind(
            (this.const_cast()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
}
impl Upcast<std___cpp2rust_callable_base_void_>
    for std___cpp2rust_callable__lambda_at_program_thread_pool_cpp_58_18___void_
{
    fn upcast(
        __p: Ptr<std___cpp2rust_callable__lambda_at_program_thread_pool_cpp_58_18___void_>,
    ) -> Ptr<std___cpp2rust_callable_base_void_> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std___cpp2rust_callable__lambda_at_program_thread_pool_cpp_58_18___void_>
    for std___cpp2rust_callable_base_void_
{
    fn downcast(
        __p: Ptr<std___cpp2rust_callable_base_void_>,
    ) -> Ptr<std___cpp2rust_callable__lambda_at_program_thread_pool_cpp_58_18___void_> {
        (__p).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_callable__lambda_at_program_thread_pool_cpp_58_18___void_>(offset_of_field!(std___cpp2rust_callable__lambda_at_program_thread_pool_cpp_58_18___void_, __base)))
    }
}
impl Polymorphic for std___cpp2rust_callable__lambda_at_program_thread_pool_cpp_58_18___void_ {
    fn dynamic_cast<__D: 'static>(
        __p: Ptr<std___cpp2rust_callable__lambda_at_program_thread_pool_cpp_58_18___void_>,
    ) -> Ptr<__D> {
        if __p.is_null() {
            return Ptr::null();
        }
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__cast;
        __f(__p.clone(), ::std::any::TypeId::of::<__D>())
            .map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap())
    }
}
impl std___cpp2rust_callable__lambda_at_program_thread_pool_cpp_58_18___void_ {
    fn delete_virtual(
        __p: Ptr<std___cpp2rust_callable__lambda_at_program_thread_pool_cpp_58_18___void_>,
    ) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std___cpp2rust_callable__lambda_at_program_thread_pool_cpp_58_18___void_ {
    fn destroy_virtual(
        this: LvalueRef<std___cpp2rust_callable__lambda_at_program_thread_pool_cpp_58_18___void_>,
    ) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std___cpp2rust_callable__lambda_at_program_thread_pool_cpp_58_18___void_ {
    pub fn constructor_1(this: Ptr<Self>, f: LvalueRef<Const<FnPtr<fn()>>>) {
        let f = f.const_cast();
        std___cpp2rust_callable_base_void_::constructor_1(field_ptr!(this, __base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(this, __base), __vptr).write(VPtr::new(
            &std___cpp2rust_callable__lambda_at_program_thread_pool_cpp_58_18___void_::__VTABLE_0,
        ));
        field!(this, f_).write((*f.upgrade().deref()).copy_from());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, f_)));
            }
        });
    }
    pub fn constructor_2(this: Ptr<Self>, f: RvalueRef<FnPtr<fn()>>) {
        let f = f.as_pointer();
        std___cpp2rust_callable_base_void_::constructor_1(field_ptr!(this, __base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(this, __base), __vptr).write(VPtr::new(
            &std___cpp2rust_callable__lambda_at_program_thread_pool_cpp_58_18___void_::__VTABLE_0,
        ));
        field!(this, f_).write((*f.upgrade().deref()).move_from());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, f_)));
            }
        });
    }
    pub fn call(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            ({ ({ ((*this.upgrade().deref()).f_).clone() }).call() });
            return;
        }
    }
    pub fn clone(this: LvalueRef<Const<Self>>) -> Ptr<std___cpp2rust_callable_base_void_> {
        let this = this.const_cast();
        return ({ let __p = Ptr::alloc(<std___cpp2rust_callable__lambda_at_program_thread_pool_cpp_58_18___void_  as ZeroInitialization>::zero_init()); std___cpp2rust_callable__lambda_at_program_thread_pool_cpp_58_18___void_::constructor_1(__p.clone(), LvalueRef::bind(field_ptr!(this , f_) )) ;
__p } ).map_non_null(|__p| field_ptr!(__p, __base)) ;
    }
    pub fn type_(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<std_type_info>> {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.const_cast();
        return LvalueRef ::bind ( (( { type_info_of_119 ( Ptr::<i8 >::from_string_literal(b"ZN4Pool6submitIZ4mainE3$_0JRiiEEESt6futureINSt13invoke_resultIT_JDpT0_EE4typeEEOS5_DpOS6_EUlvE_" ) , ) } ) ).const_cast() ) ;
    }
    pub fn constructor_4(
        this: Ptr<Self>,
        _a0: LvalueRef<
            Const<std___cpp2rust_callable__lambda_at_program_thread_pool_cpp_58_18___void_>,
        >,
    ) {
        let _a0 = _a0.const_cast();
        std___cpp2rust_callable_base_void_::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(this, __base), __vptr).write(VPtr::new(
            &std___cpp2rust_callable__lambda_at_program_thread_pool_cpp_58_18___void_::__VTABLE_0,
        ));
        field!(this, f_).write((*_a0.upgrade().deref()).f_.copy_from());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, f_)));
            }
        });
    }
    pub fn constructor_5(
        this: Ptr<Self>,
        _a0: RvalueRef<std___cpp2rust_callable__lambda_at_program_thread_pool_cpp_58_18___void_>,
    ) {
        let _a0 = _a0.as_pointer();
        std___cpp2rust_callable_base_void_::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(this, __base), __vptr).write(VPtr::new(
            &std___cpp2rust_callable__lambda_at_program_thread_pool_cpp_58_18___void_::__VTABLE_0,
        ));
        field!(this, f_).write((*_a0.upgrade().deref()).f_.move_from());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, f_)));
            }
        });
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible)]
#[virtual_delete]
#[byte_size(24)]
pub struct std___cpp2rust_callable__lambda_at_program_thread_pool_cpp_58_18___void__2 {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std___cpp2rust_callable_base_void_,
    #[offset(8)]
    #[byte_size(16)]
    f_: FnPtr<fn()>,
}
impl std___cpp2rust_callable__lambda_at_program_thread_pool_cpp_58_18___void__2 {
    const __VTABLE_0: std___cpp2rust_callable_base_void__VTable = std___cpp2rust_callable_base_void__VTable {__type: TypeInfo::of::<std___cpp2rust_callable__lambda_at_program_thread_pool_cpp_58_18___void__2>(c"St19__cpp2rust_callableIZN4Pool6submitIZ4mainE3$_0JEEESt6futureINSt13invoke_resultIT_JDpT0_EE4typeEEOS5_DpOS6_EUlvE_vJEE"),__cast: |__this, __type|  { let __p = (__this).derived_ptr::<std___cpp2rust_callable__lambda_at_program_thread_pool_cpp_58_18___void__2>(offset_of_field!(std___cpp2rust_callable__lambda_at_program_thread_pool_cpp_58_18___void__2, __base)); if __type == ::std::any::TypeId::of::<()>() { return Some(Box::new(__p.to_any().clone())); }if __type == ::std::any::TypeId::of::<std___cpp2rust_callable__lambda_at_program_thread_pool_cpp_58_18___void__2>() { return Some(Box::new(__p.clone())); }if __type == ::std::any::TypeId::of::<std___cpp2rust_callable_base_void_>() { return Some(Box::new((__p).map_non_null(|__p| field_ptr!(__p, __base)).clone())); } None },__delete: |__this|  { let __p = (__this).derived_ptr::<std___cpp2rust_callable__lambda_at_program_thread_pool_cpp_58_18___void__2>(offset_of_field!(std___cpp2rust_callable__lambda_at_program_thread_pool_cpp_58_18___void__2, __base)); Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));__p.delete(); },__destroy: |__this|  { let __p = (__this).derived_ptr::<std___cpp2rust_callable__lambda_at_program_thread_pool_cpp_58_18___void__2>(offset_of_field!(std___cpp2rust_callable__lambda_at_program_thread_pool_cpp_58_18___void__2, __base)); Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) },call: |__this, |  { std___cpp2rust_callable__lambda_at_program_thread_pool_cpp_58_18___void__2::call(LvalueRef::bind((__this.as_pointer()).derived_ptr::<std___cpp2rust_callable__lambda_at_program_thread_pool_cpp_58_18___void__2>(offset_of_field!(std___cpp2rust_callable__lambda_at_program_thread_pool_cpp_58_18___void__2, __base))), ) },clone: |__this, |  { std___cpp2rust_callable__lambda_at_program_thread_pool_cpp_58_18___void__2::clone(LvalueRef::bind((__this.const_cast()).derived_ptr::<std___cpp2rust_callable__lambda_at_program_thread_pool_cpp_58_18___void__2>(offset_of_field!(std___cpp2rust_callable__lambda_at_program_thread_pool_cpp_58_18___void__2, __base))), ) },type_: |__this, |  { std___cpp2rust_callable__lambda_at_program_thread_pool_cpp_58_18___void__2::type_(LvalueRef::bind((__this.const_cast()).derived_ptr::<std___cpp2rust_callable__lambda_at_program_thread_pool_cpp_58_18___void__2>(offset_of_field!(std___cpp2rust_callable__lambda_at_program_thread_pool_cpp_58_18___void__2, __base))), ) },};
    pub fn call_virtual(
        this: LvalueRef<std___cpp2rust_callable__lambda_at_program_thread_pool_cpp_58_18___void__2>,
    ) {
        std___cpp2rust_callable_base_void_::call_virtual(LvalueRef::bind(
            (this.as_pointer()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
    pub fn clone_virtual(
        this: LvalueRef<
            Const<std___cpp2rust_callable__lambda_at_program_thread_pool_cpp_58_18___void__2>,
        >,
    ) -> Ptr<std___cpp2rust_callable_base_void_> {
        std___cpp2rust_callable_base_void_::clone_virtual(LvalueRef::bind(
            (this.const_cast()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
    pub fn type__virtual(
        this: LvalueRef<
            Const<std___cpp2rust_callable__lambda_at_program_thread_pool_cpp_58_18___void__2>,
        >,
    ) -> LvalueRef<Const<std_type_info>> {
        std___cpp2rust_callable_base_void_::type__virtual(LvalueRef::bind(
            (this.const_cast()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
}
impl Upcast<std___cpp2rust_callable_base_void_>
    for std___cpp2rust_callable__lambda_at_program_thread_pool_cpp_58_18___void__2
{
    fn upcast(
        __p: Ptr<std___cpp2rust_callable__lambda_at_program_thread_pool_cpp_58_18___void__2>,
    ) -> Ptr<std___cpp2rust_callable_base_void_> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std___cpp2rust_callable__lambda_at_program_thread_pool_cpp_58_18___void__2>
    for std___cpp2rust_callable_base_void_
{
    fn downcast(
        __p: Ptr<std___cpp2rust_callable_base_void_>,
    ) -> Ptr<std___cpp2rust_callable__lambda_at_program_thread_pool_cpp_58_18___void__2> {
        (__p).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_callable__lambda_at_program_thread_pool_cpp_58_18___void__2>(offset_of_field!(std___cpp2rust_callable__lambda_at_program_thread_pool_cpp_58_18___void__2, __base)))
    }
}
impl Polymorphic for std___cpp2rust_callable__lambda_at_program_thread_pool_cpp_58_18___void__2 {
    fn dynamic_cast<__D: 'static>(
        __p: Ptr<std___cpp2rust_callable__lambda_at_program_thread_pool_cpp_58_18___void__2>,
    ) -> Ptr<__D> {
        if __p.is_null() {
            return Ptr::null();
        }
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__cast;
        __f(__p.clone(), ::std::any::TypeId::of::<__D>())
            .map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap())
    }
}
impl std___cpp2rust_callable__lambda_at_program_thread_pool_cpp_58_18___void__2 {
    fn delete_virtual(
        __p: Ptr<std___cpp2rust_callable__lambda_at_program_thread_pool_cpp_58_18___void__2>,
    ) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std___cpp2rust_callable__lambda_at_program_thread_pool_cpp_58_18___void__2 {
    fn destroy_virtual(
        this: LvalueRef<std___cpp2rust_callable__lambda_at_program_thread_pool_cpp_58_18___void__2>,
    ) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std___cpp2rust_callable__lambda_at_program_thread_pool_cpp_58_18___void__2 {
    pub fn constructor_1(this: Ptr<Self>, f: LvalueRef<Const<FnPtr<fn()>>>) {
        let f = f.const_cast();
        std___cpp2rust_callable_base_void_::constructor_1(field_ptr!(this, __base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(this, __base), __vptr).write(VPtr::new(
            &std___cpp2rust_callable__lambda_at_program_thread_pool_cpp_58_18___void__2::__VTABLE_0,
        ));
        field!(this, f_).write((*f.upgrade().deref()).copy_from());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, f_)));
            }
        });
    }
    pub fn constructor_2(this: Ptr<Self>, f: RvalueRef<FnPtr<fn()>>) {
        let f = f.as_pointer();
        std___cpp2rust_callable_base_void_::constructor_1(field_ptr!(this, __base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(this, __base), __vptr).write(VPtr::new(
            &std___cpp2rust_callable__lambda_at_program_thread_pool_cpp_58_18___void__2::__VTABLE_0,
        ));
        field!(this, f_).write((*f.upgrade().deref()).move_from());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, f_)));
            }
        });
    }
    pub fn call(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            ({ ({ ((*this.upgrade().deref()).f_).clone() }).call() });
            return;
        }
    }
    pub fn clone(this: LvalueRef<Const<Self>>) -> Ptr<std___cpp2rust_callable_base_void_> {
        let this = this.const_cast();
        return ({ let __p = Ptr::alloc(<std___cpp2rust_callable__lambda_at_program_thread_pool_cpp_58_18___void__2  as ZeroInitialization>::zero_init()); std___cpp2rust_callable__lambda_at_program_thread_pool_cpp_58_18___void__2::constructor_1(__p.clone(), LvalueRef::bind(field_ptr!(this , f_) )) ;
__p } ).map_non_null(|__p| field_ptr!(__p, __base)) ;
    }
    pub fn type_(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<std_type_info>> {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.const_cast();
        return LvalueRef ::bind ( (( { type_info_of_119 ( Ptr::<i8 >::from_string_literal(b"ZN4Pool6submitIZ4mainE3$_0JEEESt6futureINSt13invoke_resultIT_JDpT0_EE4typeEEOS4_DpOS5_EUlvE_" ) , ) } ) ).const_cast() ) ;
    }
    pub fn constructor_4(
        this: Ptr<Self>,
        _a0: LvalueRef<
            Const<std___cpp2rust_callable__lambda_at_program_thread_pool_cpp_58_18___void__2>,
        >,
    ) {
        let _a0 = _a0.const_cast();
        std___cpp2rust_callable_base_void_::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(this, __base), __vptr).write(VPtr::new(
            &std___cpp2rust_callable__lambda_at_program_thread_pool_cpp_58_18___void__2::__VTABLE_0,
        ));
        field!(this, f_).write((*_a0.upgrade().deref()).f_.copy_from());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, f_)));
            }
        });
    }
    pub fn constructor_5(
        this: Ptr<Self>,
        _a0: RvalueRef<std___cpp2rust_callable__lambda_at_program_thread_pool_cpp_58_18___void__2>,
    ) {
        let _a0 = _a0.as_pointer();
        std___cpp2rust_callable_base_void_::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(this, __base), __vptr).write(VPtr::new(
            &std___cpp2rust_callable__lambda_at_program_thread_pool_cpp_58_18___void__2::__VTABLE_0,
        ));
        field!(this, f_).write((*_a0.upgrade().deref()).f_.move_from());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, f_)));
            }
        });
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible)]
#[virtual_delete]
#[byte_size(24)]
pub struct std___cpp2rust_callable__lambda_at_program_thread_pool_cpp_58_18___void__3 {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std___cpp2rust_callable_base_void_,
    #[offset(8)]
    #[byte_size(16)]
    f_: FnPtr<fn()>,
}
impl std___cpp2rust_callable__lambda_at_program_thread_pool_cpp_58_18___void__3 {
    const __VTABLE_0: std___cpp2rust_callable_base_void__VTable = std___cpp2rust_callable_base_void__VTable {__type: TypeInfo::of::<std___cpp2rust_callable__lambda_at_program_thread_pool_cpp_58_18___void__3>(c"St19__cpp2rust_callableIZN4Pool6submitIZ4mainE3$_0JRA4_KcNSt7__cxx1112basic_stringIcSt11char_traitsIcESaIcEEEEEESt6futureINSt13invoke_resultIT_JDpT0_EE4typeEEOSE_DpOSF_EUlvE_vJEE"),__cast: |__this, __type|  { let __p = (__this).derived_ptr::<std___cpp2rust_callable__lambda_at_program_thread_pool_cpp_58_18___void__3>(offset_of_field!(std___cpp2rust_callable__lambda_at_program_thread_pool_cpp_58_18___void__3, __base)); if __type == ::std::any::TypeId::of::<()>() { return Some(Box::new(__p.to_any().clone())); }if __type == ::std::any::TypeId::of::<std___cpp2rust_callable__lambda_at_program_thread_pool_cpp_58_18___void__3>() { return Some(Box::new(__p.clone())); }if __type == ::std::any::TypeId::of::<std___cpp2rust_callable_base_void_>() { return Some(Box::new((__p).map_non_null(|__p| field_ptr!(__p, __base)).clone())); } None },__delete: |__this|  { let __p = (__this).derived_ptr::<std___cpp2rust_callable__lambda_at_program_thread_pool_cpp_58_18___void__3>(offset_of_field!(std___cpp2rust_callable__lambda_at_program_thread_pool_cpp_58_18___void__3, __base)); Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));__p.delete(); },__destroy: |__this|  { let __p = (__this).derived_ptr::<std___cpp2rust_callable__lambda_at_program_thread_pool_cpp_58_18___void__3>(offset_of_field!(std___cpp2rust_callable__lambda_at_program_thread_pool_cpp_58_18___void__3, __base)); Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) },call: |__this, |  { std___cpp2rust_callable__lambda_at_program_thread_pool_cpp_58_18___void__3::call(LvalueRef::bind((__this.as_pointer()).derived_ptr::<std___cpp2rust_callable__lambda_at_program_thread_pool_cpp_58_18___void__3>(offset_of_field!(std___cpp2rust_callable__lambda_at_program_thread_pool_cpp_58_18___void__3, __base))), ) },clone: |__this, |  { std___cpp2rust_callable__lambda_at_program_thread_pool_cpp_58_18___void__3::clone(LvalueRef::bind((__this.const_cast()).derived_ptr::<std___cpp2rust_callable__lambda_at_program_thread_pool_cpp_58_18___void__3>(offset_of_field!(std___cpp2rust_callable__lambda_at_program_thread_pool_cpp_58_18___void__3, __base))), ) },type_: |__this, |  { std___cpp2rust_callable__lambda_at_program_thread_pool_cpp_58_18___void__3::type_(LvalueRef::bind((__this.const_cast()).derived_ptr::<std___cpp2rust_callable__lambda_at_program_thread_pool_cpp_58_18___void__3>(offset_of_field!(std___cpp2rust_callable__lambda_at_program_thread_pool_cpp_58_18___void__3, __base))), ) },};
    pub fn call_virtual(
        this: LvalueRef<std___cpp2rust_callable__lambda_at_program_thread_pool_cpp_58_18___void__3>,
    ) {
        std___cpp2rust_callable_base_void_::call_virtual(LvalueRef::bind(
            (this.as_pointer()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
    pub fn clone_virtual(
        this: LvalueRef<
            Const<std___cpp2rust_callable__lambda_at_program_thread_pool_cpp_58_18___void__3>,
        >,
    ) -> Ptr<std___cpp2rust_callable_base_void_> {
        std___cpp2rust_callable_base_void_::clone_virtual(LvalueRef::bind(
            (this.const_cast()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
    pub fn type__virtual(
        this: LvalueRef<
            Const<std___cpp2rust_callable__lambda_at_program_thread_pool_cpp_58_18___void__3>,
        >,
    ) -> LvalueRef<Const<std_type_info>> {
        std___cpp2rust_callable_base_void_::type__virtual(LvalueRef::bind(
            (this.const_cast()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
}
impl Upcast<std___cpp2rust_callable_base_void_>
    for std___cpp2rust_callable__lambda_at_program_thread_pool_cpp_58_18___void__3
{
    fn upcast(
        __p: Ptr<std___cpp2rust_callable__lambda_at_program_thread_pool_cpp_58_18___void__3>,
    ) -> Ptr<std___cpp2rust_callable_base_void_> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std___cpp2rust_callable__lambda_at_program_thread_pool_cpp_58_18___void__3>
    for std___cpp2rust_callable_base_void_
{
    fn downcast(
        __p: Ptr<std___cpp2rust_callable_base_void_>,
    ) -> Ptr<std___cpp2rust_callable__lambda_at_program_thread_pool_cpp_58_18___void__3> {
        (__p).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_callable__lambda_at_program_thread_pool_cpp_58_18___void__3>(offset_of_field!(std___cpp2rust_callable__lambda_at_program_thread_pool_cpp_58_18___void__3, __base)))
    }
}
impl Polymorphic for std___cpp2rust_callable__lambda_at_program_thread_pool_cpp_58_18___void__3 {
    fn dynamic_cast<__D: 'static>(
        __p: Ptr<std___cpp2rust_callable__lambda_at_program_thread_pool_cpp_58_18___void__3>,
    ) -> Ptr<__D> {
        if __p.is_null() {
            return Ptr::null();
        }
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__cast;
        __f(__p.clone(), ::std::any::TypeId::of::<__D>())
            .map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap())
    }
}
impl std___cpp2rust_callable__lambda_at_program_thread_pool_cpp_58_18___void__3 {
    fn delete_virtual(
        __p: Ptr<std___cpp2rust_callable__lambda_at_program_thread_pool_cpp_58_18___void__3>,
    ) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std___cpp2rust_callable__lambda_at_program_thread_pool_cpp_58_18___void__3 {
    fn destroy_virtual(
        this: LvalueRef<std___cpp2rust_callable__lambda_at_program_thread_pool_cpp_58_18___void__3>,
    ) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std___cpp2rust_callable__lambda_at_program_thread_pool_cpp_58_18___void__3 {
    pub fn constructor_1(this: Ptr<Self>, f: LvalueRef<Const<FnPtr<fn()>>>) {
        let f = f.const_cast();
        std___cpp2rust_callable_base_void_::constructor_1(field_ptr!(this, __base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(this, __base), __vptr).write(VPtr::new(
            &std___cpp2rust_callable__lambda_at_program_thread_pool_cpp_58_18___void__3::__VTABLE_0,
        ));
        field!(this, f_).write((*f.upgrade().deref()).copy_from());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, f_)));
            }
        });
    }
    pub fn constructor_2(this: Ptr<Self>, f: RvalueRef<FnPtr<fn()>>) {
        let f = f.as_pointer();
        std___cpp2rust_callable_base_void_::constructor_1(field_ptr!(this, __base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(this, __base), __vptr).write(VPtr::new(
            &std___cpp2rust_callable__lambda_at_program_thread_pool_cpp_58_18___void__3::__VTABLE_0,
        ));
        field!(this, f_).write((*f.upgrade().deref()).move_from());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, f_)));
            }
        });
    }
    pub fn call(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            ({ ({ ((*this.upgrade().deref()).f_).clone() }).call() });
            return;
        }
    }
    pub fn clone(this: LvalueRef<Const<Self>>) -> Ptr<std___cpp2rust_callable_base_void_> {
        let this = this.const_cast();
        return ({ let __p = Ptr::alloc(<std___cpp2rust_callable__lambda_at_program_thread_pool_cpp_58_18___void__3  as ZeroInitialization>::zero_init()); std___cpp2rust_callable__lambda_at_program_thread_pool_cpp_58_18___void__3::constructor_1(__p.clone(), LvalueRef::bind(field_ptr!(this , f_) )) ;
__p } ).map_non_null(|__p| field_ptr!(__p, __base)) ;
    }
    pub fn type_(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<std_type_info>> {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.const_cast();
        return LvalueRef ::bind ( (( { type_info_of_119 ( Ptr::<i8 >::from_string_literal(b"ZN4Pool6submitIZ4mainE3$_0JRA4_KcNSt7__cxx1112basic_stringIcSt11char_traitsIcESaIcEEEEEESt6futureINSt13invoke_resultIT_JDpT0_EE4typeEEOSD_DpOSE_EUlvE_" ) , ) } ) ).const_cast() ) ;
    }
    pub fn constructor_4(
        this: Ptr<Self>,
        _a0: LvalueRef<
            Const<std___cpp2rust_callable__lambda_at_program_thread_pool_cpp_58_18___void__3>,
        >,
    ) {
        let _a0 = _a0.const_cast();
        std___cpp2rust_callable_base_void_::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(this, __base), __vptr).write(VPtr::new(
            &std___cpp2rust_callable__lambda_at_program_thread_pool_cpp_58_18___void__3::__VTABLE_0,
        ));
        field!(this, f_).write((*_a0.upgrade().deref()).f_.copy_from());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, f_)));
            }
        });
    }
    pub fn constructor_5(
        this: Ptr<Self>,
        _a0: RvalueRef<std___cpp2rust_callable__lambda_at_program_thread_pool_cpp_58_18___void__3>,
    ) {
        let _a0 = _a0.as_pointer();
        std___cpp2rust_callable_base_void_::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(this, __base), __vptr).write(VPtr::new(
            &std___cpp2rust_callable__lambda_at_program_thread_pool_cpp_58_18___void__3::__VTABLE_0,
        ));
        field!(this, f_).write((*_a0.upgrade().deref()).f_.move_from());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, f_)));
            }
        });
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___cpp2rust_hash_link {
    #[offset(0)]
    #[byte_size(8)]
    pub next: Ptr<std___cpp2rust_hash_link>,
}
impl std___cpp2rust_hash_link {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for std___cpp2rust_hash_link {
    fn default() -> Self {
        {
            std___cpp2rust_hash_link {
                next: Ptr::<std___cpp2rust_hash_link>::null(),
            }
        }
    }
}
impl std___cpp2rust_hash_node_std_pair_const_int__long__ {
    pub fn constructor_1_2(this: Ptr<Self>, args: LvalueRef<(Value<i32>, Value<i64>)>) {
        let args = args.as_pointer();
        field!(this, __base).write(<std___cpp2rust_hash_link>::default());
        field!(this, code).write(0_usize);
        Constructor::construct(
            (field_ptr!(this, value)),
            (((args).clone()).bind_lvalue_const(),),
        );
    }
}
impl std___cpp2rust_hash_node_std_pair_const_int__long__ {
    pub fn constructor_1_3(this: Ptr<Self>, args: RvalueRef<(Value<i32>, Value<i64>)>) {
        let args = args.as_pointer();
        field!(this, __base).write(<std___cpp2rust_hash_link>::default());
        field!(this, code).write(0_usize);
        Constructor::construct((field_ptr!(this, value)), (((args).clone()).bind_rvalue(),));
    }
}
impl std___cpp2rust_hash_node_std_pair_const_int__long__ {
    pub fn constructor_2_1(
        this: Ptr<Self>,
        mut _a0: std___cpp2rust_mapped,
        key: LvalueRef<Const<i32>>,
        args: LvalueRef<i64>,
    ) {
        let key = key.const_cast();
        let args = args.as_pointer();
        field!(this, __base).write(<std___cpp2rust_hash_link>::default());
        field!(this, code).write(0_usize);
        {
            ((field_ptr!(this, value)).with(|__p| __p.0.as_pointer())).write((key.read()));
            ((field_ptr!(this, value)).with(|__p| __p.1.as_pointer())).write((args.read()));
        };
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(32)]
pub struct std___cpp2rust_hash_node_std_pair_const_int__long__ {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std___cpp2rust_hash_link,
    #[offset(8)]
    pub code: usize,
    #[offset(16)]
    #[byte_size(16)]
    pub value: (Value<i32>, Value<i64>),
}
impl Upcast<std___cpp2rust_hash_link> for std___cpp2rust_hash_node_std_pair_const_int__long__ {
    fn upcast(
        __p: Ptr<std___cpp2rust_hash_node_std_pair_const_int__long__>,
    ) -> Ptr<std___cpp2rust_hash_link> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std___cpp2rust_hash_node_std_pair_const_int__long__> for std___cpp2rust_hash_link {
    fn downcast(
        __p: Ptr<std___cpp2rust_hash_link>,
    ) -> Ptr<std___cpp2rust_hash_node_std_pair_const_int__long__> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std___cpp2rust_hash_node_std_pair_const_int__long__>(
                offset_of_field!(std___cpp2rust_hash_node_std_pair_const_int__long__, __base),
            )
        })
    }
}
pub fn __cpp2rust_next_bucket_count_120(mut n: usize) -> usize {
    if (n < 14_usize) {
        return (({
            let __idx0 = (n) as usize;
            small_121.with(|rc| rc.borrow()[__idx0])
        }) as usize);
    }
    let mut count: usize = (::std::mem::size_of::<[u32; 239]>() as usize)
        .wrapping_div((::std::mem::size_of::<u32>() as usize));
    let mut first: usize = 0_usize;
    'loop_: while (count > 0_usize) {
        let mut half: usize = (count).wrapping_div(2_usize);
        if ((({
            let __idx0 = ((first).wrapping_add(half)) as usize;
            primes_122.with(|rc| rc.borrow()[__idx0])
        }) as usize)
            < n)
        {
            first = { (first).wrapping_add((half).wrapping_add(1_usize)) };
            count = { (count).wrapping_sub((half).wrapping_add(1_usize)) };
        } else {
            count = half;
        }
    }
    return if (first
        < (::std::mem::size_of::<[u32; 239]>() as usize)
            .wrapping_div((::std::mem::size_of::<u32>() as usize)))
    {
        (({
            let __idx0 = (first) as usize;
            primes_122.with(|rc| rc.borrow()[__idx0])
        }) as usize)
    } else {
        (n | 1_usize)
    };
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___cpp2rust_hash_iterator_std_pair_const_int__long___false_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __link_: Ptr<std___cpp2rust_hash_link>,
}
impl std___cpp2rust_hash_iterator_std_pair_const_int__long___false_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_2(this: Ptr<Self>, mut link: Ptr<std___cpp2rust_hash_link>) {
        field!(this, __link_).write((link).clone());
    }
    pub fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<(Value<i32>, Value<i64>)> {
        let this = this.const_cast();
        return LvalueRef::bind(field_ptr!(
            (this.with(|__s| __s.__link_.clone())).map_non_null(|__p| {
                __p.derived_ptr::<std___cpp2rust_hash_node_std_pair_const_int__long__>(
                    offset_of_field!(std___cpp2rust_hash_node_std_pair_const_int__long__, __base),
                )
            }),
            value
        ));
    }
    pub fn operator_arrow(this: LvalueRef<Const<Self>>) -> Ptr<(Value<i32>, Value<i64>)> {
        let this = this.const_cast();
        return (field_ptr!(
            (this.with(|__s| __s.__link_.clone())).map_non_null(|__p| {
                __p.derived_ptr::<std___cpp2rust_hash_node_std_pair_const_int__long__>(
                    offset_of_field!(std___cpp2rust_hash_node_std_pair_const_int__long__, __base),
                )
            }),
            value
        ));
    }
    pub fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_hash_iterator_std_pair_const_int__long___false_> {
        let this = this.as_pointer();
        field!(this, __link_).write(
            this.with(|__s| __s.__link_.clone())
                .with(|__s| __s.next.clone()),
        );
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_post_inc_7(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std___cpp2rust_hash_iterator_std_pair_const_int__long___false_ {
        let this = this.as_pointer();
        let mut old: std___cpp2rust_hash_iterator_std_pair_const_int__long___false_ =
            (*this.upgrade().deref()).clone();
        field!(this, __link_).write(
            this.with(|__s| __s.__link_.clone())
                .with(|__s| __s.next.clone()),
        );
        return old;
    }
}
impl IteratorTraits for std___cpp2rust_hash_iterator_std_pair_const_int__long___false_ {
    type DifferenceType = isize;
    type ValueType = (Value<i32>, Value<i64>);
    type Pointer = Ptr<(Value<i32>, Value<i64>)>;
    type Reference = LvalueRef<(Value<i32>, Value<i64>)>;
    type IteratorCategory = ForwardIteratorTag;
}
impl Default for std___cpp2rust_hash_iterator_std_pair_const_int__long___false_ {
    fn default() -> Self {
        {
            std___cpp2rust_hash_iterator_std_pair_const_int__long___false_ {
                __link_: Ptr::<std___cpp2rust_hash_link>::null(),
            }
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___cpp2rust_hash_iterator_std_pair_const_int__long___true_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __link_: Ptr<std___cpp2rust_hash_link>,
}
impl std___cpp2rust_hash_iterator_std_pair_const_int__long___true_ {}
impl IteratorTraits for std___cpp2rust_hash_iterator_std_pair_const_int__long___true_ {
    type DifferenceType = isize;
    type ValueType = (Value<i32>, Value<i64>);
    type Pointer = Ptr<(Value<i32>, Value<i64>)>;
    type Reference = LvalueRef<Const<(Value<i32>, Value<i64>)>>;
    type IteratorCategory = ForwardIteratorTag;
}
pub fn operator_eq_123(
    a: LvalueRef<Const<std___cpp2rust_hash_iterator_std_pair_const_int__long___false_>>,
    b: LvalueRef<Const<std___cpp2rust_hash_iterator_std_pair_const_int__long___false_>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return ({ a.with(|__s| __s.__link_.clone()) } == { b.with(|__s| __s.__link_.clone()) });
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
#[byte_size(56)]
pub struct std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__long____true_
{
    #[offset(0)]
    #[byte_size(8)]
    head_: Ptr<std___cpp2rust_hash_link>,
    #[offset(8)]
    #[byte_size(8)]
    buckets_: Ptr<Ptr<std___cpp2rust_hash_link>>,
    #[offset(16)]
    bucket_count_: usize,
    #[offset(24)]
    size_: usize,
    #[offset(32)]
    max_load_factor_: f32,
    #[offset(40)]
    next_resize_: usize,
    #[offset(48)]
    #[byte_size(1)]
    hash_: std_hash_int_,
    #[offset(49)]
    #[byte_size(1)]
    equal_: std_equal_to_int_,
    #[offset(50)]
    #[byte_size(1)]
    allocator_: CxxAllocator<(Value<i32>, Value<i64>)>,
}
impl std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__long____true_ { pub  fn constructor_1(this: Ptr<Self>, mut buckets: usize , hash: LvalueRef<Const<std_hash_int_ >>, equal: LvalueRef<Const<std_equal_to_int_ >>, allocator: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<i64>)> >>, ) { let hash = hash.const_cast(); let equal = equal.const_cast(); let allocator = allocator.const_cast(); field!(this, head_).write(Ptr::alloc( <std___cpp2rust_hash_link >::default() ) ); field!(this, buckets_).write(Ptr::<Ptr< std___cpp2rust_hash_link >>::null() ); field!(this, bucket_count_).write(0_usize ); field!(this, size_).write(0_usize ); field!(this, max_load_factor_).write(1_f32 ); field!(this, next_resize_).write(0_usize ); field!(this, hash_).write(hash.read() ); field!(this, equal_).write(equal.read() ); field!(this, allocator_).write(Default::default() ); let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
 } }); ( { std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__long____true_::__reset ( LvalueRef::bind(this.clone()) , 1_usize , ) } ) ;
( { std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__long____true_::__reset ( LvalueRef::bind(this.clone()) , ( { std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__long____true_::__next_bucket_count ( LvalueRef::bind(this.clone()) , buckets , ) } ) , ) } ) ;
} pub  fn constructor_13(this: Ptr<Self>, other: LvalueRef<Const<std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__long____true_ >>, ) { let other = other.const_cast(); field!(this, head_).write(Ptr::alloc( <std___cpp2rust_hash_link >::default() ) ); field!(this, buckets_).write(Ptr::<Ptr< std___cpp2rust_hash_link >>::null() ); field!(this, bucket_count_).write(0_usize ); field!(this, size_).write(0_usize ); field!(this, max_load_factor_).write(1_f32 ); field!(this, next_resize_).write(0_usize ); field!(this, hash_).write(other.with(|__s| __s . hash_ ) ); field!(this, equal_).write(other.with(|__s| __s . equal_ ) ); ( { __cpp2rust_copied_82 ( field_ptr!(this, allocator_) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
 } }); ( { std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__long____true_::__copy_from ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) } ) ;
} pub  fn constructor_15(this: Ptr<Self>, other: RvalueRef<std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__long____true_ >, ) { let other = other.as_pointer(); field!(this, head_).write(other.with(|__s| __s . head_ .clone()) ); field!(this, buckets_).write(other.with(|__s| __s . buckets_ .clone()) ); field!(this, bucket_count_).write(other.with(|__s| __s . bucket_count_ ) ); field!(this, size_).write(other.with(|__s| __s . size_ ) ); field!(this, max_load_factor_).write(other.with(|__s| __s . max_load_factor_ ) ); field!(this, next_resize_).write(other.with(|__s| __s . next_resize_ ) ); field!(this, hash_).write(other.with(|__s| __s . hash_ ) ); field!(this, equal_).write(other.with(|__s| __s . equal_ ) ); field!(this, allocator_).write(Default::default() ); let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
 } }); let __rhs = Ptr::alloc( <std___cpp2rust_hash_link >::default() ) ;
field!(other, head_) .write( __rhs ) ;
field!(other, buckets_) .write( Ptr::<Ptr< std___cpp2rust_hash_link >>::null() ) ;
field!(other, size_) .write( 0_usize ) ;
field!(other, next_resize_) .write( 0_usize ) ;
( { std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__long____true_::__reset ( LvalueRef::bind((other ).clone()) , 1_usize , ) } ) ;
} pub fn begin_21 ( this: LvalueRef<Self> , ) -> std___cpp2rust_hash_iterator_std_pair_const_int__long___false_ { let this = this.as_pointer(); return { let __v: Value<std___cpp2rust_hash_iterator_std_pair_const_int__long___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_hash_iterator_std_pair_const_int__long___false_::constructor_2(__v.as_pointer(), this .with(|__s| __s . head_ .clone()) .with(|__s| __s . next .clone()) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn end_24 ( this: LvalueRef<Self> , ) -> std___cpp2rust_hash_iterator_std_pair_const_int__long___false_ { let this = this.as_pointer(); return { let __v: Value<std___cpp2rust_hash_iterator_std_pair_const_int__long___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_hash_iterator_std_pair_const_int__long___false_::constructor_2(__v.as_pointer(), Ptr::<std___cpp2rust_hash_link>::null() ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn size ( this: LvalueRef<Const<Self>> , ) -> usize { let this = this.const_cast(); return this .with(|__s| __s . size_ ) ;
} pub fn clear ( this: LvalueRef<Self> , ) { let _noexcept = ::libcc2rs::NoExcept::new(); let this = this.as_pointer(); ( { std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__long____true_::__destroy ( LvalueRef::bind(this.clone()) , ) } ) ;
( { std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__long____true_::__reset ( LvalueRef::bind(this.clone()) , this .with(|__s| __s . bucket_count_ ) , ) } ) ;
} pub fn find_52 ( this: LvalueRef<Self> , key: LvalueRef<Const<i32 >>, ) -> std___cpp2rust_hash_iterator_std_pair_const_int__long___false_ { let this = this.as_pointer(); let key = key.const_cast(); return { let __v: Value<std___cpp2rust_hash_iterator_std_pair_const_int__long___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_hash_iterator_std_pair_const_int__long___false_::constructor_2(__v.as_pointer(), (( { std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__long____true_::__find_88_int ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (key ).clone() ) , ( { std_hash_int_ :: operator_call ( LvalueRef::bind(field_ptr!(this , hash_) ) , (key.read()) , ) } ) , ) } ) ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} fn __delete ( this: LvalueRef<Const<Self>> , mut node : Ptr< std___cpp2rust_hash_node_std_pair_const_int__long__ > , ) { let this = this.const_cast(); ( { __cpp2rust_delete_81 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , (node ).clone() , ) } ) ;
} fn __swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__long____true_ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); swap((field_ptr!(this , head_) ).bind_lvalue(), (field_ptr!(other , head_) ).bind_lvalue()) ;
swap((field_ptr!(this , buckets_) ).bind_lvalue(), (field_ptr!(other , buckets_) ).bind_lvalue()) ;
swap(((field_ptr!(this , bucket_count_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , bucket_count_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
swap(((field_ptr!(this , size_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , size_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
swap((field_ptr!(this , max_load_factor_) ).bind_lvalue(), (field_ptr!(other , max_load_factor_) ).bind_lvalue()) ;
swap(((field_ptr!(this , next_resize_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , next_resize_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
swap((field_ptr!(this , hash_) ).bind_lvalue(), (field_ptr!(other , hash_) ).bind_lvalue()) ;
swap((field_ptr!(this , equal_) ).bind_lvalue(), (field_ptr!(other , equal_) ).bind_lvalue()) ;
} fn __take ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__long____true_ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); if ( { __cpp2rust_same_allocator_85 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) { ( { std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__long____true_::__swap ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) } ) ;
} else { { let position : Value<std___cpp2rust_hash_iterator_std_pair_const_int__long___false_ > = Rc::new(RefCell::new(( { std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__long____true_::begin_21 ( LvalueRef::bind((other ).clone()) , ) } ) )) ;
;
;
'loop_: while { temporary!(__tmp_69: Value<std___cpp2rust_hash_iterator_std_pair_const_int__long___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));! ( ( { temporary!(__tmp_69 = Rc::new(RefCell::new(( { std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__long____true_::end_24 ( LvalueRef::bind((other ).clone()) , ) } ) ))); operator_eq_123 ( LvalueRef ::bind ( position .as_pointer() ) , LvalueRef ::bind ( __tmp_69.as_pointer() ) , ) } ) ) } { 'for_body: { { let __v: Value<(Value<std___cpp2rust_hash_iterator_std_pair_const_int__long___false_>, Value<bool>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); ( { std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__long____true_::__insert_node ( LvalueRef::bind(this.clone()) , __v.as_pointer() , ( { std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__long____true_::__new_75_struct_std_pair_const_int__long_ ( LvalueRef::bind(this.clone()) , RvalueRef ::bind ( (( { std___cpp2rust_hash_iterator_std_pair_const_int__long___false_ :: operator_deref ( LvalueRef::bind(position .as_pointer() ) , ) } ) ).as_pointer() ) , ) } ) , ) } ) ;
} ;
} std___cpp2rust_hash_iterator_std_pair_const_int__long___false_ :: operator_inc_6 ( LvalueRef::bind(position .as_pointer() ) , ) ;
} } ( { std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__long____true_::clear ( LvalueRef::bind((other ).clone()) , ) } ) ;
} } fn __key ( mut link : Ptr< std___cpp2rust_hash_link > , ) -> LvalueRef<Const<i32 >> { return LvalueRef ::bind ( (( { std___cpp2rust_key_of_map_int__long_::key ( LvalueRef ::bind ( field_ptr!((link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_std_pair_const_int__long__>(offset_of_field!(std___cpp2rust_hash_node_std_pair_const_int__long__, __base))) , value) ) , ) } ) ).const_cast() ) ;
} fn __bucket ( this: LvalueRef<Const<Self>> , mut link : Ptr< std___cpp2rust_hash_link > , ) -> usize { let this = this.const_cast(); return ( (link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_std_pair_const_int__long__>(offset_of_field!(std___cpp2rust_hash_node_std_pair_const_int__long__, __base))) .with(|__s| __s . code ) ) . wrapping_rem ( this .with(|__s| __s . bucket_count_ ) ) ;
} fn __next_bucket_count ( this: LvalueRef<Self> , mut n : usize , ) -> usize { let this = this.as_pointer(); let mut count : usize = ( { __cpp2rust_next_bucket_count_120 ( n , ) } ) ;
;
;
if ( n != 0_usize ) { field!(this , next_resize_) .write( ( ( ( ( count as f64 ) * ( this .with(|__s| __s . max_load_factor_ ) as f64 ) ) ) as usize ) ) ;
} return count ;
} fn __grow ( this: LvalueRef<Self> , mut n : usize , ) { let this = this.as_pointer(); if ( ( this .with(|__s| __s . size_ ) ) . wrapping_add ( n ) <= this .with(|__s| __s . next_resize_ ) ) { ;
return ;
;
} let mut size : usize = ( this .with(|__s| __s . size_ ) ) . wrapping_add ( n ) ;
;
;
if ( ( this .with(|__s| __s . next_resize_ ) == 0_usize ) ) && ( ( size < 11_usize ) ) { size = 11_usize ;
} let mut needed : f64 = ( ( size as f64 ) / ( this .with(|__s| __s . max_load_factor_ ) as f64 ) ) ;
;
;
if ( needed >= ( this .with(|__s| __s . bucket_count_ ) as f64 ) ) { let mut count : usize = ( ( needed as usize ) ) . wrapping_add ( 1_usize ) ;
;
;
if ( count < ( this .with(|__s| __s . bucket_count_ ) ) . wrapping_mul ( 2_usize ) ) { count = ( this .with(|__s| __s . bucket_count_ ) ) . wrapping_mul ( 2_usize ) ;
} ( { std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__long____true_::__rehash ( LvalueRef::bind(this.clone()) , ( { std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__long____true_::__next_bucket_count ( LvalueRef::bind(this.clone()) , count , ) } ) , ) } ) ;
} else { field!(this , next_resize_) .write( ( ( ( ( this .with(|__s| __s . bucket_count_ ) as f64 ) * ( this .with(|__s| __s . max_load_factor_ ) as f64 ) ) ) as usize ) ) ;
} } fn __attach ( this: LvalueRef<Self> , mut node : Ptr< std___cpp2rust_hash_node_std_pair_const_int__long__ > , mut code : usize , ) -> std___cpp2rust_hash_iterator_std_pair_const_int__long___false_ { let this = this.as_pointer(); { ( { std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__long____true_::__grow ( LvalueRef::bind(this.clone()) , 1_usize , ) } ) ;
field!(node , code) .write( code ) ;
( { std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__long____true_::__link_first ( LvalueRef::bind(this.clone()) , (node ).map_non_null(|__p| field_ptr!(__p, __base)) , ( code ) . wrapping_rem ( this .with(|__s| __s . bucket_count_ ) ) , ) } ) ;
} field!(this , size_) .with_mut(|__v| { __v. prefix_inc (); }) ;
return { let __v: Value<std___cpp2rust_hash_iterator_std_pair_const_int__long___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_hash_iterator_std_pair_const_int__long___false_::constructor_2(__v.as_pointer(), (node ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} fn __link_first ( this: LvalueRef<Self> , mut link : Ptr< std___cpp2rust_hash_link > , mut bucket : usize , ) { let this = this.as_pointer(); if ! ( ( ( elem!(this .with(|__s| __s . buckets_ .clone()) , bucket ) .read() ) ).is_null() ) { field!(link , next) .write( ( elem!(this .with(|__s| __s . buckets_ .clone()) , bucket ) .read() ) .with(|__s| __s . next .clone()) ) ;
field!(( elem!(this .with(|__s| __s . buckets_ .clone()) , bucket ) .read() ) , next) .write( (link ).clone() ) ;
;
return ;
;
} field!(link , next) .write( this .with(|__s| __s . head_ .clone()) .with(|__s| __s . next .clone()) ) ;
field!(this .with(|__s| __s . head_ .clone()) , next) .write( (link ).clone() ) ;
if ! ( ( link .with(|__s| __s . next .clone()) ).is_null() ) { elem!(this .with(|__s| __s . buckets_ .clone()) , ( { std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__long____true_::__bucket ( LvalueRef::bind(this.clone()) , link .with(|__s| __s . next .clone()) , ) } ) ) .write( (link ).clone() ) ;
} elem!(this .with(|__s| __s . buckets_ .clone()) , bucket ) .write( this .with(|__s| __s . head_ .clone()) ) ;
} fn __insert_node ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_hash_iterator_std_pair_const_int__long___false_>, Value<bool>) > , mut node : Ptr< std___cpp2rust_hash_node_std_pair_const_int__long__ > , ) { let this = this.as_pointer(); let mut code : usize = ( { std_hash_int_ :: operator_call ( LvalueRef::bind(field_ptr!(this , hash_) ) , ((( { std___cpp2rust_key_of_map_int__long_::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) } ) ).const_cast().read()) , ) } ) ;
;
;
{ { let mut found : Ptr< std___cpp2rust_hash_node_std_pair_const_int__long__ > = ( { std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__long____true_::__find_88_int ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (( { std___cpp2rust_key_of_map_int__long_::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) } ) ).const_cast() ) , code , ) } ) ;
;
;
if ! ( found ).is_null() { ( { std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__long____true_::__delete ( LvalueRef::bind(this.clone()) , (node ).clone() , ) } ) ;
__return .write ( (Rc::new(RefCell::new(({ let __v: Value<std___cpp2rust_hash_iterator_std_pair_const_int__long___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_hash_iterator_std_pair_const_int__long___false_::constructor_2(__v.as_pointer(), (found ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ))), Rc::new(RefCell::new((false )))) ) ;
return ;
;
} } __return .write ( (Rc::new(RefCell::new((( { std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__long____true_::__attach ( LvalueRef::bind(this.clone()) , (node ).clone() , code , ) } ) ))), Rc::new(RefCell::new((true )))) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } fn __rehash ( this: LvalueRef<Self> , mut count : usize , ) { let this = this.as_pointer(); let mut link : Ptr< std___cpp2rust_hash_link > = this .with(|__s| __s . head_ .clone()) .with(|__s| __s . next .clone()) ;
;
;
field!(this .with(|__s| __s . head_ .clone()) , next) .write( Ptr::<std___cpp2rust_hash_link>::null() ) ;
( { std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__long____true_::__reset_buckets ( LvalueRef::bind(this.clone()) , count , ) } ) ;
let mut previous : Ptr< std___cpp2rust_hash_link > = Ptr::<std___cpp2rust_hash_link>::null() ;
;
;
let mut previous_bucket : usize = 0_usize ;
;
;
'loop_: while ! ( ( link ).is_null() ) { let mut next : Ptr< std___cpp2rust_hash_link > = link .with(|__s| __s . next .clone()) ;
;
;
let mut bucket : usize = ( { std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__long____true_::__bucket ( LvalueRef::bind(this.clone()) , (link ).clone() , ) } ) ;
;
;
{ ( { std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__long____true_::__link_first ( LvalueRef::bind(this.clone()) , (link ).clone() , bucket , ) } ) ;
} previous = (link ).clone() ;
previous_bucket = bucket ;
link = (next ).clone() ;
} } fn __reset_buckets ( this: LvalueRef<Self> , mut count : usize , ) { let this = this.as_pointer(); if ( ( count != this .with(|__s| __s . bucket_count_ ) ) ) || ( ( this .with(|__s| __s . buckets_ .clone()) ).is_null() ) { this .with(|__s| __s . buckets_ .clone()) .delete() ;
field!(this , buckets_) .write( Ptr::alloc_array((0..count ).map(|_| Ptr::<std___cpp2rust_hash_link>::null()).collect::<Box<[Ptr< std___cpp2rust_hash_link > ]>>()) ) ;
field!(this , bucket_count_) .write( count ) ;
} { let mut i : usize = 0_usize ;
;
;
'loop_: while ( i < count ) { 'for_body: { elem!(this .with(|__s| __s . buckets_ .clone()) , i ) .write( Ptr::<std___cpp2rust_hash_link>::null() ) ;
} i . prefix_inc () ;
} } } fn __reset ( this: LvalueRef<Self> , mut count : usize , ) { let this = this.as_pointer(); field!(this .with(|__s| __s . head_ .clone()) , next) .write( Ptr::<std___cpp2rust_hash_link>::null() ) ;
field!(this , size_) .write( 0_usize ) ;
( { std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__long____true_::__reset_buckets ( LvalueRef::bind(this.clone()) , count , ) } ) ;
} fn __destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); let mut link : Ptr< std___cpp2rust_hash_link > = this .with(|__s| __s . head_ .clone()) .with(|__s| __s . next .clone()) ;
;
;
'loop_: while ! ( ( link ).is_null() ) { let mut next : Ptr< std___cpp2rust_hash_link > = link .with(|__s| __s . next .clone()) ;
;
;
( { std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__long____true_::__delete ( LvalueRef::bind(this.clone()) , (link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_std_pair_const_int__long__>(offset_of_field!(std___cpp2rust_hash_node_std_pair_const_int__long__, __base))) , ) } ) ;
link = (next ).clone() ;
} field!(this .with(|__s| __s . head_ .clone()) , next) .write( Ptr::<std___cpp2rust_hash_link>::null() ) ;
} fn __copy_from ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__long____true_ >>, ) { let this = this.as_pointer(); let other = other.const_cast(); ( { std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__long____true_::__reset ( LvalueRef::bind(this.clone()) , other.with(|__s| __s . bucket_count_ ) , ) } ) ;
let mut last : Ptr< std___cpp2rust_hash_link > = this .with(|__s| __s . head_ .clone()) ;
;
;
{ let mut link : Ptr< std___cpp2rust_hash_link > = other.with(|__s| __s . head_ .clone()) .with(|__s| __s . next .clone()) ;
;
;
'loop_: while ! ( ( link ).is_null() ) { 'for_body: { let mut node : Ptr< std___cpp2rust_hash_node_std_pair_const_int__long__ > = ( { std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__long____true_::__new_75_struct_std_pair_const_int__long__ref ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( field_ptr!((link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_std_pair_const_int__long__>(offset_of_field!(std___cpp2rust_hash_node_std_pair_const_int__long__, __base))) , value) ) , ) } ) ;
;
;
field!(node , code) .write( (link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_std_pair_const_int__long__>(offset_of_field!(std___cpp2rust_hash_node_std_pair_const_int__long__, __base))) .with(|__s| __s . code ) ) ;
field!(last , next) .write( (node ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
let mut bucket : usize = ( { std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__long____true_::__bucket ( LvalueRef::bind(this.clone()) , (node ).map_non_null(|__p| field_ptr!(__p, __base)) , ) } ) ;
;
;
if ( ( elem!(this .with(|__s| __s . buckets_ .clone()) , bucket ) .read() ) ).is_null() { elem!(this .with(|__s| __s . buckets_ .clone()) , bucket ) .write( (last ).clone() ) ;
} last = (node ).map_non_null(|__p| field_ptr!(__p, __base)) ;
} link = link .with(|__s| __s . next .clone()) ;
} } field!(this , size_) .write( other.with(|__s| __s . size_ ) ) ;
field!(this , max_load_factor_) .write( other.with(|__s| __s . max_load_factor_ ) ) ;
field!(this , next_resize_) .write( other.with(|__s| __s . next_resize_ ) ) ;
} fn __new_75_struct_std___cpp2rust_mapped_const_int_ref_long_ref ( this: LvalueRef<Const<Self>> , args_0: RvalueRef<std___cpp2rust_mapped >, args_1: LvalueRef<Const<i32 >>, args_2: LvalueRef<i64 >, ) -> Ptr< std___cpp2rust_hash_node_std_pair_const_int__long__ > { let this = this.const_cast(); let args_0 = args_0.as_pointer(); let args_1 = args_1.const_cast(); let args_2 = args_2.as_pointer(); return ( { __cpp2rust_new_node_62 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , RvalueRef ::bind ( (args_0 ).clone() ) , LvalueRef ::bind ( (args_1 ).clone() ) , LvalueRef ::bind ( (args_2 ).clone() ) , ) } ) ;
} fn __new_75_struct_std_pair_const_int__long__ref ( this: LvalueRef<Const<Self>> , args: LvalueRef<(Value<i32>, Value<i64>) >, ) -> Ptr< std___cpp2rust_hash_node_std_pair_const_int__long__ > { let this = this.const_cast(); let args = args.as_pointer(); return ( { __cpp2rust_new_node_67 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( (args ).clone() ) , ) } ) ;
} fn __new_75_struct_std_pair_const_int__long_ ( this: LvalueRef<Const<Self>> , args: RvalueRef<(Value<i32>, Value<i64>) >, ) -> Ptr< std___cpp2rust_hash_node_std_pair_const_int__long__ > { let this = this.const_cast(); let args = args.as_pointer(); return ( { __cpp2rust_new_node_68 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , RvalueRef ::bind ( (args ).clone() ) , ) } ) ;
} fn __find_88_int ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<i32 >>, mut code : usize , ) -> Ptr< std___cpp2rust_hash_node_std_pair_const_int__long__ > { let this = this.const_cast(); let key = key.const_cast(); let mut bucket : usize = ( code ) . wrapping_rem ( this .with(|__s| __s . bucket_count_ ) ) ;
;
;
if ( ( elem!(this .with(|__s| __s . buckets_ .clone()) , bucket ) .read() ) ).is_null() { return Ptr::<std___cpp2rust_hash_node_std_pair_const_int__long__>::null() ;
} let mut link : Ptr< std___cpp2rust_hash_link > = ( elem!(this .with(|__s| __s . buckets_ .clone()) , bucket ) .read() ) .with(|__s| __s . next .clone()) ;
;
;
'loop_: while ( ! ( ( link ).is_null() ) ) && ( ({ ( { std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__long____true_::__bucket ( LvalueRef::bind(this.clone()) , (link ).clone() , ) } )  } == { bucket  }) ) { let mut node : Ptr< std___cpp2rust_hash_node_std_pair_const_int__long__ > = (link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_std_pair_const_int__long__>(offset_of_field!(std___cpp2rust_hash_node_std_pair_const_int__long__, __base))) ;
;
;
if ( ({ node .with(|__s| __s . code )  } == { code  }) ) && ( ( { std_equal_to_int_ :: operator_call ( LvalueRef::bind(field_ptr!(this , equal_) ) , LvalueRef ::bind ( (key ).clone() ) , LvalueRef ::bind ( (( { std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__long____true_::__key ( (link ).clone() , ) } ) ).const_cast() ) , ) } ) ) { return node ;
} link = link .with(|__s| __s . next .clone()) ;
} return Ptr::<std___cpp2rust_hash_node_std_pair_const_int__long__>::null() ;
} }
impl Destructible for std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__long____true_ { fn destroy ( this: LvalueRef<Self> , ) { let _noexcept = ::libcc2rs::NoExcept::new(); let this = this.as_pointer(); ( { std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__long____true_::__destroy ( LvalueRef::bind(this.clone()) , ) } ) ;
this .with(|__s| __s . buckets_ .clone()) .delete() ;
this .with(|__s| __s . head_ .clone()) .delete() ;
Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
} }
impl CopyAssignable for std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__long____true_ { fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__long____true_ >>, ) -> LvalueRef<std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__long____true_ > { let this = this.as_pointer(); let other = other.const_cast(); if ( this != ( other ) ) { ( { std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__long____true_::__destroy ( LvalueRef::bind(this.clone()) , ) } ) ;
field!(this , hash_) .write( other.with(|__s| __s . hash_ ) ) ;
field!(this , equal_) .write( other.with(|__s| __s . equal_ ) ) ;
( { __cpp2rust_copy_allocator_96 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) ;
( { std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__long____true_::__copy_from ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) } ) ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl MoveAssignable for std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__long____true_ { fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__long____true_ >, ) -> LvalueRef<std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__long____true_ > { let this = this.as_pointer(); let other = other.as_pointer(); if ( this != ( other ) ) { ( { std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__long____true_::clear ( LvalueRef::bind(this.clone()) , ) } ) ;
if ( { __cpp2rust_takes_memory_88 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) { ( { __cpp2rust_move_allocator_91 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) ;
( { std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__long____true_::__swap ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) } ) ;
field!(other, next_resize_) .write( 0_usize ) ;
( { std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__long____true_::__reset ( LvalueRef::bind((other ).clone()) , 1_usize , ) } ) ;
} else { ( { std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__long____true_::__take ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) } ) ;
} } return LvalueRef ::bind ( (this ).clone() ) ;
} }
libcc2rs::shared_static!(
    static small_121: Value<Box<[u32]>> = Rc::new(RefCell::new(Box::<[_]>::from([
        1_u32, 2_u32, 2_u32, 3_u32, 5_u32, 5_u32, 7_u32, 7_u32, 11_u32, 11_u32, 11_u32, 11_u32,
        13_u32, 13_u32,
    ])));
);
libcc2rs::shared_static!(
    static primes_122: Value<Box<[u32]>> = Rc::new(RefCell::new(Box::<[_]>::from([
        17_u32,
        19_u32,
        23_u32,
        29_u32,
        31_u32,
        37_u32,
        41_u32,
        43_u32,
        47_u32,
        53_u32,
        59_u32,
        61_u32,
        67_u32,
        71_u32,
        73_u32,
        79_u32,
        83_u32,
        89_u32,
        97_u32,
        103_u32,
        109_u32,
        113_u32,
        127_u32,
        137_u32,
        139_u32,
        149_u32,
        157_u32,
        167_u32,
        179_u32,
        193_u32,
        199_u32,
        211_u32,
        227_u32,
        241_u32,
        257_u32,
        277_u32,
        293_u32,
        313_u32,
        337_u32,
        359_u32,
        383_u32,
        409_u32,
        439_u32,
        467_u32,
        503_u32,
        541_u32,
        577_u32,
        619_u32,
        661_u32,
        709_u32,
        761_u32,
        823_u32,
        887_u32,
        953_u32,
        1031_u32,
        1109_u32,
        1193_u32,
        1289_u32,
        1381_u32,
        1493_u32,
        1613_u32,
        1741_u32,
        1879_u32,
        2029_u32,
        2179_u32,
        2357_u32,
        2549_u32,
        2753_u32,
        2971_u32,
        3209_u32,
        3469_u32,
        3739_u32,
        4027_u32,
        4349_u32,
        4703_u32,
        5087_u32,
        5503_u32,
        5953_u32,
        6427_u32,
        6949_u32,
        7517_u32,
        8123_u32,
        8783_u32,
        9497_u32,
        10273_u32,
        11113_u32,
        12011_u32,
        12983_u32,
        14033_u32,
        15173_u32,
        16411_u32,
        17749_u32,
        19183_u32,
        20753_u32,
        22447_u32,
        24281_u32,
        26267_u32,
        28411_u32,
        30727_u32,
        33223_u32,
        35933_u32,
        38873_u32,
        42043_u32,
        45481_u32,
        49201_u32,
        53201_u32,
        57557_u32,
        62233_u32,
        67307_u32,
        72817_u32,
        78779_u32,
        85229_u32,
        92203_u32,
        99733_u32,
        107897_u32,
        116731_u32,
        126271_u32,
        136607_u32,
        147793_u32,
        159871_u32,
        172933_u32,
        187091_u32,
        202409_u32,
        218971_u32,
        236897_u32,
        256279_u32,
        277261_u32,
        299951_u32,
        324503_u32,
        351061_u32,
        379787_u32,
        410857_u32,
        444487_u32,
        480881_u32,
        520241_u32,
        562841_u32,
        608903_u32,
        658753_u32,
        712697_u32,
        771049_u32,
        834181_u32,
        902483_u32,
        976369_u32,
        1056323_u32,
        1142821_u32,
        1236397_u32,
        1337629_u32,
        1447153_u32,
        1565659_u32,
        1693859_u32,
        1832561_u32,
        1982627_u32,
        2144977_u32,
        2320627_u32,
        2510653_u32,
        2716249_u32,
        2938679_u32,
        3179303_u32,
        3439651_u32,
        3721303_u32,
        4026031_u32,
        4355707_u32,
        4712381_u32,
        5098259_u32,
        5515729_u32,
        5967347_u32,
        6456007_u32,
        6984629_u32,
        7556579_u32,
        8175383_u32,
        8844859_u32,
        9569143_u32,
        10352717_u32,
        11200489_u32,
        12117689_u32,
        13109983_u32,
        14183539_u32,
        15345007_u32,
        16601593_u32,
        17961079_u32,
        19431899_u32,
        21023161_u32,
        22744717_u32,
        24607243_u32,
        26622317_u32,
        28802401_u32,
        31160981_u32,
        33712729_u32,
        36473443_u32,
        39460231_u32,
        42691603_u32,
        46187573_u32,
        49969847_u32,
        54061849_u32,
        58488943_u32,
        63278561_u32,
        68460391_u32,
        74066549_u32,
        80131819_u32,
        86693767_u32,
        93793069_u32,
        101473717_u32,
        109783337_u32,
        118773397_u32,
        128499677_u32,
        139022417_u32,
        150406843_u32,
        162723577_u32,
        176048909_u32,
        190465427_u32,
        206062531_u32,
        222936881_u32,
        241193053_u32,
        260944219_u32,
        282312799_u32,
        305431229_u32,
        330442829_u32,
        357502601_u32,
        386778277_u32,
        418451333_u32,
        452718089_u32,
        489790921_u32,
        529899637_u32,
        573292817_u32,
        620239453_u32,
        671030513_u32,
        725980837_u32,
        785430967_u32,
        849749479_u32,
        919334987_u32,
        994618837_u32,
        1076067617_u32,
        1164186217_u32,
        1259520799_u32,
        1362662261_u32,
        1474249943_u32,
        1594975441_u32,
        1725587117_u32,
        1866894511_u32,
    ])));
);
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(56)]
pub struct std_unordered_map_int__long__std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__long___ { #[offset(0)] #[byte_size(56)] pub __base : std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__long____true_ , }
impl Upcast<std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__long____true_> for std_unordered_map_int__long__std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__long___ {  fn upcast(__p: Ptr< std_unordered_map_int__long__std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__long___ > ) -> Ptr< std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__long____true_ >  { (__p).map_non_null(|__p| field_ptr!(__p, __base)) } }
impl Downcast<std_unordered_map_int__long__std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__long___> for std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__long____true_ {  fn downcast(__p: Ptr< std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__long____true_ > ) -> Ptr< std_unordered_map_int__long__std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__long___ >  { (__p).map_non_null(|__p| __p.derived_ptr::<std_unordered_map_int__long__std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__long___>(offset_of_field!(std_unordered_map_int__long__std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__long___, __base))) } }
impl std_unordered_map_int__long__std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__long___ { pub  fn constructor_1(this: Ptr<Self>, ) { { temporary!(__tmp_70: Value<std_hash_int_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_71: Value<std_equal_to_int_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_72: Value<CxxAllocator<(Value<i32>, Value<i64>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__long____true_::constructor_1(field_ptr!(this, __base), 0_usize , LvalueRef::bind(temporary!(__tmp_70 = Rc::new(RefCell::new(<std_hash_int_ >::default() ))) ), LvalueRef::bind(temporary!(__tmp_71 = Rc::new(RefCell::new(<std_equal_to_int_ >::default() ))) ), LvalueRef::bind(temporary!(__tmp_72 = Rc::new(RefCell::new(CxxAllocator::zero_init() ))) )) } ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
 } }); } pub  fn constructor_3(this: Ptr<Self>, _a0: LvalueRef<Const<std_unordered_map_int__long__std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__long___ >>, ) { let _a0 = _a0.const_cast(); std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__long____true_::constructor_13(field_ptr!(this, __base), LvalueRef::bind(field_ptr!(_a0 , __base) )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
 } }); } pub  fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<std_unordered_map_int__long__std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__long___ >, ) { let _a0 = _a0.as_pointer(); std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__long____true_::constructor_15(field_ptr!(this, __base), RvalueRef::bind(field_ptr!(_a0 , __base) )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
 } }); } pub fn try_emplace_6_long_ref ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_hash_iterator_std_pair_const_int__long___false_>, Value<bool>) > , key: LvalueRef<Const<i32 >>, args: LvalueRef<i64 >, ) { let this = this.as_pointer(); let key = key.const_cast(); let args = args.as_pointer(); let mut code : usize = ( { std_hash_int_ :: operator_call ( LvalueRef::bind(field_ptr!(field_ptr!(this , __base) , hash_) ) , (key.read()) , ) } ) ;
;
;
{ let mut node : Ptr< std___cpp2rust_hash_node_std_pair_const_int__long__ > = ( { std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__long____true_::__find_88_int ( LvalueRef::bind(field_ptr!(this , __base) ) , LvalueRef ::bind ( (key ).clone() ) , code , ) } ) ;
;
;
if ! ( node ).is_null() { __return .write ( (Rc::new(RefCell::new(({ let __v: Value<std___cpp2rust_hash_iterator_std_pair_const_int__long___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_hash_iterator_std_pair_const_int__long___false_::constructor_2(__v.as_pointer(), (node ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ))), Rc::new(RefCell::new((false )))) ) ;
return ;
;
} } __return .write ( { temporary!(__tmp_73: Value<std___cpp2rust_mapped > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));(Rc::new(RefCell::new((( { std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__long____true_::__attach ( LvalueRef::bind(field_ptr!(this , __base) ) , ( { temporary!(__tmp_73 = Rc::new(RefCell::new(<std___cpp2rust_mapped >::default() ))); std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__long____true_::__new_75_struct_std___cpp2rust_mapped_const_int_ref_long_ref ( LvalueRef::bind(field_ptr!(this , __base) ) , RvalueRef ::bind ( __tmp_73.as_pointer() ) , LvalueRef ::bind ( (key ).clone() ) , LvalueRef ::bind ( (args ).clone() ) , ) } ) , code , ) } ) ))), Rc::new(RefCell::new((true )))) } ) ;
return ;
;
} }
impl std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_129_29___int__int_ {
    pub fn constructor_1_1(
        this: Ptr<Self>,
        mut _a0: std___cpp2rust_elements_tag,
        f: RvalueRef<FnPtr<fn(i32, i32) -> i32>>,
        bound_2: LvalueRef<i32>,
        bound_3: RvalueRef<i32>,
    ) {
        let f = f.as_pointer();
        let bound_2 = bound_2.as_pointer();
        let bound_3 = bound_3.as_pointer();
        field!(this, f_).write((*f.upgrade().deref()).move_from());
        std_tuple_int__int_::constructor_3_1(
            field_ptr!(this, bound_),
            LvalueRef::bind((bound_2).clone()),
            RvalueRef::bind((bound_3).clone()),
        );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, TriviallyDestructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(12)]
pub struct std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_129_29___int__int_ {
    #[offset(0)]
    #[byte_size(1)]
    f_: FnPtr<fn(i32, i32) -> i32>,
    #[offset(4)]
    #[byte_size(8)]
    bound_: std_tuple_int__int_,
}
impl std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_129_29___int__int_ {
    pub fn operator_call_2(this: LvalueRef<Self>) -> i32 {
        let this = this.as_pointer();
        return ({
            std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_129_29___int__int_::__call_4_0_1(
                LvalueRef::bind(this.clone()),
                <std___cpp2rust_indices_0__1_>::default(),
            )
        });
    }
    fn __call_4_0_1(this: LvalueRef<Self>, mut _a0: std___cpp2rust_indices_0__1_) -> i32 {
        let this = this.as_pointer();
        return ({
            __invoke_5(
                LvalueRef::bind(field_ptr!(this, f_)),
                LvalueRef::bind(
                    ({
                        std___cpp2rust_bound_int__void_::get_1(LvalueRef::bind(
                            ({ get_56(LvalueRef::bind(field_ptr!(this, bound_))) }).as_pointer(),
                        ))
                    })
                    .as_pointer(),
                ),
                LvalueRef::bind(
                    ({
                        std___cpp2rust_bound_int__void_::get_1(LvalueRef::bind(
                            ({ get_57(LvalueRef::bind(field_ptr!(this, bound_))) }).as_pointer(),
                        ))
                    })
                    .as_pointer(),
                ),
            )
        });
    }
}
impl std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_135_18__ {
    pub fn constructor_1_1(
        this: Ptr<Self>,
        mut _a0: std___cpp2rust_elements_tag,
        f: RvalueRef<FnPtr<fn(Ptr<Vec<i8>>)>>,
    ) {
        let f = f.as_pointer();
        field!(this, f_).write((*f.upgrade().deref()).move_from());
        field!(this, bound_).write(<std_tuple__>::default());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(2)]
pub struct std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_135_18__ {
    #[offset(0)]
    #[byte_size(1)]
    f_: FnPtr<fn(Ptr<Vec<i8>>)>,
    #[offset(1)]
    #[byte_size(1)]
    bound_: std_tuple__,
}
impl std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_135_18__ {
    pub fn operator_call_2(this: LvalueRef<Self>, __return: Ptr<Vec<i8>>) {
        let this = this.as_pointer();
        ({
            std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_135_18__::__call_4(
                LvalueRef::bind(this.clone()),
                __return.clone(),
                <std___cpp2rust_indices__>::default(),
            )
        });
        return;
    }
    fn __call_4(this: LvalueRef<Self>, __return: Ptr<Vec<i8>>, mut _a0: std___cpp2rust_indices__) {
        let this = this.as_pointer();
        ({ __invoke_7(__return.clone(), LvalueRef::bind(field_ptr!(this, f_))) });
        return;
    }
}
impl std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_142_18___const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char___ { pub  fn constructor_1_1(this: Ptr<Self>, mut _a0: std___cpp2rust_elements_tag , f: RvalueRef<FnPtr<fn(Ptr< Vec<i8> > ,ParameterObject<Vec<i8> >,LvalueRef<Const<Vec<i8> >>,)> >, bound_2: Ptr< i8 > , bound_3: RvalueRef<Vec<i8> >, ) { let f = f.as_pointer(); let bound_3 = bound_3.as_pointer(); field!(this, f_).write((*f.upgrade().deref()) .move_from() ); std_tuple_const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char___::constructor_3_1(field_ptr!(this, bound_), (bound_2 ).clone() , RvalueRef::bind((bound_3 ).clone() )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, bound_)));
 } }); } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(48)]
pub struct std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_142_18___const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char___ { #[offset(0)] #[byte_size(1)] f_ : FnPtr<fn(Ptr< Vec<i8> > ,ParameterObject<Vec<i8> >,LvalueRef<Const<Vec<i8> >>,)> , #[offset(8)] #[byte_size(40)] bound_ : std_tuple_const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char___ , }
impl std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_142_18___const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char___ { pub  fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_142_18___const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char___ >, ) { let _a0 = _a0.as_pointer(); field!(this, f_).write((*_a0.upgrade().deref()) . f_ .move_from() ); std_tuple_const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char___::constructor_5(field_ptr!(this, bound_), RvalueRef::bind(field_ptr!(_a0 , bound_) )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, bound_)));
 } }); } pub fn operator_call_2 ( this: LvalueRef<Self> , __return: Ptr< Vec<i8> > , ) { let this = this.as_pointer(); ( { std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_142_18___const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char___::__call_4_0_1 ( LvalueRef::bind(this.clone()) , __return.clone() , <std___cpp2rust_indices_0__1_ >::default() , ) } ) ;
return ;
;
} fn __call_4_0_1 ( this: LvalueRef<Self> , __return: Ptr< Vec<i8> > , mut _a0 : std___cpp2rust_indices_0__1_ , ) { let this = this.as_pointer(); ( { __invoke_9 ( __return.clone() , LvalueRef ::bind ( field_ptr!(this , f_) ) , LvalueRef ::bind ( (( { std___cpp2rust_bound_const_char_ptr__void_::get_1 ( LvalueRef ::bind ( (( { get_58 ( LvalueRef ::bind ( field_ptr!(this , bound_) ) , ) } ) ).as_pointer() ) , ) } ) ).as_pointer() ) , LvalueRef ::bind ( (( { std___cpp2rust_bound_std_basic_string_char__std_char_traits_char___std_allocator_char____void_::get_1 ( LvalueRef ::bind ( (( { get_59 ( LvalueRef ::bind ( field_ptr!(this , bound_) ) , ) } ) ).as_pointer() ) , ) } ) ).as_pointer() ) , ) } ) ;
return ;
;
} }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_bound_int__result__ {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_bound_int__void_ {}
impl std___cpp2rust_bound_int__void_ {
    pub fn get_1(bound: LvalueRef<i32>) -> LvalueRef<i32> {
        let bound = bound.as_pointer();
        return LvalueRef::bind((bound).clone());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_bound_const_char_ptr__result__ {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_bound_const_char_ptr__void_ {}
impl std___cpp2rust_bound_const_char_ptr__void_ {
    pub fn get_1(bound: LvalueRef<Ptr<i8>>) -> LvalueRef<Ptr<i8>> {
        let bound = bound.as_pointer();
        return LvalueRef::bind((bound).clone());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_bound_std_basic_string_char___result__ {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_bound_std_basic_string_char__std_char_traits_char___std_allocator_char____void_
{}
impl
    std___cpp2rust_bound_std_basic_string_char__std_char_traits_char___std_allocator_char____void_
{
    pub fn get_1(bound: LvalueRef<Vec<i8>>) -> LvalueRef<Vec<i8>> {
        let bound = bound.as_pointer();
        return LvalueRef::bind((bound).clone());
    }
}
impl std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_129_29___int__int_ {}
impl std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_135_18__ {}
impl std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_142_18___const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char___ { }
pub fn bind_124(
    f: RvalueRef<FnPtr<fn(i32, i32) -> i32>>,
    args_1: LvalueRef<i32>,
    args_2: RvalueRef<i32>,
) -> std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_129_29___int__int_ {
    let f = f.as_pointer();
    let args_1 = args_1.as_pointer();
    let args_2 = args_2.as_pointer();
    return {
        let __v: Value<std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_129_29___int__int_> =
            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_129_29___int__int_::constructor_1_1(
            __v.as_pointer(),
            <std___cpp2rust_elements_tag>::default(),
            RvalueRef::bind((f).clone()),
            LvalueRef::bind((args_1).clone()),
            RvalueRef::bind((args_2).clone()),
        );
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    };
}
pub fn bind_125(
    f: RvalueRef<FnPtr<fn(Ptr<Vec<i8>>)>>,
) -> std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_135_18__ {
    let f = f.as_pointer();
    return {
        let __v: Value<std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_135_18__> =
            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_135_18__::constructor_1_1(
            __v.as_pointer(),
            <std___cpp2rust_elements_tag>::default(),
            RvalueRef::bind((f).clone()),
        );
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    };
}
pub fn bind_126(
    __return: Ptr< std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_142_18___const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char___ >,
    f: RvalueRef<FnPtr<fn(Ptr<Vec<i8>>, ParameterObject<Vec<i8>>, LvalueRef<Const<Vec<i8>>>)>>,
    args_1: Ptr<i8>,
    args_2: RvalueRef<Vec<i8>>,
) {
    let f = f.as_pointer();
    let args_2 = args_2.as_pointer();
    std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_142_18___const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char___::constructor_1_1(__return.clone(), <std___cpp2rust_elements_tag >::default() , RvalueRef::bind((f ).clone() ), (args_1 ).clone() , RvalueRef::bind((args_2 ).clone() )) ;
    return;
}
pub type std_future_errc = i32;
pub const std_future_errc_future_already_retrieved: std_future_errc = 1;
pub const std_future_errc_promise_already_satisfied: std_future_errc = 2;
pub const std_future_errc_no_state: std_future_errc = 3;
pub const std_future_errc_broken_promise: std_future_errc = 4;
#[derive(TypeTraits)]
#[is_three_way_comparable]
#[derive(CppRecord, Destructible)]
#[virtual_delete]
#[byte_size(8)]
pub struct std___cpp2rust_future_category {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std_error_category,
}
impl std___cpp2rust_future_category {
    const __VTABLE_0: std_error_category_VTable = std_error_category_VTable {
        __type: TypeInfo::of::<std___cpp2rust_future_category>(c"St26__cpp2rust_future_category"),
        __cast: |__this, __type| {
            let __p = (__this).derived_ptr::<std___cpp2rust_future_category>(offset_of_field!(
                std___cpp2rust_future_category,
                __base
            ));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<std___cpp2rust_future_category>() {
                return Some(Box::new(__p.clone()));
            }
            if __type == ::std::any::TypeId::of::<std_error_category>() {
                return Some(Box::new(
                    (__p).map_non_null(|__p| field_ptr!(__p, __base)).clone(),
                ));
            }
            None
        },
        __delete: |__this| {
            let __p = (__this).derived_ptr::<std___cpp2rust_future_category>(offset_of_field!(
                std___cpp2rust_future_category,
                __base
            ));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = (__this).derived_ptr::<std___cpp2rust_future_category>(offset_of_field!(
                std___cpp2rust_future_category,
                __base
            ));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        name: |__this| {
            std___cpp2rust_future_category::name(LvalueRef::bind(
                (__this.const_cast()).derived_ptr::<std___cpp2rust_future_category>(
                    offset_of_field!(std___cpp2rust_future_category, __base),
                ),
            ))
        },
        message: |__this, __a0, __a1| {
            std___cpp2rust_future_category::message(
                LvalueRef::bind(
                    (__this.const_cast()).derived_ptr::<std___cpp2rust_future_category>(
                        offset_of_field!(std___cpp2rust_future_category, __base),
                    ),
                ),
                __a0,
                __a1,
            )
        },
        default_error_condition: |__this, __a0| {
            std_error_category::default_error_condition(LvalueRef::bind(__this.const_cast()), __a0)
        },
        equivalent_8: |__this, __a0, __a1| {
            std_error_category::equivalent_8(LvalueRef::bind(__this.const_cast()), __a0, __a1)
        },
        equivalent_9: |__this, __a0, __a1| {
            std_error_category::equivalent_9(LvalueRef::bind(__this.const_cast()), __a0, __a1)
        },
    };
    pub fn name_virtual(this: LvalueRef<Const<std___cpp2rust_future_category>>) -> Ptr<i8> {
        std_error_category::name_virtual(LvalueRef::bind(
            (this.const_cast()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
    pub fn message_virtual(
        this: LvalueRef<Const<std___cpp2rust_future_category>>,
        __a0: Ptr<Vec<i8>>,
        __a1: i32,
    ) {
        std_error_category::message_virtual(
            LvalueRef::bind((this.const_cast()).map_non_null(|__p| field_ptr!(__p, __base))),
            __a0,
            __a1,
        )
    }
}
impl Upcast<std_error_category> for std___cpp2rust_future_category {
    fn upcast(__p: Ptr<std___cpp2rust_future_category>) -> Ptr<std_error_category> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std___cpp2rust_future_category> for std_error_category {
    fn downcast(__p: Ptr<std_error_category>) -> Ptr<std___cpp2rust_future_category> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std___cpp2rust_future_category>(offset_of_field!(
                std___cpp2rust_future_category,
                __base
            ))
        })
    }
}
impl Polymorphic for std___cpp2rust_future_category {
    fn dynamic_cast<__D: 'static>(__p: Ptr<std___cpp2rust_future_category>) -> Ptr<__D> {
        if __p.is_null() {
            return Ptr::null();
        }
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__cast;
        __f(__p.clone(), ::std::any::TypeId::of::<__D>())
            .map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap())
    }
}
impl std___cpp2rust_future_category {
    fn delete_virtual(__p: Ptr<std___cpp2rust_future_category>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std___cpp2rust_future_category {
    fn destroy_virtual(this: LvalueRef<std___cpp2rust_future_category>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std___cpp2rust_future_category {
    pub fn name(this: LvalueRef<Const<Self>>) -> Ptr<i8> {
        let this = this.const_cast();
        return Ptr::<i8>::from_string_literal(b"future");
    }
    pub fn message(this: LvalueRef<Const<Self>>, __return: Ptr<Vec<i8>>, mut code: i32) {
        let this = this.const_cast();
        'switch: {
            match { ((code) as std_future_errc) } {
                __v if __v == std_future_errc_broken_promise => {
                    __return.write({
                        let mut __bytes =
                            (Ptr::<i8>::from_string_literal(b"Broken promise")).to_c_bytes();
                        __bytes.push(0);
                        __bytes
                    });
                    return;
                }
                __v if __v == std_future_errc_future_already_retrieved => {
                    __return.write({
                        let mut __bytes =
                            (Ptr::<i8>::from_string_literal(b"Future already retrieved"))
                                .to_c_bytes();
                        __bytes.push(0);
                        __bytes
                    });
                    return;
                }
                __v if __v == std_future_errc_promise_already_satisfied => {
                    __return.write({
                        let mut __bytes =
                            (Ptr::<i8>::from_string_literal(b"Promise already satisfied"))
                                .to_c_bytes();
                        __bytes.push(0);
                        __bytes
                    });
                    return;
                }
                __v if __v == std_future_errc_no_state => {
                    __return.write({
                        let mut __bytes =
                            (Ptr::<i8>::from_string_literal(b"No associated state")).to_c_bytes();
                        __bytes.push(0);
                        __bytes
                    });
                    return;
                }
                _ => {}
            }
        };
        __return.write({
            let mut __bytes = (Ptr::<i8>::from_string_literal(b"Unknown error")).to_c_bytes();
            __bytes.push(0);
            __bytes
        });
        return;
    }
    pub fn constructor_1(this: Ptr<Self>) {
        std_error_category::constructor_1(field_ptr!(this, __base));
        field!(field!(this, __base), __vptr)
            .write(VPtr::new(&std___cpp2rust_future_category::__VTABLE_0));
    }
}
pub fn future_category_127() -> LvalueRef<Const<std_error_category>> {
    let _ = category_128.with(|_| ());
    return LvalueRef::bind(field_ptr!(category_128.with(|v| v.as_pointer()), __base));
}
pub fn make_error_code_129(mut e: std_future_errc) -> std_error_code {
    return {
        let __v: Value<std_error_code> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        std_error_code::constructor_2(
            __v.as_pointer(),
            (e as i32),
            LvalueRef::bind(({ future_category_127() }).const_cast()),
        );
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    };
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
#[byte_size(56)]
pub struct std_future_error {
    #[offset(0)]
    #[byte_size(40)]
    pub __base: std_logic_error,
    #[offset(40)]
    #[byte_size(16)]
    code_: std_error_code,
}
impl std_future_error {
    const __VTABLE_0: std_exception_VTable = std_exception_VTable {
        __type: TypeInfo::of::<std_future_error>(c"St12future_error"),
        __cast: |__this, __type| {
            let __p = (__this)
                .derived_ptr::<std_logic_error>(offset_of_field!(std_logic_error, __base))
                .derived_ptr::<std_future_error>(offset_of_field!(std_future_error, __base));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<std_future_error>() {
                return Some(Box::new(__p.clone()));
            }
            if __type == ::std::any::TypeId::of::<std_logic_error>() {
                return Some(Box::new(
                    (__p).map_non_null(|__p| field_ptr!(__p, __base)).clone(),
                ));
            }
            if __type == ::std::any::TypeId::of::<std_exception>() {
                return Some(Box::new(
                    (__p)
                        .map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base))
                        .clone(),
                ));
            }
            None
        },
        __delete: |__this| {
            let __p = (__this)
                .derived_ptr::<std_logic_error>(offset_of_field!(std_logic_error, __base))
                .derived_ptr::<std_future_error>(offset_of_field!(std_future_error, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = (__this)
                .derived_ptr::<std_logic_error>(offset_of_field!(std_logic_error, __base))
                .derived_ptr::<std_future_error>(offset_of_field!(std_future_error, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        what: |__this| {
            std_logic_error::what(LvalueRef::bind(
                (__this.const_cast())
                    .derived_ptr::<std_logic_error>(offset_of_field!(std_logic_error, __base)),
            ))
        },
    };
}
impl Upcast<std_logic_error> for std_future_error {
    fn upcast(__p: Ptr<std_future_error>) -> Ptr<std_logic_error> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std_future_error> for std_logic_error {
    fn downcast(__p: Ptr<std_logic_error>) -> Ptr<std_future_error> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std_future_error>(offset_of_field!(std_future_error, __base))
        })
    }
}
impl Upcast<std_exception> for std_future_error {
    fn upcast(__p: Ptr<std_future_error>) -> Ptr<std_exception> {
        (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base))
    }
}
impl Downcast<std_future_error> for std_exception {
    fn downcast(__p: Ptr<std_exception>) -> Ptr<std_future_error> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std_logic_error>(offset_of_field!(std_logic_error, __base))
                .derived_ptr::<std_future_error>(offset_of_field!(std_future_error, __base))
        })
    }
}
impl Polymorphic for std_future_error {
    fn dynamic_cast<__D: 'static>(__p: Ptr<std_future_error>) -> Ptr<__D> {
        if __p.is_null() {
            return Ptr::null();
        }
        let __p = (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base));
        let __f = __p.with(|__s| __s.__vptr).get().__cast;
        __f(__p.clone(), ::std::any::TypeId::of::<__D>())
            .map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap())
    }
}
impl std_future_error {
    fn delete_virtual(__p: Ptr<std_future_error>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std_future_error {
    fn destroy_virtual(this: LvalueRef<std_future_error>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std_future_error {
    pub fn constructor_1(this: Ptr<Self>, mut e: std_future_errc) {
        {
            temporary!(__tmp_76: Value<std_error_code > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_75: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_74: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            std_logic_error::constructor_1(
                field_ptr!(this, __base),
                LvalueRef::bind(temporary!(
                    __tmp_74 = Rc::new(RefCell::new({
                        let mut __s =
                            (Ptr::<i8>::from_string_literal(b"std::future_error: ")).to_c_bytes();
                        __s.extend_from_slice(
                            (&(*temporary!(
                                __tmp_75,
                                ({
                                    std_error_code::message(
                                        LvalueRef::bind(temporary!(
                                            __tmp_76 = Rc::new(RefCell::new(
                                                ({ make_error_code_129(e,) })
                                            ))
                                        )),
                                        __tmp_75.as_pointer(),
                                    )
                                })
                            )
                            .upgrade()
                            .deref())),
                        );
                        __s
                    }))
                )),
            )
        };
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(field!(this, __base), __base), __vptr)
            .write(VPtr::new(&std_future_error::__VTABLE_0));
        field!(this, code_).write(({ make_error_code_129(e) }));
    }
    pub fn code(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<std_error_code>> {
        let this = this.const_cast();
        return LvalueRef::bind(field_ptr!(this, code_));
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: LvalueRef<Const<std_future_error>>) {
        let _a0 = _a0.const_cast();
        std_logic_error::constructor_4(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(field!(this, __base), __base), __vptr)
            .write(VPtr::new(&std_future_error::__VTABLE_0));
        field!(this, code_).write(_a0.with(|__s| __s.code_.clone()));
    }
    pub fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<std_future_error>) {
        let _a0 = _a0.as_pointer();
        std_logic_error::constructor_5(
            field_ptr!(this, __base),
            RvalueRef::bind(field_ptr!(_a0, __base)),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(field!(this, __base), __base), __vptr)
            .write(VPtr::new(&std_future_error::__VTABLE_0));
        field!(this, code_).write({ (*_a0.upgrade().deref()).code_.clone() });
    }
}
pub type std_future_status = i32;
pub const std_future_status_ready: std_future_status = 0;
pub const std_future_status_timeout: std_future_status = 1;
pub const std_future_status_deferred: std_future_status = 2;
pub type std_launch = i32;
pub const std_launch_async: std_launch = 1;
pub const std_launch_deferred: std_launch = 2;
pub fn operator_bitand_130(mut a: std_launch, mut b: std_launch) -> std_launch {
    return (((a as i32) & (b as i32)) as std_launch);
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible)]
#[byte_size(16)]
pub struct std_future_int_ {
    #[offset(0)]
    #[byte_size(16)]
    pub __base: std___cpp2rust_future_int_,
}
impl Upcast<std___cpp2rust_future_int_> for std_future_int_ {
    fn upcast(__p: Ptr<std_future_int_>) -> Ptr<std___cpp2rust_future_int_> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std_future_int_> for std___cpp2rust_future_int_ {
    fn downcast(__p: Ptr<std___cpp2rust_future_int_>) -> Ptr<std_future_int_> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std_future_int_>(offset_of_field!(std_future_int_, __base))
        })
    }
}
impl std_future_int_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_2(
        this: Ptr<Self>,
        state: ParameterObject<std_shared_ptr_std___cpp2rust_future_state_int__>,
    ) {
        let state = state.as_pointer();
        {
            temporary!(__tmp_77: Value<std_shared_ptr_std___cpp2rust_future_state_int__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            std___cpp2rust_future_int_::constructor_2(
                field_ptr!(this, __base),
                ParameterObject::bind(temporary!(
                    __tmp_77,
                    std_shared_ptr_std___cpp2rust_future_state_int__::constructor_12(
                        __tmp_77.as_pointer(),
                        RvalueRef::bind((state).clone())
                    )
                )),
            )
        };
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<std_future_int_>) {
        let _a0 = _a0.as_pointer();
        std___cpp2rust_future_int_::constructor_5(
            field_ptr!(this, __base),
            RvalueRef::bind(field_ptr!(_a0, __base)),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
    }
    pub fn get(this: LvalueRef<Self>) -> i32 {
        let this = this.as_pointer();
        ({ std___cpp2rust_future_int_::state(LvalueRef::bind(field_ptr!(this, __base))) });
        object!(
            state,
            std_shared_ptr_std___cpp2rust_future_state_int__::constructor_12(RvalueRef::bind(
                field_ptr!(field_ptr!(this, __base), state_)
            ))
        );
        return (({
            std___cpp2rust_future_state_int_::get(LvalueRef::bind(
                ({
                    std_shared_ptr_std___cpp2rust_future_state_int__::operator_arrow(
                        LvalueRef::bind(state.as_pointer()),
                    )
                }),
            ))
        })
        .as_pointer()
        .read());
    }
    pub fn share(this: LvalueRef<Self>, __return: Ptr<std_shared_future_int_>) {
        let this = this.as_pointer();
        std_shared_future_int_::constructor_2(__return.clone(), RvalueRef::bind((this).clone()));
        return;
    }
}
impl Default for std_future_int_ {
    fn default() -> Self {
        {
            std_future_int_ {
                __base: <std___cpp2rust_future_int_>::default(),
            }
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible)]
#[byte_size(16)]
pub struct std_future_std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    #[offset(0)]
    #[byte_size(16)]
    pub __base:
        std___cpp2rust_future_std_basic_string_char__std_char_traits_char___std_allocator_char___,
}
impl
    Upcast<
        std___cpp2rust_future_std_basic_string_char__std_char_traits_char___std_allocator_char___,
    > for std_future_std_basic_string_char__std_char_traits_char___std_allocator_char___
{
    fn upcast(
        __p: Ptr<std_future_std_basic_string_char__std_char_traits_char___std_allocator_char___>,
    ) -> Ptr<
        std___cpp2rust_future_std_basic_string_char__std_char_traits_char___std_allocator_char___,
    > {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std_future_std_basic_string_char__std_char_traits_char___std_allocator_char___>
    for std___cpp2rust_future_std_basic_string_char__std_char_traits_char___std_allocator_char___
{
    fn downcast(
        __p: Ptr< std___cpp2rust_future_std_basic_string_char__std_char_traits_char___std_allocator_char___ >,
    ) -> Ptr<std_future_std_basic_string_char__std_char_traits_char___std_allocator_char___> {
        (__p).map_non_null(|__p| __p.derived_ptr::<std_future_std_basic_string_char__std_char_traits_char___std_allocator_char___>(offset_of_field!(std_future_std_basic_string_char__std_char_traits_char___std_allocator_char___, __base)))
    }
}
impl std_future_std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_2(
        this: Ptr<Self>,
        state: ParameterObject<std_shared_ptr_std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char____ >,
    ) {
        let state = state.as_pointer();
        {
            temporary!(__tmp_78: Value<std_shared_ptr_std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char____ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            std___cpp2rust_future_std_basic_string_char__std_char_traits_char___std_allocator_char___::constructor_2(field_ptr!(this, __base), ParameterObject::bind(temporary!(__tmp_78, std_shared_ptr_std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char____::constructor_12(__tmp_78.as_pointer(), RvalueRef::bind((state ).clone() )) )) )
        };
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
    }
    pub fn constructor_3(
        this: Ptr<Self>,
        _a0: RvalueRef<
            std_future_std_basic_string_char__std_char_traits_char___std_allocator_char___,
        >,
    ) {
        let _a0 = _a0.as_pointer();
        std___cpp2rust_future_std_basic_string_char__std_char_traits_char___std_allocator_char___::constructor_5(field_ptr!(this, __base), RvalueRef::bind(field_ptr!(_a0 , __base) )) ;
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
    }
    pub fn get(this: LvalueRef<Self>, __return: Ptr<Vec<i8>>) {
        let this = this.as_pointer();
        ({
            std___cpp2rust_future_std_basic_string_char__std_char_traits_char___std_allocator_char___::state ( LvalueRef::bind(field_ptr!(this , __base) ) , )
        });
        object!(state, std_shared_ptr_std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char____::constructor_12(RvalueRef::bind(field_ptr!(field_ptr!(this , __base) , state_) )));
        __return .write ( (( { std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char___::get ( LvalueRef::bind(( { std_shared_ptr_std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char____ :: operator_arrow ( LvalueRef::bind(state .as_pointer() ) , ) } ) ) , ) } ) ).as_pointer().with_mut(|__v: &mut Vec<i8>| __v.take_chars()) ) ;
        return;
    }
}
impl Default for std_future_std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    fn default() -> Self {
        {
            std_future_std_basic_string_char__std_char_traits_char___std_allocator_char___ { __base : <std___cpp2rust_future_std_basic_string_char__std_char_traits_char___std_allocator_char___ >::default() , }
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(16)]
pub struct std_shared_future_int_ {
    #[offset(0)]
    #[byte_size(16)]
    pub __base: std___cpp2rust_future_int_,
}
impl Upcast<std___cpp2rust_future_int_> for std_shared_future_int_ {
    fn upcast(__p: Ptr<std_shared_future_int_>) -> Ptr<std___cpp2rust_future_int_> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std_shared_future_int_> for std___cpp2rust_future_int_ {
    fn downcast(__p: Ptr<std___cpp2rust_future_int_>) -> Ptr<std_shared_future_int_> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std_shared_future_int_>(offset_of_field!(
                std_shared_future_int_,
                __base
            ))
        })
    }
}
impl std_shared_future_int_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_2(this: Ptr<Self>, other: RvalueRef<std_future_int_>) {
        let other = other.as_pointer();
        {
            temporary!(__tmp_79: Value<std_shared_ptr_std___cpp2rust_future_state_int__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            std___cpp2rust_future_int_::constructor_2(
                field_ptr!(this, __base),
                ParameterObject::bind(temporary!(
                    __tmp_79,
                    std_shared_ptr_std___cpp2rust_future_state_int__::constructor_12(
                        __tmp_79.as_pointer(),
                        RvalueRef::bind(field_ptr!(field_ptr!(other, __base), state_))
                    )
                )),
            )
        };
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
    }
    pub fn get(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<i32>> {
        let this = this.const_cast();
        return LvalueRef::bind(
            ({
                std___cpp2rust_future_state_int_::get(LvalueRef::bind(
                    ({
                        std___cpp2rust_future_int_::state(LvalueRef::bind(field_ptr!(this, __base)))
                    })
                    .as_pointer(),
                ))
            })
            .as_pointer(),
        );
    }
    pub fn constructor_4(this: Ptr<Self>, _a0: LvalueRef<Const<std_shared_future_int_>>) {
        let _a0 = _a0.const_cast();
        std___cpp2rust_future_int_::constructor_4(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
    }
    pub fn constructor_5(this: Ptr<Self>, _a0: RvalueRef<std_shared_future_int_>) {
        let _a0 = _a0.as_pointer();
        std___cpp2rust_future_int_::constructor_5(
            field_ptr!(this, __base),
            RvalueRef::bind(field_ptr!(_a0, __base)),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
    }
}
impl Default for std_shared_future_int_ {
    fn default() -> Self {
        {
            std_shared_future_int_ {
                __base: <std___cpp2rust_future_int_>::default(),
            }
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(16)]
pub struct std_shared_future_std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    #[offset(0)]
    #[byte_size(16)]
    pub __base:
        std___cpp2rust_future_std_basic_string_char__std_char_traits_char___std_allocator_char___,
}
impl
    Upcast<
        std___cpp2rust_future_std_basic_string_char__std_char_traits_char___std_allocator_char___,
    > for std_shared_future_std_basic_string_char__std_char_traits_char___std_allocator_char___
{
    fn upcast(
        __p: Ptr<
            std_shared_future_std_basic_string_char__std_char_traits_char___std_allocator_char___,
        >,
    ) -> Ptr<
        std___cpp2rust_future_std_basic_string_char__std_char_traits_char___std_allocator_char___,
    > {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std_shared_future_std_basic_string_char__std_char_traits_char___std_allocator_char___>
    for std___cpp2rust_future_std_basic_string_char__std_char_traits_char___std_allocator_char___
{
    fn downcast(
        __p: Ptr< std___cpp2rust_future_std_basic_string_char__std_char_traits_char___std_allocator_char___ >,
    ) -> Ptr<std_shared_future_std_basic_string_char__std_char_traits_char___std_allocator_char___>
    {
        (__p).map_non_null(|__p| __p.derived_ptr::<std_shared_future_std_basic_string_char__std_char_traits_char___std_allocator_char___>(offset_of_field!(std_shared_future_std_basic_string_char__std_char_traits_char___std_allocator_char___, __base)))
    }
}
impl std_shared_future_std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_4(
        this: Ptr<Self>,
        _a0: LvalueRef<Const<std_shared_future_std_basic_string_char__std_char_traits_char___std_allocator_char___ >>,
    ) {
        let _a0 = _a0.const_cast();
        std___cpp2rust_future_std_basic_string_char__std_char_traits_char___std_allocator_char___::constructor_4(field_ptr!(this, __base), LvalueRef::bind(field_ptr!(_a0 , __base) )) ;
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
    }
    pub fn constructor_5(
        this: Ptr<Self>,
        _a0: RvalueRef<
            std_shared_future_std_basic_string_char__std_char_traits_char___std_allocator_char___,
        >,
    ) {
        let _a0 = _a0.as_pointer();
        std___cpp2rust_future_std_basic_string_char__std_char_traits_char___std_allocator_char___::constructor_5(field_ptr!(this, __base), RvalueRef::bind(field_ptr!(_a0 , __base) )) ;
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
    }
}
impl Default
    for std_shared_future_std_basic_string_char__std_char_traits_char___std_allocator_char___
{
    fn default() -> Self {
        {
            std_shared_future_std_basic_string_char__std_char_traits_char___std_allocator_char___ { __base : <std___cpp2rust_future_std_basic_string_char__std_char_traits_char___std_allocator_char___ >::default() , }
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible)]
#[byte_size(16)]
pub struct std_promise_int_ {
    #[offset(0)]
    #[byte_size(16)]
    pub __base: std___cpp2rust_promise_int_,
}
impl Upcast<std___cpp2rust_promise_int_> for std_promise_int_ {
    fn upcast(__p: Ptr<std_promise_int_>) -> Ptr<std___cpp2rust_promise_int_> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std_promise_int_> for std___cpp2rust_promise_int_ {
    fn downcast(__p: Ptr<std___cpp2rust_promise_int_>) -> Ptr<std_promise_int_> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std_promise_int_>(offset_of_field!(std_promise_int_, __base))
        })
    }
}
impl std_promise_int_ {
    pub fn constructor_1(this: Ptr<Self>) {
        std___cpp2rust_promise_int_::constructor_1(field_ptr!(this, __base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
    }
    pub fn constructor_2(this: Ptr<Self>, _a0: RvalueRef<std_promise_int_>) {
        let _a0 = _a0.as_pointer();
        std___cpp2rust_promise_int_::constructor_2(
            field_ptr!(this, __base),
            RvalueRef::bind(field_ptr!(_a0, __base)),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
    }
    pub fn set_value_8(this: LvalueRef<Self>, value: RvalueRef<i32>) {
        let this = this.as_pointer();
        let value = value.as_pointer();
        ({
            std___cpp2rust_future_state_int_::set_1_int(
                LvalueRef::bind(
                    ({
                        std___cpp2rust_promise_int_::state(LvalueRef::bind(field_ptr!(
                            this, __base
                        )))
                    })
                    .as_pointer(),
                ),
                RvalueRef::bind((value).clone()),
            )
        });
        ({
            std___cpp2rust_future_base::finish(LvalueRef::bind(field_ptr!(
                ({
                    std_shared_ptr_std___cpp2rust_future_state_int__::operator_arrow(
                        LvalueRef::bind(field_ptr!(field_ptr!(this, __base), state_)),
                    )
                }),
                __base
            )))
        });
    }
}
impl std_packaged_task_int____ {
    pub fn constructor_2_1(
        this: Ptr<Self>,
        f: RvalueRef<std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_129_29___int__int_>,
    ) {
        let f = f.as_pointer();
        ({ make_shared_109(field_ptr!(this, state_)) });
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, state_)));
            }
        });
        std_unique_ptr_std___cpp2rust_task_int___std_default_delete_std___cpp2rust_task_int___::constructor_3_2(field_ptr!(this, task_), ({ let __p = Ptr::alloc(<std___cpp2rust_task_function_std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_129_29___int__int___int_  as ZeroInitialization>::zero_init()); std___cpp2rust_task_function_std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_129_29___int__int___int_::constructor_1_1(__p.clone(), RvalueRef::bind((f ).clone() )) ;
__p } ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, task_)));
            }
        });
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
#[byte_size(24)]
pub struct std_packaged_task_int____ {
    #[offset(0)]
    #[byte_size(16)]
    state_: std_shared_ptr_std___cpp2rust_future_state_int__,
    #[offset(16)]
    #[byte_size(8)]
    task_: std_unique_ptr_std___cpp2rust_task_int___std_default_delete_std___cpp2rust_task_int___,
}
impl std_packaged_task_int____ {
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, state_).write(<std_shared_ptr_std___cpp2rust_future_state_int__>::default());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, state_)));
            }
        });
        std_unique_ptr_std___cpp2rust_task_int___std_default_delete_std___cpp2rust_task_int___::constructor_1_1(field_ptr!(this, task_)) ;
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, task_)));
            }
        });
    }
    pub fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<std_packaged_task_int____>) {
        let _a0 = _a0.as_pointer();
        std_shared_ptr_std___cpp2rust_future_state_int__::constructor_12(
            field_ptr!(this, state_),
            RvalueRef::bind(field_ptr!(_a0, state_)),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, state_)));
            }
        });
        std_unique_ptr_std___cpp2rust_task_int___std_default_delete_std___cpp2rust_task_int___::constructor_6(field_ptr!(this, task_), RvalueRef::bind(field_ptr!(_a0 , task_) )) ;
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, task_)));
            }
        });
    }
    pub fn get_future(this: LvalueRef<Self>, __return: Ptr<std_future_int_>) {
        let this = this.as_pointer();
        ({ std_packaged_task_int____::check(LvalueRef::bind(this.clone())) });
        ({
            std___cpp2rust_future_base::retrieve(LvalueRef::bind(field_ptr!(
                ({
                    std_shared_ptr_std___cpp2rust_future_state_int__::operator_arrow(
                        LvalueRef::bind(field_ptr!(this, state_)),
                    )
                }),
                __base
            )))
        });
        {
            temporary!(__tmp_80: Value<std_shared_ptr_std___cpp2rust_future_state_int__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            std_future_int_::constructor_2(
                __return.clone(),
                ParameterObject::bind(temporary!(
                    __tmp_80,
                    std_shared_ptr_std___cpp2rust_future_state_int__::constructor_10(
                        __tmp_80.as_pointer(),
                        LvalueRef::bind(field_ptr!(this, state_))
                    )
                )),
            )
        };
        return;
    }
    pub fn operator_call(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        ({ std_packaged_task_int____::check(LvalueRef::bind(this.clone())) });
        ({
            std___cpp2rust_task_int_::run_virtual(
                LvalueRef::bind(
                    ({
                        std_unique_ptr_std___cpp2rust_task_int___std_default_delete_std___cpp2rust_task_int___ :: operator_arrow ( LvalueRef::bind(field_ptr!(this , task_) ) , )
                    }),
                ),
                LvalueRef::bind(
                    ({
                        std_shared_ptr_std___cpp2rust_future_state_int__::operator_deref(
                            LvalueRef::bind(field_ptr!(this, state_)),
                        )
                    })
                    .as_pointer(),
                ),
            )
        });
        ({
            std___cpp2rust_future_base::finish(LvalueRef::bind(field_ptr!(
                ({
                    std_shared_ptr_std___cpp2rust_future_state_int__::operator_arrow(
                        LvalueRef::bind(field_ptr!(this, state_)),
                    )
                }),
                __base
            )))
        });
    }
    fn check(this: LvalueRef<Const<Self>>) {
        let this = this.const_cast();
        if ({
            operator_eq_113(
                LvalueRef::bind(field_ptr!(this, state_)),
                Ptr::<()>::null().to_any(),
            )
        }) {
            ::libcc2rs::throw(
                {
                    let __p = Ptr::alloc(<std_future_error as ZeroInitialization>::zero_init());
                    std_future_error::constructor_1(__p.clone(), std_future_errc_no_state);
                    __p
                },
                "future_error",
                [
                    ("St12future_error", |__p| Box::new(__p)),
                    ("St11logic_error", |__p| {
                        Box::new((__p).map_non_null(|__p| field_ptr!(__p, __base)))
                    }),
                    ("St9exception", |__p| {
                        Box::new(
                            (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base)),
                        )
                    }),
                ],
            );
        }
    }
}
impl Destructible for std_packaged_task_int____ {
    fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_pointer();
        if !({
            operator_eq_113(
                LvalueRef::bind(field_ptr!(this, state_)),
                Ptr::<()>::null().to_any(),
            )
        }) {
            ({
                std___cpp2rust_future_base::abandon(LvalueRef::bind(field_ptr!(
                    ({
                        std_shared_ptr_std___cpp2rust_future_state_int__::operator_arrow(
                            LvalueRef::bind(field_ptr!(this, state_)),
                        )
                    }),
                    __base
                )))
            });
        }
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, task_)));
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, state_)));
    }
}
impl std_packaged_task_std_basic_string_char__std_char_traits_char___std_allocator_char______ {
    pub fn constructor_2_1(
        this: Ptr<Self>,
        f: RvalueRef<std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_135_18__>,
    ) {
        let f = f.as_pointer();
        ({ make_shared_111(field_ptr!(this, state_)) });
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, state_)));
            }
        });
        std_unique_ptr_std___cpp2rust_task_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_default_delete_std___cpp2rust_task_std_basic_string_char__std_char_traits_char___std_allocator_char_____::constructor_3_2(field_ptr!(this, task_), ({ let __p = Ptr::alloc(<std___cpp2rust_task_function_std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_135_18____std_basic_string_char__std_char_traits_char___std_allocator_char___  as ZeroInitialization>::zero_init()); std___cpp2rust_task_function_std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_135_18____std_basic_string_char__std_char_traits_char___std_allocator_char___::constructor_1_1(__p.clone(), RvalueRef::bind((f ).clone() )) ;
__p } ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, task_)));
            }
        });
    }
}
impl std_packaged_task_std_basic_string_char__std_char_traits_char___std_allocator_char______ {
    pub fn constructor_2_2(
        this: Ptr<Self>,
        f: RvalueRef<std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_142_18___const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char___ >,
    ) {
        let f = f.as_pointer();
        ({ make_shared_111(field_ptr!(this, state_)) });
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, state_)));
            }
        });
        std_unique_ptr_std___cpp2rust_task_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_default_delete_std___cpp2rust_task_std_basic_string_char__std_char_traits_char___std_allocator_char_____::constructor_3_2(field_ptr!(this, task_), ({ let __p = Ptr::alloc(<std___cpp2rust_task_function_std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_142_18___const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_basic_string_char__std_char_traits_char___std_allocator_char___  as ZeroInitialization>::zero_init()); std___cpp2rust_task_function_std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_142_18___const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_basic_string_char__std_char_traits_char___std_allocator_char___::constructor_1_1(__p.clone(), RvalueRef::bind((f ).clone() )) ;
__p } ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, task_)));
            }
        });
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
#[byte_size(24)]
pub struct std_packaged_task_std_basic_string_char__std_char_traits_char___std_allocator_char______ { #[offset(0)] #[byte_size(16)] state_ : std_shared_ptr_std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char____ , #[offset(16)] #[byte_size(8)] task_ : std_unique_ptr_std___cpp2rust_task_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_default_delete_std___cpp2rust_task_std_basic_string_char__std_char_traits_char___std_allocator_char_____ , }
impl std_packaged_task_std_basic_string_char__std_char_traits_char___std_allocator_char______ {
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, state_).write(<std_shared_ptr_std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char____ >::default() );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, state_)));
            }
        });
        std_unique_ptr_std___cpp2rust_task_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_default_delete_std___cpp2rust_task_std_basic_string_char__std_char_traits_char___std_allocator_char_____::constructor_1_1(field_ptr!(this, task_)) ;
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, task_)));
            }
        });
    }
    pub fn constructor_4(
        this: Ptr<Self>,
        _a0: RvalueRef<std_packaged_task_std_basic_string_char__std_char_traits_char___std_allocator_char______ >,
    ) {
        let _a0 = _a0.as_pointer();
        std_shared_ptr_std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char____::constructor_12(field_ptr!(this, state_), RvalueRef::bind(field_ptr!(_a0 , state_) )) ;
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, state_)));
            }
        });
        std_unique_ptr_std___cpp2rust_task_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_default_delete_std___cpp2rust_task_std_basic_string_char__std_char_traits_char___std_allocator_char_____::constructor_6(field_ptr!(this, task_), RvalueRef::bind(field_ptr!(_a0 , task_) )) ;
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, task_)));
            }
        });
    }
    pub fn get_future(
        this: LvalueRef<Self>,
        __return: Ptr<
            std_future_std_basic_string_char__std_char_traits_char___std_allocator_char___,
        >,
    ) {
        let this = this.as_pointer();
        ({
            std_packaged_task_std_basic_string_char__std_char_traits_char___std_allocator_char______::check ( LvalueRef::bind(this.clone()) , )
        });
        ({
            std___cpp2rust_future_base::retrieve(LvalueRef::bind(field_ptr!(
                ({
                    std_shared_ptr_std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char____ :: operator_arrow ( LvalueRef::bind(field_ptr!(this , state_) ) , )
                }),
                __base
            )))
        });
        {
            temporary!(__tmp_81: Value<std_shared_ptr_std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char____ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            std_future_std_basic_string_char__std_char_traits_char___std_allocator_char___::constructor_2(__return.clone(), ParameterObject::bind(temporary!(__tmp_81, std_shared_ptr_std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char____::constructor_10(__tmp_81.as_pointer(), LvalueRef::bind(field_ptr!(this , state_) )) )) )
        };
        return;
    }
    pub fn operator_call(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        ({
            std_packaged_task_std_basic_string_char__std_char_traits_char___std_allocator_char______::check ( LvalueRef::bind(this.clone()) , )
        });
        ({
            std___cpp2rust_task_std_basic_string_char__std_char_traits_char___std_allocator_char___::run_virtual ( LvalueRef::bind(( { std_unique_ptr_std___cpp2rust_task_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_default_delete_std___cpp2rust_task_std_basic_string_char__std_char_traits_char___std_allocator_char_____ :: operator_arrow ( LvalueRef::bind(field_ptr!(this , task_) ) , ) } ) ) , LvalueRef ::bind ( (( { std_shared_ptr_std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char____ :: operator_deref ( LvalueRef::bind(field_ptr!(this , state_) ) , ) } ) ).as_pointer() ) , )
        });
        ({
            std___cpp2rust_future_base::finish(LvalueRef::bind(field_ptr!(
                ({
                    std_shared_ptr_std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char____ :: operator_arrow ( LvalueRef::bind(field_ptr!(this , state_) ) , )
                }),
                __base
            )))
        });
    }
    fn check(this: LvalueRef<Const<Self>>) {
        let this = this.const_cast();
        if ({
            operator_eq_114(
                LvalueRef::bind(field_ptr!(this, state_)),
                Ptr::<()>::null().to_any(),
            )
        }) {
            ::libcc2rs::throw(
                {
                    let __p = Ptr::alloc(<std_future_error as ZeroInitialization>::zero_init());
                    std_future_error::constructor_1(__p.clone(), std_future_errc_no_state);
                    __p
                },
                "future_error",
                [
                    ("St12future_error", |__p| Box::new(__p)),
                    ("St11logic_error", |__p| {
                        Box::new((__p).map_non_null(|__p| field_ptr!(__p, __base)))
                    }),
                    ("St9exception", |__p| {
                        Box::new(
                            (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base)),
                        )
                    }),
                ],
            );
        }
    }
}
impl Destructible
    for std_packaged_task_std_basic_string_char__std_char_traits_char___std_allocator_char______
{
    fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_pointer();
        if !({
            operator_eq_114(
                LvalueRef::bind(field_ptr!(this, state_)),
                Ptr::<()>::null().to_any(),
            )
        }) {
            ({
                std___cpp2rust_future_base::abandon(LvalueRef::bind(field_ptr!(
                    ({
                        std_shared_ptr_std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char____ :: operator_arrow ( LvalueRef::bind(field_ptr!(this , state_) ) , )
                    }),
                    __base
                )))
            });
        }
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, task_)));
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, state_)));
    }
}
#[derive(TypeTraits, CppRecord, Destructible)]
#[virtual_delete]
#[byte_size(112)]
pub struct std___cpp2rust_future_base {
    #[offset(0)]
    #[byte_size(8)]
    pub __vptr: VPtr<std___cpp2rust_future_base_VTable>,
    #[offset(8)]
    #[byte_size(40)]
    mutex_: std_mutex,
    #[offset(48)]
    #[byte_size(48)]
    cond_: std_condition_variable,
    #[offset(96)]
    #[byte_size(8)]
    exception_: ExceptionPtr,
    #[offset(104)]
    claimed_: bool,
    #[offset(105)]
    ready_: bool,
    #[offset(106)]
    retrieved_: bool,
}
pub struct std___cpp2rust_future_base_VTable {
    pub __type: TypeInfo,
    pub __cast:
        fn(Ptr<std___cpp2rust_future_base>, ::std::any::TypeId) -> Option<Box<dyn ::std::any::Any>>,
    pub __delete: fn(Ptr<std___cpp2rust_future_base>),
    pub __destroy: fn(Ptr<std___cpp2rust_future_base>),
    pub is_deferred: fn(LvalueRef<Const<std___cpp2rust_future_base>>) -> bool,
    pub complete: fn(LvalueRef<std___cpp2rust_future_base>),
}
impl std___cpp2rust_future_base {
    const __VTABLE_0: std___cpp2rust_future_base_VTable = std___cpp2rust_future_base_VTable {
        __type: TypeInfo::of::<std___cpp2rust_future_base>(c"St22__cpp2rust_future_base"),
        __cast: |__this, __type| {
            let __p = __this;
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<std___cpp2rust_future_base>() {
                return Some(Box::new(__p.clone()));
            }
            None
        },
        __delete: |__this| {
            let __p = __this;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = __this;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        is_deferred: |__this| {
            std___cpp2rust_future_base::is_deferred(LvalueRef::bind(__this.const_cast()))
        },
        complete: |__this| {
            std___cpp2rust_future_base::complete(LvalueRef::bind(__this.as_pointer()))
        },
    };
    pub fn is_deferred_virtual(this: LvalueRef<Const<std___cpp2rust_future_base>>) -> bool {
        let __f = this.const_cast().with(|__s| __s.__vptr).get().is_deferred;
        __f(this)
    }
    pub fn complete_virtual(this: LvalueRef<std___cpp2rust_future_base>) {
        let __f = this.as_pointer().with(|__s| __s.__vptr).get().complete;
        __f(this)
    }
}
impl Polymorphic for std___cpp2rust_future_base {
    fn dynamic_cast<__D: 'static>(__p: Ptr<std___cpp2rust_future_base>) -> Ptr<__D> {
        if __p.is_null() {
            return Ptr::null();
        }
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__cast;
        __f(__p.clone(), ::std::any::TypeId::of::<__D>())
            .map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap())
    }
}
impl std___cpp2rust_future_base {
    fn delete_virtual(__p: Ptr<std___cpp2rust_future_base>) {
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std___cpp2rust_future_base {
    fn destroy_virtual(this: LvalueRef<std___cpp2rust_future_base>) {
        let __p = this.as_pointer();
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std___cpp2rust_future_base {
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, __vptr).write(VPtr::new(&std___cpp2rust_future_base::__VTABLE_0));
        std_mutex::constructor_1(field_ptr!(this, mutex_));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, mutex_)));
            }
        });
        std_condition_variable::constructor_1(field_ptr!(this, cond_));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, cond_)));
            }
        });
        field!(this, exception_).write(ExceptionPtr::default());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, exception_)));
            }
        });
        field!(this, claimed_).write(false);
        field!(this, ready_).write(false);
        field!(this, retrieved_).write(false);
    }
    pub fn is_deferred(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return false;
    }
    pub fn complete(this: LvalueRef<Self>) {
        let this = this.as_pointer();
    }
    pub fn wait(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        ({ std___cpp2rust_future_base::complete_virtual(LvalueRef::bind(this.clone())) });
        object!(
            lock,
            std_unique_lock_std_mutex_::constructor_2(LvalueRef::bind(field_ptr!(this, mutex_)))
        );
        'loop_: while !(this.with(|__s| __s.ready_)) {
            ({
                std_condition_variable::wait(
                    LvalueRef::bind(field_ptr!(this, cond_)),
                    LvalueRef::bind(lock.as_pointer()),
                )
            });
        }
    }
    pub fn claim(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        object!(
            lock,
            std_lock_guard_std_mutex_::constructor_1(LvalueRef::bind(field_ptr!(this, mutex_)))
        );
        if this.with(|__s| __s.claimed_) {
            ::libcc2rs::throw(
                {
                    let __p = Ptr::alloc(<std_future_error as ZeroInitialization>::zero_init());
                    std_future_error::constructor_1(
                        __p.clone(),
                        std_future_errc_promise_already_satisfied,
                    );
                    __p
                },
                "future_error",
                [
                    ("St12future_error", |__p| Box::new(__p)),
                    ("St11logic_error", |__p| {
                        Box::new((__p).map_non_null(|__p| field_ptr!(__p, __base)))
                    }),
                    ("St9exception", |__p| {
                        Box::new(
                            (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base)),
                        )
                    }),
                ],
            );
        }
        field!(this, claimed_).write(true);
    }
    pub fn unclaim(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        object!(
            lock,
            std_lock_guard_std_mutex_::constructor_1(LvalueRef::bind(field_ptr!(this, mutex_)))
        );
        field!(this, claimed_).write(false);
    }
    pub fn finish(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        object!(
            lock,
            std_lock_guard_std_mutex_::constructor_1(LvalueRef::bind(field_ptr!(this, mutex_)))
        );
        field!(this, ready_).write(true);
        ({ std_condition_variable::notify_all(LvalueRef::bind(field_ptr!(this, cond_))) });
    }
    pub fn set_exception(this: LvalueRef<Self>, exception: ExceptionPtr) {
        let this = this.as_pointer();
        let exception: Value<ExceptionPtr> = Rc::new(RefCell::new(exception));
        ({ std___cpp2rust_future_base::claim(LvalueRef::bind(this.clone())) });
        field!(this, exception_).write({ (*exception.borrow()).clone() });
    }
    pub fn abandon(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            object!(
                lock,
                std_lock_guard_std_mutex_::constructor_1(LvalueRef::bind(field_ptr!(this, mutex_)))
            );
            if this.with(|__s| __s.claimed_) {
                return;
            }
            field!(this, claimed_).write(true);
        }
        {
            temporary!(__tmp_82: Value<std_future_error > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            let __rhs = ({
                temporary!(
                    __tmp_82,
                    std_future_error::constructor_1(
                        __tmp_82.as_pointer(),
                        std_future_errc_broken_promise
                    )
                );
                make_exception_ptr_131(ParameterObject::bind(__tmp_82.as_pointer()))
            });
            field!(this, exception_).write(__rhs)
        };
        ({ std___cpp2rust_future_base::finish(LvalueRef::bind(this.clone())) });
    }
    pub fn retrieve(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        object!(
            lock,
            std_lock_guard_std_mutex_::constructor_1(LvalueRef::bind(field_ptr!(this, mutex_)))
        );
        if this.with(|__s| __s.retrieved_) {
            ::libcc2rs::throw(
                {
                    let __p = Ptr::alloc(<std_future_error as ZeroInitialization>::zero_init());
                    std_future_error::constructor_1(
                        __p.clone(),
                        std_future_errc_future_already_retrieved,
                    );
                    __p
                },
                "future_error",
                [
                    ("St12future_error", |__p| Box::new(__p)),
                    ("St11logic_error", |__p| {
                        Box::new((__p).map_non_null(|__p| field_ptr!(__p, __base)))
                    }),
                    ("St9exception", |__p| {
                        Box::new(
                            (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base)),
                        )
                    }),
                ],
            );
        }
        field!(this, retrieved_).write(true);
    }
    pub fn rethrow(this: LvalueRef<Const<Self>>) {
        let this = this.const_cast();
        if {
            temporary!(__tmp_83: Value<ExceptionPtr > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            !(((*this.upgrade().deref()).exception_)
                == (*temporary!(__tmp_83 = Rc::new(RefCell::new(ExceptionPtr::default())))
                    .upgrade()
                    .deref()))
        } {
            libcc2rs::rethrow_exception((this.with(|__s| __s.exception_.clone())));
        }
    }
    pub fn wait_until_8_struct_std_chrono_steady_clock_class_std_chrono_duration_long__struct_std_ratio_1__1000000000___(
        this: LvalueRef<Self>,
        time: LvalueRef<Const<std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___ >>,
    ) -> std_future_status {
        let this = this.as_pointer();
        let time = time.const_cast();
        if ({ std___cpp2rust_future_base::is_deferred_virtual(LvalueRef::bind(this.clone())) }) {
            return std_future_status_deferred;
        }
        object!(
            lock,
            std_unique_lock_std_mutex_::constructor_2(LvalueRef::bind(field_ptr!(this, mutex_)))
        );
        'loop_: while !(this.with(|__s| __s.ready_)) {
            if (({
                std_condition_variable::wait_until_9_struct_std_chrono_steady_clock_class_std_chrono_duration_long__struct_std_ratio_1__1000000000___ ( LvalueRef::bind(field_ptr!(this , cond_) ) , LvalueRef ::bind ( lock .as_pointer() ) , LvalueRef ::bind ( (time ).clone() ) , )
            }) == std_cv_status_timeout)
                && (!(this.with(|__s| __s.ready_)))
            {
                return std_future_status_timeout;
            }
        }
        return std_future_status_ready;
    }
}
#[derive(TypeTraits, CppRecord, Destructible)]
#[virtual_delete]
#[byte_size(120)]
pub struct std___cpp2rust_future_state_int_ {
    #[offset(0)]
    #[byte_size(112)]
    pub __base: std___cpp2rust_future_base,
    #[offset(112)]
    #[byte_size(8)]
    value_: std_unique_ptr_int__std_default_delete_int__,
}
impl std___cpp2rust_future_state_int_ {
    const __VTABLE_0: std___cpp2rust_future_base_VTable = std___cpp2rust_future_base_VTable {
        __type: TypeInfo::of::<std___cpp2rust_future_state_int_>(c"St23__cpp2rust_future_stateIiE"),
        __cast: |__this, __type| {
            let __p = (__this).derived_ptr::<std___cpp2rust_future_state_int_>(offset_of_field!(
                std___cpp2rust_future_state_int_,
                __base
            ));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<std___cpp2rust_future_state_int_>() {
                return Some(Box::new(__p.clone()));
            }
            if __type == ::std::any::TypeId::of::<std___cpp2rust_future_base>() {
                return Some(Box::new(
                    (__p).map_non_null(|__p| field_ptr!(__p, __base)).clone(),
                ));
            }
            None
        },
        __delete: |__this| {
            let __p = (__this).derived_ptr::<std___cpp2rust_future_state_int_>(offset_of_field!(
                std___cpp2rust_future_state_int_,
                __base
            ));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = (__this).derived_ptr::<std___cpp2rust_future_state_int_>(offset_of_field!(
                std___cpp2rust_future_state_int_,
                __base
            ));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        is_deferred: |__this| {
            std___cpp2rust_future_base::is_deferred(LvalueRef::bind(__this.const_cast()))
        },
        complete: |__this| {
            std___cpp2rust_future_base::complete(LvalueRef::bind(__this.as_pointer()))
        },
    };
}
impl Upcast<std___cpp2rust_future_base> for std___cpp2rust_future_state_int_ {
    fn upcast(__p: Ptr<std___cpp2rust_future_state_int_>) -> Ptr<std___cpp2rust_future_base> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std___cpp2rust_future_state_int_> for std___cpp2rust_future_base {
    fn downcast(__p: Ptr<std___cpp2rust_future_base>) -> Ptr<std___cpp2rust_future_state_int_> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std___cpp2rust_future_state_int_>(offset_of_field!(
                std___cpp2rust_future_state_int_,
                __base
            ))
        })
    }
}
impl Polymorphic for std___cpp2rust_future_state_int_ {
    fn dynamic_cast<__D: 'static>(__p: Ptr<std___cpp2rust_future_state_int_>) -> Ptr<__D> {
        if __p.is_null() {
            return Ptr::null();
        }
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__cast;
        __f(__p.clone(), ::std::any::TypeId::of::<__D>())
            .map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap())
    }
}
impl std___cpp2rust_future_state_int_ {
    fn delete_virtual(__p: Ptr<std___cpp2rust_future_state_int_>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std___cpp2rust_future_state_int_ {
    fn destroy_virtual(this: LvalueRef<std___cpp2rust_future_state_int_>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std___cpp2rust_future_state_int_ {
    pub fn get(this: LvalueRef<Self>) -> LvalueRef<i32> {
        let this = this.as_pointer();
        ({ std___cpp2rust_future_base::wait(LvalueRef::bind(field_ptr!(this, __base))) });
        ({ std___cpp2rust_future_base::rethrow(LvalueRef::bind(field_ptr!(this, __base))) });
        return LvalueRef::bind(
            ({
                std_unique_ptr_int__std_default_delete_int__::operator_deref(LvalueRef::bind(
                    field_ptr!(this, value_),
                ))
            })
            .as_pointer(),
        );
    }
    pub fn constructor_1(this: Ptr<Self>) {
        std___cpp2rust_future_base::constructor_1(field_ptr!(this, __base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(this, __base), __vptr)
            .write(VPtr::new(&std___cpp2rust_future_state_int_::__VTABLE_0));
        std_unique_ptr_int__std_default_delete_int__::constructor_1_1(field_ptr!(this, value_));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, value_)));
            }
        });
    }
    pub fn set_1_int(this: LvalueRef<Self>, value: RvalueRef<i32>) {
        let this = this.as_pointer();
        let value = value.as_pointer();
        ({ std___cpp2rust_future_base::claim(LvalueRef::bind(field_ptr!(this, __base))) });
        match ::libcc2rs::catch::<()>(&["..."], || {
            ({
                std_unique_ptr_int__std_default_delete_int__::reset(
                    LvalueRef::bind(field_ptr!(this, value_)),
                    Ptr::alloc((value.read())),
                )
            });
            ::libcc2rs::Flow::Next
        }) {
            Ok(::libcc2rs::Flow::Next) => {}
            Err(__caught) => {
                ({
                    std___cpp2rust_future_base::unclaim(LvalueRef::bind(field_ptr!(this, __base)))
                });
                ::libcc2rs::rethrow();
            }
            _ => unreachable!(),
        };
    }
    pub fn set_result_2_class__lambda_at_future_475_34__ref(
        this: LvalueRef<Self>,
        f: LvalueRef<FnPtr<fn() -> i32>>,
    ) {
        let this = this.as_pointer();
        let f = f.as_pointer();
        {
            temporary!(__tmp_84: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(
                    __tmp_84 = Rc::new(RefCell::new(
                        ({ ({ (*f.upgrade().deref()).clone() }).call() })
                    ))
                );
                std___cpp2rust_future_state_int_::set_1_int(
                    LvalueRef::bind(this.clone()),
                    RvalueRef::bind(__tmp_84.as_pointer()),
                )
            })
        };
    }
    pub fn set_result_2_class_std___cpp2rust_async_call_int__class__lambda_at_program_thread_pool_cpp_172_43___ref(
        this: LvalueRef<Self>,
        f: LvalueRef<std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43__>,
    ) {
        let this = this.as_pointer();
        let f = f.as_pointer();
        {
            temporary!(__tmp_85: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(
                    __tmp_85 = Rc::new(RefCell::new(
                        ({
                            std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43__ :: operator_call ( LvalueRef::bind((f ).clone()) , )
                        })
                    ))
                );
                std___cpp2rust_future_state_int_::set_1_int(
                    LvalueRef::bind(this.clone()),
                    RvalueRef::bind(__tmp_85.as_pointer()),
                )
            })
        };
    }
    pub fn set_result_2_class_std___cpp2rust_async_call_int__class__lambda_at_program_thread_pool_cpp_173_46___ref(
        this: LvalueRef<Self>,
        f: LvalueRef<std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46__>,
    ) {
        let this = this.as_pointer();
        let f = f.as_pointer();
        {
            temporary!(__tmp_86: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(
                    __tmp_86 = Rc::new(RefCell::new(
                        ({
                            std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46__ :: operator_call ( LvalueRef::bind((f ).clone()) , )
                        })
                    ))
                );
                std___cpp2rust_future_state_int_::set_1_int(
                    LvalueRef::bind(this.clone()),
                    RvalueRef::bind(__tmp_86.as_pointer()),
                )
            })
        };
    }
}
#[derive(TypeTraits, CppRecord, Destructible)]
#[virtual_delete]
#[byte_size(120)]
pub struct std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char___ { #[offset(0)] #[byte_size(112)] pub __base : std___cpp2rust_future_base , #[offset(112)] #[byte_size(8)] value_ : std_unique_ptr_std_basic_string_char__std_char_traits_char___std_allocator_char____std_default_delete_std_basic_string_char__std_char_traits_char___std_allocator_char____ , }
impl
    std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char___
{
    const __VTABLE_0: std___cpp2rust_future_base_VTable = std___cpp2rust_future_base_VTable {__type: TypeInfo::of::<std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char___>(c"St23__cpp2rust_future_stateINSt7__cxx1112basic_stringIcSt11char_traitsIcESaIcEEEE"),__cast: |__this, __type|  { let __p = (__this).derived_ptr::<std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char___>(offset_of_field!(std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char___, __base)); if __type == ::std::any::TypeId::of::<()>() { return Some(Box::new(__p.to_any().clone())); }if __type == ::std::any::TypeId::of::<std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char___>() { return Some(Box::new(__p.clone())); }if __type == ::std::any::TypeId::of::<std___cpp2rust_future_base>() { return Some(Box::new((__p).map_non_null(|__p| field_ptr!(__p, __base)).clone())); } None },__delete: |__this|  { let __p = (__this).derived_ptr::<std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char___>(offset_of_field!(std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char___, __base)); Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));__p.delete(); },__destroy: |__this|  { let __p = (__this).derived_ptr::<std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char___>(offset_of_field!(std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char___, __base)); Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) },is_deferred: |__this, |  { std___cpp2rust_future_base::is_deferred(LvalueRef::bind(__this.const_cast()), ) },complete: |__this, |  { std___cpp2rust_future_base::complete(LvalueRef::bind(__this.as_pointer()), ) },};
}
impl Upcast<std___cpp2rust_future_base> for std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char___ {  fn upcast(__p: Ptr< std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char___ > ) -> Ptr< std___cpp2rust_future_base >  { (__p).map_non_null(|__p| field_ptr!(__p, __base)) } }
impl Downcast<std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char___> for std___cpp2rust_future_base {  fn downcast(__p: Ptr< std___cpp2rust_future_base > ) -> Ptr< std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char___ >  { (__p).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char___>(offset_of_field!(std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char___, __base))) } }
impl Polymorphic for std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char___ {  fn dynamic_cast<__D: 'static>(__p: Ptr< std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char___ > ) -> Ptr<__D> { if __p.is_null() { return Ptr::null(); } let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base)); let __f = __p.with(|__s| __s.__vptr).get().__cast; __f(__p.clone(), ::std::any::TypeId::of::<__D>()).map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap()) } }
impl
    std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char___
{
    fn delete_virtual(
        __p: Ptr< std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char___ >,
    ) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl
    std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char___
{
    fn destroy_virtual(
        this: LvalueRef<std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char___>,
    ) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl
    std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char___
{
    pub fn get(this: LvalueRef<Self>) -> LvalueRef<Vec<i8>> {
        let this = this.as_pointer();
        ({ std___cpp2rust_future_base::wait(LvalueRef::bind(field_ptr!(this, __base))) });
        ({ std___cpp2rust_future_base::rethrow(LvalueRef::bind(field_ptr!(this, __base))) });
        return LvalueRef ::bind ( (( { std_unique_ptr_std_basic_string_char__std_char_traits_char___std_allocator_char____std_default_delete_std_basic_string_char__std_char_traits_char___std_allocator_char____ :: operator_deref ( LvalueRef::bind(field_ptr!(this , value_) ) , ) } ) ).as_pointer() ) ;
    }
    pub fn constructor_1(this: Ptr<Self>) {
        std___cpp2rust_future_base::constructor_1(field_ptr!(this, __base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(this, __base), __vptr).write(VPtr::new(&std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char___::__VTABLE_0));
        std_unique_ptr_std_basic_string_char__std_char_traits_char___std_allocator_char____std_default_delete_std_basic_string_char__std_char_traits_char___std_allocator_char____::constructor_1_1(field_ptr!(this, value_)) ;
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, value_)));
            }
        });
    }
    pub fn set_1_class_std_basic_string_char_(this: LvalueRef<Self>, value: RvalueRef<Vec<i8>>) {
        let this = this.as_pointer();
        let value = value.as_pointer();
        ({ std___cpp2rust_future_base::claim(LvalueRef::bind(field_ptr!(this, __base))) });
        match ::libcc2rs::catch::<()>(&["..."], || {
            ({
                std_unique_ptr_std_basic_string_char__std_char_traits_char___std_allocator_char____std_default_delete_std_basic_string_char__std_char_traits_char___std_allocator_char____::reset ( LvalueRef::bind(field_ptr!(this , value_) ) , Ptr::alloc( value.with_mut(|__v: &mut Vec<i8>| __v.take_chars()) ) , )
            });
            ::libcc2rs::Flow::Next
        }) {
            Ok(::libcc2rs::Flow::Next) => {}
            Err(__caught) => {
                ({
                    std___cpp2rust_future_base::unclaim(LvalueRef::bind(field_ptr!(this, __base)))
                });
                ::libcc2rs::rethrow();
            }
            _ => unreachable!(),
        };
    }
    pub fn set_result_2_class__lambda_at_future_475_34__ref(
        this: LvalueRef<Self>,
        f: LvalueRef<FnPtr<fn(Ptr<Vec<i8>>)>>,
    ) {
        let this = this.as_pointer();
        let f = f.as_pointer();
        {
            temporary!(__tmp_87: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(
                    __tmp_87,
                    ({ ({ (*f.upgrade().deref()).clone() }).call(__tmp_87.as_pointer(),) })
                );
                std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char___::set_1_class_std_basic_string_char_ ( LvalueRef::bind(this.clone()) , RvalueRef ::bind ( __tmp_87.as_pointer() ) , )
            })
        };
    }
    pub fn set_result_2_class__lambda_at_future_475_34__ref_2(
        this: LvalueRef<Self>,
        f: LvalueRef<FnPtr<fn(Ptr<Vec<i8>>)>>,
    ) {
        let this = this.as_pointer();
        let f = f.as_pointer();
        {
            temporary!(__tmp_88: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(
                    __tmp_88,
                    ({ ({ (*f.upgrade().deref()).clone() }).call(__tmp_88.as_pointer(),) })
                );
                std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char___::set_1_class_std_basic_string_char_ ( LvalueRef::bind(this.clone()) , RvalueRef ::bind ( __tmp_88.as_pointer() ) , )
            })
        };
    }
}
pub fn __cpp2rust_set_result_132(
    state: LvalueRef<std___cpp2rust_future_state_int_>,
    f: RvalueRef<FnPtr<fn() -> i32>>,
) {
    let state = state.as_pointer();
    let f = f.as_pointer();
    match ::libcc2rs::catch::<()>(&["..."], || {
        ({
            std___cpp2rust_future_state_int_::set_result_2_class__lambda_at_future_475_34__ref(
                LvalueRef::bind((state).clone()),
                LvalueRef::bind((f).clone()),
            )
        });
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            ({
                std___cpp2rust_future_base::set_exception(
                    LvalueRef::bind(field_ptr!(state, __base)),
                    libcc2rs::current_exception(),
                )
            });
        }
        _ => unreachable!(),
    };
}
pub fn __cpp2rust_set_result_133(
    state: LvalueRef<std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char___ >,
    f: RvalueRef<FnPtr<fn(Ptr<Vec<i8>>)>>,
) {
    let state = state.as_pointer();
    let f = f.as_pointer();
    match ::libcc2rs::catch::<()>(&["..."], || {
        ({
            std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char___::set_result_2_class__lambda_at_future_475_34__ref ( LvalueRef::bind((state ).clone()) , LvalueRef ::bind ( (f ).clone() ) , )
        });
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            ({
                std___cpp2rust_future_base::set_exception(
                    LvalueRef::bind(field_ptr!(state, __base)),
                    libcc2rs::current_exception(),
                )
            });
        }
        _ => unreachable!(),
    };
}
pub fn __cpp2rust_set_result_134(
    state: LvalueRef<std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char___ >,
    f: RvalueRef<FnPtr<fn(Ptr<Vec<i8>>)>>,
) {
    let state = state.as_pointer();
    let f = f.as_pointer();
    match ::libcc2rs::catch::<()>(&["..."], || {
        ({
            std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char___::set_result_2_class__lambda_at_future_475_34__ref_2 ( LvalueRef::bind((state ).clone()) , LvalueRef ::bind ( (f ).clone() ) , )
        });
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            ({
                std___cpp2rust_future_base::set_exception(
                    LvalueRef::bind(field_ptr!(state, __base)),
                    libcc2rs::current_exception(),
                )
            });
        }
        _ => unreachable!(),
    };
}
pub fn __cpp2rust_set_result_135(
    state: LvalueRef<std___cpp2rust_future_state_int_>,
    f: LvalueRef<std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43__>,
) {
    let state = state.as_pointer();
    let f = f.as_pointer();
    match ::libcc2rs::catch::<()>(&["..."], || {
        ({
            std___cpp2rust_future_state_int_::set_result_2_class_std___cpp2rust_async_call_int__class__lambda_at_program_thread_pool_cpp_172_43___ref ( LvalueRef::bind((state ).clone()) , LvalueRef ::bind ( (f ).clone() ) , )
        });
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            ({
                std___cpp2rust_future_base::set_exception(
                    LvalueRef::bind(field_ptr!(state, __base)),
                    libcc2rs::current_exception(),
                )
            });
        }
        _ => unreachable!(),
    };
}
pub fn __cpp2rust_set_result_136(
    state: LvalueRef<std___cpp2rust_future_state_int_>,
    f: LvalueRef<std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46__>,
) {
    let state = state.as_pointer();
    let f = f.as_pointer();
    match ::libcc2rs::catch::<()>(&["..."], || {
        ({
            std___cpp2rust_future_state_int_::set_result_2_class_std___cpp2rust_async_call_int__class__lambda_at_program_thread_pool_cpp_173_46___ref ( LvalueRef::bind((state ).clone()) , LvalueRef ::bind ( (f ).clone() ) , )
        });
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            ({
                std___cpp2rust_future_base::set_exception(
                    LvalueRef::bind(field_ptr!(state, __base)),
                    libcc2rs::current_exception(),
                )
            });
        }
        _ => unreachable!(),
    };
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(16)]
pub struct std___cpp2rust_future_int_ {
    #[offset(0)]
    #[byte_size(16)]
    state_: std_shared_ptr_std___cpp2rust_future_state_int__,
}
impl std___cpp2rust_future_int_ {
    fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    fn constructor_2(
        this: Ptr<Self>,
        state: ParameterObject<std_shared_ptr_std___cpp2rust_future_state_int__>,
    ) {
        let state = state.as_pointer();
        std_shared_ptr_std___cpp2rust_future_state_int__::constructor_12(
            field_ptr!(this, state_),
            RvalueRef::bind((state).clone()),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, state_)));
            }
        });
    }
    fn state(this: LvalueRef<Const<Self>>) -> LvalueRef<std___cpp2rust_future_state_int_> {
        let this = this.const_cast();
        if ({
            operator_eq_113(
                LvalueRef::bind(field_ptr!(this, state_)),
                Ptr::<()>::null().to_any(),
            )
        }) {
            ::libcc2rs::throw(
                {
                    let __p = Ptr::alloc(<std_future_error as ZeroInitialization>::zero_init());
                    std_future_error::constructor_1(__p.clone(), std_future_errc_no_state);
                    __p
                },
                "future_error",
                [
                    ("St12future_error", |__p| Box::new(__p)),
                    ("St11logic_error", |__p| {
                        Box::new((__p).map_non_null(|__p| field_ptr!(__p, __base)))
                    }),
                    ("St9exception", |__p| {
                        Box::new(
                            (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base)),
                        )
                    }),
                ],
            );
        }
        return LvalueRef::bind(
            ({
                std_shared_ptr_std___cpp2rust_future_state_int__::operator_deref(LvalueRef::bind(
                    field_ptr!(this, state_),
                ))
            })
            .as_pointer(),
        );
    }
    pub fn constructor_4(this: Ptr<Self>, _a0: LvalueRef<Const<std___cpp2rust_future_int_>>) {
        let _a0 = _a0.const_cast();
        std_shared_ptr_std___cpp2rust_future_state_int__::constructor_10(
            field_ptr!(this, state_),
            LvalueRef::bind(field_ptr!(_a0, state_)),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, state_)));
            }
        });
    }
    pub fn constructor_5(this: Ptr<Self>, _a0: RvalueRef<std___cpp2rust_future_int_>) {
        let _a0 = _a0.as_pointer();
        std_shared_ptr_std___cpp2rust_future_state_int__::constructor_12(
            field_ptr!(this, state_),
            RvalueRef::bind(field_ptr!(_a0, state_)),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, state_)));
            }
        });
    }
    pub fn wait_for_3_long_struct_std_ratio_1_(
        this: LvalueRef<Const<Self>>,
        time: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1__>>,
    ) -> std_future_status {
        let this = this.const_cast();
        let time = time.const_cast();
        return {
            temporary!(__tmp_89: Value<std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                let __object = field_ptr!(
                    ({ std___cpp2rust_future_int_::state(LvalueRef::bind(this.clone()),) })
                        .as_pointer(),
                    __base
                );
                temporary!(
                    __tmp_89 = Rc::new(RefCell::new(
                        ({ __cpp2rust_deadline_106(LvalueRef::bind((time).clone()),) })
                    ))
                );
                std___cpp2rust_future_base::wait_until_8_struct_std_chrono_steady_clock_class_std_chrono_duration_long__struct_std_ratio_1__1000000000___ ( LvalueRef::bind(__object) , LvalueRef ::bind ( __tmp_89.as_pointer() ) , )
            })
        };
    }
}
impl Default for std___cpp2rust_future_int_ {
    fn default() -> Self {
        {
            std___cpp2rust_future_int_ {
                state_: <std_shared_ptr_std___cpp2rust_future_state_int__>::default(),
            }
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(16)]
pub struct std___cpp2rust_future_std_basic_string_char__std_char_traits_char___std_allocator_char___ { #[offset(0)] #[byte_size(16)] state_ : std_shared_ptr_std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char____ , }
impl std___cpp2rust_future_std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    fn constructor_2(
        this: Ptr<Self>,
        state: ParameterObject<std_shared_ptr_std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char____ >,
    ) {
        let state = state.as_pointer();
        std_shared_ptr_std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char____::constructor_12(field_ptr!(this, state_), RvalueRef::bind((state ).clone() )) ;
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, state_)));
            }
        });
    }    fn state ( this: LvalueRef<Const<Self>> , ) -> LvalueRef<std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char___ >{
        let this = this.const_cast();
        if ({
            operator_eq_114(
                LvalueRef::bind(field_ptr!(this, state_)),
                Ptr::<()>::null().to_any(),
            )
        }) {
            ::libcc2rs::throw(
                {
                    let __p = Ptr::alloc(<std_future_error as ZeroInitialization>::zero_init());
                    std_future_error::constructor_1(__p.clone(), std_future_errc_no_state);
                    __p
                },
                "future_error",
                [
                    ("St12future_error", |__p| Box::new(__p)),
                    ("St11logic_error", |__p| {
                        Box::new((__p).map_non_null(|__p| field_ptr!(__p, __base)))
                    }),
                    ("St9exception", |__p| {
                        Box::new(
                            (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base)),
                        )
                    }),
                ],
            );
        }
        return LvalueRef ::bind ( (( { std_shared_ptr_std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char____ :: operator_deref ( LvalueRef::bind(field_ptr!(this , state_) ) , ) } ) ).as_pointer() ) ;
    }
    pub fn constructor_4(
        this: Ptr<Self>,
        _a0: LvalueRef<Const<std___cpp2rust_future_std_basic_string_char__std_char_traits_char___std_allocator_char___ >>,
    ) {
        let _a0 = _a0.const_cast();
        std_shared_ptr_std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char____::constructor_10(field_ptr!(this, state_), LvalueRef::bind(field_ptr!(_a0 , state_) )) ;
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, state_)));
            }
        });
    }
    pub fn constructor_5(
        this: Ptr<Self>,
        _a0: RvalueRef<std___cpp2rust_future_std_basic_string_char__std_char_traits_char___std_allocator_char___ >,
    ) {
        let _a0 = _a0.as_pointer();
        std_shared_ptr_std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char____::constructor_12(field_ptr!(this, state_), RvalueRef::bind(field_ptr!(_a0 , state_) )) ;
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, state_)));
            }
        });
    }
}
impl Default
    for std___cpp2rust_future_std_basic_string_char__std_char_traits_char___std_allocator_char___
{
    fn default() -> Self {
        {
            std___cpp2rust_future_std_basic_string_char__std_char_traits_char___std_allocator_char___ { state_ : <std_shared_ptr_std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char____ >::default() , }
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
#[byte_size(16)]
pub struct std___cpp2rust_promise_int_ {
    #[offset(0)]
    #[byte_size(16)]
    state_: std_shared_ptr_std___cpp2rust_future_state_int__,
}
impl std___cpp2rust_promise_int_ {
    pub fn constructor_1(this: Ptr<Self>) {
        ({ make_shared_109(field_ptr!(this, state_)) });
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, state_)));
            }
        });
    }
    pub fn constructor_2(this: Ptr<Self>, _a0: RvalueRef<std___cpp2rust_promise_int_>) {
        let _a0 = _a0.as_pointer();
        std_shared_ptr_std___cpp2rust_future_state_int__::constructor_12(
            field_ptr!(this, state_),
            RvalueRef::bind(field_ptr!(_a0, state_)),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, state_)));
            }
        });
    }
    pub fn get_future(this: LvalueRef<Self>, __return: Ptr<std_future_int_>) {
        let this = this.as_pointer();
        ({
            std___cpp2rust_future_base::retrieve(LvalueRef::bind(field_ptr!(
                ({ std___cpp2rust_promise_int_::state(LvalueRef::bind(this.clone()),) })
                    .as_pointer(),
                __base
            )))
        });
        {
            temporary!(__tmp_90: Value<std_shared_ptr_std___cpp2rust_future_state_int__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            std_future_int_::constructor_2(
                __return.clone(),
                ParameterObject::bind(temporary!(
                    __tmp_90,
                    std_shared_ptr_std___cpp2rust_future_state_int__::constructor_10(
                        __tmp_90.as_pointer(),
                        LvalueRef::bind(field_ptr!(this, state_))
                    )
                )),
            )
        };
        return;
    }
    fn state(this: LvalueRef<Self>) -> LvalueRef<std___cpp2rust_future_state_int_> {
        let this = this.as_pointer();
        if ({
            operator_eq_113(
                LvalueRef::bind(field_ptr!(this, state_)),
                Ptr::<()>::null().to_any(),
            )
        }) {
            ::libcc2rs::throw(
                {
                    let __p = Ptr::alloc(<std_future_error as ZeroInitialization>::zero_init());
                    std_future_error::constructor_1(__p.clone(), std_future_errc_no_state);
                    __p
                },
                "future_error",
                [
                    ("St12future_error", |__p| Box::new(__p)),
                    ("St11logic_error", |__p| {
                        Box::new((__p).map_non_null(|__p| field_ptr!(__p, __base)))
                    }),
                    ("St9exception", |__p| {
                        Box::new(
                            (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base)),
                        )
                    }),
                ],
            );
        }
        return LvalueRef::bind(
            ({
                std_shared_ptr_std___cpp2rust_future_state_int__::operator_deref(LvalueRef::bind(
                    field_ptr!(this, state_),
                ))
            })
            .as_pointer(),
        );
    }
}
impl Destructible for std___cpp2rust_promise_int_ {
    fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_pointer();
        if !({
            operator_eq_113(
                LvalueRef::bind(field_ptr!(this, state_)),
                Ptr::<()>::null().to_any(),
            )
        }) {
            ({
                std___cpp2rust_future_base::abandon(LvalueRef::bind(field_ptr!(
                    ({
                        std_shared_ptr_std___cpp2rust_future_state_int__::operator_arrow(
                            LvalueRef::bind(field_ptr!(this, state_)),
                        )
                    }),
                    __base
                )))
            });
        }
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, state_)));
    }
}
#[derive(TypeTraits, CppRecord, Destructible, Memberwise, MoveAssignable)]
#[virtual_delete]
#[memberwise(copy_assign)]
#[byte_size(8)]
pub struct std___cpp2rust_task_int_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __vptr: VPtr<std___cpp2rust_task_int__VTable>,
}
pub struct std___cpp2rust_task_int__VTable {
    pub __type: TypeInfo,
    pub __cast:
        fn(Ptr<std___cpp2rust_task_int_>, ::std::any::TypeId) -> Option<Box<dyn ::std::any::Any>>,
    pub __delete: fn(Ptr<std___cpp2rust_task_int_>),
    pub __destroy: fn(Ptr<std___cpp2rust_task_int_>),
    pub run: fn(LvalueRef<std___cpp2rust_task_int_>, LvalueRef<std___cpp2rust_future_state_int_>),
}
impl std___cpp2rust_task_int_ {
    const __VTABLE_0: std___cpp2rust_task_int__VTable = std___cpp2rust_task_int__VTable {
        __type: TypeInfo::of::<std___cpp2rust_task_int_>(c"St15__cpp2rust_taskIiJEE"),
        __cast: |__this, __type| {
            let __p = __this;
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<std___cpp2rust_task_int_>() {
                return Some(Box::new(__p.clone()));
            }
            None
        },
        __delete: |_| pure_virtual_call(),
        __destroy: |_| pure_virtual_call(),
        run: |__this, __a0| pure_virtual_call(),
    };
    pub fn run_virtual(
        this: LvalueRef<std___cpp2rust_task_int_>,
        __a0: LvalueRef<std___cpp2rust_future_state_int_>,
    ) {
        let __f = this.as_pointer().with(|__s| __s.__vptr).get().run;
        __f(this, __a0)
    }
}
impl Polymorphic for std___cpp2rust_task_int_ {
    fn dynamic_cast<__D: 'static>(__p: Ptr<std___cpp2rust_task_int_>) -> Ptr<__D> {
        if __p.is_null() {
            return Ptr::null();
        }
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__cast;
        __f(__p.clone(), ::std::any::TypeId::of::<__D>())
            .map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap())
    }
}
impl std___cpp2rust_task_int_ {
    fn delete_virtual(__p: Ptr<std___cpp2rust_task_int_>) {
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std___cpp2rust_task_int_ {
    fn destroy_virtual(this: LvalueRef<std___cpp2rust_task_int_>) {
        let __p = this.as_pointer();
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std___cpp2rust_task_int_ {
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<std___cpp2rust_task_int_>>) {
        let _a0 = _a0.const_cast();
        field!(this, __vptr).write(VPtr::new(&std___cpp2rust_task_int_::__VTABLE_0));
    }
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, __vptr).write(VPtr::new(&std___cpp2rust_task_int_::__VTABLE_0));
    }
}
#[derive(TypeTraits, CppRecord, Destructible, Memberwise, MoveAssignable)]
#[virtual_delete]
#[memberwise(copy_assign)]
#[byte_size(8)]
pub struct std___cpp2rust_task_std_basic_string_char__std_char_traits_char___std_allocator_char___ { #[offset(0)] #[byte_size(8)] pub __vptr: VPtr<std___cpp2rust_task_std_basic_string_char__std_char_traits_char___std_allocator_char____VTable>, }
pub struct std___cpp2rust_task_std_basic_string_char__std_char_traits_char___std_allocator_char____VTable { pub __type: TypeInfo, pub __cast:  fn(Ptr< std___cpp2rust_task_std_basic_string_char__std_char_traits_char___std_allocator_char___ > , ::std::any::TypeId) -> Option<Box<dyn ::std::any::Any>>, pub __delete:  fn(Ptr< std___cpp2rust_task_std_basic_string_char__std_char_traits_char___std_allocator_char___ > ), pub __destroy:  fn(Ptr< std___cpp2rust_task_std_basic_string_char__std_char_traits_char___std_allocator_char___ > ), pub run:  fn(LvalueRef<std___cpp2rust_task_std_basic_string_char__std_char_traits_char___std_allocator_char___>, LvalueRef<std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char___ >) , }
impl std___cpp2rust_task_std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    const __VTABLE_0: std___cpp2rust_task_std_basic_string_char__std_char_traits_char___std_allocator_char____VTable = std___cpp2rust_task_std_basic_string_char__std_char_traits_char___std_allocator_char____VTable {__type: TypeInfo::of::<std___cpp2rust_task_std_basic_string_char__std_char_traits_char___std_allocator_char___>(c"St15__cpp2rust_taskINSt7__cxx1112basic_stringIcSt11char_traitsIcESaIcEEEJEE"),__cast: |__this, __type|  { let __p = __this; if __type == ::std::any::TypeId::of::<()>() { return Some(Box::new(__p.to_any().clone())); }if __type == ::std::any::TypeId::of::<std___cpp2rust_task_std_basic_string_char__std_char_traits_char___std_allocator_char___>() { return Some(Box::new(__p.clone())); } None },__delete: |_| pure_virtual_call(),__destroy: |_| pure_virtual_call(),run: |__this, __a0,| pure_virtual_call(),};
    pub fn run_virtual(
        this: LvalueRef<
            std___cpp2rust_task_std_basic_string_char__std_char_traits_char___std_allocator_char___,
        >,
        __a0: LvalueRef<std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char___ >,
    ) {
        let __f = this.as_pointer().with(|__s| __s.__vptr).get().run;
        __f(this, __a0)
    }
}
impl Polymorphic
    for std___cpp2rust_task_std_basic_string_char__std_char_traits_char___std_allocator_char___
{
    fn dynamic_cast<__D: 'static>(
        __p: Ptr<
            std___cpp2rust_task_std_basic_string_char__std_char_traits_char___std_allocator_char___,
        >,
    ) -> Ptr<__D> {
        if __p.is_null() {
            return Ptr::null();
        }
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__cast;
        __f(__p.clone(), ::std::any::TypeId::of::<__D>())
            .map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap())
    }
}
impl std___cpp2rust_task_std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    fn delete_virtual(
        __p: Ptr<
            std___cpp2rust_task_std_basic_string_char__std_char_traits_char___std_allocator_char___,
        >,
    ) {
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std___cpp2rust_task_std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    fn destroy_virtual(
        this: LvalueRef<
            std___cpp2rust_task_std_basic_string_char__std_char_traits_char___std_allocator_char___,
        >,
    ) {
        let __p = this.as_pointer();
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std___cpp2rust_task_std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    pub fn constructor_2(
        this: Ptr<Self>,
        _a0: LvalueRef<Const<std___cpp2rust_task_std_basic_string_char__std_char_traits_char___std_allocator_char___ >>,
    ) {
        let _a0 = _a0.const_cast();
        field!(this, __vptr).write(VPtr::new(&std___cpp2rust_task_std_basic_string_char__std_char_traits_char___std_allocator_char___::__VTABLE_0));
    }
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, __vptr).write(VPtr::new(&std___cpp2rust_task_std_basic_string_char__std_char_traits_char___std_allocator_char___::__VTABLE_0));
    }
}
impl std___cpp2rust_task_function_std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_129_29___int__int___int_ { pub  fn constructor_1_1(this: Ptr<Self>, f: RvalueRef<std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_129_29___int__int_ >, ) { let f = f.as_pointer(); std___cpp2rust_task_int_::constructor_1(field_ptr!(this, __base)) ;
field!(field!(this, __base), __vptr).write(VPtr::new(&std___cpp2rust_task_function_std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_129_29___int__int___int_::__VTABLE_0)); field!(this, f_).write(((*f.upgrade().deref()) ).clone() ); } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
#[byte_size(24)]
pub struct std___cpp2rust_task_function_std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_129_29___int__int___int_
{
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std___cpp2rust_task_int_,
    #[offset(8)]
    #[byte_size(12)]
    f_: std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_129_29___int__int_,
}
impl std___cpp2rust_task_function_std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_129_29___int__int___int_ { const __VTABLE_0: std___cpp2rust_task_int__VTable = std___cpp2rust_task_int__VTable {__type: TypeInfo::of::<std___cpp2rust_task_function_std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_129_29___int__int___int_>(c"St24__cpp2rust_task_functionISt15__cpp2rust_bindIZ4mainE3$_0JiiEEiJEE"),__cast: |__this, __type|  { let __p = (__this).derived_ptr::<std___cpp2rust_task_function_std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_129_29___int__int___int_>(offset_of_field!(std___cpp2rust_task_function_std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_129_29___int__int___int_, __base)); if __type == ::std::any::TypeId::of::<()>() { return Some(Box::new(__p.to_any().clone())); }if __type == ::std::any::TypeId::of::<std___cpp2rust_task_function_std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_129_29___int__int___int_>() { return Some(Box::new(__p.clone())); }if __type == ::std::any::TypeId::of::<std___cpp2rust_task_int_>() { return Some(Box::new((__p).map_non_null(|__p| field_ptr!(__p, __base)).clone())); } None },__delete: |__this|  { let __p = (__this).derived_ptr::<std___cpp2rust_task_function_std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_129_29___int__int___int_>(offset_of_field!(std___cpp2rust_task_function_std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_129_29___int__int___int_, __base)); __p.delete(); },__destroy: |__this|  { let __p = (__this).derived_ptr::<std___cpp2rust_task_function_std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_129_29___int__int___int_>(offset_of_field!(std___cpp2rust_task_function_std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_129_29___int__int___int_, __base)); Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) },run: |__this, __a0,|  { std___cpp2rust_task_function_std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_129_29___int__int___int_::run(LvalueRef::bind((__this.as_pointer()).derived_ptr::<std___cpp2rust_task_function_std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_129_29___int__int___int_>(offset_of_field!(std___cpp2rust_task_function_std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_129_29___int__int___int_, __base))), __a0,) },}; pub  fn run_virtual(this: LvalueRef<std___cpp2rust_task_function_std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_129_29___int__int___int_>, __a0: LvalueRef<std___cpp2rust_future_state_int_ >,) { std___cpp2rust_task_int_::run_virtual(LvalueRef::bind((this.as_pointer()).map_non_null(|__p| field_ptr!(__p, __base))), __a0,) } }
impl Upcast<std___cpp2rust_task_int_> for std___cpp2rust_task_function_std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_129_29___int__int___int_ {  fn upcast(__p: Ptr< std___cpp2rust_task_function_std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_129_29___int__int___int_ > ) -> Ptr< std___cpp2rust_task_int_ >  { (__p).map_non_null(|__p| field_ptr!(__p, __base)) } }
impl Downcast<std___cpp2rust_task_function_std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_129_29___int__int___int_> for std___cpp2rust_task_int_ {  fn downcast(__p: Ptr< std___cpp2rust_task_int_ > ) -> Ptr< std___cpp2rust_task_function_std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_129_29___int__int___int_ >  { (__p).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_task_function_std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_129_29___int__int___int_>(offset_of_field!(std___cpp2rust_task_function_std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_129_29___int__int___int_, __base))) } }
impl Polymorphic for std___cpp2rust_task_function_std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_129_29___int__int___int_ {  fn dynamic_cast<__D: 'static>(__p: Ptr< std___cpp2rust_task_function_std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_129_29___int__int___int_ > ) -> Ptr<__D> { if __p.is_null() { return Ptr::null(); } let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base)); let __f = __p.with(|__s| __s.__vptr).get().__cast; __f(__p.clone(), ::std::any::TypeId::of::<__D>()).map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap()) } }
impl std___cpp2rust_task_function_std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_129_29___int__int___int_ {  fn delete_virtual(__p: Ptr< std___cpp2rust_task_function_std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_129_29___int__int___int_ > ) { let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base)); let __f = __p.with(|__s| __s.__vptr).get().__delete; __f(__p); } }
impl std___cpp2rust_task_function_std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_129_29___int__int___int_ {  fn destroy_virtual(this: LvalueRef<std___cpp2rust_task_function_std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_129_29___int__int___int_>) { let __p = this.as_pointer(); let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base)); let __f = __p.with(|__s| __s.__vptr).get().__destroy; __f(__p); } }
impl std___cpp2rust_task_function_std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_129_29___int__int___int_ { pub fn run ( this: LvalueRef<Self> , state: LvalueRef<std___cpp2rust_future_state_int_ >, ) { let this = this.as_pointer(); let state = state.as_pointer(); { temporary!(__tmp_91: Value<FnPtr<fn() -> i32 > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( { temporary!(__tmp_91 = Rc::new(RefCell::new(lambda! ( { let this_ : Value<Ptr< std___cpp2rust_task_function_std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_129_29___int__int___int_ > > = Rc::new(RefCell::new((this ).clone())) ;
} , | | -> i32 { return ( { __invoke_r_18 ( LvalueRef ::bind ( { field_ptr!((*this_.borrow()) , f_)  } ) , ) } ) ;
} ) ))); __cpp2rust_set_result_132 ( LvalueRef ::bind ( (state ).clone() ) , RvalueRef ::bind ( __tmp_91.as_pointer() ) , ) } ) } ;
} pub  fn constructor_3(this: Ptr<Self>, _a0: LvalueRef<Const<std___cpp2rust_task_function_std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_129_29___int__int___int_ >>, ) { let _a0 = _a0.const_cast(); std___cpp2rust_task_int_::constructor_2(field_ptr!(this, __base), LvalueRef::bind(field_ptr!(_a0 , __base) )) ;
field!(field!(this, __base), __vptr).write(VPtr::new(&std___cpp2rust_task_function_std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_129_29___int__int___int_::__VTABLE_0)); field!(this, f_).write(_a0.with(|__s| __s . f_ .clone()) ); } pub  fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<std___cpp2rust_task_function_std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_129_29___int__int___int_ >, ) { let _a0 = _a0.as_pointer(); std___cpp2rust_task_int_::constructor_2(field_ptr!(this, __base), LvalueRef::bind(field_ptr!(_a0 , __base) )) ;
field!(field!(this, __base), __vptr).write(VPtr::new(&std___cpp2rust_task_function_std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_129_29___int__int___int_::__VTABLE_0)); field!(this, f_).write({ (*_a0.upgrade().deref()) . f_ .clone() } ); } }
impl std___cpp2rust_task_function_std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_135_18____std_basic_string_char__std_char_traits_char___std_allocator_char___ { pub  fn constructor_1_1(this: Ptr<Self>, f: RvalueRef<std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_135_18__ >, ) { let f = f.as_pointer(); std___cpp2rust_task_std_basic_string_char__std_char_traits_char___std_allocator_char___::constructor_1(field_ptr!(this, __base)) ;
field!(field!(this, __base), __vptr).write(VPtr::new(&std___cpp2rust_task_function_std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_135_18____std_basic_string_char__std_char_traits_char___std_allocator_char___::__VTABLE_0)); field!(this, f_).write(((*f.upgrade().deref()) ).clone() ); } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
#[byte_size(16)]
pub struct std___cpp2rust_task_function_std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_135_18____std_basic_string_char__std_char_traits_char___std_allocator_char___
{
    #[offset(0)]
    #[byte_size(8)]
    pub __base:
        std___cpp2rust_task_std_basic_string_char__std_char_traits_char___std_allocator_char___,
    #[offset(8)]
    #[byte_size(2)]
    f_: std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_135_18__,
}
impl std___cpp2rust_task_function_std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_135_18____std_basic_string_char__std_char_traits_char___std_allocator_char___ { const __VTABLE_0: std___cpp2rust_task_std_basic_string_char__std_char_traits_char___std_allocator_char____VTable = std___cpp2rust_task_std_basic_string_char__std_char_traits_char___std_allocator_char____VTable {__type: TypeInfo::of::<std___cpp2rust_task_function_std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_135_18____std_basic_string_char__std_char_traits_char___std_allocator_char___>(c"St24__cpp2rust_task_functionISt15__cpp2rust_bindIZ4mainE3$_0JEENSt7__cxx1112basic_stringIcSt11char_traitsIcESaIcEEEJEE"),__cast: |__this, __type|  { let __p = (__this).derived_ptr::<std___cpp2rust_task_function_std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_135_18____std_basic_string_char__std_char_traits_char___std_allocator_char___>(offset_of_field!(std___cpp2rust_task_function_std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_135_18____std_basic_string_char__std_char_traits_char___std_allocator_char___, __base)); if __type == ::std::any::TypeId::of::<()>() { return Some(Box::new(__p.to_any().clone())); }if __type == ::std::any::TypeId::of::<std___cpp2rust_task_function_std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_135_18____std_basic_string_char__std_char_traits_char___std_allocator_char___>() { return Some(Box::new(__p.clone())); }if __type == ::std::any::TypeId::of::<std___cpp2rust_task_std_basic_string_char__std_char_traits_char___std_allocator_char___>() { return Some(Box::new((__p).map_non_null(|__p| field_ptr!(__p, __base)).clone())); } None },__delete: |__this|  { let __p = (__this).derived_ptr::<std___cpp2rust_task_function_std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_135_18____std_basic_string_char__std_char_traits_char___std_allocator_char___>(offset_of_field!(std___cpp2rust_task_function_std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_135_18____std_basic_string_char__std_char_traits_char___std_allocator_char___, __base)); __p.delete(); },__destroy: |__this|  { let __p = (__this).derived_ptr::<std___cpp2rust_task_function_std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_135_18____std_basic_string_char__std_char_traits_char___std_allocator_char___>(offset_of_field!(std___cpp2rust_task_function_std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_135_18____std_basic_string_char__std_char_traits_char___std_allocator_char___, __base)); Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) },run: |__this, __a0,|  { std___cpp2rust_task_function_std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_135_18____std_basic_string_char__std_char_traits_char___std_allocator_char___::run(LvalueRef::bind((__this.as_pointer()).derived_ptr::<std___cpp2rust_task_function_std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_135_18____std_basic_string_char__std_char_traits_char___std_allocator_char___>(offset_of_field!(std___cpp2rust_task_function_std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_135_18____std_basic_string_char__std_char_traits_char___std_allocator_char___, __base))), __a0,) },}; pub  fn run_virtual(this: LvalueRef<std___cpp2rust_task_function_std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_135_18____std_basic_string_char__std_char_traits_char___std_allocator_char___>, __a0: LvalueRef<std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char___ >,) { std___cpp2rust_task_std_basic_string_char__std_char_traits_char___std_allocator_char___::run_virtual(LvalueRef::bind((this.as_pointer()).map_non_null(|__p| field_ptr!(__p, __base))), __a0,) } }
impl Upcast<std___cpp2rust_task_std_basic_string_char__std_char_traits_char___std_allocator_char___> for std___cpp2rust_task_function_std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_135_18____std_basic_string_char__std_char_traits_char___std_allocator_char___ {  fn upcast(__p: Ptr< std___cpp2rust_task_function_std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_135_18____std_basic_string_char__std_char_traits_char___std_allocator_char___ > ) -> Ptr< std___cpp2rust_task_std_basic_string_char__std_char_traits_char___std_allocator_char___ >  { (__p).map_non_null(|__p| field_ptr!(__p, __base)) } }
impl Downcast<std___cpp2rust_task_function_std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_135_18____std_basic_string_char__std_char_traits_char___std_allocator_char___> for std___cpp2rust_task_std_basic_string_char__std_char_traits_char___std_allocator_char___ {  fn downcast(__p: Ptr< std___cpp2rust_task_std_basic_string_char__std_char_traits_char___std_allocator_char___ > ) -> Ptr< std___cpp2rust_task_function_std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_135_18____std_basic_string_char__std_char_traits_char___std_allocator_char___ >  { (__p).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_task_function_std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_135_18____std_basic_string_char__std_char_traits_char___std_allocator_char___>(offset_of_field!(std___cpp2rust_task_function_std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_135_18____std_basic_string_char__std_char_traits_char___std_allocator_char___, __base))) } }
impl Polymorphic for std___cpp2rust_task_function_std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_135_18____std_basic_string_char__std_char_traits_char___std_allocator_char___ {  fn dynamic_cast<__D: 'static>(__p: Ptr< std___cpp2rust_task_function_std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_135_18____std_basic_string_char__std_char_traits_char___std_allocator_char___ > ) -> Ptr<__D> { if __p.is_null() { return Ptr::null(); } let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base)); let __f = __p.with(|__s| __s.__vptr).get().__cast; __f(__p.clone(), ::std::any::TypeId::of::<__D>()).map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap()) } }
impl std___cpp2rust_task_function_std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_135_18____std_basic_string_char__std_char_traits_char___std_allocator_char___ {  fn delete_virtual(__p: Ptr< std___cpp2rust_task_function_std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_135_18____std_basic_string_char__std_char_traits_char___std_allocator_char___ > ) { let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base)); let __f = __p.with(|__s| __s.__vptr).get().__delete; __f(__p); } }
impl std___cpp2rust_task_function_std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_135_18____std_basic_string_char__std_char_traits_char___std_allocator_char___ {  fn destroy_virtual(this: LvalueRef<std___cpp2rust_task_function_std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_135_18____std_basic_string_char__std_char_traits_char___std_allocator_char___>) { let __p = this.as_pointer(); let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base)); let __f = __p.with(|__s| __s.__vptr).get().__destroy; __f(__p); } }
impl std___cpp2rust_task_function_std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_135_18____std_basic_string_char__std_char_traits_char___std_allocator_char___ { pub fn run ( this: LvalueRef<Self> , state: LvalueRef<std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char___ >, ) { let this = this.as_pointer(); let state = state.as_pointer(); { temporary!(__tmp_92: Value<FnPtr<fn(Ptr< Vec<i8> > ,)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( { temporary!(__tmp_92 = Rc::new(RefCell::new(lambda! ( { let this_ : Value<Ptr< std___cpp2rust_task_function_std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_135_18____std_basic_string_char__std_char_traits_char___std_allocator_char___ > > = Rc::new(RefCell::new((this ).clone())) ;
} , | __return: Ptr< Vec<i8> > , | { ( { __invoke_r_19 ( __return.clone() , LvalueRef ::bind ( { field_ptr!((*this_.borrow()) , f_)  } ) , ) } ) ;
return ;
;
} ) ))); __cpp2rust_set_result_133 ( LvalueRef ::bind ( (state ).clone() ) , RvalueRef ::bind ( __tmp_92.as_pointer() ) , ) } ) } ;
} pub  fn constructor_3(this: Ptr<Self>, _a0: LvalueRef<Const<std___cpp2rust_task_function_std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_135_18____std_basic_string_char__std_char_traits_char___std_allocator_char___ >>, ) { let _a0 = _a0.const_cast(); std___cpp2rust_task_std_basic_string_char__std_char_traits_char___std_allocator_char___::constructor_2(field_ptr!(this, __base), LvalueRef::bind(field_ptr!(_a0 , __base) )) ;
field!(field!(this, __base), __vptr).write(VPtr::new(&std___cpp2rust_task_function_std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_135_18____std_basic_string_char__std_char_traits_char___std_allocator_char___::__VTABLE_0)); field!(this, f_).write(_a0.with(|__s| __s . f_ .clone()) ); } pub  fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<std___cpp2rust_task_function_std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_135_18____std_basic_string_char__std_char_traits_char___std_allocator_char___ >, ) { let _a0 = _a0.as_pointer(); std___cpp2rust_task_std_basic_string_char__std_char_traits_char___std_allocator_char___::constructor_2(field_ptr!(this, __base), LvalueRef::bind(field_ptr!(_a0 , __base) )) ;
field!(field!(this, __base), __vptr).write(VPtr::new(&std___cpp2rust_task_function_std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_135_18____std_basic_string_char__std_char_traits_char___std_allocator_char___::__VTABLE_0)); field!(this, f_).write({ (*_a0.upgrade().deref()) . f_ .clone() } ); } }
impl std___cpp2rust_task_function_std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_142_18___const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_basic_string_char__std_char_traits_char___std_allocator_char___ { pub  fn constructor_1_1(this: Ptr<Self>, f: RvalueRef<std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_142_18___const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char___ >, ) { let f = f.as_pointer(); std___cpp2rust_task_std_basic_string_char__std_char_traits_char___std_allocator_char___::constructor_1(field_ptr!(this, __base)) ;
field!(field!(this, __base), __vptr).write(VPtr::new(&std___cpp2rust_task_function_std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_142_18___const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_basic_string_char__std_char_traits_char___std_allocator_char___::__VTABLE_0)); std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_142_18___const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char___::constructor_4(field_ptr!(this, f_), RvalueRef::bind((f ).clone() )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, f_)));
 } }); } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
#[byte_size(56)]
pub struct std___cpp2rust_task_function_std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_142_18___const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_basic_string_char__std_char_traits_char___std_allocator_char___ { #[offset(0)] #[byte_size(8)] pub __base : std___cpp2rust_task_std_basic_string_char__std_char_traits_char___std_allocator_char___ , #[offset(8)] #[byte_size(48)] f_ : std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_142_18___const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char___ , }
impl std___cpp2rust_task_function_std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_142_18___const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_basic_string_char__std_char_traits_char___std_allocator_char___ { const __VTABLE_0: std___cpp2rust_task_std_basic_string_char__std_char_traits_char___std_allocator_char____VTable = std___cpp2rust_task_std_basic_string_char__std_char_traits_char___std_allocator_char____VTable {__type: TypeInfo::of::<std___cpp2rust_task_function_std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_142_18___const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_basic_string_char__std_char_traits_char___std_allocator_char___>(c"St24__cpp2rust_task_functionISt15__cpp2rust_bindIZ4mainE3$_0JPKcNSt7__cxx1112basic_stringIcSt11char_traitsIcESaIcEEEEES9_JEE"),__cast: |__this, __type|  { let __p = (__this).derived_ptr::<std___cpp2rust_task_function_std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_142_18___const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_basic_string_char__std_char_traits_char___std_allocator_char___>(offset_of_field!(std___cpp2rust_task_function_std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_142_18___const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_basic_string_char__std_char_traits_char___std_allocator_char___, __base)); if __type == ::std::any::TypeId::of::<()>() { return Some(Box::new(__p.to_any().clone())); }if __type == ::std::any::TypeId::of::<std___cpp2rust_task_function_std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_142_18___const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_basic_string_char__std_char_traits_char___std_allocator_char___>() { return Some(Box::new(__p.clone())); }if __type == ::std::any::TypeId::of::<std___cpp2rust_task_std_basic_string_char__std_char_traits_char___std_allocator_char___>() { return Some(Box::new((__p).map_non_null(|__p| field_ptr!(__p, __base)).clone())); } None },__delete: |__this|  { let __p = (__this).derived_ptr::<std___cpp2rust_task_function_std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_142_18___const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_basic_string_char__std_char_traits_char___std_allocator_char___>(offset_of_field!(std___cpp2rust_task_function_std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_142_18___const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_basic_string_char__std_char_traits_char___std_allocator_char___, __base)); Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));__p.delete(); },__destroy: |__this|  { let __p = (__this).derived_ptr::<std___cpp2rust_task_function_std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_142_18___const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_basic_string_char__std_char_traits_char___std_allocator_char___>(offset_of_field!(std___cpp2rust_task_function_std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_142_18___const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_basic_string_char__std_char_traits_char___std_allocator_char___, __base)); Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) },run: |__this, __a0,|  { std___cpp2rust_task_function_std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_142_18___const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_basic_string_char__std_char_traits_char___std_allocator_char___::run(LvalueRef::bind((__this.as_pointer()).derived_ptr::<std___cpp2rust_task_function_std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_142_18___const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_basic_string_char__std_char_traits_char___std_allocator_char___>(offset_of_field!(std___cpp2rust_task_function_std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_142_18___const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_basic_string_char__std_char_traits_char___std_allocator_char___, __base))), __a0,) },}; pub  fn run_virtual(this: LvalueRef<std___cpp2rust_task_function_std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_142_18___const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_basic_string_char__std_char_traits_char___std_allocator_char___>, __a0: LvalueRef<std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char___ >,) { std___cpp2rust_task_std_basic_string_char__std_char_traits_char___std_allocator_char___::run_virtual(LvalueRef::bind((this.as_pointer()).map_non_null(|__p| field_ptr!(__p, __base))), __a0,) } }
impl Upcast<std___cpp2rust_task_std_basic_string_char__std_char_traits_char___std_allocator_char___> for std___cpp2rust_task_function_std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_142_18___const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_basic_string_char__std_char_traits_char___std_allocator_char___ {  fn upcast(__p: Ptr< std___cpp2rust_task_function_std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_142_18___const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_basic_string_char__std_char_traits_char___std_allocator_char___ > ) -> Ptr< std___cpp2rust_task_std_basic_string_char__std_char_traits_char___std_allocator_char___ >  { (__p).map_non_null(|__p| field_ptr!(__p, __base)) } }
impl Downcast<std___cpp2rust_task_function_std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_142_18___const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_basic_string_char__std_char_traits_char___std_allocator_char___> for std___cpp2rust_task_std_basic_string_char__std_char_traits_char___std_allocator_char___ {  fn downcast(__p: Ptr< std___cpp2rust_task_std_basic_string_char__std_char_traits_char___std_allocator_char___ > ) -> Ptr< std___cpp2rust_task_function_std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_142_18___const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_basic_string_char__std_char_traits_char___std_allocator_char___ >  { (__p).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_task_function_std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_142_18___const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_basic_string_char__std_char_traits_char___std_allocator_char___>(offset_of_field!(std___cpp2rust_task_function_std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_142_18___const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_basic_string_char__std_char_traits_char___std_allocator_char___, __base))) } }
impl Polymorphic for std___cpp2rust_task_function_std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_142_18___const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_basic_string_char__std_char_traits_char___std_allocator_char___ {  fn dynamic_cast<__D: 'static>(__p: Ptr< std___cpp2rust_task_function_std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_142_18___const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_basic_string_char__std_char_traits_char___std_allocator_char___ > ) -> Ptr<__D> { if __p.is_null() { return Ptr::null(); } let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base)); let __f = __p.with(|__s| __s.__vptr).get().__cast; __f(__p.clone(), ::std::any::TypeId::of::<__D>()).map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap()) } }
impl std___cpp2rust_task_function_std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_142_18___const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_basic_string_char__std_char_traits_char___std_allocator_char___ {  fn delete_virtual(__p: Ptr< std___cpp2rust_task_function_std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_142_18___const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_basic_string_char__std_char_traits_char___std_allocator_char___ > ) { let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base)); let __f = __p.with(|__s| __s.__vptr).get().__delete; __f(__p); } }
impl std___cpp2rust_task_function_std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_142_18___const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_basic_string_char__std_char_traits_char___std_allocator_char___ {  fn destroy_virtual(this: LvalueRef<std___cpp2rust_task_function_std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_142_18___const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_basic_string_char__std_char_traits_char___std_allocator_char___>) { let __p = this.as_pointer(); let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base)); let __f = __p.with(|__s| __s.__vptr).get().__destroy; __f(__p); } }
impl std___cpp2rust_task_function_std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_142_18___const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_basic_string_char__std_char_traits_char___std_allocator_char___ { pub fn run ( this: LvalueRef<Self> , state: LvalueRef<std___cpp2rust_future_state_std_basic_string_char__std_char_traits_char___std_allocator_char___ >, ) { let this = this.as_pointer(); let state = state.as_pointer(); { temporary!(__tmp_93: Value<FnPtr<fn(Ptr< Vec<i8> > ,)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( { temporary!(__tmp_93 = Rc::new(RefCell::new(lambda! ( { let this_ : Value<Ptr< std___cpp2rust_task_function_std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_142_18___const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_basic_string_char__std_char_traits_char___std_allocator_char___ > > = Rc::new(RefCell::new((this ).clone())) ;
} , | __return: Ptr< Vec<i8> > , | { ( { __invoke_r_20 ( __return.clone() , LvalueRef ::bind ( { field_ptr!((*this_.borrow()) , f_)  } ) , ) } ) ;
return ;
;
} ) ))); __cpp2rust_set_result_134 ( LvalueRef ::bind ( (state ).clone() ) , RvalueRef ::bind ( __tmp_93.as_pointer() ) , ) } ) } ;
} pub  fn constructor_3(this: Ptr<Self>, _a0: LvalueRef<Const<std___cpp2rust_task_function_std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_142_18___const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_basic_string_char__std_char_traits_char___std_allocator_char___ >>, ) { let _a0 = _a0.const_cast(); std___cpp2rust_task_std_basic_string_char__std_char_traits_char___std_allocator_char___::constructor_2(field_ptr!(this, __base), LvalueRef::bind(field_ptr!(_a0 , __base) )) ;
field!(field!(this, __base), __vptr).write(VPtr::new(&std___cpp2rust_task_function_std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_142_18___const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_basic_string_char__std_char_traits_char___std_allocator_char___::__VTABLE_0)); field!(this, f_).write(_a0.with(|__s| __s . f_ .clone()) ); let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, f_)));
 } }); } pub  fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<std___cpp2rust_task_function_std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_142_18___const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_basic_string_char__std_char_traits_char___std_allocator_char___ >, ) { let _a0 = _a0.as_pointer(); std___cpp2rust_task_std_basic_string_char__std_char_traits_char___std_allocator_char___::constructor_2(field_ptr!(this, __base), LvalueRef::bind(field_ptr!(_a0 , __base) )) ;
field!(field!(this, __base), __vptr).write(VPtr::new(&std___cpp2rust_task_function_std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_142_18___const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_basic_string_char__std_char_traits_char___std_allocator_char___::__VTABLE_0)); std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_142_18___const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char___::constructor_4(field_ptr!(this, f_), RvalueRef::bind(field_ptr!(_a0 , f_) )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, f_)));
 } }); } }
#[derive(TypeTraits, CppRecord, Destructible)]
#[virtual_delete]
#[byte_size(152)]
pub struct std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43___
{
    #[offset(0)]
    #[byte_size(120)]
    pub __base: std___cpp2rust_future_state_int_,
    #[offset(120)]
    #[byte_size(24)]
    f_: std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43__,
    #[offset(144)]
    #[byte_size(1)]
    called_: std_atomic_bool_,
}
impl std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43___ { const __VTABLE_0: std___cpp2rust_future_base_VTable = std___cpp2rust_future_base_VTable {__type: TypeInfo::of::<std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43___>(c"St25__cpp2rust_deferred_stateIiSt21__cpp2rust_async_callIiZ4mainE3$_0JEEE"),__cast: |__this, __type|  { let __p = (__this).derived_ptr::<std___cpp2rust_future_state_int_>(offset_of_field!(std___cpp2rust_future_state_int_, __base)).derived_ptr::<std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43___>(offset_of_field!(std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43___, __base)); if __type == ::std::any::TypeId::of::<()>() { return Some(Box::new(__p.to_any().clone())); }if __type == ::std::any::TypeId::of::<std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43___>() { return Some(Box::new(__p.clone())); }if __type == ::std::any::TypeId::of::<std___cpp2rust_future_state_int_>() { return Some(Box::new((__p).map_non_null(|__p| field_ptr!(__p, __base)).clone())); }if __type == ::std::any::TypeId::of::<std___cpp2rust_future_base>() { return Some(Box::new((__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base)).clone())); } None },__delete: |__this|  { let __p = (__this).derived_ptr::<std___cpp2rust_future_state_int_>(offset_of_field!(std___cpp2rust_future_state_int_, __base)).derived_ptr::<std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43___>(offset_of_field!(std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43___, __base)); Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));__p.delete(); },__destroy: |__this|  { let __p = (__this).derived_ptr::<std___cpp2rust_future_state_int_>(offset_of_field!(std___cpp2rust_future_state_int_, __base)).derived_ptr::<std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43___>(offset_of_field!(std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43___, __base)); Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) },is_deferred: |__this, |  { std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43___::is_deferred(LvalueRef::bind((__this.const_cast()).derived_ptr::<std___cpp2rust_future_state_int_>(offset_of_field!(std___cpp2rust_future_state_int_, __base)).derived_ptr::<std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43___>(offset_of_field!(std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43___, __base))), ) },complete: |__this, |  { std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43___::complete(LvalueRef::bind((__this.as_pointer()).derived_ptr::<std___cpp2rust_future_state_int_>(offset_of_field!(std___cpp2rust_future_state_int_, __base)).derived_ptr::<std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43___>(offset_of_field!(std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43___, __base))), ) },}; pub  fn is_deferred_virtual(this: LvalueRef<Const<std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43___>>, )  -> bool { std___cpp2rust_future_base::is_deferred_virtual(LvalueRef::bind((this.const_cast()).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base))), ) } pub  fn complete_virtual(this: LvalueRef<std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43___>, ) { std___cpp2rust_future_base::complete_virtual(LvalueRef::bind((this.as_pointer()).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base))), ) } }
impl Upcast<std___cpp2rust_future_state_int_> for std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43___ {  fn upcast(__p: Ptr< std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43___ > ) -> Ptr< std___cpp2rust_future_state_int_ >  { (__p).map_non_null(|__p| field_ptr!(__p, __base)) } }
impl Downcast<std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43___> for std___cpp2rust_future_state_int_ {  fn downcast(__p: Ptr< std___cpp2rust_future_state_int_ > ) -> Ptr< std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43___ >  { (__p).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43___>(offset_of_field!(std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43___, __base))) } }
impl Upcast<std___cpp2rust_future_base> for std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43___ {  fn upcast(__p: Ptr< std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43___ > ) -> Ptr< std___cpp2rust_future_base >  { (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base)) } }
impl Downcast<std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43___> for std___cpp2rust_future_base {  fn downcast(__p: Ptr< std___cpp2rust_future_base > ) -> Ptr< std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43___ >  { (__p).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_future_state_int_>(offset_of_field!(std___cpp2rust_future_state_int_, __base)).derived_ptr::<std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43___>(offset_of_field!(std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43___, __base))) } }
impl Polymorphic for std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43___ {  fn dynamic_cast<__D: 'static>(__p: Ptr< std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43___ > ) -> Ptr<__D> { if __p.is_null() { return Ptr::null(); } let __p = (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base)); let __f = __p.with(|__s| __s.__vptr).get().__cast; __f(__p.clone(), ::std::any::TypeId::of::<__D>()).map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap()) } }
impl std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43___ {  fn delete_virtual(__p: Ptr< std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43___ > ) { let __p = (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base)); let __f = __p.with(|__s| __s.__vptr).get().__delete; __f(__p); } }
impl std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43___ {  fn destroy_virtual(this: LvalueRef<std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43___>) { let __p = this.as_pointer(); let __p = (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base)); let __f = __p.with(|__s| __s.__vptr).get().__destroy; __f(__p); } }
impl std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43___ { pub  fn constructor_1(this: Ptr<Self>, f: RvalueRef<std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43__ >, ) { let f = f.as_pointer(); std___cpp2rust_future_state_int_::constructor_1(field_ptr!(this, __base)) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
 } }); field!(field!(field!(this, __base), __base), __vptr).write(VPtr::new(&std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43___::__VTABLE_0)); std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43__::constructor_4(field_ptr!(this, f_), RvalueRef::bind((f ).clone() )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, f_)));
 } }); std_atomic_bool_::constructor_2(field_ptr!(this, called_), false ) ;
} pub fn is_deferred ( this: LvalueRef<Const<Self>> , ) -> bool { let this = this.const_cast(); return ! ( ( { std___cpp2rust_atomic_scalar_bool__std___cpp2rust_atomic_object_bool__::load ( LvalueRef::bind(field_ptr!(field_ptr!(this , called_) , __base) ) , memory_order_seq_cst_22 .with(|rc| *rc.borrow()) , ) } ) ) ;
} pub fn complete ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); if ! ( ( { std___cpp2rust_atomic_scalar_bool__std___cpp2rust_atomic_object_bool__::exchange ( LvalueRef::bind(field_ptr!(field_ptr!(this , called_) , __base) ) , true , memory_order_seq_cst_22 .with(|rc| *rc.borrow()) , ) } ) ) { ( { __cpp2rust_set_result_135 ( LvalueRef ::bind ( field_ptr!(this , __base) ) , LvalueRef ::bind ( field_ptr!(this , f_) ) , ) } ) ;
( { std___cpp2rust_future_base::finish ( LvalueRef::bind(field_ptr!(field_ptr!(this , __base) , __base) ) , ) } ) ;
} } }
#[derive(TypeTraits, CppRecord, Destructible)]
#[virtual_delete]
#[byte_size(152)]
pub struct std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46___
{
    #[offset(0)]
    #[byte_size(120)]
    pub __base: std___cpp2rust_future_state_int_,
    #[offset(120)]
    #[byte_size(24)]
    f_: std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46__,
    #[offset(144)]
    #[byte_size(1)]
    called_: std_atomic_bool_,
}
impl std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46___ { const __VTABLE_0: std___cpp2rust_future_base_VTable = std___cpp2rust_future_base_VTable {__type: TypeInfo::of::<std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46___>(c"St25__cpp2rust_deferred_stateIiSt21__cpp2rust_async_callIiZ4mainE3$_0JEEE"),__cast: |__this, __type|  { let __p = (__this).derived_ptr::<std___cpp2rust_future_state_int_>(offset_of_field!(std___cpp2rust_future_state_int_, __base)).derived_ptr::<std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46___>(offset_of_field!(std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46___, __base)); if __type == ::std::any::TypeId::of::<()>() { return Some(Box::new(__p.to_any().clone())); }if __type == ::std::any::TypeId::of::<std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46___>() { return Some(Box::new(__p.clone())); }if __type == ::std::any::TypeId::of::<std___cpp2rust_future_state_int_>() { return Some(Box::new((__p).map_non_null(|__p| field_ptr!(__p, __base)).clone())); }if __type == ::std::any::TypeId::of::<std___cpp2rust_future_base>() { return Some(Box::new((__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base)).clone())); } None },__delete: |__this|  { let __p = (__this).derived_ptr::<std___cpp2rust_future_state_int_>(offset_of_field!(std___cpp2rust_future_state_int_, __base)).derived_ptr::<std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46___>(offset_of_field!(std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46___, __base)); Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));__p.delete(); },__destroy: |__this|  { let __p = (__this).derived_ptr::<std___cpp2rust_future_state_int_>(offset_of_field!(std___cpp2rust_future_state_int_, __base)).derived_ptr::<std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46___>(offset_of_field!(std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46___, __base)); Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) },is_deferred: |__this, |  { std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46___::is_deferred(LvalueRef::bind((__this.const_cast()).derived_ptr::<std___cpp2rust_future_state_int_>(offset_of_field!(std___cpp2rust_future_state_int_, __base)).derived_ptr::<std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46___>(offset_of_field!(std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46___, __base))), ) },complete: |__this, |  { std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46___::complete(LvalueRef::bind((__this.as_pointer()).derived_ptr::<std___cpp2rust_future_state_int_>(offset_of_field!(std___cpp2rust_future_state_int_, __base)).derived_ptr::<std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46___>(offset_of_field!(std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46___, __base))), ) },}; pub  fn is_deferred_virtual(this: LvalueRef<Const<std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46___>>, )  -> bool { std___cpp2rust_future_base::is_deferred_virtual(LvalueRef::bind((this.const_cast()).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base))), ) } pub  fn complete_virtual(this: LvalueRef<std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46___>, ) { std___cpp2rust_future_base::complete_virtual(LvalueRef::bind((this.as_pointer()).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base))), ) } }
impl Upcast<std___cpp2rust_future_state_int_> for std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46___ {  fn upcast(__p: Ptr< std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46___ > ) -> Ptr< std___cpp2rust_future_state_int_ >  { (__p).map_non_null(|__p| field_ptr!(__p, __base)) } }
impl Downcast<std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46___> for std___cpp2rust_future_state_int_ {  fn downcast(__p: Ptr< std___cpp2rust_future_state_int_ > ) -> Ptr< std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46___ >  { (__p).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46___>(offset_of_field!(std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46___, __base))) } }
impl Upcast<std___cpp2rust_future_base> for std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46___ {  fn upcast(__p: Ptr< std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46___ > ) -> Ptr< std___cpp2rust_future_base >  { (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base)) } }
impl Downcast<std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46___> for std___cpp2rust_future_base {  fn downcast(__p: Ptr< std___cpp2rust_future_base > ) -> Ptr< std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46___ >  { (__p).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_future_state_int_>(offset_of_field!(std___cpp2rust_future_state_int_, __base)).derived_ptr::<std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46___>(offset_of_field!(std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46___, __base))) } }
impl Polymorphic for std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46___ {  fn dynamic_cast<__D: 'static>(__p: Ptr< std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46___ > ) -> Ptr<__D> { if __p.is_null() { return Ptr::null(); } let __p = (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base)); let __f = __p.with(|__s| __s.__vptr).get().__cast; __f(__p.clone(), ::std::any::TypeId::of::<__D>()).map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap()) } }
impl std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46___ {  fn delete_virtual(__p: Ptr< std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46___ > ) { let __p = (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base)); let __f = __p.with(|__s| __s.__vptr).get().__delete; __f(__p); } }
impl std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46___ {  fn destroy_virtual(this: LvalueRef<std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46___>) { let __p = this.as_pointer(); let __p = (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base)); let __f = __p.with(|__s| __s.__vptr).get().__destroy; __f(__p); } }
impl std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46___ { pub  fn constructor_1(this: Ptr<Self>, f: RvalueRef<std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46__ >, ) { let f = f.as_pointer(); std___cpp2rust_future_state_int_::constructor_1(field_ptr!(this, __base)) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
 } }); field!(field!(field!(this, __base), __base), __vptr).write(VPtr::new(&std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46___::__VTABLE_0)); std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46__::constructor_4(field_ptr!(this, f_), RvalueRef::bind((f ).clone() )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, f_)));
 } }); std_atomic_bool_::constructor_2(field_ptr!(this, called_), false ) ;
} pub fn is_deferred ( this: LvalueRef<Const<Self>> , ) -> bool { let this = this.const_cast(); return ! ( ( { std___cpp2rust_atomic_scalar_bool__std___cpp2rust_atomic_object_bool__::load ( LvalueRef::bind(field_ptr!(field_ptr!(this , called_) , __base) ) , memory_order_seq_cst_22 .with(|rc| *rc.borrow()) , ) } ) ) ;
} pub fn complete ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); if ! ( ( { std___cpp2rust_atomic_scalar_bool__std___cpp2rust_atomic_object_bool__::exchange ( LvalueRef::bind(field_ptr!(field_ptr!(this , called_) , __base) ) , true , memory_order_seq_cst_22 .with(|rc| *rc.borrow()) , ) } ) ) { ( { __cpp2rust_set_result_136 ( LvalueRef ::bind ( field_ptr!(this , __base) ) , LvalueRef ::bind ( field_ptr!(this , f_) ) , ) } ) ;
( { std___cpp2rust_future_base::finish ( LvalueRef::bind(field_ptr!(field_ptr!(this , __base) , __base) ) , ) } ) ;
} } }
#[derive(TypeTraits, CppRecord)]
#[byte_size(152)]
pub struct std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43___
{
    #[offset(0)]
    #[byte_size(120)]
    pub __base: std___cpp2rust_future_state_int_,
    #[offset(120)]
    #[byte_size(24)]
    f_: std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43__,
    #[offset(144)]
    #[byte_size(8)]
    thread_: std_thread,
}
impl std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43___ { const __VTABLE_0: std___cpp2rust_future_base_VTable = std___cpp2rust_future_base_VTable {__type: TypeInfo::of::<std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43___>(c"St22__cpp2rust_async_stateIiSt21__cpp2rust_async_callIiZ4mainE3$_0JEEE"),__cast: |__this, __type|  { let __p = (__this).derived_ptr::<std___cpp2rust_future_state_int_>(offset_of_field!(std___cpp2rust_future_state_int_, __base)).derived_ptr::<std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43___>(offset_of_field!(std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43___, __base)); if __type == ::std::any::TypeId::of::<()>() { return Some(Box::new(__p.to_any().clone())); }if __type == ::std::any::TypeId::of::<std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43___>() { return Some(Box::new(__p.clone())); }if __type == ::std::any::TypeId::of::<std___cpp2rust_future_state_int_>() { return Some(Box::new((__p).map_non_null(|__p| field_ptr!(__p, __base)).clone())); }if __type == ::std::any::TypeId::of::<std___cpp2rust_future_base>() { return Some(Box::new((__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base)).clone())); } None },__delete: |__this|  { let __p = (__this).derived_ptr::<std___cpp2rust_future_state_int_>(offset_of_field!(std___cpp2rust_future_state_int_, __base)).derived_ptr::<std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43___>(offset_of_field!(std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43___, __base)); Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));__p.delete(); },__destroy: |__this|  { let __p = (__this).derived_ptr::<std___cpp2rust_future_state_int_>(offset_of_field!(std___cpp2rust_future_state_int_, __base)).derived_ptr::<std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43___>(offset_of_field!(std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43___, __base)); Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) },is_deferred: |__this, |  { std___cpp2rust_future_base::is_deferred(LvalueRef::bind(__this.const_cast()), ) },complete: |__this, |  { std___cpp2rust_future_base::complete(LvalueRef::bind(__this.as_pointer()), ) },}; }
impl Upcast<std___cpp2rust_future_state_int_> for std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43___ {  fn upcast(__p: Ptr< std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43___ > ) -> Ptr< std___cpp2rust_future_state_int_ >  { (__p).map_non_null(|__p| field_ptr!(__p, __base)) } }
impl Downcast<std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43___> for std___cpp2rust_future_state_int_ {  fn downcast(__p: Ptr< std___cpp2rust_future_state_int_ > ) -> Ptr< std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43___ >  { (__p).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43___>(offset_of_field!(std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43___, __base))) } }
impl Upcast<std___cpp2rust_future_base> for std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43___ {  fn upcast(__p: Ptr< std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43___ > ) -> Ptr< std___cpp2rust_future_base >  { (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base)) } }
impl Downcast<std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43___> for std___cpp2rust_future_base {  fn downcast(__p: Ptr< std___cpp2rust_future_base > ) -> Ptr< std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43___ >  { (__p).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_future_state_int_>(offset_of_field!(std___cpp2rust_future_state_int_, __base)).derived_ptr::<std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43___>(offset_of_field!(std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43___, __base))) } }
impl Polymorphic for std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43___ {  fn dynamic_cast<__D: 'static>(__p: Ptr< std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43___ > ) -> Ptr<__D> { if __p.is_null() { return Ptr::null(); } let __p = (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base)); let __f = __p.with(|__s| __s.__vptr).get().__cast; __f(__p.clone(), ::std::any::TypeId::of::<__D>()).map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap()) } }
impl std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43___ {  fn delete_virtual(__p: Ptr< std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43___ > ) { let __p = (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base)); let __f = __p.with(|__s| __s.__vptr).get().__delete; __f(__p); } }
impl std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43___ {  fn destroy_virtual(this: LvalueRef<std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43___>) { let __p = this.as_pointer(); let __p = (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base)); let __f = __p.with(|__s| __s.__vptr).get().__destroy; __f(__p); } }
impl std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43___ { pub  fn constructor_1(this: Ptr<Self>, f: RvalueRef<std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43__ >, ) { let f = f.as_pointer(); std___cpp2rust_future_state_int_::constructor_1(field_ptr!(this, __base)) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
 } }); field!(field!(field!(this, __base), __base), __vptr).write(VPtr::new(&std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43___::__VTABLE_0)); std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43__::constructor_4(field_ptr!(this, f_), RvalueRef::bind((f ).clone() )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, f_)));
 } }); field!(this, thread_).write(<std_thread >::default() ); let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, thread_)));
 } }); { temporary!(__tmp_95: Value<MemberFunctionPointer< FnPtr<fn(LvalueRef<std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43___ >,)> > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_96: Value<Ptr< std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43___ > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_94: Value<std_thread > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( { temporary!(__tmp_94, std_thread::constructor_2_5(__tmp_94.as_pointer(), RvalueRef::bind(temporary!(__tmp_95 = Rc::new(RefCell::new(MemberFunctionPointer::new ( FnPtr::<fn(LvalueRef<std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43___ >,)>::new(std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43___::run) ) ))) ), RvalueRef::bind(temporary!(__tmp_96 = Rc::new(RefCell::new((this ).clone()))) )) ); assign!(*field_ptr!(this , thread_)  = RvalueRef(__tmp_94)) } ) } ;
} fn run ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); ( { __cpp2rust_set_result_135 ( LvalueRef ::bind ( field_ptr!(this , __base) ) , LvalueRef ::bind ( field_ptr!(this , f_) ) , ) } ) ;
( { std___cpp2rust_future_base::finish ( LvalueRef::bind(field_ptr!(field_ptr!(this , __base) , __base) ) , ) } ) ;
} }
impl Destructible for std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43___ { fn destroy ( this: LvalueRef<Self> , ) { let _noexcept = ::libcc2rs::NoExcept::new(); let this = this.as_pointer(); field!(field!(field!(this, __base), __base), __vptr).write(VPtr::new(&std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43___::__VTABLE_0)); ( { std_thread::join ( LvalueRef::bind(field_ptr!(this , thread_) ) , ) } ) ;
Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, thread_)));
Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, f_)));
Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
}  fn delete_object(this: Ptr<Self>) { Self::delete_virtual(this) } }
#[derive(TypeTraits, CppRecord)]
#[byte_size(152)]
pub struct std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46___
{
    #[offset(0)]
    #[byte_size(120)]
    pub __base: std___cpp2rust_future_state_int_,
    #[offset(120)]
    #[byte_size(24)]
    f_: std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46__,
    #[offset(144)]
    #[byte_size(8)]
    thread_: std_thread,
}
impl std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46___ { const __VTABLE_0: std___cpp2rust_future_base_VTable = std___cpp2rust_future_base_VTable {__type: TypeInfo::of::<std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46___>(c"St22__cpp2rust_async_stateIiSt21__cpp2rust_async_callIiZ4mainE3$_0JEEE"),__cast: |__this, __type|  { let __p = (__this).derived_ptr::<std___cpp2rust_future_state_int_>(offset_of_field!(std___cpp2rust_future_state_int_, __base)).derived_ptr::<std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46___>(offset_of_field!(std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46___, __base)); if __type == ::std::any::TypeId::of::<()>() { return Some(Box::new(__p.to_any().clone())); }if __type == ::std::any::TypeId::of::<std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46___>() { return Some(Box::new(__p.clone())); }if __type == ::std::any::TypeId::of::<std___cpp2rust_future_state_int_>() { return Some(Box::new((__p).map_non_null(|__p| field_ptr!(__p, __base)).clone())); }if __type == ::std::any::TypeId::of::<std___cpp2rust_future_base>() { return Some(Box::new((__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base)).clone())); } None },__delete: |__this|  { let __p = (__this).derived_ptr::<std___cpp2rust_future_state_int_>(offset_of_field!(std___cpp2rust_future_state_int_, __base)).derived_ptr::<std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46___>(offset_of_field!(std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46___, __base)); Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));__p.delete(); },__destroy: |__this|  { let __p = (__this).derived_ptr::<std___cpp2rust_future_state_int_>(offset_of_field!(std___cpp2rust_future_state_int_, __base)).derived_ptr::<std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46___>(offset_of_field!(std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46___, __base)); Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) },is_deferred: |__this, |  { std___cpp2rust_future_base::is_deferred(LvalueRef::bind(__this.const_cast()), ) },complete: |__this, |  { std___cpp2rust_future_base::complete(LvalueRef::bind(__this.as_pointer()), ) },}; }
impl Upcast<std___cpp2rust_future_state_int_> for std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46___ {  fn upcast(__p: Ptr< std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46___ > ) -> Ptr< std___cpp2rust_future_state_int_ >  { (__p).map_non_null(|__p| field_ptr!(__p, __base)) } }
impl Downcast<std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46___> for std___cpp2rust_future_state_int_ {  fn downcast(__p: Ptr< std___cpp2rust_future_state_int_ > ) -> Ptr< std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46___ >  { (__p).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46___>(offset_of_field!(std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46___, __base))) } }
impl Upcast<std___cpp2rust_future_base> for std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46___ {  fn upcast(__p: Ptr< std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46___ > ) -> Ptr< std___cpp2rust_future_base >  { (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base)) } }
impl Downcast<std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46___> for std___cpp2rust_future_base {  fn downcast(__p: Ptr< std___cpp2rust_future_base > ) -> Ptr< std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46___ >  { (__p).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_future_state_int_>(offset_of_field!(std___cpp2rust_future_state_int_, __base)).derived_ptr::<std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46___>(offset_of_field!(std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46___, __base))) } }
impl Polymorphic for std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46___ {  fn dynamic_cast<__D: 'static>(__p: Ptr< std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46___ > ) -> Ptr<__D> { if __p.is_null() { return Ptr::null(); } let __p = (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base)); let __f = __p.with(|__s| __s.__vptr).get().__cast; __f(__p.clone(), ::std::any::TypeId::of::<__D>()).map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap()) } }
impl std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46___ {  fn delete_virtual(__p: Ptr< std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46___ > ) { let __p = (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base)); let __f = __p.with(|__s| __s.__vptr).get().__delete; __f(__p); } }
impl std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46___ {  fn destroy_virtual(this: LvalueRef<std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46___>) { let __p = this.as_pointer(); let __p = (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base)); let __f = __p.with(|__s| __s.__vptr).get().__destroy; __f(__p); } }
impl std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46___ { pub  fn constructor_1(this: Ptr<Self>, f: RvalueRef<std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46__ >, ) { let f = f.as_pointer(); std___cpp2rust_future_state_int_::constructor_1(field_ptr!(this, __base)) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
 } }); field!(field!(field!(this, __base), __base), __vptr).write(VPtr::new(&std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46___::__VTABLE_0)); std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46__::constructor_4(field_ptr!(this, f_), RvalueRef::bind((f ).clone() )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, f_)));
 } }); field!(this, thread_).write(<std_thread >::default() ); let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, thread_)));
 } }); { temporary!(__tmp_98: Value<MemberFunctionPointer< FnPtr<fn(LvalueRef<std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46___ >,)> > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_99: Value<Ptr< std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46___ > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_97: Value<std_thread > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( { temporary!(__tmp_97, std_thread::constructor_2_6(__tmp_97.as_pointer(), RvalueRef::bind(temporary!(__tmp_98 = Rc::new(RefCell::new(MemberFunctionPointer::new ( FnPtr::<fn(LvalueRef<std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46___ >,)>::new(std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46___::run) ) ))) ), RvalueRef::bind(temporary!(__tmp_99 = Rc::new(RefCell::new((this ).clone()))) )) ); assign!(*field_ptr!(this , thread_)  = RvalueRef(__tmp_97)) } ) } ;
} fn run ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); ( { __cpp2rust_set_result_136 ( LvalueRef ::bind ( field_ptr!(this , __base) ) , LvalueRef ::bind ( field_ptr!(this , f_) ) , ) } ) ;
( { std___cpp2rust_future_base::finish ( LvalueRef::bind(field_ptr!(field_ptr!(this , __base) , __base) ) , ) } ) ;
} }
impl Destructible for std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46___ { fn destroy ( this: LvalueRef<Self> , ) { let _noexcept = ::libcc2rs::NoExcept::new(); let this = this.as_pointer(); field!(field!(field!(this, __base), __base), __vptr).write(VPtr::new(&std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46___::__VTABLE_0)); ( { std_thread::join ( LvalueRef::bind(field_ptr!(this , thread_) ) , ) } ) ;
Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, thread_)));
Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, f_)));
Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
}  fn delete_object(this: Ptr<Self>) { Self::delete_virtual(this) } }
impl std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43__ {
    pub fn constructor_1_1(this: Ptr<Self>, _a0: TrueType, f: RvalueRef<FnPtr<fn() -> i32>>) {
        let f = f.as_pointer();
        let _a0: Value<TrueType> = Rc::new(RefCell::new(_a0));
        field!(this, f_).write((*f.upgrade().deref()).move_from());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, f_)));
            }
        });
        field!(this, args_).write(<std_tuple__>::default());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, CopyAssignable, MoveAssignable)]
#[byte_size(24)]
pub struct std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43__ {
    #[offset(0)]
    #[byte_size(16)]
    f_: FnPtr<fn() -> i32>,
    #[offset(16)]
    #[byte_size(1)]
    args_: std_tuple__,
}
impl std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43__ {
    pub fn operator_call(this: LvalueRef<Self>) -> i32 {
        let this = this.as_pointer();
        return ({
            std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43__::call_3(
                LvalueRef::bind(this.clone()),
                <std___cpp2rust_indices__>::default(),
            )
        });
    }
    pub fn constructor_4(
        this: Ptr<Self>,
        _a0: RvalueRef<std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43__>,
    ) {
        let _a0 = _a0.as_pointer();
        field!(this, f_).write((*_a0.upgrade().deref()).f_.move_from());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, f_)));
            }
        });
        field!(this, args_).write({ (*_a0.upgrade().deref()).args_ });
    }
    fn call_3(this: LvalueRef<Self>, mut _a0: std___cpp2rust_indices__) -> i32 {
        let this = this.as_pointer();
        return ({ __invoke_12(RvalueRef::bind(field_ptr!(this, f_))) });
    }
}
impl std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46__ {
    pub fn constructor_1_1(this: Ptr<Self>, _a0: TrueType, f: RvalueRef<FnPtr<fn() -> i32>>) {
        let f = f.as_pointer();
        let _a0: Value<TrueType> = Rc::new(RefCell::new(_a0));
        field!(this, f_).write((*f.upgrade().deref()).move_from());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, f_)));
            }
        });
        field!(this, args_).write(<std_tuple__>::default());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, CopyAssignable, MoveAssignable)]
#[byte_size(24)]
pub struct std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46__ {
    #[offset(0)]
    #[byte_size(16)]
    f_: FnPtr<fn() -> i32>,
    #[offset(16)]
    #[byte_size(1)]
    args_: std_tuple__,
}
impl std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46__ {
    pub fn operator_call(this: LvalueRef<Self>) -> i32 {
        let this = this.as_pointer();
        return ({
            std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46__::call_3(
                LvalueRef::bind(this.clone()),
                <std___cpp2rust_indices__>::default(),
            )
        });
    }
    pub fn constructor_4(
        this: Ptr<Self>,
        _a0: RvalueRef<std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46__>,
    ) {
        let _a0 = _a0.as_pointer();
        field!(this, f_).write((*_a0.upgrade().deref()).f_.move_from());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, f_)));
            }
        });
        field!(this, args_).write({ (*_a0.upgrade().deref()).args_ });
    }
    fn call_3(this: LvalueRef<Self>, mut _a0: std___cpp2rust_indices__) -> i32 {
        let this = this.as_pointer();
        return ({ __invoke_14(RvalueRef::bind(field_ptr!(this, f_))) });
    }
}
pub fn async_137(
    __return: Ptr<std_future_int_>,
    mut policy: std_launch,
    f: RvalueRef<FnPtr<fn() -> i32>>,
) {
    let f = f.as_pointer();
    object!(
        call,
        std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43__::constructor_1_1(
            TrueType,
            RvalueRef::bind((f).clone())
        )
    );
    let state: Value<std_shared_ptr_std___cpp2rust_future_state_int__> = Rc::new(RefCell::new(
        <std_shared_ptr_std___cpp2rust_future_state_int__>::default(),
    ));
    let _dtor_state = DestroyGuard::new(&state);
    if (({ operator_bitand_130(policy, std_launch_async) }) == std_launch_async) {
        ({
            std_shared_ptr_std___cpp2rust_future_state_int__::reset_26_class_std___cpp2rust_async_state_int__class_std___cpp2rust_async_call_int__class__lambda_at_program_thread_pool_cpp_172_43_____void ( LvalueRef::bind(state .as_pointer() ) , { let __p = Ptr::alloc(<std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43___  as ZeroInitialization>::zero_init()); std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43___::constructor_1(__p.clone(), RvalueRef::bind(call .as_pointer() )) ;
__p } , )
        });
    } else {
        ({
            std_shared_ptr_std___cpp2rust_future_state_int__::reset_26_class_std___cpp2rust_deferred_state_int__class_std___cpp2rust_async_call_int__class__lambda_at_program_thread_pool_cpp_172_43_____void ( LvalueRef::bind(state .as_pointer() ) , { let __p = Ptr::alloc(<std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43___  as ZeroInitialization>::zero_init()); std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_172_43___::constructor_1(__p.clone(), RvalueRef::bind(call .as_pointer() )) ;
__p } , )
        });
    }
    {
        temporary!(__tmp_100: Value<std_shared_ptr_std___cpp2rust_future_state_int__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        std_future_int_::constructor_2(
            __return.clone(),
            ParameterObject::bind(temporary!(
                __tmp_100,
                std_shared_ptr_std___cpp2rust_future_state_int__::constructor_12(
                    __tmp_100.as_pointer(),
                    RvalueRef::bind(state.as_pointer())
                )
            )),
        )
    };
    return;
}
pub fn async_138(
    __return: Ptr<std_future_int_>,
    mut policy: std_launch,
    f: RvalueRef<FnPtr<fn() -> i32>>,
) {
    let f = f.as_pointer();
    object!(
        call,
        std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46__::constructor_1_1(
            TrueType,
            RvalueRef::bind((f).clone())
        )
    );
    let state: Value<std_shared_ptr_std___cpp2rust_future_state_int__> = Rc::new(RefCell::new(
        <std_shared_ptr_std___cpp2rust_future_state_int__>::default(),
    ));
    let _dtor_state = DestroyGuard::new(&state);
    if (({ operator_bitand_130(policy, std_launch_async) }) == std_launch_async) {
        ({
            std_shared_ptr_std___cpp2rust_future_state_int__::reset_26_class_std___cpp2rust_async_state_int__class_std___cpp2rust_async_call_int__class__lambda_at_program_thread_pool_cpp_173_46_____void ( LvalueRef::bind(state .as_pointer() ) , { let __p = Ptr::alloc(<std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46___  as ZeroInitialization>::zero_init()); std___cpp2rust_async_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46___::constructor_1(__p.clone(), RvalueRef::bind(call .as_pointer() )) ;
__p } , )
        });
    } else {
        ({
            std_shared_ptr_std___cpp2rust_future_state_int__::reset_26_class_std___cpp2rust_deferred_state_int__class_std___cpp2rust_async_call_int__class__lambda_at_program_thread_pool_cpp_173_46_____void ( LvalueRef::bind(state .as_pointer() ) , { let __p = Ptr::alloc(<std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46___  as ZeroInitialization>::zero_init()); std___cpp2rust_deferred_state_int__std___cpp2rust_async_call_int___lambda_at_program_thread_pool_cpp_173_46___::constructor_1(__p.clone(), RvalueRef::bind(call .as_pointer() )) ;
__p } , )
        });
    }
    {
        temporary!(__tmp_101: Value<std_shared_ptr_std___cpp2rust_future_state_int__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        std_future_int_::constructor_2(
            __return.clone(),
            ParameterObject::bind(temporary!(
                __tmp_101,
                std_shared_ptr_std___cpp2rust_future_state_int__::constructor_12(
                    __tmp_101.as_pointer(),
                    RvalueRef::bind(state.as_pointer())
                )
            )),
        )
    };
    return;
}
libcc2rs::shared_static!(
    static category_128: Value<std___cpp2rust_future_category> = {
        let __static: Value<std___cpp2rust_future_category> = Rc::new(RefCell::new({
            let __v: Value<std___cpp2rust_future_category> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std___cpp2rust_future_category::constructor_1(__v.as_pointer());
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }));
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(ReferenceBinding::bind_lvalue(
                category_128.with(Value::clone).as_pointer(),
            ))
        });
        __static
    };
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(1)]
pub struct std_nullopt_t {}
impl std_nullopt_t {
    pub fn constructor_1(this: Ptr<Self>, mut _a0: i32) {}
}
libcc2rs::shared_static!(
    pub static nullopt_139: Value<std_nullopt_t> = Rc::new(RefCell::new({
        let __v: Value<std_nullopt_t> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        std_nullopt_t::constructor_1(__v.as_pointer(), 0);
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    }));
);
impl std_optional_std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    pub fn constructor_6_1(this: Ptr<Self>, value: RvalueRef<Vec<i8>>) {
        let value = value.as_pointer();
        field!(this, value_).write(Ptr::alloc(
            value.with_mut(|__v: &mut Vec<i8>| __v.take_chars()),
        ));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(CppRecord)]
#[byte_size(8)]
pub struct std_optional_std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    #[offset(0)]
    #[byte_size(8)]
    value_: Ptr<Vec<i8>>,
}
impl std_optional_std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    pub fn constructor_2(this: Ptr<Self>, mut _a0: std_nullopt_t) {
        field!(this, value_).write(Ptr::<Vec<i8>>::null());
    }
    pub fn operator_arrow_24(this: LvalueRef<Self>) -> Ptr<Vec<i8>> {
        let this = this.as_pointer();
        return this.with(|__s| __s.value_.clone());
    }
    pub fn operator_deref_26(this: LvalueRef<Self>) -> LvalueRef<Vec<i8>> {
        let this = this.as_pointer();
        return LvalueRef::bind(this.with(|__s| __s.value_.clone()));
    }
    pub fn to_bool(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return !((this.with(|__s| __s.value_.clone())).is_null());
    }
}
impl Destructible
    for std_optional_std_basic_string_char__std_char_traits_char___std_allocator_char___
{
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            let __p = this.with(|__s| __s.value_.clone());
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
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(1)]
pub struct std_cpp2rust_optional_unusable {}
impl std_cpp2rust_optional_unusable {}
impl std_optional_std_basic_string_char__std_char_traits_char___std_allocator_char___ {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(24)]
pub struct std___cpp2rust_deque_iterator_std_function_void______false_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __slots_: Ptr<Ptr<std_function_void____>>,
    #[offset(8)]
    pub __mask_: usize,
    #[offset(16)]
    pub __position_: usize,
}
impl std___cpp2rust_deque_iterator_std_function_void______false_ {
    pub fn constructor_2(
        this: Ptr<Self>,
        mut slots: Ptr<Ptr<std_function_void____>>,
        mut mask: usize,
        mut position: usize,
    ) {
        field!(this, __slots_).write((slots).clone());
        field!(this, __mask_).write(mask);
        field!(this, __position_).write(position);
    }
    pub fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<std_function_void____> {
        let this = this.const_cast();
        return LvalueRef::bind(
            (elem!(
                this.with(|__s| __s.__slots_.clone()),
                (this.with(|__s| __s.__position_) & this.with(|__s| __s.__mask_))
            )
            .read()),
        );
    }
    pub fn operator_inc_7(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_deque_iterator_std_function_void______false_> {
        let this = this.as_pointer();
        field!(this, __position_).with_mut(|__v| {
            __v.prefix_inc();
        });
        return LvalueRef::bind((this).clone());
    }
}
impl IteratorTraits for std___cpp2rust_deque_iterator_std_function_void______false_ {
    type DifferenceType = isize;
    type ValueType = std_function_void____;
    type Pointer = Ptr<std_function_void____>;
    type Reference = LvalueRef<std_function_void____>;
    type IteratorCategory = RandomAccessIteratorTag;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(24)]
pub struct std___cpp2rust_deque_iterator_std_function_void______true_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __slots_: Ptr<Ptr<std_function_void____>>,
    #[offset(8)]
    pub __mask_: usize,
    #[offset(16)]
    pub __position_: usize,
}
impl std___cpp2rust_deque_iterator_std_function_void______true_ {
    pub fn constructor_2(
        this: Ptr<Self>,
        mut slots: Ptr<Ptr<std_function_void____>>,
        mut mask: usize,
        mut position: usize,
    ) {
        field!(this, __slots_).write((slots).clone());
        field!(this, __mask_).write(mask);
        field!(this, __position_).write(position);
    }
    pub fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<std_function_void____>> {
        let this = this.const_cast();
        return LvalueRef::bind(
            (elem!(
                this.with(|__s| __s.__slots_.clone()),
                (this.with(|__s| __s.__position_) & this.with(|__s| __s.__mask_))
            )
            .read()),
        );
    }
    pub fn operator_inc_7(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_deque_iterator_std_function_void______true_> {
        let this = this.as_pointer();
        field!(this, __position_).with_mut(|__v| {
            __v.prefix_inc();
        });
        return LvalueRef::bind((this).clone());
    }
}
impl IteratorTraits for std___cpp2rust_deque_iterator_std_function_void______true_ {
    type DifferenceType = isize;
    type ValueType = std_function_void____;
    type Pointer = Ptr<std_function_void____>;
    type Reference = LvalueRef<Const<std_function_void____>>;
    type IteratorCategory = RandomAccessIteratorTag;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(24)]
pub struct std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_
{
    #[offset(0)]
    #[byte_size(8)]
    pub __slots_: Ptr<Ptr<Vec<i8>>>,
    #[offset(8)]
    pub __mask_: usize,
    #[offset(16)]
    pub __position_: usize,
}
impl std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ { pub  fn constructor_2(this: Ptr<Self>, mut slots: Ptr< Ptr< Vec<i8> > > , mut mask: usize , mut position: usize , ) { field!(this, __slots_).write((slots ).clone() ); field!(this, __mask_).write(mask ); field!(this, __position_).write(position ); } pub fn operator_deref ( this: LvalueRef<Const<Self>> , ) -> LvalueRef<Vec<i8> > { let this = this.const_cast(); return LvalueRef ::bind ( ( elem!(this .with(|__s| __s . __slots_ .clone()) , ( this .with(|__s| __s . __position_ ) & this .with(|__s| __s . __mask_ ) ) ) .read() ) ) ;
} pub fn operator_inc_7 ( this: LvalueRef<Self> , ) -> LvalueRef<std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ > { let this = this.as_pointer(); field!(this , __position_) .with_mut(|__v| { __v. prefix_inc (); }) ;
return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl IteratorTraits for std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ { type DifferenceType = isize ; type ValueType = Vec<i8> ; type Pointer = Ptr< Vec<i8> > ; type Reference = LvalueRef<Vec<i8> >; type IteratorCategory = RandomAccessIteratorTag ; }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(24)]
pub struct std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_
{
    #[offset(0)]
    #[byte_size(8)]
    pub __slots_: Ptr<Ptr<Vec<i8>>>,
    #[offset(8)]
    pub __mask_: usize,
    #[offset(16)]
    pub __position_: usize,
}
impl std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ { pub  fn constructor_2(this: Ptr<Self>, mut slots: Ptr< Ptr< Vec<i8> > > , mut mask: usize , mut position: usize , ) { field!(this, __slots_).write((slots ).clone() ); field!(this, __mask_).write(mask ); field!(this, __position_).write(position ); } pub fn operator_deref ( this: LvalueRef<Const<Self>> , ) -> LvalueRef<Const<Vec<i8> >> { let this = this.const_cast(); return LvalueRef ::bind ( ( elem!(this .with(|__s| __s . __slots_ .clone()) , ( this .with(|__s| __s . __position_ ) & this .with(|__s| __s . __mask_ ) ) ) .read() ) ) ;
} pub fn operator_inc_7 ( this: LvalueRef<Self> , ) -> LvalueRef<std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ > { let this = this.as_pointer(); field!(this , __position_) .with_mut(|__v| { __v. prefix_inc (); }) ;
return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl IteratorTraits for std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ { type DifferenceType = isize ; type ValueType = Vec<i8> ; type Pointer = Ptr< Vec<i8> > ; type Reference = LvalueRef<Const<Vec<i8> >>; type IteratorCategory = RandomAccessIteratorTag ; }
pub fn operator_eq_140(
    a: LvalueRef<Const<std___cpp2rust_deque_iterator_std_function_void______true_>>,
    b: LvalueRef<Const<std___cpp2rust_deque_iterator_std_function_void______true_>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return ({ a.with(|__s| __s.__position_) } == { b.with(|__s| __s.__position_) });
}
pub fn operator_eq_141(
    a: LvalueRef<Const<std___cpp2rust_deque_iterator_std_function_void______false_>>,
    b: LvalueRef<Const<std___cpp2rust_deque_iterator_std_function_void______false_>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return ({ a.with(|__s| __s.__position_) } == { b.with(|__s| __s.__position_) });
}
pub fn operator_eq_142(
    a: LvalueRef<Const<std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ >>,
    b: LvalueRef<Const<std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ >>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return ({ a.with(|__s| __s.__position_) } == { b.with(|__s| __s.__position_) });
}
pub fn operator_eq_143(
    a: LvalueRef<Const<std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ >>,
    b: LvalueRef<Const<std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ >>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return ({ a.with(|__s| __s.__position_) } == { b.with(|__s| __s.__position_) });
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
#[byte_size(40)]
pub struct std_deque_std_function_void______std_allocator_std_function_void______ {
    #[offset(0)]
    #[byte_size(8)]
    slots_: Ptr<Ptr<std_function_void____>>,
    #[offset(8)]
    capacity_: usize,
    #[offset(16)]
    first_: usize,
    #[offset(24)]
    size_: usize,
    #[offset(32)]
    #[byte_size(1)]
    allocator_: CxxAllocator<std_function_void____>,
}
impl std_deque_std_function_void______std_allocator_std_function_void______ {
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, slots_).write(Ptr::<Ptr<std_function_void____>>::null());
        field!(this, capacity_).write(0_usize);
        field!(this, first_).write(0_usize);
        field!(this, size_).write(0_usize);
        field!(this, allocator_).write(CxxAllocator::zero_init());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
            }
        });
    }
    pub fn constructor_7(
        this: Ptr<Self>,
        other: LvalueRef<
            Const<std_deque_std_function_void______std_allocator_std_function_void______>,
        >,
    ) {
        let other = other.const_cast();
        field!(this, slots_).write(Ptr::<Ptr<std_function_void____>>::null());
        field!(this, capacity_).write(0_usize);
        field!(this, first_).write(0_usize);
        field!(this, size_).write(0_usize);
        ({
            __cpp2rust_copied_83(
                field_ptr!(this, allocator_),
                LvalueRef::bind(field_ptr!(other, allocator_)),
            )
        });
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
            }
        });
        ({
            std_deque_std_function_void______std_allocator_std_function_void______::__append_70_class_std___cpp2rust_deque_iterator_class_std_function_void__void____true_ ( LvalueRef::bind(this.clone()) , ( { std_deque_std_function_void______std_allocator_std_function_void______::begin_20 ( LvalueRef::bind((other ).clone()) , ) } ) , ( { std_deque_std_function_void______std_allocator_std_function_void______::end_23 ( LvalueRef::bind((other ).clone()) , ) } ) , )
        });
    }
    pub fn constructor_9(
        this: Ptr<Self>,
        other: RvalueRef<std_deque_std_function_void______std_allocator_std_function_void______>,
    ) {
        let other = other.as_pointer();
        field!(this, slots_).write(other.with(|__s| __s.slots_.clone()));
        field!(this, capacity_).write(other.with(|__s| __s.capacity_));
        field!(this, first_).write(other.with(|__s| __s.first_));
        field!(this, size_).write(other.with(|__s| __s.size_));
        field!(this, allocator_).write(Default::default());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
            }
        });
        field!(other, slots_).write(Ptr::<Ptr<std_function_void____>>::null());
        field!(other, capacity_).write(0_usize);
        field!(other, first_).write(0_usize);
        field!(other, size_).write(0_usize);
    }
    pub fn begin_19(
        this: LvalueRef<Self>,
    ) -> std___cpp2rust_deque_iterator_std_function_void______false_ {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_pointer();
        return ({
            std_deque_std_function_void______std_allocator_std_function_void______::__iterator(
                LvalueRef::bind(this.clone()),
                0_usize,
            )
        });
    }
    pub fn begin_20(
        this: LvalueRef<Const<Self>>,
    ) -> std___cpp2rust_deque_iterator_std_function_void______true_ {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.const_cast();
        return ({
            std_deque_std_function_void______std_allocator_std_function_void______::__const_iterator(
                LvalueRef::bind(this.clone()),
                0_usize,
            )
        });
    }
    pub fn end_22(
        this: LvalueRef<Self>,
    ) -> std___cpp2rust_deque_iterator_std_function_void______false_ {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_pointer();
        return ({
            std_deque_std_function_void______std_allocator_std_function_void______::__iterator(
                LvalueRef::bind(this.clone()),
                this.with(|__s| __s.size_),
            )
        });
    }
    pub fn end_23(
        this: LvalueRef<Const<Self>>,
    ) -> std___cpp2rust_deque_iterator_std_function_void______true_ {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.const_cast();
        return ({
            std_deque_std_function_void______std_allocator_std_function_void______::__const_iterator(
                LvalueRef::bind(this.clone()),
                this.with(|__s| __s.size_),
            )
        });
    }
    pub fn empty(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return (this.with(|__s| __s.size_) == 0_usize);
    }
    pub fn operator_index_37(
        this: LvalueRef<Self>,
        mut i: usize,
    ) -> LvalueRef<std_function_void____> {
        let this = this.as_pointer();
        return LvalueRef::bind(
            (elem!(
                this.with(|__s| __s.slots_.clone()),
                (((this.with(|__s| __s.first_)).wrapping_add(i))
                    & ((this.with(|__s| __s.capacity_)).wrapping_sub(1_usize)))
            )
            .read()),
        );
    }
    pub fn front_41(this: LvalueRef<Self>) -> LvalueRef<std_function_void____> {
        let this = this.as_pointer();
        return LvalueRef ::bind ( (( { std_deque_std_function_void______std_allocator_std_function_void______ :: operator_index_37 ( LvalueRef::bind((( this ) ).clone()) , 0_usize , ) } ) ).as_pointer() ) ;
    }
    pub fn back_43(this: LvalueRef<Self>) -> LvalueRef<std_function_void____> {
        let this = this.as_pointer();
        return LvalueRef ::bind ( (( { std_deque_std_function_void______std_allocator_std_function_void______ :: operator_index_37 ( LvalueRef::bind((( this ) ).clone()) , ( this .with(|__s| __s . size_ ) ) . wrapping_sub ( 1_usize ) , ) } ) ).as_pointer() ) ;
    }
    pub fn push_back_45(this: LvalueRef<Self>, value: LvalueRef<Const<std_function_void____>>) {
        let this = this.as_pointer();
        let value = value.const_cast();
        ({
            std_deque_std_function_void______std_allocator_std_function_void______::__link_back(
                LvalueRef::bind(this.clone()),
                ({
                    std_deque_std_function_void______std_allocator_std_function_void______::__new_63_const_class_std_function_void__void___ref ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (value ).clone() ) , )
                }),
            )
        });
    }
    pub fn push_back_46(this: LvalueRef<Self>, value: RvalueRef<std_function_void____>) {
        let this = this.as_pointer();
        let value = value.as_pointer();
        ({
            std_deque_std_function_void______std_allocator_std_function_void______::__link_back(
                LvalueRef::bind(this.clone()),
                ({
                    std_deque_std_function_void______std_allocator_std_function_void______::__new_63_class_std_function_void__void__ ( LvalueRef::bind(this.clone()) , RvalueRef ::bind ( (value ).clone() ) , )
                }),
            )
        });
    }
    pub fn pop_back(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        field!(this, size_).with_mut(|__v| {
            __v.prefix_dec();
        });
        ({
            std_deque_std_function_void______std_allocator_std_function_void______::__delete(
                LvalueRef::bind(this.clone()),
                (elem!(
                    this.with(|__s| __s.slots_.clone()),
                    (((this.with(|__s| __s.first_)).wrapping_add(this.with(|__s| __s.size_)))
                        & ((this.with(|__s| __s.capacity_)).wrapping_sub(1_usize)))
                )
                .read()),
            )
        });
    }
    pub fn pop_front(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        ({
            std_deque_std_function_void______std_allocator_std_function_void______::__delete(
                LvalueRef::bind(this.clone()),
                (elem!(
                    this.with(|__s| __s.slots_.clone()),
                    (this.with(|__s| __s.first_)
                        & ((this.with(|__s| __s.capacity_)).wrapping_sub(1_usize)))
                )
                .read()),
            )
        });
        field!(this, first_).with_mut(|__v| {
            __v.prefix_inc();
        });
        field!(this, size_).with_mut(|__v| {
            __v.prefix_dec();
        });
    }
    pub fn clear(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_pointer();
        'loop_: while (this.with(|__s| __s.size_) > 0_usize) {
            ({
                std_deque_std_function_void______std_allocator_std_function_void______::pop_front(
                    LvalueRef::bind(this.clone()),
                )
            });
        }
    }
    fn __delete(this: LvalueRef<Self>, mut value: Ptr<std_function_void____>) {
        let this = this.as_pointer();
        ({
            __cpp2rust_delete_79(
                LvalueRef::bind(field_ptr!(this, allocator_)),
                (value).clone(),
            )
        });
    }
    fn __swap(
        this: LvalueRef<Self>,
        other: LvalueRef<std_deque_std_function_void______std_allocator_std_function_void______>,
    ) {
        let this = this.as_pointer();
        let other = other.as_pointer();
        swap(
            (field_ptr!(this, slots_)).bind_lvalue(),
            (field_ptr!(other, slots_)).bind_lvalue(),
        );
        swap(
            ((field_ptr!(this, capacity_)).reinterpret_cast::<u64>()).bind_lvalue(),
            ((field_ptr!(other, capacity_)).reinterpret_cast::<u64>()).bind_lvalue(),
        );
        swap(
            ((field_ptr!(this, first_)).reinterpret_cast::<u64>()).bind_lvalue(),
            ((field_ptr!(other, first_)).reinterpret_cast::<u64>()).bind_lvalue(),
        );
        swap(
            ((field_ptr!(this, size_)).reinterpret_cast::<u64>()).bind_lvalue(),
            ((field_ptr!(other, size_)).reinterpret_cast::<u64>()).bind_lvalue(),
        );
    }
    fn __take(
        this: LvalueRef<Self>,
        other: LvalueRef<std_deque_std_function_void______std_allocator_std_function_void______>,
    ) {
        let this = this.as_pointer();
        let other = other.as_pointer();
        if ({
            __cpp2rust_same_allocator_86(
                LvalueRef::bind(field_ptr!(this, allocator_)),
                LvalueRef::bind(field_ptr!(other, allocator_)),
            )
        }) {
            ({
                std_deque_std_function_void______std_allocator_std_function_void______::__swap(
                    LvalueRef::bind(this.clone()),
                    LvalueRef::bind((other).clone()),
                )
            });
        } else {
            {
                let position: Value<std___cpp2rust_deque_iterator_std_function_void______false_> =
                    Rc::new(RefCell::new(
                        ({
                            std_deque_std_function_void______std_allocator_std_function_void______::begin_19 ( LvalueRef::bind((other ).clone()) , )
                        }),
                    ));
                'loop_: while {
                    temporary!(__tmp_102: Value<std___cpp2rust_deque_iterator_std_function_void______false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    !({
                        temporary!(
                            __tmp_102 = Rc::new(RefCell::new(
                                ({
                                    std_deque_std_function_void______std_allocator_std_function_void______::end_22 ( LvalueRef::bind((other ).clone()) , )
                                })
                            ))
                        );
                        operator_eq_141(
                            LvalueRef::bind(position.as_pointer()),
                            LvalueRef::bind(__tmp_102.as_pointer()),
                        )
                    })
                } {
                    'for_body: {
                        ({
                            std_deque_std_function_void______std_allocator_std_function_void______::push_back_46 ( LvalueRef::bind(this.clone()) , RvalueRef ::bind ( (( { std___cpp2rust_deque_iterator_std_function_void______false_ :: operator_deref ( LvalueRef::bind(position .as_pointer() ) , ) } ) ).as_pointer() ) , )
                        });
                    }
                    std___cpp2rust_deque_iterator_std_function_void______false_::operator_inc_7(
                        LvalueRef::bind(position.as_pointer()),
                    );
                }
            }
            ({
                std_deque_std_function_void______std_allocator_std_function_void______::clear(
                    LvalueRef::bind((other).clone()),
                )
            });
        }
    }
    fn __iterator(
        this: LvalueRef<Const<Self>>,
        mut index: usize,
    ) -> std___cpp2rust_deque_iterator_std_function_void______false_ {
        let this = this.const_cast();
        return {
            let __v: Value<std___cpp2rust_deque_iterator_std_function_void______false_> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std___cpp2rust_deque_iterator_std_function_void______false_::constructor_2(
                __v.as_pointer(),
                this.with(|__s| __s.slots_.clone()),
                (this.with(|__s| __s.capacity_)).wrapping_sub(1_usize),
                (this.with(|__s| __s.first_)).wrapping_add(index),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
    fn __const_iterator(
        this: LvalueRef<Const<Self>>,
        mut index: usize,
    ) -> std___cpp2rust_deque_iterator_std_function_void______true_ {
        let this = this.const_cast();
        return {
            let __v: Value<std___cpp2rust_deque_iterator_std_function_void______true_> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std___cpp2rust_deque_iterator_std_function_void______true_::constructor_2(
                __v.as_pointer(),
                this.with(|__s| __s.slots_.clone()),
                (this.with(|__s| __s.capacity_)).wrapping_sub(1_usize),
                (this.with(|__s| __s.first_)).wrapping_add(index),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
    fn __reserve_one(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        if (this.with(|__s| __s.size_) < this.with(|__s| __s.capacity_)) {
            return;
        }
        let mut capacity: usize = if (this.with(|__s| __s.capacity_) == 0_usize) {
            8_usize
        } else {
            (this.with(|__s| __s.capacity_)).wrapping_mul(2_usize)
        };
        let mut slots: Ptr<Ptr<std_function_void____>> = Ptr::alloc_array(
            (0..capacity)
                .map(|_| Ptr::<std_function_void____>::null())
                .collect::<Box<[Ptr<std_function_void____>]>>(),
        );
        {
            let mut i: usize = 0_usize;
            'loop_: while (i < this.with(|__s| __s.size_)) {
                'for_body: {
                    elem!(slots, i).write(
                        (elem!(
                            this.with(|__s| __s.slots_.clone()),
                            (((this.with(|__s| __s.first_)).wrapping_add(i))
                                & ((this.with(|__s| __s.capacity_)).wrapping_sub(1_usize)))
                        )
                        .read()),
                    );
                }
                i.prefix_inc();
            }
        }
        this.with(|__s| __s.slots_.clone()).delete();
        field!(this, slots_).write((slots).clone());
        field!(this, capacity_).write(capacity);
        field!(this, first_).write(0_usize);
    }
    fn __link_back(this: LvalueRef<Self>, mut value: Ptr<std_function_void____>) {
        let this = this.as_pointer();
        ({
            std_deque_std_function_void______std_allocator_std_function_void______::__reserve_one(
                LvalueRef::bind(this.clone()),
            )
        });
        elem!(
            this.with(|__s| __s.slots_.clone()),
            (((this.with(|__s| __s.first_)).wrapping_add(this.with(|__s| __s.size_)))
                & ((this.with(|__s| __s.capacity_)).wrapping_sub(1_usize)))
        )
        .write((value).clone());
        field!(this, size_).with_mut(|__v| {
            __v.prefix_inc();
        });
    }
    pub fn assign_15_class_std___cpp2rust_deque_iterator_class_std_function_void__void____true__0(
        this: LvalueRef<Self>,
        first: std___cpp2rust_deque_iterator_std_function_void______true_,
        last: std___cpp2rust_deque_iterator_std_function_void______true_,
    ) {
        let this = this.as_pointer();
        let first: Value<std___cpp2rust_deque_iterator_std_function_void______true_> =
            Rc::new(RefCell::new(first));
        let last: Value<std___cpp2rust_deque_iterator_std_function_void______true_> =
            Rc::new(RefCell::new(last));
        let mut assigned: usize = 0_usize;
        'loop_: while (assigned < this.with(|__s| __s.size_))
            && (!({
                operator_eq_140(
                    LvalueRef::bind(first.as_pointer()),
                    LvalueRef::bind(last.as_pointer()),
                )
            }))
        {
            assign!(*(( { std_deque_std_function_void______std_allocator_std_function_void______ :: operator_index_37 ( LvalueRef::bind((( this ) ).clone()) , assigned , ) } ) ).as_pointer()  = *(( { std___cpp2rust_deque_iterator_std_function_void______true_ :: operator_deref ( LvalueRef::bind(first .as_pointer() ) , ) } ) ).const_cast() );
            assigned.prefix_inc();
            std___cpp2rust_deque_iterator_std_function_void______true_::operator_inc_7(
                LvalueRef::bind(first.as_pointer()),
            );
        }
        'loop_: while (this.with(|__s| __s.size_) > assigned) {
            ({
                std_deque_std_function_void______std_allocator_std_function_void______::pop_back(
                    LvalueRef::bind(this.clone()),
                )
            });
        }
        ({
            std_deque_std_function_void______std_allocator_std_function_void______::__append_70_class_std___cpp2rust_deque_iterator_class_std_function_void__void____true_ ( LvalueRef::bind(this.clone()) , { ((*first.borrow()) ).clone()  } , { ((*last.borrow()) ).clone()  } , )
        });
    }
    pub fn emplace_back_47_class__lambda_at_program_thread_pool_cpp_58_18_(
        this: LvalueRef<Self>,
        args: RvalueRef<FnPtr<fn()>>,
    ) -> LvalueRef<std_function_void____> {
        let this = this.as_pointer();
        let args = args.as_pointer();
        ({
            std_deque_std_function_void______std_allocator_std_function_void______::__link_back(
                LvalueRef::bind(this.clone()),
                ({
                    std_deque_std_function_void______std_allocator_std_function_void______::__new_63_class__lambda_at_program_thread_pool_cpp_58_18_ ( LvalueRef::bind(this.clone()) , RvalueRef ::bind ( (args ).clone() ) , )
                }),
            )
        });
        return LvalueRef::bind(
            ({
                std_deque_std_function_void______std_allocator_std_function_void______::back_43(
                    LvalueRef::bind(this.clone()),
                )
            })
            .as_pointer(),
        );
    }
    pub fn emplace_back_47_class__lambda_at_program_thread_pool_cpp_58_18__2(
        this: LvalueRef<Self>,
        args: RvalueRef<FnPtr<fn()>>,
    ) -> LvalueRef<std_function_void____> {
        let this = this.as_pointer();
        let args = args.as_pointer();
        ({
            std_deque_std_function_void______std_allocator_std_function_void______::__link_back(
                LvalueRef::bind(this.clone()),
                ({
                    std_deque_std_function_void______std_allocator_std_function_void______::__new_63_class__lambda_at_program_thread_pool_cpp_58_18__2 ( LvalueRef::bind(this.clone()) , RvalueRef ::bind ( (args ).clone() ) , )
                }),
            )
        });
        return LvalueRef::bind(
            ({
                std_deque_std_function_void______std_allocator_std_function_void______::back_43(
                    LvalueRef::bind(this.clone()),
                )
            })
            .as_pointer(),
        );
    }
    pub fn emplace_back_47_class__lambda_at_program_thread_pool_cpp_58_18__3(
        this: LvalueRef<Self>,
        args: RvalueRef<FnPtr<fn()>>,
    ) -> LvalueRef<std_function_void____> {
        let this = this.as_pointer();
        let args = args.as_pointer();
        ({
            std_deque_std_function_void______std_allocator_std_function_void______::__link_back(
                LvalueRef::bind(this.clone()),
                ({
                    std_deque_std_function_void______std_allocator_std_function_void______::__new_63_class__lambda_at_program_thread_pool_cpp_58_18__3 ( LvalueRef::bind(this.clone()) , RvalueRef ::bind ( (args ).clone() ) , )
                }),
            )
        });
        return LvalueRef::bind(
            ({
                std_deque_std_function_void______std_allocator_std_function_void______::back_43(
                    LvalueRef::bind(this.clone()),
                )
            })
            .as_pointer(),
        );
    }
    fn __new_63_class__lambda_at_program_thread_pool_cpp_58_18_(
        this: LvalueRef<Self>,
        args: RvalueRef<FnPtr<fn()>>,
    ) -> Ptr<std_function_void____> {
        let this = this.as_pointer();
        let args = args.as_pointer();
        return ({
            __cpp2rust_new_element_72(
                LvalueRef::bind(field_ptr!(this, allocator_)),
                RvalueRef::bind((args).clone()),
            )
        });
    }
    fn __new_63_class__lambda_at_program_thread_pool_cpp_58_18__2(
        this: LvalueRef<Self>,
        args: RvalueRef<FnPtr<fn()>>,
    ) -> Ptr<std_function_void____> {
        let this = this.as_pointer();
        let args = args.as_pointer();
        return ({
            __cpp2rust_new_element_73(
                LvalueRef::bind(field_ptr!(this, allocator_)),
                RvalueRef::bind((args).clone()),
            )
        });
    }
    fn __new_63_class__lambda_at_program_thread_pool_cpp_58_18__3(
        this: LvalueRef<Self>,
        args: RvalueRef<FnPtr<fn()>>,
    ) -> Ptr<std_function_void____> {
        let this = this.as_pointer();
        let args = args.as_pointer();
        return ({
            __cpp2rust_new_element_74(
                LvalueRef::bind(field_ptr!(this, allocator_)),
                RvalueRef::bind((args).clone()),
            )
        });
    }
    fn __new_63_const_class_std_function_void__void___ref(
        this: LvalueRef<Self>,
        args: LvalueRef<Const<std_function_void____>>,
    ) -> Ptr<std_function_void____> {
        let this = this.as_pointer();
        let args = args.const_cast();
        return ({
            __cpp2rust_new_element_76(
                LvalueRef::bind(field_ptr!(this, allocator_)),
                LvalueRef::bind((args).clone()),
            )
        });
    }
    fn __new_63_class_std_function_void__void__(
        this: LvalueRef<Self>,
        args: RvalueRef<std_function_void____>,
    ) -> Ptr<std_function_void____> {
        let this = this.as_pointer();
        let args = args.as_pointer();
        return ({
            __cpp2rust_new_element_77(
                LvalueRef::bind(field_ptr!(this, allocator_)),
                RvalueRef::bind((args).clone()),
            )
        });
    }
    fn __append_70_class_std___cpp2rust_deque_iterator_class_std_function_void__void____true_(
        this: LvalueRef<Self>,
        first: std___cpp2rust_deque_iterator_std_function_void______true_,
        last: std___cpp2rust_deque_iterator_std_function_void______true_,
    ) {
        let this = this.as_pointer();
        let first: Value<std___cpp2rust_deque_iterator_std_function_void______true_> =
            Rc::new(RefCell::new(first));
        let last: Value<std___cpp2rust_deque_iterator_std_function_void______true_> =
            Rc::new(RefCell::new(last));
        'loop_: while !({
            operator_eq_140(
                LvalueRef::bind(first.as_pointer()),
                LvalueRef::bind(last.as_pointer()),
            )
        }) {
            ({
                std_deque_std_function_void______std_allocator_std_function_void______::push_back_45 ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (( { std___cpp2rust_deque_iterator_std_function_void______true_ :: operator_deref ( LvalueRef::bind(first .as_pointer() ) , ) } ) ).const_cast() ) , )
            });
            std___cpp2rust_deque_iterator_std_function_void______true_::operator_inc_7(
                LvalueRef::bind(first.as_pointer()),
            );
        }
    }
}
impl Destructible for std_deque_std_function_void______std_allocator_std_function_void______ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        ({
            std_deque_std_function_void______std_allocator_std_function_void______::clear(
                LvalueRef::bind(this.clone()),
            )
        });
        this.with(|__s| __s.slots_.clone()).delete();
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
    }
}
impl CopyAssignable for std_deque_std_function_void______std_allocator_std_function_void______ {
    fn copy_assign(
        this: LvalueRef<Self>,
        other: LvalueRef<
            Const<std_deque_std_function_void______std_allocator_std_function_void______>,
        >,
    ) -> LvalueRef<std_deque_std_function_void______std_allocator_std_function_void______> {
        let this = this.as_pointer();
        let other = other.const_cast();
        if (this != (other)) {
            if ({
                __cpp2rust_replaces_allocator_94(
                    LvalueRef::bind(field_ptr!(this, allocator_)),
                    LvalueRef::bind(field_ptr!(other, allocator_)),
                )
            }) {
                ({
                    std_deque_std_function_void______std_allocator_std_function_void______::clear(
                        LvalueRef::bind(this.clone()),
                    )
                });
            }
            ({
                __cpp2rust_copy_allocator_97(
                    LvalueRef::bind(field_ptr!(this, allocator_)),
                    LvalueRef::bind(field_ptr!(other, allocator_)),
                )
            });
            ({
                std_deque_std_function_void______std_allocator_std_function_void______::assign_15_class_std___cpp2rust_deque_iterator_class_std_function_void__void____true__0 ( LvalueRef::bind(this.clone()) , ( { std_deque_std_function_void______std_allocator_std_function_void______::begin_20 ( LvalueRef::bind((other ).clone()) , ) } ) , ( { std_deque_std_function_void______std_allocator_std_function_void______::end_23 ( LvalueRef::bind((other ).clone()) , ) } ) , )
            });
        }
        return LvalueRef::bind((this).clone());
    }
}
impl MoveAssignable for std_deque_std_function_void______std_allocator_std_function_void______ {
    fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<std_deque_std_function_void______std_allocator_std_function_void______>,
    ) -> LvalueRef<std_deque_std_function_void______std_allocator_std_function_void______> {
        let this = this.as_pointer();
        let other = other.as_pointer();
        if (this != (other)) {
            ({
                std_deque_std_function_void______std_allocator_std_function_void______::clear(
                    LvalueRef::bind(this.clone()),
                )
            });
            if ({
                __cpp2rust_takes_memory_89(
                    LvalueRef::bind(field_ptr!(this, allocator_)),
                    LvalueRef::bind(field_ptr!(other, allocator_)),
                )
            }) {
                ({
                    __cpp2rust_move_allocator_92(
                        LvalueRef::bind(field_ptr!(this, allocator_)),
                        LvalueRef::bind(field_ptr!(other, allocator_)),
                    )
                });
                ({
                    std_deque_std_function_void______std_allocator_std_function_void______::__swap(
                        LvalueRef::bind(this.clone()),
                        LvalueRef::bind((other).clone()),
                    )
                });
            } else {
                ({
                    std_deque_std_function_void______std_allocator_std_function_void______::__take(
                        LvalueRef::bind(this.clone()),
                        LvalueRef::bind((other).clone()),
                    )
                });
            }
        }
        return LvalueRef::bind((this).clone());
    }
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(CppRecord)]
#[byte_size(40)]
pub struct std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____
{
    #[offset(0)]
    #[byte_size(8)]
    slots_: Ptr<Ptr<Vec<i8>>>,
    #[offset(8)]
    capacity_: usize,
    #[offset(16)]
    first_: usize,
    #[offset(24)]
    size_: usize,
    #[offset(32)]
    #[byte_size(1)]
    allocator_: CxxAllocator<Vec<i8>>,
}
impl std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ { pub  fn constructor_1(this: Ptr<Self>, ) { field!(this, slots_).write(Ptr::<Ptr< Vec<i8> >>::null() ); field!(this, capacity_).write(0_usize ); field!(this, first_).write(0_usize ); field!(this, size_).write(0_usize ); field!(this, allocator_).write(CxxAllocator::zero_init() ); let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
 } }); } pub  fn constructor_7(this: Ptr<Self>, other: LvalueRef<Const<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ >>, ) { let other = other.const_cast(); field!(this, slots_).write(Ptr::<Ptr< Vec<i8> >>::null() ); field!(this, capacity_).write(0_usize ); field!(this, first_).write(0_usize ); field!(this, size_).write(0_usize ); ( { __cpp2rust_copied_84 ( field_ptr!(this, allocator_) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
 } }); ( { std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::__append_70_class_std___cpp2rust_deque_iterator_class_std_basic_string_char___true_ ( LvalueRef::bind(this.clone()) , ( { std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::begin_20 ( LvalueRef::bind((other ).clone()) , ) } ) , ( { std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::end_23 ( LvalueRef::bind((other ).clone()) , ) } ) , ) } ) ;
} pub  fn constructor_9(this: Ptr<Self>, other: RvalueRef<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ >, ) { let other = other.as_pointer(); field!(this, slots_).write(other.with(|__s| __s . slots_ .clone()) ); field!(this, capacity_).write(other.with(|__s| __s . capacity_ ) ); field!(this, first_).write(other.with(|__s| __s . first_ ) ); field!(this, size_).write(other.with(|__s| __s . size_ ) ); field!(this, allocator_).write(Default::default() ); let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
 } }); field!(other, slots_) .write( Ptr::<Ptr< Vec<i8> >>::null() ) ;
field!(other, capacity_) .write( 0_usize ) ;
field!(other, first_) .write( 0_usize ) ;
field!(other, size_) .write( 0_usize ) ;
} pub fn begin_19 ( this: LvalueRef<Self> , ) -> std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ { let _noexcept = ::libcc2rs::NoExcept::new(); let this = this.as_pointer(); return ( { std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::__iterator ( LvalueRef::bind(this.clone()) , 0_usize , ) } ) ;
} pub fn begin_20 ( this: LvalueRef<Const<Self>> , ) -> std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ { let _noexcept = ::libcc2rs::NoExcept::new(); let this = this.const_cast(); return ( { std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::__const_iterator ( LvalueRef::bind(this.clone()) , 0_usize , ) } ) ;
} pub fn end_22 ( this: LvalueRef<Self> , ) -> std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ { let _noexcept = ::libcc2rs::NoExcept::new(); let this = this.as_pointer(); return ( { std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::__iterator ( LvalueRef::bind(this.clone()) , this .with(|__s| __s . size_ ) , ) } ) ;
} pub fn end_23 ( this: LvalueRef<Const<Self>> , ) -> std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ { let _noexcept = ::libcc2rs::NoExcept::new(); let this = this.const_cast(); return ( { std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::__const_iterator ( LvalueRef::bind(this.clone()) , this .with(|__s| __s . size_ ) , ) } ) ;
} pub fn empty ( this: LvalueRef<Const<Self>> , ) -> bool { let this = this.const_cast(); return ( this .with(|__s| __s . size_ ) == 0_usize ) ;
} pub fn operator_index_37 ( this: LvalueRef<Self> , mut i : usize , ) -> LvalueRef<Vec<i8> > { let this = this.as_pointer(); return LvalueRef ::bind ( ( elem!(this .with(|__s| __s . slots_ .clone()) , ( ( ( this .with(|__s| __s . first_ ) ) . wrapping_add ( i ) ) & ( ( this .with(|__s| __s . capacity_ ) ) . wrapping_sub ( 1_usize ) ) ) ) .read() ) ) ;
} pub fn front_41 ( this: LvalueRef<Self> , ) -> LvalueRef<Vec<i8> > { let this = this.as_pointer(); return LvalueRef ::bind ( (( { std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ :: operator_index_37 ( LvalueRef::bind((( this ) ).clone()) , 0_usize , ) } ) ).as_pointer() ) ;
} pub fn push_back_45 ( this: LvalueRef<Self> , value: LvalueRef<Const<Vec<i8> >>, ) { let this = this.as_pointer(); let value = value.const_cast(); ( { std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::__link_back ( LvalueRef::bind(this.clone()) , ( { std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::__new_63_const_class_std_basic_string_char__ref ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (value ).clone() ) , ) } ) , ) } ) ;
} pub fn push_back_46 ( this: LvalueRef<Self> , value: RvalueRef<Vec<i8> >, ) { let this = this.as_pointer(); let value = value.as_pointer(); ( { std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::__link_back ( LvalueRef::bind(this.clone()) , ( { std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::__new_63_class_std_basic_string_char_ ( LvalueRef::bind(this.clone()) , RvalueRef ::bind ( (value ).clone() ) , ) } ) , ) } ) ;
} pub fn pop_back ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); field!(this , size_) .with_mut(|__v| { __v. prefix_dec (); }) ;
( { std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::__delete ( LvalueRef::bind(this.clone()) , ( elem!(this .with(|__s| __s . slots_ .clone()) , ( ( ( this .with(|__s| __s . first_ ) ) . wrapping_add ( this .with(|__s| __s . size_ ) ) ) & ( ( this .with(|__s| __s . capacity_ ) ) . wrapping_sub ( 1_usize ) ) ) ) .read() ) , ) } ) ;
} pub fn pop_front ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); ( { std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::__delete ( LvalueRef::bind(this.clone()) , ( elem!(this .with(|__s| __s . slots_ .clone()) , ( this .with(|__s| __s . first_ ) & ( ( this .with(|__s| __s . capacity_ ) ) . wrapping_sub ( 1_usize ) ) ) ) .read() ) , ) } ) ;
field!(this , first_) .with_mut(|__v| { __v. prefix_inc (); }) ;
field!(this , size_) .with_mut(|__v| { __v. prefix_dec (); }) ;
} pub fn clear ( this: LvalueRef<Self> , ) { let _noexcept = ::libcc2rs::NoExcept::new(); let this = this.as_pointer(); 'loop_: while ( this .with(|__s| __s . size_ ) > 0_usize ) { ( { std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::pop_front ( LvalueRef::bind(this.clone()) , ) } ) ;
} } fn __delete ( this: LvalueRef<Self> , mut value : Ptr< Vec<i8> > , ) { let this = this.as_pointer(); ( { __cpp2rust_delete_80 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , (value ).clone() , ) } ) ;
} fn __swap ( this: LvalueRef<Self> , other: LvalueRef<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); swap((field_ptr!(this , slots_) ).bind_lvalue(), (field_ptr!(other , slots_) ).bind_lvalue()) ;
swap(((field_ptr!(this , capacity_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , capacity_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
swap(((field_ptr!(this , first_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , first_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
swap(((field_ptr!(this , size_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , size_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
} fn __take ( this: LvalueRef<Self> , other: LvalueRef<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); if ( { __cpp2rust_same_allocator_87 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) { ( { std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::__swap ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) } ) ;
} else { { let position : Value<std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ > = Rc::new(RefCell::new(( { std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::begin_19 ( LvalueRef::bind((other ).clone()) , ) } ) )) ;
;
;
'loop_: while { temporary!(__tmp_103: Value<std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));! ( ( { temporary!(__tmp_103 = Rc::new(RefCell::new(( { std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::end_22 ( LvalueRef::bind((other ).clone()) , ) } ) ))); operator_eq_143 ( LvalueRef ::bind ( position .as_pointer() ) , LvalueRef ::bind ( __tmp_103.as_pointer() ) , ) } ) ) } { 'for_body: { ( { std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::push_back_46 ( LvalueRef::bind(this.clone()) , RvalueRef ::bind ( (( { std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ :: operator_deref ( LvalueRef::bind(position .as_pointer() ) , ) } ) ).as_pointer() ) , ) } ) ;
} std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ :: operator_inc_7 ( LvalueRef::bind(position .as_pointer() ) , ) ;
} } ( { std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::clear ( LvalueRef::bind((other ).clone()) , ) } ) ;
} } fn __iterator ( this: LvalueRef<Const<Self>> , mut index : usize , ) -> std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ { let this = this.const_cast(); return { let __v: Value<std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_::constructor_2(__v.as_pointer(), this .with(|__s| __s . slots_ .clone()) , ( this .with(|__s| __s . capacity_ ) ) . wrapping_sub ( 1_usize ) , ( this .with(|__s| __s . first_ ) ) . wrapping_add ( index ) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} fn __const_iterator ( this: LvalueRef<Const<Self>> , mut index : usize , ) -> std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ { let this = this.const_cast(); return { let __v: Value<std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_::constructor_2(__v.as_pointer(), this .with(|__s| __s . slots_ .clone()) , ( this .with(|__s| __s . capacity_ ) ) . wrapping_sub ( 1_usize ) , ( this .with(|__s| __s . first_ ) ) . wrapping_add ( index ) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} fn __reserve_one ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); if ( this .with(|__s| __s . size_ ) < this .with(|__s| __s . capacity_ ) ) { ;
return ;
;
} let mut capacity : usize = if ( this .with(|__s| __s . capacity_ ) == 0_usize ) { 8_usize } else { ( this .with(|__s| __s . capacity_ ) ) . wrapping_mul ( 2_usize ) } ;
;
;
let mut slots : Ptr< Ptr< Vec<i8> > > = Ptr::alloc_array((0..capacity ).map(|_| Ptr::<Vec<i8>>::null()).collect::<Box<[Ptr< Vec<i8> > ]>>()) ;
;
;
{ let mut i : usize = 0_usize ;
;
;
'loop_: while ( i < this .with(|__s| __s . size_ ) ) { 'for_body: { elem!(slots , i ) .write( ( elem!(this .with(|__s| __s . slots_ .clone()) , ( ( ( this .with(|__s| __s . first_ ) ) . wrapping_add ( i ) ) & ( ( this .with(|__s| __s . capacity_ ) ) . wrapping_sub ( 1_usize ) ) ) ) .read() ) ) ;
} i . prefix_inc () ;
} } this .with(|__s| __s . slots_ .clone()) .delete() ;
field!(this , slots_) .write( (slots ).clone() ) ;
field!(this , capacity_) .write( capacity ) ;
field!(this , first_) .write( 0_usize ) ;
} fn __link_back ( this: LvalueRef<Self> , mut value : Ptr< Vec<i8> > , ) { let this = this.as_pointer(); ( { std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::__reserve_one ( LvalueRef::bind(this.clone()) , ) } ) ;
elem!(this .with(|__s| __s . slots_ .clone()) , ( ( ( this .with(|__s| __s . first_ ) ) . wrapping_add ( this .with(|__s| __s . size_ ) ) ) & ( ( this .with(|__s| __s . capacity_ ) ) . wrapping_sub ( 1_usize ) ) ) ) .write( (value ).clone() ) ;
field!(this , size_) .with_mut(|__v| { __v. prefix_inc (); }) ;
} pub fn assign_15_class_std___cpp2rust_deque_iterator_class_std_basic_string_char___true__0 ( this: LvalueRef<Self> , first : std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ , last : std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ , ) { let this = this.as_pointer(); let first : Value<std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ >  = Rc::new(RefCell::new(first)) ;
let last : Value<std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ >  = Rc::new(RefCell::new(last)) ;
let mut assigned : usize = 0_usize ;
;
;
'loop_: while ( ( assigned < this .with(|__s| __s . size_ ) ) ) && ( ! ( ( { operator_eq_142 ( LvalueRef ::bind ( first .as_pointer() ) , LvalueRef ::bind ( last .as_pointer() ) , ) } ) ) ) { match ((( { std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ :: operator_index_37 ( LvalueRef::bind((( this ) ).clone()) , assigned , ) } ) ).as_pointer() , (( { std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ :: operator_deref ( LvalueRef::bind(first .as_pointer() ) , ) } ) ).const_cast() ,) { (__tmp_104, __tmp_105,) => { {__tmp_104 .write( ({ ((*__tmp_105.upgrade().deref()) ).clone() }) ) ;
} } } ;
assigned . prefix_inc () ;
std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ :: operator_inc_7 ( LvalueRef::bind(first .as_pointer() ) , ) ;
} 'loop_: while ( this .with(|__s| __s . size_ ) > assigned ) { ( { std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::pop_back ( LvalueRef::bind(this.clone()) , ) } ) ;
} ( { std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::__append_70_class_std___cpp2rust_deque_iterator_class_std_basic_string_char___true_ ( LvalueRef::bind(this.clone()) , { ((*first.borrow()) ).clone()  } , { ((*last.borrow()) ).clone()  } , ) } ) ;
} fn __new_63_class_std_basic_string_char_ ( this: LvalueRef<Self> , args: RvalueRef<Vec<i8> >, ) -> Ptr< Vec<i8> > { let this = this.as_pointer(); let args = args.as_pointer(); return ( { __cpp2rust_new_element_75 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , RvalueRef ::bind ( (args ).clone() ) , ) } ) ;
} fn __new_63_const_class_std_basic_string_char__ref ( this: LvalueRef<Self> , args: LvalueRef<Const<Vec<i8> >>, ) -> Ptr< Vec<i8> > { let this = this.as_pointer(); let args = args.const_cast(); return ( { __cpp2rust_new_element_78 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( (args ).clone() ) , ) } ) ;
} fn __append_70_class_std___cpp2rust_deque_iterator_class_std_basic_string_char___true_ ( this: LvalueRef<Self> , first : std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ , last : std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ , ) { let this = this.as_pointer(); let first : Value<std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ >  = Rc::new(RefCell::new(first)) ;
let last : Value<std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ >  = Rc::new(RefCell::new(last)) ;
'loop_: while ! ( ( { operator_eq_142 ( LvalueRef ::bind ( first .as_pointer() ) , LvalueRef ::bind ( last .as_pointer() ) , ) } ) ) { ( { std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::push_back_45 ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (( { std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ :: operator_deref ( LvalueRef::bind(first .as_pointer() ) , ) } ) ).const_cast() ) , ) } ) ;
std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ :: operator_inc_7 ( LvalueRef::bind(first .as_pointer() ) , ) ;
} } }
impl Destructible for std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ { fn destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); ( { std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::clear ( LvalueRef::bind(this.clone()) , ) } ) ;
this .with(|__s| __s . slots_ .clone()) .delete() ;
Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
} }
impl CopyAssignable for std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ { fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ >>, ) -> LvalueRef<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ > { let this = this.as_pointer(); let other = other.const_cast(); if ( this != ( other ) ) { if ( { __cpp2rust_replaces_allocator_95 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) { ( { std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::clear ( LvalueRef::bind(this.clone()) , ) } ) ;
} ( { __cpp2rust_copy_allocator_98 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) ;
( { std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::assign_15_class_std___cpp2rust_deque_iterator_class_std_basic_string_char___true__0 ( LvalueRef::bind(this.clone()) , ( { std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::begin_20 ( LvalueRef::bind((other ).clone()) , ) } ) , ( { std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::end_23 ( LvalueRef::bind((other ).clone()) , ) } ) , ) } ) ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl MoveAssignable for std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ { fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ >, ) -> LvalueRef<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ > { let this = this.as_pointer(); let other = other.as_pointer(); if ( this != ( other ) ) { ( { std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::clear ( LvalueRef::bind(this.clone()) , ) } ) ;
if ( { __cpp2rust_takes_memory_90 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) { ( { __cpp2rust_move_allocator_93 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) ;
( { std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::__swap ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) } ) ;
} else { ( { std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::__take ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) } ) ;
} } return LvalueRef ::bind ( (this ).clone() ) ;
} }
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(40)]
pub struct std_queue_std_function_void______std_deque_std_function_void______std_allocator_std_function_void_______
{
    #[offset(0)]
    #[byte_size(40)]
    c: std_deque_std_function_void______std_allocator_std_function_void______,
}
impl std_queue_std_function_void______std_deque_std_function_void______std_allocator_std_function_void_______ { pub  fn constructor_1(this: Ptr<Self>, ) { std_deque_std_function_void______std_allocator_std_function_void______::constructor_1(field_ptr!(this, c)) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, c)));
 } }); } pub fn empty ( this: LvalueRef<Const<Self>> , ) -> bool { let this = this.const_cast(); return ( { std_deque_std_function_void______std_allocator_std_function_void______::empty ( LvalueRef::bind(field_ptr!(this , c) ) , ) } ) ;
} pub fn front_11 ( this: LvalueRef<Self> , ) -> LvalueRef<std_function_void____ > { let this = this.as_pointer(); return LvalueRef ::bind ( (( { std_deque_std_function_void______std_allocator_std_function_void______::front_41 ( LvalueRef::bind(field_ptr!(this , c) ) , ) } ) ).as_pointer() ) ;
} pub fn pop ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); ( { std_deque_std_function_void______std_allocator_std_function_void______::pop_front ( LvalueRef::bind(field_ptr!(this , c) ) , ) } ) ;
} pub  fn constructor_10(this: Ptr<Self>, _a0: LvalueRef<Const<std_queue_std_function_void______std_deque_std_function_void______std_allocator_std_function_void_______ >>, ) { let _a0 = _a0.const_cast(); std_deque_std_function_void______std_allocator_std_function_void______::constructor_7(field_ptr!(this, c), LvalueRef::bind(field_ptr!(_a0 , c) )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, c)));
 } }); } pub  fn constructor_11(this: Ptr<Self>, _a0: RvalueRef<std_queue_std_function_void______std_deque_std_function_void______std_allocator_std_function_void_______ >, ) { let _a0 = _a0.as_pointer(); std_deque_std_function_void______std_allocator_std_function_void______::constructor_9(field_ptr!(this, c), RvalueRef::bind(field_ptr!(_a0 , c) )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, c)));
 } }); } pub fn emplace_17_class__lambda_at_program_thread_pool_cpp_58_18_ ( this: LvalueRef<Self> , args: RvalueRef<FnPtr<fn()> >, ) -> LvalueRef<std_function_void____ > { let this = this.as_pointer(); let args = args.as_pointer(); return LvalueRef ::bind ( (( { std_deque_std_function_void______std_allocator_std_function_void______::emplace_back_47_class__lambda_at_program_thread_pool_cpp_58_18_ ( LvalueRef::bind(field_ptr!(this , c) ) , RvalueRef ::bind ( (args ).clone() ) , ) } ) ).as_pointer() ) ;
} pub fn emplace_17_class__lambda_at_program_thread_pool_cpp_58_18__2 ( this: LvalueRef<Self> , args: RvalueRef<FnPtr<fn()> >, ) -> LvalueRef<std_function_void____ > { let this = this.as_pointer(); let args = args.as_pointer(); return LvalueRef ::bind ( (( { std_deque_std_function_void______std_allocator_std_function_void______::emplace_back_47_class__lambda_at_program_thread_pool_cpp_58_18__2 ( LvalueRef::bind(field_ptr!(this , c) ) , RvalueRef ::bind ( (args ).clone() ) , ) } ) ).as_pointer() ) ;
} pub fn emplace_17_class__lambda_at_program_thread_pool_cpp_58_18__3 ( this: LvalueRef<Self> , args: RvalueRef<FnPtr<fn()> >, ) -> LvalueRef<std_function_void____ > { let this = this.as_pointer(); let args = args.as_pointer(); return LvalueRef ::bind ( (( { std_deque_std_function_void______std_allocator_std_function_void______::emplace_back_47_class__lambda_at_program_thread_pool_cpp_58_18__3 ( LvalueRef::bind(field_ptr!(this , c) ) , RvalueRef ::bind ( (args ).clone() ) , ) } ) ).as_pointer() ) ;
} }
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(40)]
pub struct std_queue_std_basic_string_char__std_char_traits_char___std_allocator_char____std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____ { #[offset(0)] #[byte_size(40)] c : std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ , }
impl std_queue_std_basic_string_char__std_char_traits_char___std_allocator_char____std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____ { pub  fn constructor_1(this: Ptr<Self>, ) { std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::constructor_1(field_ptr!(this, c)) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, c)));
 } }); } pub fn empty ( this: LvalueRef<Const<Self>> , ) -> bool { let this = this.const_cast(); return ( { std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::empty ( LvalueRef::bind(field_ptr!(this , c) ) , ) } ) ;
} pub fn front_11 ( this: LvalueRef<Self> , ) -> LvalueRef<Vec<i8> > { let this = this.as_pointer(); return LvalueRef ::bind ( (( { std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::front_41 ( LvalueRef::bind(field_ptr!(this , c) ) , ) } ) ).as_pointer() ) ;
} pub fn push_16 ( this: LvalueRef<Self> , value: RvalueRef<Vec<i8> >, ) { let this = this.as_pointer(); let value = value.as_pointer(); ( { std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::push_back_46 ( LvalueRef::bind(field_ptr!(this , c) ) , RvalueRef ::bind ( (value ).clone() ) , ) } ) ;
} pub fn pop ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); ( { std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::pop_front ( LvalueRef::bind(field_ptr!(this , c) ) , ) } ) ;
} pub  fn constructor_10(this: Ptr<Self>, _a0: LvalueRef<Const<std_queue_std_basic_string_char__std_char_traits_char___std_allocator_char____std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____ >>, ) { let _a0 = _a0.const_cast(); std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::constructor_7(field_ptr!(this, c), LvalueRef::bind(field_ptr!(_a0 , c) )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, c)));
 } }); } pub  fn constructor_11(this: Ptr<Self>, _a0: RvalueRef<std_queue_std_basic_string_char__std_char_traits_char___std_allocator_char____std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____ >, ) { let _a0 = _a0.as_pointer(); std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::constructor_9(field_ptr!(this, c), RvalueRef::bind(field_ptr!(_a0 , c) )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, c)));
 } }); } }
#[derive(TypeTraits, CppRecord)]
#[byte_size(56)]
pub struct std_shared_mutex {
    #[offset(0)]
    #[byte_size(56)]
    lock_: PthreadRwLock,
}
impl std_shared_mutex {
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, lock_).write(Default::default());
    }
    pub fn lock(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        ({
            __cpp2rust_check_thread_104(libcc2rs::c_pthread_rwlock_wrlock(
                (field_ptr!(this, lock_)),
            ))
        });
    }
    pub fn try_lock(this: LvalueRef<Self>) -> bool {
        let this = this.as_pointer();
        return (libcc2rs::c_pthread_rwlock_trywrlock((field_ptr!(this, lock_))) == 0);
    }
    pub fn unlock(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        libcc2rs::c_pthread_rwlock_unlock((field_ptr!(this, lock_)));
    }
    pub fn lock_shared(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        ({
            __cpp2rust_check_thread_104(libcc2rs::c_pthread_rwlock_rdlock(
                (field_ptr!(this, lock_)),
            ))
        });
    }
    pub fn try_lock_shared(this: LvalueRef<Self>) -> bool {
        let this = this.as_pointer();
        return (libcc2rs::c_pthread_rwlock_tryrdlock((field_ptr!(this, lock_))) == 0);
    }
    pub fn unlock_shared(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        libcc2rs::c_pthread_rwlock_unlock((field_ptr!(this, lock_)));
    }
    pub fn native_handle(this: LvalueRef<Self>) -> Ptr<PthreadRwLock> {
        let this = this.as_pointer();
        return (field_ptr!(this, lock_));
    }
}
impl Destructible for std_shared_mutex {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        0;
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
#[byte_size(16)]
pub struct std_shared_lock_std_shared_mutex_ {
    #[offset(0)]
    #[byte_size(8)]
    mutex_: Ptr<std_shared_mutex>,
    #[offset(8)]
    owns_: bool,
}
impl std_shared_lock_std_shared_mutex_ {
    pub fn constructor_2(this: Ptr<Self>, mutex: LvalueRef<std_shared_mutex>) {
        let mutex = mutex.as_pointer();
        field!(this, mutex_).write((mutex).clone());
        field!(this, owns_).write(false);
        ({ std_shared_lock_std_shared_mutex_::lock(LvalueRef::bind(this.clone())) });
    }
    pub fn lock(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        ({ std_shared_lock_std_shared_mutex_::check(LvalueRef::bind(this.clone())) });
        ({ std_shared_mutex::lock_shared(LvalueRef::bind(this.with(|__s| __s.mutex_.clone()))) });
        field!(this, owns_).write(true);
    }
    fn check(this: LvalueRef<Const<Self>>) {
        let this = this.const_cast();
        if (this.with(|__s| __s.mutex_.clone())).is_null() {
            ({ __cpp2rust_check_thread_104(libc::EPERM) });
        }
        if this.with(|__s| __s.owns_) {
            ({ __cpp2rust_check_thread_104(libc::EDEADLK) });
        }
    }
}
impl Destructible for std_shared_lock_std_shared_mutex_ {
    fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_pointer();
        if this.with(|__s| __s.owns_) {
            ({
                std_shared_mutex::unlock_shared(LvalueRef::bind(
                    this.with(|__s| __s.mutex_.clone()),
                ))
            });
        }
    }
}
#[derive(TypeTraits, CppRecord)]
#[byte_size(160)]
pub struct Pool { #[offset(0)] #[byte_size(24)] ws_ : CxxVector<std_thread> , #[offset(24)] #[byte_size(40)] q_ : std_queue_std_function_void______std_deque_std_function_void______std_allocator_std_function_void_______ , #[offset(64)] #[byte_size(40)] m_ : std_mutex , #[offset(104)] #[byte_size(48)] cv_ : std_condition_variable , #[offset(152)] stop_ : bool , }
impl Pool {
    pub fn constructor_1(this: Ptr<Self>, mut n: u32) {
        CxxVector::construct((field_ptr!(this, ws_)), ());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, ws_)));
            }
        });
        std_queue_std_function_void______std_deque_std_function_void______std_allocator_std_function_void_______::constructor_1(field_ptr!(this, q_)) ;
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, q_)));
            }
        });
        std_mutex::constructor_1(field_ptr!(this, m_));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, m_)));
            }
        });
        std_condition_variable::constructor_1(field_ptr!(this, cv_));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, cv_)));
            }
        });
        field!(this, stop_).write(false);
        {
            let mut i: u32 = 0_u32;
            'loop_: while (i < n) {
                'for_body: {
                    CxxVector::emplace_back((field_ptr!(this , ws_) ).bind_lvalue(), (<RvalueRef<FnPtr<fn()> >>::bind((Rc::new(RefCell::new(lambda! ( { let this_ : Value<Ptr< Pool > > = Rc::new(RefCell::new((this ).clone())) ;
} , | | { 'loop_: while true { let f : Value<std_function_void____ > = Rc::new(RefCell::new(<std_function_void____ >::default() )) ;
;
let _dtor_f = DestroyGuard::new(&f) ;
;
{ object!(l, std_unique_lock_std_mutex_::constructor_2(LvalueRef::bind({ field_ptr!((*this_.borrow()) , m_)  }))); ;
;
( { std_condition_variable::wait_8_class__lambda_at_program_thread_pool_cpp_38_25_ ( LvalueRef::bind({ field_ptr!((*this_.borrow()) , cv_)  }) , LvalueRef ::bind ( l .as_pointer() ) , { lambda! ( { let this_ : Value<Ptr< Pool > > = Rc::new(RefCell::new(((*this_.borrow()) ).clone())) ;
} , | | -> bool { return ( (*this_.borrow()) .with(|__s| __s . stop_ ) ) || ( ! ( ( { std_queue_std_function_void______std_deque_std_function_void______std_allocator_std_function_void_______::empty ( LvalueRef::bind({ field_ptr!((*this_.borrow()) , q_)  }) , ) } ) ) ) ;
} )  } , ) } ) ;
if ( (*this_.borrow()) .with(|__s| __s . stop_ ) ) && ( ( { std_queue_std_function_void______std_deque_std_function_void______std_allocator_std_function_void_______::empty ( LvalueRef::bind({ field_ptr!((*this_.borrow()) , q_)  }) , ) } ) ) { ;
return ;
;
} assign!(f  = RvalueRef(*(( { std_queue_std_function_void______std_deque_std_function_void______std_allocator_std_function_void_______::front_11 ( LvalueRef::bind({ field_ptr!((*this_.borrow()) , q_)  }) , ) } ) ).as_pointer() )) ;
( { std_queue_std_function_void______std_deque_std_function_void______std_allocator_std_function_void_______::pop ( LvalueRef::bind({ field_ptr!((*this_.borrow()) , q_)  }) , ) } ) ;
} std_function_void____ :: operator_call ( LvalueRef::bind(f .as_pointer() ) , ) ;
;
} } ) ))).as_pointer() ),)) ;
                }
                i.prefix_inc();
            }
        }
    }
    pub fn submit_2_class__lambda_at_program_thread_pool_cpp_129_29__int_ref_int(
        this: LvalueRef<Self>,
        __return: Ptr<std_future_int_>,
        f: RvalueRef<FnPtr<fn(i32, i32) -> i32>>,
        a_1: LvalueRef<i32>,
        a_2: RvalueRef<i32>,
    ) {
        let this = this.as_pointer();
        let f = f.as_pointer();
        let a_1 = a_1.as_pointer();
        let a_2 = a_2.as_pointer();
        object!(t, (std_shared_ptr_std_packaged_task_int_____), |t| {
            temporary!(__tmp_106: Value<std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_129_29___int__int_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(
                    __tmp_106 = Rc::new(RefCell::new(
                        ({
                            bind_124(
                                RvalueRef::bind((f).clone()),
                                LvalueRef::bind((a_1).clone()),
                                RvalueRef::bind((a_2).clone()),
                            )
                        })
                    ))
                );
                make_shared_108(t.clone(), RvalueRef::bind(__tmp_106.as_pointer()))
            })
        });
        object!(r, (std_future_int_), |r| ({
            std_packaged_task_int____::get_future(
                LvalueRef::bind(
                    ({
                        std_shared_ptr_std_packaged_task_int_____::operator_arrow(LvalueRef::bind(
                            t.as_pointer(),
                        ))
                    }),
                ),
                r.clone(),
            )
        }));
        {
            object!(
                l,
                std_lock_guard_std_mutex_::constructor_1(LvalueRef::bind(field_ptr!(this, m_)))
            );
            if this.with(|__s| __s.stop_) {
                ::libcc2rs::throw(
                    {
                        let __p =
                            Ptr::alloc(<std_runtime_error as ZeroInitialization>::zero_init());
                        std_runtime_error::constructor_2(
                            __p.clone(),
                            Ptr::<i8>::from_string_literal(b"stopped"),
                        );
                        __p
                    },
                    "std::runtime_error",
                    [
                        ("St13runtime_error", |__p| Box::new(__p)),
                        ("St9exception", |__p| {
                            Box::new((__p).map_non_null(|__p| field_ptr!(__p, __base)))
                        }),
                    ],
                );
            }
            {
                temporary!(__tmp_107: Value<FnPtr<fn()> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                ({
                    temporary!(
                        __tmp_107 = Rc::new(RefCell::new(lambda!(
                            {
                                #[copy_constructor(
                                    std_shared_ptr_std_packaged_task_int_____::constructor_10
                                )]
                                #[move_constructor(
                                    std_shared_ptr_std_packaged_task_int_____::constructor_12
                                )]
                                let t: Value<
                                    std_shared_ptr_std_packaged_task_int_____,
                                > = Rc::new(RefCell::new({
                                    let __v: Value<std_shared_ptr_std_packaged_task_int_____> =
                                        Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                                    std_shared_ptr_std_packaged_task_int_____::constructor_10(
                                        __v.as_pointer(),
                                        LvalueRef::bind(t.as_pointer()),
                                    );
                                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                                }));
                            },
                            || {
                                std_packaged_task_int____::operator_call(LvalueRef::bind(
                                    (({
                                        std_shared_ptr_std_packaged_task_int_____::operator_deref(
                                            LvalueRef::bind(t.as_pointer()),
                                        )
                                    })
                                    .as_pointer()),
                                ));
                            }
                        )))
                    );
                    std_queue_std_function_void______std_deque_std_function_void______std_allocator_std_function_void_______::emplace_17_class__lambda_at_program_thread_pool_cpp_58_18_ ( LvalueRef::bind(field_ptr!(this , q_) ) , RvalueRef ::bind ( __tmp_107.as_pointer() ) , )
                })
            };
        }
        ({ std_condition_variable::notify_one(LvalueRef::bind(field_ptr!(this, cv_))) });
        std_future_int_::constructor_3(__return.clone(), RvalueRef::bind(r.as_pointer()));
        return;
    }
    pub fn submit_2_class__lambda_at_program_thread_pool_cpp_135_18_(
        this: LvalueRef<Self>,
        __return: Ptr<
            std_future_std_basic_string_char__std_char_traits_char___std_allocator_char___,
        >,
        f: RvalueRef<FnPtr<fn(Ptr<Vec<i8>>)>>,
    ) {
        let this = this.as_pointer();
        let f = f.as_pointer();
        object!(t, (std_shared_ptr_std_packaged_task_std_basic_string_char__std_char_traits_char___std_allocator_char_______ ), |t| { temporary!(__tmp_108: Value<std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_135_18__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( { temporary!(__tmp_108 = Rc::new(RefCell::new(( { bind_125 ( RvalueRef ::bind ( (f ).clone() ) , ) } ) ))); make_shared_110 ( t.clone() , RvalueRef ::bind ( __tmp_108.as_pointer() ) , ) } )  });
        object!(
            r,
            (std_future_std_basic_string_char__std_char_traits_char___std_allocator_char___),
            |r| ({
                std_packaged_task_std_basic_string_char__std_char_traits_char___std_allocator_char______::get_future ( LvalueRef::bind(( { std_shared_ptr_std_packaged_task_std_basic_string_char__std_char_traits_char___std_allocator_char_______ :: operator_arrow ( LvalueRef::bind(t .as_pointer() ) , ) } ) ) , r.clone() , )
            })
        );
        {
            object!(
                l,
                std_lock_guard_std_mutex_::constructor_1(LvalueRef::bind(field_ptr!(this, m_)))
            );
            if this.with(|__s| __s.stop_) {
                ::libcc2rs::throw(
                    {
                        let __p =
                            Ptr::alloc(<std_runtime_error as ZeroInitialization>::zero_init());
                        std_runtime_error::constructor_2(
                            __p.clone(),
                            Ptr::<i8>::from_string_literal(b"stopped"),
                        );
                        __p
                    },
                    "std::runtime_error",
                    [
                        ("St13runtime_error", |__p| Box::new(__p)),
                        ("St9exception", |__p| {
                            Box::new((__p).map_non_null(|__p| field_ptr!(__p, __base)))
                        }),
                    ],
                );
            }
            {
                temporary!(__tmp_109: Value<FnPtr<fn()> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                ({
                    temporary!(
                        __tmp_109 = Rc::new(RefCell::new(lambda!(
                            {
                                #[copy_constructor(std_shared_ptr_std_packaged_task_std_basic_string_char__std_char_traits_char___std_allocator_char_______::constructor_10)] #[move_constructor(std_shared_ptr_std_packaged_task_std_basic_string_char__std_char_traits_char___std_allocator_char_______::constructor_12)] let t : Value<std_shared_ptr_std_packaged_task_std_basic_string_char__std_char_traits_char___std_allocator_char_______ > = Rc::new(RefCell::new({ let __v: Value<std_shared_ptr_std_packaged_task_std_basic_string_char__std_char_traits_char___std_allocator_char_______ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std_shared_ptr_std_packaged_task_std_basic_string_char__std_char_traits_char___std_allocator_char_______::constructor_10(__v.as_pointer(), LvalueRef::bind(t .as_pointer() )) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } )) ;
                            },
                            || {
                                std_packaged_task_std_basic_string_char__std_char_traits_char___std_allocator_char______ :: operator_call ( LvalueRef::bind(( (( { std_shared_ptr_std_packaged_task_std_basic_string_char__std_char_traits_char___std_allocator_char_______ :: operator_deref ( LvalueRef::bind(t .as_pointer() ) , ) } ) ).as_pointer() ) ) , ) ;
                            }
                        )))
                    );
                    std_queue_std_function_void______std_deque_std_function_void______std_allocator_std_function_void_______::emplace_17_class__lambda_at_program_thread_pool_cpp_58_18__2 ( LvalueRef::bind(field_ptr!(this , q_) ) , RvalueRef ::bind ( __tmp_109.as_pointer() ) , )
                })
            };
        }
        ({ std_condition_variable::notify_one(LvalueRef::bind(field_ptr!(this, cv_))) });
        std_future_std_basic_string_char__std_char_traits_char___std_allocator_char___::constructor_3(__return.clone(), RvalueRef::bind(r .as_pointer() )) ;
        return;
    }
    pub fn submit_2_class__lambda_at_program_thread_pool_cpp_142_18__const_char__ref_arr4arr_class_std_basic_string_char_(
        this: LvalueRef<Self>,
        __return: Ptr<
            std_future_std_basic_string_char__std_char_traits_char___std_allocator_char___,
        >,
        f: RvalueRef<FnPtr<fn(Ptr<Vec<i8>>, ParameterObject<Vec<i8>>, LvalueRef<Const<Vec<i8>>>)>>,
        a_1: Ptr<i8>,
        a_2: RvalueRef<Vec<i8>>,
    ) {
        let this = this.as_pointer();
        let f = f.as_pointer();
        let a_2 = a_2.as_pointer();
        object!(t, (std_shared_ptr_std_packaged_task_std_basic_string_char__std_char_traits_char___std_allocator_char_______ ), |t| { temporary!(__tmp_110: Value<std___cpp2rust_bind__lambda_at_program_thread_pool_cpp_142_18___const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( { temporary!(__tmp_110, ( { bind_126 ( __tmp_110.as_pointer() , RvalueRef ::bind ( (f ).clone() ) , (a_1 ).clone() , RvalueRef ::bind ( (a_2 ).clone() ) , ) } ) ); make_shared_112 ( t.clone() , RvalueRef ::bind ( __tmp_110.as_pointer() ) , ) } )  });
        object!(
            r,
            (std_future_std_basic_string_char__std_char_traits_char___std_allocator_char___),
            |r| ({
                std_packaged_task_std_basic_string_char__std_char_traits_char___std_allocator_char______::get_future ( LvalueRef::bind(( { std_shared_ptr_std_packaged_task_std_basic_string_char__std_char_traits_char___std_allocator_char_______ :: operator_arrow ( LvalueRef::bind(t .as_pointer() ) , ) } ) ) , r.clone() , )
            })
        );
        {
            object!(
                l,
                std_lock_guard_std_mutex_::constructor_1(LvalueRef::bind(field_ptr!(this, m_)))
            );
            if this.with(|__s| __s.stop_) {
                ::libcc2rs::throw(
                    {
                        let __p =
                            Ptr::alloc(<std_runtime_error as ZeroInitialization>::zero_init());
                        std_runtime_error::constructor_2(
                            __p.clone(),
                            Ptr::<i8>::from_string_literal(b"stopped"),
                        );
                        __p
                    },
                    "std::runtime_error",
                    [
                        ("St13runtime_error", |__p| Box::new(__p)),
                        ("St9exception", |__p| {
                            Box::new((__p).map_non_null(|__p| field_ptr!(__p, __base)))
                        }),
                    ],
                );
            }
            {
                temporary!(__tmp_111: Value<FnPtr<fn()> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                ({
                    temporary!(
                        __tmp_111 = Rc::new(RefCell::new(lambda!(
                            {
                                #[copy_constructor(std_shared_ptr_std_packaged_task_std_basic_string_char__std_char_traits_char___std_allocator_char_______::constructor_10)] #[move_constructor(std_shared_ptr_std_packaged_task_std_basic_string_char__std_char_traits_char___std_allocator_char_______::constructor_12)] let t : Value<std_shared_ptr_std_packaged_task_std_basic_string_char__std_char_traits_char___std_allocator_char_______ > = Rc::new(RefCell::new({ let __v: Value<std_shared_ptr_std_packaged_task_std_basic_string_char__std_char_traits_char___std_allocator_char_______ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std_shared_ptr_std_packaged_task_std_basic_string_char__std_char_traits_char___std_allocator_char_______::constructor_10(__v.as_pointer(), LvalueRef::bind(t .as_pointer() )) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } )) ;
                            },
                            || {
                                std_packaged_task_std_basic_string_char__std_char_traits_char___std_allocator_char______ :: operator_call ( LvalueRef::bind(( (( { std_shared_ptr_std_packaged_task_std_basic_string_char__std_char_traits_char___std_allocator_char_______ :: operator_deref ( LvalueRef::bind(t .as_pointer() ) , ) } ) ).as_pointer() ) ) , ) ;
                            }
                        )))
                    );
                    std_queue_std_function_void______std_deque_std_function_void______std_allocator_std_function_void_______::emplace_17_class__lambda_at_program_thread_pool_cpp_58_18__3 ( LvalueRef::bind(field_ptr!(this , q_) ) , RvalueRef ::bind ( __tmp_111.as_pointer() ) , )
                })
            };
        }
        ({ std_condition_variable::notify_one(LvalueRef::bind(field_ptr!(this, cv_))) });
        std_future_std_basic_string_char__std_char_traits_char___std_allocator_char___::constructor_3(__return.clone(), RvalueRef::bind(r .as_pointer() )) ;
        return;
    }
}
impl Destructible for Pool {
    fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_pointer();
        '__body: {
            {
                object!(
                    l,
                    std_lock_guard_std_mutex_::constructor_1(LvalueRef::bind(field_ptr!(this, m_)))
                );
                field!(this, stop_).write(true);
            }
            ({ std_condition_variable::notify_all(LvalueRef::bind(field_ptr!(this, cv_))) });
            {
                let __begin1: Value<RandomAccessIterator<std_thread>> =
                    Rc::new(RefCell::new(((*this.upgrade().deref()).ws_).begin()));
                let __end1: Value<RandomAccessIterator<std_thread>> =
                    Rc::new(RefCell::new(((*this.upgrade().deref()).ws_).end()));
                'loop_: for _ in Iterator::new(
                    (__begin1.as_pointer()).bind_lvalue(),
                    (__end1.as_pointer()).bind_lvalue_const(),
                ) {
                    let w: Ptr<std_thread> =
                        (Indirection::indirection((__begin1.as_pointer()).bind_lvalue_const()))
                            .as_pointer();
                    ({ std_thread::join(LvalueRef::bind((w).clone())) });
                }
            }
        }
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, cv_)));
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, m_)));
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, q_)));
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, ws_)));
    }
}
#[derive(TypeTraits, CppRecord, Destructible)]
#[byte_size(136)]
pub struct Channel_std_basic_string_char__std_char_traits_char___std_allocator_char___ { #[offset(0)] #[byte_size(40)] q_ : std_queue_std_basic_string_char__std_char_traits_char___std_allocator_char____std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____ , #[offset(40)] #[byte_size(40)] m_ : std_mutex , #[offset(80)] #[byte_size(48)] cv_ : std_condition_variable , #[offset(128)] closed_ : bool , }
impl Channel_std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    pub fn send(this: LvalueRef<Self>, v: ParameterObject<Vec<i8>>) {
        let v = v.as_pointer();
        let this = this.as_pointer();
        object!(
            l,
            std_scoped_lock_std_mutex_::constructor_1(LvalueRef::bind(field_ptr!(this, m_)))
        );
        ({
            std_queue_std_basic_string_char__std_char_traits_char___std_allocator_char____std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____::push_16 ( LvalueRef::bind(field_ptr!(this , q_) ) , RvalueRef ::bind ( (v ).clone() ) , )
        });
        ({ std_condition_variable::notify_one(LvalueRef::bind(field_ptr!(this, cv_))) });
    }
    pub fn close(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        object!(
            l,
            std_scoped_lock_std_mutex_::constructor_1(LvalueRef::bind(field_ptr!(this, m_)))
        );
        field!(this, closed_).write(true);
        ({ std_condition_variable::notify_all(LvalueRef::bind(field_ptr!(this, cv_))) });
    }
    pub fn recv(
        this: LvalueRef<Self>,
        __return: Ptr<
            std_optional_std_basic_string_char__std_char_traits_char___std_allocator_char___,
        >,
    ) {
        let this = this.as_pointer();
        object!(
            l,
            std_unique_lock_std_mutex_::constructor_2(LvalueRef::bind(field_ptr!(this, m_)))
        );
        ({
            std_condition_variable::wait_8_class__lambda_at_program_thread_pool_cpp_92_17_(
                LvalueRef::bind(field_ptr!(this, cv_)),
                LvalueRef::bind(l.as_pointer()),
                {
                    lambda!(
                        {
                            let this_ : Value<Ptr< Channel_std_basic_string_char__std_char_traits_char___std_allocator_char___ > > = Rc::new(RefCell::new((this ).clone())) ;
                        },
                        || -> bool {
                            return ((*this_.borrow()).with(|__s| __s.closed_))
                                || (!({
                                    std_queue_std_basic_string_char__std_char_traits_char___std_allocator_char____std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____::empty ( LvalueRef::bind({ field_ptr!((*this_.borrow()) , q_)  }) , )
                                }));
                        }
                    )
                },
            )
        });
        if ({
            std_queue_std_basic_string_char__std_char_traits_char___std_allocator_char____std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____::empty ( LvalueRef::bind(field_ptr!(this , q_) ) , )
        }) {
            std_optional_std_basic_string_char__std_char_traits_char___std_allocator_char___::constructor_2(__return.clone(), nullopt_139 .with(|rc| *rc.borrow()) ) ;
            return;
        }
        let v : Value<Vec<i8> > = Rc::new(RefCell::new((( { std_queue_std_basic_string_char__std_char_traits_char___std_allocator_char____std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____::front_11 ( LvalueRef::bind(field_ptr!(this , q_) ) , ) } ) ).as_pointer().with_mut(|__v: &mut Vec<i8>| __v.take_chars()) )) ;
        let _dtor_v = DestroyGuard::new(&v);
        ({
            std_queue_std_basic_string_char__std_char_traits_char___std_allocator_char____std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____::pop ( LvalueRef::bind(field_ptr!(this , q_) ) , )
        });
        std_optional_std_basic_string_char__std_char_traits_char___std_allocator_char___::constructor_6_1(__return.clone(), RvalueRef::bind(v .as_pointer() )) ;
        return;
    }
    pub fn constructor_1(this: Ptr<Self>) {
        std_queue_std_basic_string_char__std_char_traits_char___std_allocator_char____std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____::constructor_1(field_ptr!(this, q_)) ;
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, q_)));
            }
        });
        std_mutex::constructor_1(field_ptr!(this, m_));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, m_)));
            }
        });
        std_condition_variable::constructor_1(field_ptr!(this, cv_));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, cv_)));
            }
        });
        field!(this, closed_).write(false);
    }
}
#[derive(TypeTraits, CppRecord, Destructible)]
#[byte_size(120)]
pub struct Cache { #[offset(0)] #[byte_size(56)] m_ : std_shared_mutex , #[offset(56)] #[byte_size(56)] c_ : std_unordered_map_int__long__std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__long___ , #[offset(112)] #[byte_size(4)] miss_ : std_atomic_int_ , }
impl Cache {
    pub fn get(this: LvalueRef<Self>, n: i32) -> i64 {
        let this = this.as_pointer();
        let n: Value<i32> = Rc::new(RefCell::new(n));
        {
            object!(
                l,
                std_shared_lock_std_shared_mutex_::constructor_2(LvalueRef::bind(field_ptr!(
                    this, m_
                )))
            );
            {
                let it: Value<std___cpp2rust_hash_iterator_std_pair_const_int__long___false_> =
                    Rc::new(RefCell::new(
                        ({
                            std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__long____true_::find_52 ( LvalueRef::bind(field_ptr!(field_ptr!(this , c_) , __base) ) , LvalueRef ::bind ( n .as_pointer() ) , )
                        }),
                    ));
                if {
                    temporary!(__tmp_112: Value<std___cpp2rust_hash_iterator_std_pair_const_int__long___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    !({
                        temporary!(
                            __tmp_112 = Rc::new(RefCell::new(
                                ({
                                    std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__long____true_::end_24 ( LvalueRef::bind(field_ptr!(field_ptr!(this , c_) , __base) ) , )
                                })
                            ))
                        );
                        operator_eq_123(
                            LvalueRef::bind(it.as_pointer()),
                            LvalueRef::bind(__tmp_112.as_pointer()),
                        )
                    })
                } {
                    return (*(( * ( { std___cpp2rust_hash_iterator_std_pair_const_int__long___false_ :: operator_arrow ( LvalueRef::bind(it .as_pointer() ) , ) } ) .upgrade().deref() ) ).1.borrow()) ;
                }
            }
        }
        std___cpp2rust_atomic_integer_int__std___cpp2rust_atomic_object_int__::operator_inc_10(
            LvalueRef::bind(field_ptr!(field_ptr!(this, miss_), __base)),
        );
        let v: Value<i64> = Rc::new(RefCell::new(1_i64));
        {
            let mut i: i32 = 2;
            'loop_: while (i <= (*n.borrow())) {
                'for_body: {
                    (*v.borrow_mut()) *= (i as i64);
                }
                i.prefix_inc();
            }
        }
        object!(
            l,
            std_unique_lock_std_shared_mutex_::constructor_2(LvalueRef::bind(field_ptr!(this, m_)))
        );
        return {
            temporary!(__tmp_114: Value<(Value<std___cpp2rust_hash_iterator_std_pair_const_int__long___false_>, Value<bool>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_113: Value<std___cpp2rust_hash_iterator_std_pair_const_int__long___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            (*(( * ( { std___cpp2rust_hash_iterator_std_pair_const_int__long___false_ :: operator_arrow ( LvalueRef::bind(temporary!(__tmp_113 = Rc::new(RefCell::new(((*((*temporary!(__tmp_114, ( { std_unordered_map_int__long__std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__long___::try_emplace_6_long_ref ( LvalueRef::bind(field_ptr!(this , c_) ) , __tmp_114.as_pointer() , LvalueRef ::bind ( n .as_pointer() ) , LvalueRef ::bind ( v .as_pointer() ) , ) } ) ) .upgrade().deref()) ).0.borrow()) ).clone())))) , ) } ) .upgrade().deref() ) ).1.borrow())
        };
    }
    pub fn size(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.const_cast();
        object!(
            l,
            std_shared_lock_std_shared_mutex_::constructor_2(LvalueRef::bind(field_ptr!(this, m_)))
        );
        return ({
            std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__long____true_::size ( LvalueRef::bind(field_ptr!(field_ptr!(this , c_) , __base) ) , )
        });
    }
    pub fn constructor_1(this: Ptr<Self>) {
        std_shared_mutex::constructor_1(field_ptr!(this, m_));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, m_)));
            }
        });
        std_unordered_map_int__long__std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__long___::constructor_1(field_ptr!(this, c_)) ;
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, c_)));
            }
        });
        std_atomic_int_::constructor_2(field_ptr!(this, miss_), 0);
    }
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    {
        object!(p, Pool::constructor_1(3_u32));
        object!(mut fs, (CxxVector<std_future_int_>), |fs| {
            CxxVector::construct((fs), ())
        });
        {
            let i: Value<i32> = Rc::new(RefCell::new(0));
            'loop_: while ((*i.borrow()) < 8) {
                'for_body: {
                    {
                        temporary!(__tmp_116: Value<FnPtr<fn(i32 ,i32 ,) -> i32 > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                        temporary!(__tmp_117: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                        temporary!(__tmp_115: Value<std_future_int_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                        CxxVector::push_back((&mut fs ), (temporary!(__tmp_115, ( { temporary!(__tmp_116 = Rc::new(RefCell::new(FnPtr::<fn(i32 ,i32 ,) -> i32 >::new ( | mut a : i32 , mut b : i32 , | -> i32 { { return ( a * b ) ;
} } ) ))); temporary!(__tmp_117 = Rc::new(RefCell::new(( (*i.borrow()) + 1 ) ))); Pool::submit_2_class__lambda_at_program_thread_pool_cpp_129_29__int_ref_int ( LvalueRef::bind(p .as_pointer() ) , __tmp_115.as_pointer() , RvalueRef ::bind ( __tmp_116.as_pointer() ) , LvalueRef ::bind ( i .as_pointer() ) , RvalueRef ::bind ( __tmp_117.as_pointer() ) , ) } ) )).bind_rvalue())
                    };
                }
                (*i.borrow_mut()).prefix_inc();
            }
        }
        let mut s: i32 = 0;
        {
            let __begin1: Value<RandomAccessIterator<std_future_int_>> =
                Rc::new(RefCell::new((fs).begin()));
            let __end1: Value<RandomAccessIterator<std_future_int_>> =
                Rc::new(RefCell::new((fs).end()));
            'loop_: for _ in Iterator::new(
                (__begin1.as_pointer()).bind_lvalue(),
                (__end1.as_pointer()).bind_lvalue_const(),
            ) {
                let f: Ptr<std_future_int_> =
                    (Indirection::indirection((__begin1.as_pointer()).bind_lvalue_const()))
                        .as_pointer();
                s += ({ std_future_int_::get(LvalueRef::bind((f).clone())) });
            }
        }
        {
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((s)));
            };
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(('\n' as i8)));
            }
        };
        object!(
            bad,
            (std_future_std_basic_string_char__std_char_traits_char___std_allocator_char___),
            |bad| {
                temporary!(__tmp_118: Value<FnPtr<fn(Ptr< Vec<i8> > ,)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                ({
                    temporary!(
                        __tmp_118 = Rc::new(RefCell::new(FnPtr::<fn(Ptr<Vec<i8>>)>::new(
                            |__return: Ptr<Vec<i8>>| {
                                {
                                    ::libcc2rs::throw(
                                        {
                                            let __p = Ptr::alloc(
                                                <std_logic_error as ZeroInitialization>::zero_init(
                                                ),
                                            );
                                            std_logic_error::constructor_2(
                                                __p.clone(),
                                                Ptr::<i8>::from_string_literal(b"boom"),
                                            );
                                            __p
                                        },
                                        "std::logic_error",
                                        [
                                            ("St11logic_error", |__p| Box::new(__p)),
                                            ("St9exception", |__p| {
                                                Box::new(
                                                    (__p).map_non_null(|__p| {
                                                        field_ptr!(__p, __base)
                                                    }),
                                                )
                                            }),
                                        ],
                                    );
                                    panic!("ub: non-void function does not return a value")
                                }
                            }
                        )))
                    );
                    Pool::submit_2_class__lambda_at_program_thread_pool_cpp_135_18_(
                        LvalueRef::bind(p.as_pointer()),
                        bad.clone(),
                        RvalueRef::bind(__tmp_118.as_pointer()),
                    )
                })
            }
        );
        match ::libcc2rs::catch::<()>(&["St9exception"], || {
            {
                temporary!(__tmp_119: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                {
                    temporary!(
                        __tmp_119,
                        ({
                            std_future_std_basic_string_char__std_char_traits_char___std_allocator_char___::get ( LvalueRef::bind(bad .as_pointer() ) , __tmp_119.as_pointer() , )
                        })
                    );
                }
            };
            ::libcc2rs::Flow::Next
        }) {
            Ok(::libcc2rs::Flow::Next) => {}
            Err(__caught) => {
                if let Some(__thrown) = __caught.get::<Ptr<std_exception>>("St9exception") {
                    let e: Ptr<std_exception> = (__thrown).clone();
                    {
                        {
                            let mut __tmp_120 =
                                { ({ std_exception::what_virtual(LvalueRef::bind((e).clone())) }) };
                            let __bytes = (__tmp_120).to_c_u8_bytes();
                            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_str(&__bytes));
                        };
                        {
                            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(('\n' as i8)));
                        }
                    };
                } else {
                    unreachable!()
                }
            }
            _ => unreachable!(),
        };
        object!(
            str,
            (std_future_std_basic_string_char__std_char_traits_char___std_allocator_char___),
            |str| {
                temporary!(__tmp_121: Value<FnPtr<fn(Ptr< Vec<i8> > ,ParameterObject<Vec<i8> >,LvalueRef<Const<Vec<i8> >>,)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                temporary!(__tmp_122: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                ({
                    temporary!(
                        __tmp_121 = Rc::new(RefCell::new(FnPtr::<
                            fn(Ptr<Vec<i8>>, ParameterObject<Vec<i8>>, LvalueRef<Const<Vec<i8>>>),
                        >::new(
                            |__return: Ptr<Vec<i8>>,
                             a: ParameterObject<Vec<i8>>,
                             b: LvalueRef<Const<Vec<i8>>>| {
                                {
                                    let a = a.as_pointer();
                                    let b = b.const_cast();
                                    __return.write({
                                        let mut __s = ({ (*a.upgrade().deref()).clone() });
                                        __s.append_chars((*b.upgrade().deref()).chars());
                                        __s
                                    });
                                    return;
                                }
                            }
                        )))
                    );
                    temporary!(
                        __tmp_122 = Rc::new(RefCell::new({
                            let mut __bytes = (Ptr::<i8>::from_string_literal(b"cat")).to_c_bytes();
                            __bytes.push(0);
                            __bytes
                        }))
                    );
                    Pool::submit_2_class__lambda_at_program_thread_pool_cpp_142_18__const_char__ref_arr4arr_class_std_basic_string_char_ ( LvalueRef::bind(p .as_pointer() ) , str.clone() , RvalueRef ::bind ( __tmp_121.as_pointer() ) , Ptr::<i8 >::from_string_literal(b"con" ) , RvalueRef ::bind ( __tmp_122.as_pointer() ) , )
                })
            }
        );
        {
            {
                let mut __tmp_123 = {
                    {
                        let __v: Value<Vec<i8>> =
                            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                        ({
                            std_future_std_basic_string_char__std_char_traits_char___std_allocator_char___::get ( LvalueRef::bind(str .as_pointer() ) , __v.as_pointer() , )
                        });
                        Rc::try_unwrap(__v).ok().unwrap().into_inner()
                    }
                };
                libcc2rs::cout()
                    .with_mut(|__v: &mut Stream| __v.put_str(&string_bytes((&__tmp_123))));
            };
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(('\n' as i8)));
            }
        };
    }
    object!(
        ch,
        Channel_std_basic_string_char__std_char_traits_char___std_allocator_char___::constructor_1(
        )
    );
    object!(prod, (std_thread), |prod| {
        temporary!(__tmp_124: Value<FnPtr<fn()> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        std_thread::constructor_2_2(
            prod.clone(),
            RvalueRef::bind(temporary!(
                __tmp_124 = Rc::new(RefCell::new(lambda!(
                    {
                        let ch : Ptr< Channel_std_basic_string_char__std_char_traits_char___std_allocator_char___ > = ch .as_pointer() ;
                    },
                    || {
                        {
                            let mut i: i32 = 0;
                            'loop_: while (i < 4) {
                                'for_body: {
                                    {
                                        temporary!(__tmp_126: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                                        temporary!(__tmp_125: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                                        ({
                                            temporary!(
                                                __tmp_125 = Rc::new(RefCell::new({
                                                    let mut __s =
                                                        (Ptr::<i8>::from_string_literal(b"m"))
                                                            .to_c_bytes();
                                                    __s.extend_from_slice(
                                                        (&(*temporary!(
                                                            __tmp_126 = Rc::new(RefCell::new(
                                                                (i).format_into(
                                                                    &mut std::fmt::NumBuffer::new()
                                                                )
                                                                .bytes()
                                                                .map(|__b| __b as i8)
                                                                .chain([0])
                                                                .collect::<Vec<_>>()
                                                            ))
                                                        )
                                                        .upgrade()
                                                        .deref())),
                                                    );
                                                    __s
                                                }))
                                            );
                                            Channel_std_basic_string_char__std_char_traits_char___std_allocator_char___::send ( LvalueRef::bind((ch ).clone()) , ParameterObject::bind(__tmp_125.as_pointer()) , )
                                        })
                                    };
                                }
                                i.prefix_inc();
                            }
                        }
                        ({
                            Channel_std_basic_string_char__std_char_traits_char___std_allocator_char___::close ( LvalueRef::bind((ch ).clone()) , )
                        });
                    }
                )))
            )),
        )
    });
    let mut n: usize = 0_usize;
    'loop_: loop {
        object!(
            m,
            (std_optional_std_basic_string_char__std_char_traits_char___std_allocator_char___),
            |m| ({
                Channel_std_basic_string_char__std_char_traits_char___std_allocator_char___::recv(
                    LvalueRef::bind(ch.as_pointer()),
                    m.clone(),
                )
            })
        );
        if !({
            std_optional_std_basic_string_char__std_char_traits_char___std_allocator_char___::to_bool ( LvalueRef::bind(m .as_pointer() ) , )
        }) {
            break;
        }
        {
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_str(&string_bytes((&(*(( { std_optional_std_basic_string_char__std_char_traits_char___std_allocator_char___ :: operator_deref_26 ( LvalueRef::bind(m .as_pointer() ) , ) } ) ).as_pointer().upgrade().deref()) ))));
            };
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((' ' as i8)));
            }
        };
        n = {
            ( ( n as u64 ) . wrapping_add ( ( ((( * ( { std_optional_std_basic_string_char__std_char_traits_char___std_allocator_char___ :: operator_arrow_24 ( LvalueRef::bind(m .as_pointer() ) , ) } ) .upgrade().deref() ) ).len() - 1) as u64 ) ) ) as usize
        };
    }
    ({ std_thread::join(LvalueRef::bind(prod.as_pointer())) });
    {
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((n as u64)));
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(('\n' as i8)));
        }
    };
    object!(c, Cache::constructor_1());
    object!(mut ts, (CxxVector<std_thread>), |ts| CxxVector::construct(
        (ts),
        ()
    ));
    object!(tot, std_atomic_long_::constructor_2(0_i64));
    {
        let t: Value<i32> = Rc::new(RefCell::new(0));
        'loop_: while ((*t.borrow()) < 4) {
            'for_body: {
                CxxVector::emplace_back((&mut ts ), (<RvalueRef<FnPtr<fn()> >>::bind((Rc::new(RefCell::new(lambda! ( { let t : Value<i32 > = Rc::new(RefCell::new((*t.borrow()) )) ;
let tot : Ptr< std_atomic_long_ > = tot .as_pointer() ;
let c : Ptr< Cache > = c .as_pointer() ;
} , | | { { let mut i : i32 = 1 ;
;
;
'loop_: while ( i <= 10 ) { 'for_body: { ( { std___cpp2rust_atomic_integer_long__std___cpp2rust_atomic_object_long__::fetch_add ( LvalueRef::bind(field_ptr!(tot , __base) ) , ( { Cache::get ( LvalueRef::bind((c ).clone()) , { ( ( ( ( i + (*t.borrow()) ) ) % 10 ) + 1 )  } , ) } ) , memory_order_relaxed_21 .with(|rc| *rc.borrow()) , ) } ) ;
} i . prefix_inc () ;
} } } ) ))).as_pointer() ),OverloadMarker::<1>,)) ;
            }
            (*t.borrow_mut()).prefix_inc();
        }
    }
    {
        let __begin1: Value<RandomAccessIterator<std_thread>> = Rc::new(RefCell::new((ts).begin()));
        let __end1: Value<RandomAccessIterator<std_thread>> = Rc::new(RefCell::new((ts).end()));
        'loop_: for _ in Iterator::new(
            (__begin1.as_pointer()).bind_lvalue(),
            (__end1.as_pointer()).bind_lvalue_const(),
        ) {
            let t: Ptr<std_thread> =
                (Indirection::indirection((__begin1.as_pointer()).bind_lvalue_const()))
                    .as_pointer();
            ({ std_thread::join(LvalueRef::bind((t).clone())) });
        }
    }
    {
        match (
            {
                {
                    let mut __tmp_128 = {
                        ({
                            std___cpp2rust_atomic_scalar_long__std___cpp2rust_atomic_object_long__::to_i64 ( LvalueRef::bind(field_ptr!(field_ptr!(tot .as_pointer() , __base) , __base) ) , )
                        })
                    };
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_128)));
                };
                {
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((' ' as i8)));
                    libcc2rs::cout()
                }
            },
            { (({ Cache::size(LvalueRef::bind(c.as_pointer())) }) as u64) },
        ) {
            (__tmp_127, mut __tmp_129) => {
                __tmp_127.with_mut(|__v: &mut Stream| __v.put((__tmp_129)));
            }
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(('\n' as i8)));
        }
    };
    object!(pr, std_promise_int_::constructor_1());
    object!(fut, (std_shared_future_int_), |fut| {
        temporary!(__tmp_130: Value<std_future_int_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            std_future_int_::share(
                LvalueRef::bind(temporary!(
                    __tmp_130,
                    ({
                        std___cpp2rust_promise_int_::get_future(
                            LvalueRef::bind(field_ptr!(pr.as_pointer(), __base)),
                            __tmp_130.as_pointer(),
                        )
                    })
                )),
                fut.clone(),
            )
        })
    });
    object!(a, (std_future_int_), |a| {
        temporary!(__tmp_131: Value<FnPtr<fn() -> i32 > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(
                __tmp_131 = Rc::new(RefCell::new(lambda!(
                    {
                        #[copy_constructor(std_shared_future_int_::constructor_4)]
                        #[move_constructor(std_shared_future_int_::constructor_5)]
                        let fut: Value<std_shared_future_int_> = Rc::new(RefCell::new({
                            let __v: Value<std_shared_future_int_> =
                                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                            std_shared_future_int_::constructor_4(
                                __v.as_pointer(),
                                LvalueRef::bind(fut.as_pointer()),
                            );
                            Rc::try_unwrap(__v).ok().unwrap().into_inner()
                        }));
                    },
                    || -> i32 {
                        return ((({
                            std_shared_future_int_::get(LvalueRef::bind(fut.as_pointer()))
                        })
                        .const_cast()
                        .read())
                            + 1);
                    }
                )))
            );
            async_137(
                a.clone(),
                std_launch_async,
                RvalueRef::bind(__tmp_131.as_pointer()),
            )
        })
    });
    object!(b, (std_future_int_), |b| {
        temporary!(__tmp_132: Value<FnPtr<fn() -> i32 > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(
                __tmp_132 = Rc::new(RefCell::new(lambda!(
                    {
                        #[copy_constructor(std_shared_future_int_::constructor_4)]
                        #[move_constructor(std_shared_future_int_::constructor_5)]
                        let fut: Value<std_shared_future_int_> = Rc::new(RefCell::new({
                            let __v: Value<std_shared_future_int_> =
                                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                            std_shared_future_int_::constructor_4(
                                __v.as_pointer(),
                                LvalueRef::bind(fut.as_pointer()),
                            );
                            Rc::try_unwrap(__v).ok().unwrap().into_inner()
                        }));
                    },
                    || -> i32 {
                        return ((({
                            std_shared_future_int_::get(LvalueRef::bind(fut.as_pointer()))
                        })
                        .const_cast()
                        .read())
                            * 2);
                    }
                )))
            );
            async_138(
                b.clone(),
                std_launch_deferred,
                RvalueRef::bind(__tmp_132.as_pointer()),
            )
        })
    });
    {
        temporary!(__tmp_133: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(__tmp_133 = Rc::new(RefCell::new(20)));
            std_promise_int_::set_value_8(
                LvalueRef::bind(pr.as_pointer()),
                RvalueRef::bind(__tmp_133.as_pointer()),
            )
        })
    };
    {
        {
            let mut __tmp_134 = {
                (({ std_future_int_::get(LvalueRef::bind(a.as_pointer())) })
                    + ({ std_future_int_::get(LvalueRef::bind(b.as_pointer())) }))
            };
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_134)));
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(('\n' as i8)));
        }
    };
    object!(once, std_once_flag::constructor_1());
    let calls: Value<i32> = Rc::new(RefCell::new(0));
    {
        let mut i: i32 = 0;
        'loop_: while (i < 3) {
            'for_body: {
                {
                    temporary!(__tmp_135: Value<FnPtr<fn()> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    ({
                        temporary!(
                            __tmp_135 = Rc::new(RefCell::new(lambda!(
                                {
                                    let calls: Ptr<i32> = calls.as_pointer();
                                },
                                || {
                                    calls.with_mut(|__v| {
                                        __v.prefix_inc();
                                    });
                                }
                            )))
                        );
                        call_once_107(
                            LvalueRef::bind(once.as_pointer()),
                            RvalueRef::bind(__tmp_135.as_pointer()),
                        )
                    })
                };
            }
            i.prefix_inc();
        }
    }
    {
        temporary!(__tmp_139: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_138: Value<std_chrono_duration_long__std_ratio_1__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            match (
                {
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(({ (*calls.borrow()) })));
                    libcc2rs::cout()
                },
                {
                    (({
                        temporary!(
                            __tmp_138,
                            std_chrono_duration_long__std_ratio_1__1__::constructor_3_2(
                                __tmp_138.as_pointer(),
                                LvalueRef::bind(temporary!(__tmp_139 = Rc::new(RefCell::new(0))))
                            )
                        );
                        std___cpp2rust_future_int_::wait_for_3_long_struct_std_ratio_1_(
                            LvalueRef::bind(field_ptr!(fut.as_pointer(), __base)),
                            LvalueRef::bind(__tmp_138.as_pointer()),
                        )
                    }) == std_future_status_ready)
                },
            ) {
                (__tmp_136, mut __tmp_137) => {
                    __tmp_136.with_mut(|__v: &mut Stream| __v.put((__tmp_137)));
                }
            };
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(('\n' as i8)));
            }
        }
    };
    {
        temporary!(__tmp_141: Value<FnPtr<fn()> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_140: Value<std_thread > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            std_thread::join(LvalueRef::bind(temporary!(
                __tmp_140,
                std_thread::constructor_2_4(
                    __tmp_140.as_pointer(),
                    RvalueRef::bind(temporary!(
                        __tmp_141 = Rc::new(RefCell::new(FnPtr::<fn()>::new(|| {
                            {
                                tl_144.with(|rc| *rc.borrow_mut() = 9);
                            }
                        })))
                    ))
                )
            )))
        })
    };
    {
        {
            let mut __tmp_142 = { tl_144.with(|rc| *rc.borrow()) };
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_142)));
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(('\n' as i8)));
        }
    };
    0
}
libcc2rs::thread_static!(
    static tl_144: Value<i32> = Rc::new(RefCell::new(5));
);
pub fn make_exception_ptr_131(object: ParameterObject<std_future_error>) -> ExceptionPtr {
    let object = object.as_pointer();
    match ::libcc2rs::catch::<()>(&["..."], || {
        ::libcc2rs::throw(
            {
                let __p = Ptr::alloc(<std_future_error as ZeroInitialization>::zero_init());
                std_future_error::constructor_3(__p.clone(), LvalueRef::bind((object).clone()));
                __p
            },
            "std::future_error",
            [
                ("St12future_error", |__p| Box::new(__p)),
                ("St11logic_error", |__p| {
                    Box::new((__p).map_non_null(|__p| field_ptr!(__p, __base)))
                }),
                ("St9exception", |__p| {
                    Box::new((__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base)))
                }),
            ],
        );
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            return libcc2rs::current_exception();
        }
        _ => unreachable!(),
    };
    panic!("ub: non-void function does not return a value")
}
pub fn type_info_of_119(mut name: Ptr<i8>) -> LvalueRef<Const<std_type_info>> {
    if (name).is_null() {
        ({ throwing___throw_bad_typeid_147() });
    }
    {
        let mut node: Ptr<Node_145> = (*first_146.with(Value::clone).borrow()).clone();
        'loop_: while !((node).is_null()) {
            'for_body: {
                if ({
                    let mut __it1 =
                        ({ std_type_info::name(LvalueRef::bind(field_ptr!(node, info))) })
                            .to_c_string_iterator();
                    let mut __it2 = (name).to_c_string_iterator();
                    loop {
                        let __c1 = __it1.next();
                        let __c2 = __it2.next();
                        if __c1 != __c2 {
                            break (__c1.unwrap_or(0) as u8 as i32)
                                - (__c2.unwrap_or(0) as u8 as i32);
                        }
                        if __c1.is_none() {
                            break 0;
                        }
                    }
                } == 0)
                {
                    return LvalueRef::bind(field_ptr!(node, info));
                }
            }
            node = node.with(|__s| __s.next.clone());
        }
    }
    let __rhs = {
        let __p = Ptr::alloc(<Node_145 as ZeroInitialization>::zero_init());
        {
            std_type_info::constructor_1(field_ptr!(__p.clone(), info), (name).clone());
            (field_ptr!(__p.clone(), next)).write((*first_146.with(Value::clone).borrow()).clone());
        };
        __p
    };
    first_146.with(|rc| *rc.borrow_mut() = __rhs);
    return LvalueRef::bind(field_ptr!((*first_146.with(Value::clone).borrow()), info));
}
pub fn throwing___throw_bad_typeid_147() {
    ::libcc2rs::throw(
        {
            let __p = Ptr::alloc(<std_bad_typeid as ZeroInitialization>::zero_init());
            std_bad_typeid::constructor_1(__p.clone());
            __p
        },
        "std::bad_typeid",
        [
            ("St10bad_typeid", |__p| Box::new(__p)),
            ("St9exception", |__p| {
                Box::new((__p).map_non_null(|__p| field_ptr!(__p, __base)))
            }),
        ],
    );
}
pub fn throwing___throw_bad_function_call_118() {
    ::libcc2rs::throw(
        {
            let __p = Ptr::alloc(<std_bad_function_call as ZeroInitialization>::zero_init());
            std_bad_function_call::constructor_1(__p.clone());
            __p
        },
        "std::bad_function_call",
        [
            ("St17bad_function_call", |__p| Box::new(__p)),
            ("St9exception", |__p| {
                Box::new((__p).map_non_null(|__p| field_ptr!(__p, __base)))
            }),
        ],
    );
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct Node_145 {
    #[offset(0)]
    #[byte_size(8)]
    pub info: std_type_info,
    #[offset(8)]
    #[byte_size(8)]
    pub next: Ptr<Node_145>,
}
libcc2rs::shared_static!(
    static first_146: Value<Ptr<Node_145>> = Rc::new(RefCell::new(Ptr::<Node_145>::null()));
);
pub struct OrphanRuleMarker;
impl Cpp17EmplaceConstructible<CxxAllocator<Self>, (RvalueRef<FnPtr<fn()>>,), OrphanRuleMarker>
    for std_thread
{
    fn emplace_construct(
        a: LvalueRef<CxxAllocator<Self>>,
        p: Ptr<Self>,
        __args: (RvalueRef<FnPtr<fn()>>,),
    ) {
        let (args,) = __args;
        let a = a.as_pointer();
        let args = args.as_pointer();
        &({
            let __p = ((p).to_any()).reinterpret_cast::<Self>();
            std_thread::constructor_2_1(__p.clone(), RvalueRef::bind((args).clone()));
            __p
        });
    }
}
impl
    Cpp17EmplaceConstructible<
        CxxAllocator<Self>,
        (RvalueRef<FnPtr<fn()>>, OverloadMarker<1>),
        OrphanRuleMarker,
    > for std_thread
{
    fn emplace_construct(
        a: LvalueRef<CxxAllocator<Self>>,
        p: Ptr<Self>,
        __args: (RvalueRef<FnPtr<fn()>>, OverloadMarker<1>),
    ) {
        let (args, _) = __args;
        let a = a.as_pointer();
        let args = args.as_pointer();
        &({
            let __p = ((p).to_any()).reinterpret_cast::<Self>();
            std_thread::constructor_2_3(__p.clone(), RvalueRef::bind((args).clone()));
            __p
        });
    }
}
impl Swappable for std___cpp2rust_hash_iterator_std_pair_const_int__long___false_ {
    fn swap(t: LvalueRef<Self>, u: LvalueRef<Self>) {
        let t = t.as_pointer();
        let u = u.as_pointer();
        swap(((t).clone()).bind_lvalue(), ((u).clone()).bind_lvalue());
    }
}
impl Indirection<LvalueRef<Const<Self>>>
    for std___cpp2rust_hash_iterator_std_pair_const_int__long___false_
{
    type IndirectionResult = LvalueRef<(Value<i32>, Value<i64>)>;
    fn indirection(a: LvalueRef<Const<Self>>) -> LvalueRef<(Value<i32>, Value<i64>)> {
        let a = a.const_cast();
        LvalueRef::bind(({ Self::operator_deref(LvalueRef::bind((a).clone())) }).as_pointer())
    }
}
impl PrefixIncrement<LvalueRef<Self>>
    for std___cpp2rust_hash_iterator_std_pair_const_int__long___false_
{
    type PrefixIncrementResult = LvalueRef<Self>;
    fn prefix_increment(a: LvalueRef<Self>) -> LvalueRef<Self> {
        let a = a.as_pointer();
        LvalueRef::bind(({ Self::operator_inc_6(LvalueRef::bind((a).clone())) }).as_pointer())
    }
}
impl PostfixIncrement<LvalueRef<Self>>
    for std___cpp2rust_hash_iterator_std_pair_const_int__long___false_
{
    type PostfixIncrementResult = Self;
    fn postfix_increment(__return: Ptr<Self>, a: LvalueRef<Self>) {
        let a = a.as_pointer();
        __return.write(({ Self::operator_post_inc_7(LvalueRef::bind((a).clone()), 0) }));
    }
}
impl Constructor<(RvalueRef<Self>,)> for std_thread_id {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
impl Constructor<(RvalueRef<Self>,)> for std_hash_int_ {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
impl Constructor<(RvalueRef<Self>,)> for std_equal_to_int_ {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)>
    for std___cpp2rust_hash_iterator_std_pair_const_int__long___false_
{
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        __return.write(args.read());
    }
}
impl Constructor<(RvalueRef<Self>,)> for std_thread {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        std_thread::constructor_4(__return.clone(), RvalueRef::bind((args).clone()));
    }
}
impl Constructor<(RvalueRef<Self>,)> for std_future_int_ {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        std_future_int_::constructor_3(__return.clone(), RvalueRef::bind((args).clone()));
    }
}
impl Constructor<(RvalueRef<Self>,)>
    for std___cpp2rust_hash_iterator_std_pair_const_int__long___false_
{
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
libcc2rs::foreign_struct!(sigval);
libcc2rs::foreign_struct!(itimerspec);
libcc2rs::foreign_struct!(__pthread_cond_s);
libcc2rs::foreign_struct!(__atomic_wide_counter);
libcc2rs::foreign_struct!(anon_0);
libcc2rs::foreign_struct!(__pthread_rwlock_arch_t);
impl MoveAssignable for std_future_int_ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_future_int_::move_assign is never defined")
    }
}
impl MoveAssignable
    for std_future_std_basic_string_char__std_char_traits_char___std_allocator_char___
{
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_future_std_basic_string_char__std_char_traits_char___std_allocator_char___::move_assign is never defined"
        )
    }
}
impl CopyAssignable
    for std_optional_std_basic_string_char__std_char_traits_char___std_allocator_char___
{
    fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!(
            "std_optional_std_basic_string_char__std_char_traits_char___std_allocator_char___::copy_assign is never defined"
        )
    }
}
impl MoveAssignable
    for std_optional_std_basic_string_char__std_char_traits_char___std_allocator_char___
{
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_optional_std_basic_string_char__std_char_traits_char___std_allocator_char___::move_assign is never defined"
        )
    }
}
impl MoveAssignable for std_packaged_task_int____ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_packaged_task_int____::move_assign is never defined")
    }
}
impl MoveAssignable
    for std_packaged_task_std_basic_string_char__std_char_traits_char___std_allocator_char______
{
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_packaged_task_std_basic_string_char__std_char_traits_char___std_allocator_char______::move_assign is never defined"
        )
    }
}
impl MoveAssignable for std_promise_int_ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_promise_int_::move_assign is never defined")
    }
}
impl MoveAssignable for std_shared_lock_std_shared_mutex_ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_shared_lock_std_shared_mutex_::move_assign is never defined")
    }
}
impl CopyAssignable for std_shared_ptr_std_packaged_task_int_____ {
    fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_shared_ptr_std_packaged_task_int_____::copy_assign is never defined")
    }
}
impl MoveAssignable for std_shared_ptr_std_packaged_task_int_____ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_shared_ptr_std_packaged_task_int_____::move_assign is never defined")
    }
}
impl CopyAssignable for std_shared_ptr_std_packaged_task_std_basic_string_char__std_char_traits_char___std_allocator_char_______ { fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> { unreachable!("std_shared_ptr_std_packaged_task_std_basic_string_char__std_char_traits_char___std_allocator_char_______::copy_assign is never defined") } }
impl MoveAssignable for std_shared_ptr_std_packaged_task_std_basic_string_char__std_char_traits_char___std_allocator_char_______ { fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> { unreachable!("std_shared_ptr_std_packaged_task_std_basic_string_char__std_char_traits_char___std_allocator_char_______::move_assign is never defined") } }
impl MoveAssignable for std_unique_lock_std_mutex_ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_unique_lock_std_mutex_::move_assign is never defined")
    }
}
impl MoveAssignable for std_unique_lock_std_shared_mutex_ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_unique_lock_std_shared_mutex_::move_assign is never defined")
    }
}
impl MoveAssignable for std_unique_ptr_int__std_default_delete_int__ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_unique_ptr_int__std_default_delete_int__::move_assign is never defined")
    }
}
impl MoveAssignable
    for std_unique_ptr_std___cpp2rust_task_int___std_default_delete_std___cpp2rust_task_int___
{
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_unique_ptr_std___cpp2rust_task_int___std_default_delete_std___cpp2rust_task_int___::move_assign is never defined"
        )
    }
}
impl MoveAssignable for std_unique_ptr_std___cpp2rust_task_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_default_delete_std___cpp2rust_task_std_basic_string_char__std_char_traits_char___std_allocator_char_____ { fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> { unreachable!("std_unique_ptr_std___cpp2rust_task_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_default_delete_std___cpp2rust_task_std_basic_string_char__std_char_traits_char___std_allocator_char_____::move_assign is never defined") } }
impl MoveAssignable
    for std_unique_ptr_std___cpp2rust_thread_main__std_default_delete_std___cpp2rust_thread_main__
{
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_unique_ptr_std___cpp2rust_thread_main__std_default_delete_std___cpp2rust_thread_main__::move_assign is never defined"
        )
    }
}
impl MoveAssignable for std_unique_ptr_std_basic_string_char__std_char_traits_char___std_allocator_char____std_default_delete_std_basic_string_char__std_char_traits_char___std_allocator_char____ { fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> { unreachable!("std_unique_ptr_std_basic_string_char__std_char_traits_char___std_allocator_char____std_default_delete_std_basic_string_char__std_char_traits_char___std_allocator_char____::move_assign is never defined") } }
pub fn __cpp2rust_init_globals() {
    let _ = memory_order_relaxed_21.with(|_| ());
    let _ = memory_order_seq_cst_22.with(|_| ());
    let _ = is_steady_42.with(|_| ());
    let _ = is_steady_43.with(|_| ());
    let _ = nullopt_139.with(|_| ());
}
