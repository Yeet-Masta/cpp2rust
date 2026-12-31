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
pub struct std_allocator_arg_t {}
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
pub fn __invoke_0(f: RvalueRef<FnPtr<Generic>>) {
    let f = f.as_pointer();
    {
        ({ ({ (*f.upgrade().deref()).clone() }).spec::<fn()>(0).call() });
        return;
    }
}
pub fn __invoke_1(f: RvalueRef<FnPtr<Generic>>) {
    let f = f.as_pointer();
    {
        ({ ({ (*f.upgrade().deref()).clone() }).spec::<fn()>(0).call() });
        return;
    }
}
pub fn __invoke_2(f: RvalueRef<FnPtr<Generic>>, args: LvalueRef<FnPtr<fn(Ptr<i32>)>>) {
    let f = f.as_pointer();
    let args = args.as_pointer();
    {
        ({
            ({ (*f.upgrade().deref()).clone() })
                .spec::<fn(LvalueRef<FnPtr<fn(Ptr<i32>)>>)>(0)
                .call(LvalueRef::bind((args).clone()))
        });
        return;
    }
}
impl std___cpp2rust_tuple_elements_0___lambda_at_out_ptr_cpp_26_21__refref_ {
    pub fn constructor_2_1(
        this: Ptr<Self>,
        mut _a0: std___cpp2rust_elements_tag,
        first: RvalueRef<FnPtr<fn(Ptr<i32>)>>,
    ) {
        let first = first.as_pointer();
        field!(this, __base).write(<std___cpp2rust_tuple_elements_1_>::default());
        field!(this, element).write((first).clone());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible)]
#[byte_size(8)]
pub struct std___cpp2rust_tuple_elements_0___lambda_at_out_ptr_cpp_26_21__refref_ {
    #[offset(0)]
    #[byte_size(1)]
    pub __base: std___cpp2rust_tuple_elements_1_,
    #[offset(0)]
    #[byte_size(8)]
    pub element: Ptr<FnPtr<fn(Ptr<i32>)>>,
}
impl Upcast<std___cpp2rust_tuple_elements_1_>
    for std___cpp2rust_tuple_elements_0___lambda_at_out_ptr_cpp_26_21__refref_
{
    fn upcast(
        __p: Ptr<std___cpp2rust_tuple_elements_0___lambda_at_out_ptr_cpp_26_21__refref_>,
    ) -> Ptr<std___cpp2rust_tuple_elements_1_> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std___cpp2rust_tuple_elements_0___lambda_at_out_ptr_cpp_26_21__refref_>
    for std___cpp2rust_tuple_elements_1_
{
    fn downcast(
        __p: Ptr<std___cpp2rust_tuple_elements_1_>,
    ) -> Ptr<std___cpp2rust_tuple_elements_0___lambda_at_out_ptr_cpp_26_21__refref_> {
        (__p).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tuple_elements_0___lambda_at_out_ptr_cpp_26_21__refref_>(offset_of_field!(std___cpp2rust_tuple_elements_0___lambda_at_out_ptr_cpp_26_21__refref_, __base)))
    }
}
impl std___cpp2rust_tuple_elements_0___lambda_at_out_ptr_cpp_26_21__refref_ {
    pub fn constructor_7(
        this: Ptr<Self>,
        _a0: RvalueRef<std___cpp2rust_tuple_elements_0___lambda_at_out_ptr_cpp_26_21__refref_>,
    ) {
        let _a0 = _a0.as_pointer();
        field!(this, __base).write({ (*_a0.upgrade().deref()).__base });
        field!(this, element).write(({ (*_a0.upgrade().deref()).element.clone() }).clone());
    }
}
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
pub struct std___cpp2rust_indices_0_ {}
pub fn __cpp2rust_element_3(
    elements: LvalueRef<std___cpp2rust_tuple_elements_0___lambda_at_out_ptr_cpp_26_21__refref_>,
) -> LvalueRef<FnPtr<fn(Ptr<i32>)>> {
    let elements = elements.as_pointer();
    return LvalueRef::bind((elements.with(|__s| __s.element.clone())).clone());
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
impl std_tuple__lambda_at_out_ptr_cpp_26_21__refref_ {
    pub fn constructor_3_1(this: Ptr<Self>, values: RvalueRef<FnPtr<fn(Ptr<i32>)>>) {
        let values = values.as_pointer();
        std___cpp2rust_tuple_elements_0___lambda_at_out_ptr_cpp_26_21__refref_::constructor_2_1(
            field_ptr!(this, __elements),
            <std___cpp2rust_elements_tag>::default(),
            RvalueRef::bind((values).clone()),
        );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_three_way_comparable]
#[derive(CppRecord, Destructible, TriviallyDestructible)]
#[byte_size(8)]
pub struct std_tuple__lambda_at_out_ptr_cpp_26_21__refref_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __elements: std___cpp2rust_tuple_elements_0___lambda_at_out_ptr_cpp_26_21__refref_,
}
impl std_tuple__lambda_at_out_ptr_cpp_26_21__refref_ {
    pub fn constructor_5(
        this: Ptr<Self>,
        _a0: RvalueRef<std_tuple__lambda_at_out_ptr_cpp_26_21__refref_>,
    ) {
        let _a0 = _a0.as_pointer();
        std___cpp2rust_tuple_elements_0___lambda_at_out_ptr_cpp_26_21__refref_::constructor_7(
            field_ptr!(this, __elements),
            RvalueRef::bind(field_ptr!(_a0, __elements)),
        );
    }
}
pub fn get_4(
    t: LvalueRef<std_tuple__lambda_at_out_ptr_cpp_26_21__refref_>,
) -> LvalueRef<FnPtr<fn(Ptr<i32>)>> {
    let t = t.as_pointer();
    return LvalueRef::bind(
        ({ __cpp2rust_element_3(LvalueRef::bind(field_ptr!(t, __elements))) }).as_pointer(),
    );
}
pub fn __cpp2rust_apply_5(
    f: RvalueRef<FnPtr<Generic>>,
    t: LvalueRef<std_tuple__>,
    mut _a2: std___cpp2rust_indices__,
) {
    let f = f.as_pointer();
    let t = t.as_pointer();
    ({ __invoke_0(RvalueRef::bind((f).clone())) });
    return;
}
pub fn __cpp2rust_apply_6(
    f: RvalueRef<FnPtr<Generic>>,
    t: LvalueRef<std_tuple__>,
    mut _a2: std___cpp2rust_indices__,
) {
    let f = f.as_pointer();
    let t = t.as_pointer();
    ({ __invoke_1(RvalueRef::bind((f).clone())) });
    return;
}
pub fn __cpp2rust_apply_7(
    f: RvalueRef<FnPtr<Generic>>,
    t: LvalueRef<std_tuple__lambda_at_out_ptr_cpp_26_21__refref_>,
    mut _a2: std___cpp2rust_indices_0_,
) {
    let f = f.as_pointer();
    let t = t.as_pointer();
    ({
        __invoke_2(
            RvalueRef::bind((f).clone()),
            LvalueRef::bind(({ get_4(LvalueRef::bind((t).clone())) }).as_pointer()),
        )
    });
    return;
}
pub fn apply_8(f: RvalueRef<FnPtr<Generic>>, t: LvalueRef<std_tuple__>) {
    let f = f.as_pointer();
    let t = t.as_pointer();
    ({
        __cpp2rust_apply_5(
            RvalueRef::bind((f).clone()),
            LvalueRef::bind((t).clone()),
            <std___cpp2rust_indices__>::default(),
        )
    });
    return;
}
pub fn apply_9(f: RvalueRef<FnPtr<Generic>>, t: LvalueRef<std_tuple__>) {
    let f = f.as_pointer();
    let t = t.as_pointer();
    ({
        __cpp2rust_apply_6(
            RvalueRef::bind((f).clone()),
            LvalueRef::bind((t).clone()),
            <std___cpp2rust_indices__>::default(),
        )
    });
    return;
}
pub fn apply_10(
    f: RvalueRef<FnPtr<Generic>>,
    t: LvalueRef<std_tuple__lambda_at_out_ptr_cpp_26_21__refref_>,
) {
    let f = f.as_pointer();
    let t = t.as_pointer();
    ({
        __cpp2rust_apply_7(
            RvalueRef::bind((f).clone()),
            LvalueRef::bind((t).clone()),
            <std___cpp2rust_indices_0_>::default(),
        )
    });
    return;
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
    pub fn release(this: LvalueRef<Self>) -> Ptr<i32> {
        let this = this.as_pointer();
        let mut p: Ptr<i32> = this.with(|__s| __s.data_.pointer_.clone());
        field!(field!(this, data_), pointer_).write(Ptr::<i32>::null());
        return (p).clone();
    }
    pub fn reset(this: LvalueRef<Self>, mut p: Ptr<i32>) {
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
impl std_shared_ptr_int_ {
    pub fn constructor_4_1(this: Ptr<Self>, mut p: Ptr<i32>, deleter: FnPtr<fn(Ptr<i32>)>) {
        let deleter: Value<FnPtr<fn(Ptr<i32>)>> = Rc::new(RefCell::new(deleter));
        field!(this, pointer_).write((p).clone());
        field!(this, block_).write(({ let __p = Ptr::alloc(<std___deleter_block_int_ptr___lambda_at_out_ptr_cpp_26_21__  as ZeroInitialization>::zero_init()); std___deleter_block_int_ptr___lambda_at_out_ptr_cpp_26_21__::constructor_1(__p.clone(), (p ).clone() , LvalueRef::bind(deleter .as_pointer() )) ;
__p } ).map_non_null(|__p| field_ptr!(__p, __base)) );
        ({ std_shared_ptr_int_::__share_this_44_int(LvalueRef::bind(this.clone()), (p).clone()) });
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
    pub fn reset(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            temporary!(__tmp_0: Value<std_shared_ptr_int_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                std_shared_ptr_int_::swap(
                    LvalueRef::bind(temporary!(
                        __tmp_0 = Rc::new(RefCell::new(<std_shared_ptr_int_>::default()))
                    )),
                    LvalueRef::bind((this).clone()),
                )
            })
        };
    }
    pub fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<i32> {
        let this = this.const_cast();
        return LvalueRef::bind(this.with(|__s| __s.pointer_.clone()));
    }
    pub fn reset_27_int_class__lambda_at_out_ptr_cpp_26_21__void(
        this: LvalueRef<Self>,
        mut p: Ptr<i32>,
        deleter: FnPtr<fn(Ptr<i32>)>,
    ) {
        let this = this.as_pointer();
        let deleter: Value<FnPtr<fn(Ptr<i32>)>> = Rc::new(RefCell::new(deleter));
        {
            temporary!(__tmp_1: Value<std_shared_ptr_int_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                std_shared_ptr_int_::swap(
                    LvalueRef::bind(temporary!(
                        __tmp_1,
                        std_shared_ptr_int_::constructor_4_1(__tmp_1.as_pointer(), (p).clone(), {
                            (*deleter.borrow()).move_from()
                        })
                    )),
                    LvalueRef::bind((this).clone()),
                )
            })
        };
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
        ({
            std_shared_ptr_int_::__share_43_int_struct_std_integral_constant__Bool__false_(
                LvalueRef::bind(this.clone()),
                (p).clone(),
                FalseType,
                0_i64,
            )
        });
    }
}
impl Destructible for std_shared_ptr_int_ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        ({ std___control_block::release(this.with(|__s| __s.block_.clone())) });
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
#[byte_size(40)]
pub struct std___deleter_block_int_ptr___lambda_at_out_ptr_cpp_26_21__ {
    #[offset(0)]
    #[byte_size(24)]
    pub __base: std___control_block,
    #[offset(24)]
    #[byte_size(8)]
    pointer_: Ptr<i32>,
    #[offset(32)]
    #[byte_size(1)]
    deleter_: FnPtr<fn(Ptr<i32>)>,
}
impl std___deleter_block_int_ptr___lambda_at_out_ptr_cpp_26_21__ {
    const __VTABLE_0: std___control_block_VTable = std___control_block_VTable {
        __type: TypeInfo::of::<std___deleter_block_int_ptr___lambda_at_out_ptr_cpp_26_21__>(
            c"St15__deleter_blockIPiZ4mainE3$_0E",
        ),
        __cast: |__this, __type| {
            let __p = (__this)
                .derived_ptr::<std___deleter_block_int_ptr___lambda_at_out_ptr_cpp_26_21__>(
                    offset_of_field!(
                        std___deleter_block_int_ptr___lambda_at_out_ptr_cpp_26_21__,
                        __base
                    ),
                );
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type
                == ::std::any::TypeId::of::<
                    std___deleter_block_int_ptr___lambda_at_out_ptr_cpp_26_21__,
                >()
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
                .derived_ptr::<std___deleter_block_int_ptr___lambda_at_out_ptr_cpp_26_21__>(
                    offset_of_field!(
                        std___deleter_block_int_ptr___lambda_at_out_ptr_cpp_26_21__,
                        __base
                    ),
                );
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = (__this)
                .derived_ptr::<std___deleter_block_int_ptr___lambda_at_out_ptr_cpp_26_21__>(
                    offset_of_field!(
                        std___deleter_block_int_ptr___lambda_at_out_ptr_cpp_26_21__,
                        __base
                    ),
                );
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        dispose: |__this| {
            std___deleter_block_int_ptr___lambda_at_out_ptr_cpp_26_21__::dispose(LvalueRef::bind(
                (__this.as_pointer())
                    .derived_ptr::<std___deleter_block_int_ptr___lambda_at_out_ptr_cpp_26_21__>(
                        offset_of_field!(
                            std___deleter_block_int_ptr___lambda_at_out_ptr_cpp_26_21__,
                            __base
                        ),
                    ),
            ))
        },
        deleter: |__this, __a0| {
            std___deleter_block_int_ptr___lambda_at_out_ptr_cpp_26_21__::deleter(
                LvalueRef::bind(
                    (__this.as_pointer())
                        .derived_ptr::<std___deleter_block_int_ptr___lambda_at_out_ptr_cpp_26_21__>(
                        offset_of_field!(
                            std___deleter_block_int_ptr___lambda_at_out_ptr_cpp_26_21__,
                            __base
                        ),
                    ),
                ),
                __a0,
            )
        },
    };
    pub fn dispose_virtual(
        this: LvalueRef<std___deleter_block_int_ptr___lambda_at_out_ptr_cpp_26_21__>,
    ) {
        std___control_block::dispose_virtual(LvalueRef::bind(
            (this.as_pointer()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
    pub fn deleter_virtual(
        this: LvalueRef<std___deleter_block_int_ptr___lambda_at_out_ptr_cpp_26_21__>,
        __a0: LvalueRef<Const<std_type_info>>,
    ) -> AnyPtr {
        std___control_block::deleter_virtual(
            LvalueRef::bind((this.as_pointer()).map_non_null(|__p| field_ptr!(__p, __base))),
            __a0,
        )
    }
}
impl Upcast<std___control_block> for std___deleter_block_int_ptr___lambda_at_out_ptr_cpp_26_21__ {
    fn upcast(
        __p: Ptr<std___deleter_block_int_ptr___lambda_at_out_ptr_cpp_26_21__>,
    ) -> Ptr<std___control_block> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std___deleter_block_int_ptr___lambda_at_out_ptr_cpp_26_21__> for std___control_block {
    fn downcast(
        __p: Ptr<std___control_block>,
    ) -> Ptr<std___deleter_block_int_ptr___lambda_at_out_ptr_cpp_26_21__> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std___deleter_block_int_ptr___lambda_at_out_ptr_cpp_26_21__>(
                offset_of_field!(
                    std___deleter_block_int_ptr___lambda_at_out_ptr_cpp_26_21__,
                    __base
                ),
            )
        })
    }
}
impl Polymorphic for std___deleter_block_int_ptr___lambda_at_out_ptr_cpp_26_21__ {
    fn dynamic_cast<__D: 'static>(
        __p: Ptr<std___deleter_block_int_ptr___lambda_at_out_ptr_cpp_26_21__>,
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
impl std___deleter_block_int_ptr___lambda_at_out_ptr_cpp_26_21__ {
    fn delete_virtual(__p: Ptr<std___deleter_block_int_ptr___lambda_at_out_ptr_cpp_26_21__>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std___deleter_block_int_ptr___lambda_at_out_ptr_cpp_26_21__ {
    fn destroy_virtual(
        this: LvalueRef<std___deleter_block_int_ptr___lambda_at_out_ptr_cpp_26_21__>,
    ) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std___deleter_block_int_ptr___lambda_at_out_ptr_cpp_26_21__ {
    pub fn constructor_1(
        this: Ptr<Self>,
        mut p: Ptr<i32>,
        deleter: LvalueRef<FnPtr<fn(Ptr<i32>)>>,
    ) {
        let deleter = deleter.as_pointer();
        std___control_block::constructor_1(field_ptr!(this, __base));
        field!(field!(this, __base), __vptr).write(VPtr::new(
            &std___deleter_block_int_ptr___lambda_at_out_ptr_cpp_26_21__::__VTABLE_0,
        ));
        field!(this, pointer_).write((p).clone());
        field!(this, deleter_).write((*deleter.upgrade().deref()).move_from());
    }
    pub fn dispose(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        ({
            ({ ((*this.upgrade().deref()).deleter_).clone() })
                .call(this.with(|__s| __s.pointer_.clone()))
        });
    }
    pub fn deleter(this: LvalueRef<Self>, type_: LvalueRef<Const<std_type_info>>) -> AnyPtr {
        let this = this.as_pointer();
        let type_ = type_.const_cast();
        return if ({
            std_type_info::operator_eq(
                LvalueRef::bind((type_).clone()),
                LvalueRef::bind(
                    ({ type_info_of_11(Ptr::<i8>::from_string_literal(b"Z4mainE3$_0")) })
                        .const_cast(),
                ),
            )
        }) {
            (field_ptr!(this, deleter_)).to_any()
        } else {
            AnyPtr::default()
        };
    }
    pub fn constructor_3(
        this: Ptr<Self>,
        _a0: LvalueRef<Const<std___deleter_block_int_ptr___lambda_at_out_ptr_cpp_26_21__>>,
    ) {
        let _a0 = _a0.const_cast();
        std___control_block::constructor_3(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(
            &std___deleter_block_int_ptr___lambda_at_out_ptr_cpp_26_21__::__VTABLE_0,
        ));
        field!(this, pointer_).write(_a0.with(|__s| __s.pointer_.clone()));
        field!(this, deleter_).write((*_a0.upgrade().deref()).deleter_.copy_from());
    }
    pub fn constructor_4(
        this: Ptr<Self>,
        _a0: RvalueRef<std___deleter_block_int_ptr___lambda_at_out_ptr_cpp_26_21__>,
    ) {
        let _a0 = _a0.as_pointer();
        std___control_block::constructor_3(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(
            &std___deleter_block_int_ptr___lambda_at_out_ptr_cpp_26_21__::__VTABLE_0,
        ));
        field!(this, pointer_).write({ (*_a0.upgrade().deref()).pointer_.clone() });
        field!(this, deleter_).write((*_a0.upgrade().deref()).deleter_.move_from());
    }
}
impl std_shared_ptr_int_ {}
#[derive(TypeTraits, CppRecord)]
#[byte_size(24)]
pub struct std_out_ptr_t_std_unique_ptr_int__std_default_delete_int____int_ptr_ {
    #[offset(0)]
    #[byte_size(8)]
    smart_: Ptr<std_unique_ptr_int__std_default_delete_int__>,
    #[offset(8)]
    #[byte_size(1)]
    args_: std_tuple__,
    #[offset(16)]
    #[byte_size(8)]
    pointer_: Ptr<i32>,
}
impl std_out_ptr_t_std_unique_ptr_int__std_default_delete_int____int_ptr_ {
    pub fn constructor_1(
        this: Ptr<Self>,
        smart: LvalueRef<std_unique_ptr_int__std_default_delete_int__>,
    ) {
        let smart = smart.as_pointer();
        field!(this, smart_).write((smart).clone());
        field!(this, args_).write(<std_tuple__>::default());
        field!(this, pointer_).write(Ptr::<i32>::null());
        {
            ({
                std_unique_ptr_int__std_default_delete_int__::reset(
                    LvalueRef::bind((smart).clone()),
                    Ptr::<i32>::null(),
                )
            });
        }
    }
    pub fn to_pmutpmuti32(this: LvalueRef<Const<Self>>) -> Ptr<Ptr<i32>> {
        let this = this.const_cast();
        return (field_ptr!(this, pointer_));
    }
}
impl Destructible for std_out_ptr_t_std_unique_ptr_int__std_default_delete_int____int_ptr_ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        if !((this.with(|__s| __s.pointer_.clone())).is_null()) {
            {
                temporary!(__tmp_2: Value<FnPtr<Generic> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                ({
                    temporary!(
                        __tmp_2 = Rc::new(RefCell::new(lambda!(
                            Generic,
                            {
                                let this_ : Value<Ptr< std_out_ptr_t_std_unique_ptr_int__std_default_delete_int____int_ptr_ > > = Rc::new(RefCell::new((this ).clone())) ;
                            },
                            || {
                                ({
                                    __store_pointer_12(
                                        LvalueRef::bind({
                                            ((*this_.borrow()).with(|__s| __s.smart_.clone()))
                                                .clone()
                                        }),
                                        { (*this_.borrow()).with(|__s| __s.pointer_.clone()) },
                                    )
                                });
                            }
                        )))
                    );
                    apply_8(
                        RvalueRef::bind(__tmp_2.as_pointer()),
                        LvalueRef::bind(field_ptr!(this, args_)),
                    )
                })
            };
        }
    }
}
#[derive(TypeTraits, CppRecord)]
#[byte_size(24)]
pub struct std_out_ptr_t_std_shared_ptr_int___int_ptr___lambda_at_out_ptr_cpp_26_21__refref_ {
    #[offset(0)]
    #[byte_size(8)]
    smart_: Ptr<std_shared_ptr_int_>,
    #[offset(8)]
    #[byte_size(8)]
    args_: std_tuple__lambda_at_out_ptr_cpp_26_21__refref_,
    #[offset(16)]
    #[byte_size(8)]
    pointer_: Ptr<i32>,
}
impl std_out_ptr_t_std_shared_ptr_int___int_ptr___lambda_at_out_ptr_cpp_26_21__refref_ {
    pub fn constructor_1(
        this: Ptr<Self>,
        smart: LvalueRef<std_shared_ptr_int_>,
        args: RvalueRef<FnPtr<fn(Ptr<i32>)>>,
    ) {
        let smart = smart.as_pointer();
        let args = args.as_pointer();
        field!(this, smart_).write((smart).clone());
        std_tuple__lambda_at_out_ptr_cpp_26_21__refref_::constructor_3_1(
            field_ptr!(this, args_),
            RvalueRef::bind((args).clone()),
        );
        field!(this, pointer_).write(Ptr::<i32>::null());
        {
            ({ std_shared_ptr_int_::reset(LvalueRef::bind((smart).clone())) });
        }
    }
    pub fn to_pmutpmuti32(this: LvalueRef<Const<Self>>) -> Ptr<Ptr<i32>> {
        let this = this.const_cast();
        return (field_ptr!(this, pointer_));
    }
}
impl Destructible
    for std_out_ptr_t_std_shared_ptr_int___int_ptr___lambda_at_out_ptr_cpp_26_21__refref_
{
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        if !((this.with(|__s| __s.pointer_.clone())).is_null()) {
            {
                temporary!(__tmp_3: Value<FnPtr<Generic> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                ({
                    temporary!(
                        __tmp_3 = Rc::new(RefCell::new(lambda!(
                            Generic,
                            {
                                let this_ : Value<Ptr< std_out_ptr_t_std_shared_ptr_int___int_ptr___lambda_at_out_ptr_cpp_26_21__refref_ > > = Rc::new(RefCell::new((this ).clone())) ;
                            },
                            |args: LvalueRef<FnPtr<fn(Ptr<i32>)>>| {
                                let args = args.as_pointer();
                                ({
                                    __store_pointer_13(
                                        LvalueRef::bind({
                                            ((*this_.borrow()).with(|__s| __s.smart_.clone()))
                                                .clone()
                                        }),
                                        { (*this_.borrow()).with(|__s| __s.pointer_.clone()) },
                                        LvalueRef::bind((args).clone()),
                                    )
                                });
                            }
                        )))
                    );
                    apply_10(
                        RvalueRef::bind(__tmp_3.as_pointer()),
                        LvalueRef::bind(field_ptr!(this, args_)),
                    )
                })
            };
        }
    }
}
pub fn __store_pointer_12(
    smart: LvalueRef<std_unique_ptr_int__std_default_delete_int__>,
    mut pointer: Ptr<i32>,
) {
    let smart = smart.as_pointer();
    {
        ({
            std_unique_ptr_int__std_default_delete_int__::reset(
                LvalueRef::bind((smart).clone()),
                pointer.reinterpret_cast::<i32>(),
            )
        });
    }
}
pub fn __store_pointer_13(
    smart: LvalueRef<std_shared_ptr_int_>,
    mut pointer: Ptr<i32>,
    args: LvalueRef<FnPtr<fn(Ptr<i32>)>>,
) {
    let smart = smart.as_pointer();
    let args = args.as_pointer();
    {
        ({
            std_shared_ptr_int_::reset_27_int_class__lambda_at_out_ptr_cpp_26_21__void(
                LvalueRef::bind((smart).clone()),
                pointer.reinterpret_cast::<i32>(),
                { (*args.upgrade().deref()).move_from() },
            )
        });
    }
}
#[derive(TypeTraits, CppRecord)]
#[byte_size(24)]
pub struct std_inout_ptr_t_std_unique_ptr_int__std_default_delete_int____int_ptr_ {
    #[offset(0)]
    #[byte_size(8)]
    smart_: Ptr<std_unique_ptr_int__std_default_delete_int__>,
    #[offset(8)]
    #[byte_size(1)]
    args_: std_tuple__,
    #[offset(16)]
    #[byte_size(8)]
    pointer_: Ptr<i32>,
}
impl std_inout_ptr_t_std_unique_ptr_int__std_default_delete_int____int_ptr_ {
    pub fn constructor_1(
        this: Ptr<Self>,
        smart: LvalueRef<std_unique_ptr_int__std_default_delete_int__>,
    ) {
        let smart = smart.as_pointer();
        field!(this, smart_).write((smart).clone());
        field!(this, args_).write(<std_tuple__>::default());
        field!(this, pointer_).write(Ptr::<i32>::null());
        {
            let __rhs = ({
                std_unique_ptr_int__std_default_delete_int__::release(LvalueRef::bind(
                    (smart).clone(),
                ))
            });
            field!(this, pointer_).write(__rhs);
        }
    }
    pub fn to_pmutpmuti32(this: LvalueRef<Const<Self>>) -> Ptr<Ptr<i32>> {
        let this = this.const_cast();
        return (field_ptr!(this, pointer_));
    }
}
impl Destructible for std_inout_ptr_t_std_unique_ptr_int__std_default_delete_int____int_ptr_ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        if !((this.with(|__s| __s.pointer_.clone())).is_null()) {
            {
                temporary!(__tmp_4: Value<FnPtr<Generic> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                ({
                    temporary!(
                        __tmp_4 = Rc::new(RefCell::new(lambda!(
                            Generic,
                            {
                                let this_ : Value<Ptr< std_inout_ptr_t_std_unique_ptr_int__std_default_delete_int____int_ptr_ > > = Rc::new(RefCell::new((this ).clone())) ;
                            },
                            || {
                                ({
                                    __store_pointer_12(
                                        LvalueRef::bind({
                                            ((*this_.borrow()).with(|__s| __s.smart_.clone()))
                                                .clone()
                                        }),
                                        { (*this_.borrow()).with(|__s| __s.pointer_.clone()) },
                                    )
                                });
                            }
                        )))
                    );
                    apply_9(
                        RvalueRef::bind(__tmp_4.as_pointer()),
                        LvalueRef::bind(field_ptr!(this, args_)),
                    )
                })
            };
        }
    }
}
pub fn out_ptr_14(
    __return: Ptr<std_out_ptr_t_std_unique_ptr_int__std_default_delete_int____int_ptr_>,
    smart: LvalueRef<std_unique_ptr_int__std_default_delete_int__>,
) {
    let smart = smart.as_pointer();
    std_out_ptr_t_std_unique_ptr_int__std_default_delete_int____int_ptr_::constructor_1(
        __return.clone(),
        LvalueRef::bind((smart).clone()),
    );
    return;
}
pub fn out_ptr_15(
    __return: Ptr<
        std_out_ptr_t_std_shared_ptr_int___int_ptr___lambda_at_out_ptr_cpp_26_21__refref_,
    >,
    smart: LvalueRef<std_shared_ptr_int_>,
    args: RvalueRef<FnPtr<fn(Ptr<i32>)>>,
) {
    let smart = smart.as_pointer();
    let args = args.as_pointer();
    std_out_ptr_t_std_shared_ptr_int___int_ptr___lambda_at_out_ptr_cpp_26_21__refref_::constructor_1(__return.clone(), LvalueRef::bind((smart ).clone() ), RvalueRef::bind((args ).clone() )) ;
    return;
}
pub fn inout_ptr_16(
    __return: Ptr<std_inout_ptr_t_std_unique_ptr_int__std_default_delete_int____int_ptr_>,
    smart: LvalueRef<std_unique_ptr_int__std_default_delete_int__>,
) {
    let smart = smart.as_pointer();
    std_inout_ptr_t_std_unique_ptr_int__std_default_delete_int____int_ptr_::constructor_1(
        __return.clone(),
        LvalueRef::bind((smart).clone()),
    );
    return;
}
pub fn open_17(mut out: Ptr<Ptr<i32>>, mut v: i32) -> i32 {
    out.write(Ptr::alloc(v));
    return 0;
}
pub fn change_18(mut p: Ptr<Ptr<i32>>) -> i32 {
    (p.read()).delete();
    p.write(Ptr::alloc(9));
    return 0;
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    object!(
        u,
        std_unique_ptr_int__std_default_delete_int__::constructor_1_1()
    );
    {
        temporary!(__tmp_5: Value<std_out_ptr_t_std_unique_ptr_int__std_default_delete_int____int_ptr_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            open_17(
                ({
                    std_out_ptr_t_std_unique_ptr_int__std_default_delete_int____int_ptr_::to_pmutpmuti32 ( LvalueRef::bind(temporary!(__tmp_5, ( { out_ptr_14 ( __tmp_5.as_pointer() , LvalueRef ::bind ( u .as_pointer() ) , ) } ) )) , )
                }),
                4,
            )
        })
    };
    printf!(
        b"%d\n",
        (({
            std_unique_ptr_int__std_default_delete_int__::operator_deref(LvalueRef::bind(
                u.as_pointer(),
            ))
        })
        .as_pointer()
        .read())
    );
    {
        temporary!(__tmp_6: Value<std_inout_ptr_t_std_unique_ptr_int__std_default_delete_int____int_ptr_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            change_18(
                ({
                    std_inout_ptr_t_std_unique_ptr_int__std_default_delete_int____int_ptr_::to_pmutpmuti32 ( LvalueRef::bind(temporary!(__tmp_6, ( { inout_ptr_16 ( __tmp_6.as_pointer() , LvalueRef ::bind ( u .as_pointer() ) , ) } ) )) , )
                }),
            )
        })
    };
    printf!(
        b"%d\n",
        (({
            std_unique_ptr_int__std_default_delete_int__::operator_deref(LvalueRef::bind(
                u.as_pointer(),
            ))
        })
        .as_pointer()
        .read())
    );
    let s: Value<std_shared_ptr_int_> = Rc::new(RefCell::new(<std_shared_ptr_int_>::default()));
    let _dtor_s = DestroyGuard::new(&s);
    {
        temporary!(__tmp_8: Value<FnPtr<fn(Ptr< i32 > ,)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_7: Value<std_out_ptr_t_std_shared_ptr_int___int_ptr___lambda_at_out_ptr_cpp_26_21__refref_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            open_17(
                ({
                    std_out_ptr_t_std_shared_ptr_int___int_ptr___lambda_at_out_ptr_cpp_26_21__refref_::to_pmutpmuti32 ( LvalueRef::bind(temporary!(__tmp_7, ( { temporary!(__tmp_8 = Rc::new(RefCell::new(FnPtr::<fn(Ptr< i32 > ,)>::new ( | mut p : Ptr< i32 > , | { { {let mut __bytes = (Ptr::<i8 >::from_string_literal(b"del" ) ).to_c_u8_bytes(); __bytes.push(b'\n'); match libcc2rs::c_stdout().write_stream(&__bytes) == __bytes.len() { true => 0, false => -1, }} ;
p .delete() ;
} } ) ))); out_ptr_15 ( __tmp_7.as_pointer() , LvalueRef ::bind ( s .as_pointer() ) , RvalueRef ::bind ( __tmp_8.as_pointer() ) , ) } ) )) , )
                }),
                5,
            )
        })
    };
    printf!(
        b"%d\n",
        (({ std_shared_ptr_int_::operator_deref(LvalueRef::bind(s.as_pointer()),) })
            .as_pointer()
            .read())
    );
    0
}
pub fn type_info_of_11(mut name: Ptr<i8>) -> LvalueRef<Const<std_type_info>> {
    if (name).is_null() {
        std::process::abort();
    }
    {
        let mut node: Ptr<Node_19> = (*first_20.with(Value::clone).borrow()).clone();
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
        let __p = Ptr::alloc(<Node_19 as ZeroInitialization>::zero_init());
        {
            std_type_info::constructor_1(field_ptr!(__p.clone(), info), (name).clone());
            (field_ptr!(__p.clone(), next)).write((*first_20.with(Value::clone).borrow()).clone());
        };
        __p
    };
    first_20.with(|rc| *rc.borrow_mut() = __rhs);
    return LvalueRef::bind(field_ptr!((*first_20.with(Value::clone).borrow()), info));
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct Node_19 {
    #[offset(0)]
    #[byte_size(8)]
    pub info: std_type_info,
    #[offset(8)]
    #[byte_size(8)]
    pub next: Ptr<Node_19>,
}
libcc2rs::shared_static!(
    static first_20: Value<Ptr<Node_19>> = Rc::new(RefCell::new(Ptr::<Node_19>::null()));
);
libcc2rs::foreign_struct!(sigval);
libcc2rs::foreign_struct!(itimerspec);
impl CopyAssignable for std_shared_ptr_int_ {
    fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_shared_ptr_int_::copy_assign is never defined")
    }
}
impl MoveAssignable for std_shared_ptr_int_ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_shared_ptr_int_::move_assign is never defined")
    }
}
impl CopyAssignable for std_tuple__lambda_at_out_ptr_cpp_26_21__refref_ {
    fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!(
            "std_tuple__lambda_at_out_ptr_cpp_26_21__refref_::copy_assign is never defined"
        )
    }
}
impl MoveAssignable for std_tuple__lambda_at_out_ptr_cpp_26_21__refref_ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_tuple__lambda_at_out_ptr_cpp_26_21__refref_::move_assign is never defined"
        )
    }
}
impl MoveAssignable for std_unique_ptr_int__std_default_delete_int__ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_unique_ptr_int__std_default_delete_int__::move_assign is never defined")
    }
}
pub fn __cpp2rust_init_globals() {}
