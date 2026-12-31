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
impl std___unique_ptr_data_int_ptr__void__ptr__int_ptr___false_ {
    pub fn constructor_3_1(
        this: Ptr<Self>,
        mut p: Ptr<i32>,
        deleter: RvalueRef<FnPtr<fn(Ptr<i32>)>>,
    ) {
        let deleter = deleter.as_pointer();
        field!(this, pointer_).write((p).clone());
        field!(this, deleter_).write((deleter.read()));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct std___unique_ptr_data_int_ptr__void__ptr__int_ptr___false_ {
    #[offset(0)]
    #[byte_size(8)]
    pub pointer_: Ptr<i32>,
    #[offset(8)]
    #[byte_size(8)]
    pub deleter_: FnPtr<fn(Ptr<i32>)>,
}
impl std___unique_ptr_data_int_ptr__void__ptr__int_ptr___false_ {
    pub fn __destroy(this: LvalueRef<Self>, mut p: Ptr<i32>) {
        let this = this.as_pointer();
        ({ this.with(|__s| __s.deleter_.clone()).call((p).clone()) });
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___unique_ptr_data__IO_FILE_ptr__Closer__true_ {
    #[offset(0)]
    #[byte_size(8)]
    pub pointer_: Ptr<CFile>,
}
impl std___unique_ptr_data__IO_FILE_ptr__Closer__true_ {
    pub fn constructor_2(this: Ptr<Self>, mut p: Ptr<CFile>) {
        field!(this, pointer_).write((p).clone());
    }
    pub fn __destroy(this: LvalueRef<Self>, mut p: Ptr<CFile>) {
        let this = this.as_pointer();
        let deleter: Value<Closer> = Rc::new(RefCell::new(<Closer>::default()));
        Closer::operator_call(LvalueRef::bind(deleter.as_pointer()), (p).clone());
    }
}
impl std___unique_ptr_data__IO_FILE_ptr__int__ptr___IO_FILE_ptr___false_ {
    pub fn constructor_3_1(
        this: Ptr<Self>,
        mut p: Ptr<CFile>,
        deleter: RvalueRef<FnPtr<fn(Ptr<CFile>) -> i32>>,
    ) {
        let deleter = deleter.as_pointer();
        field!(this, pointer_).write((p).clone());
        field!(this, deleter_).write((deleter.read()));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct std___unique_ptr_data__IO_FILE_ptr__int__ptr___IO_FILE_ptr___false_ {
    #[offset(0)]
    #[byte_size(8)]
    pub pointer_: Ptr<CFile>,
    #[offset(8)]
    #[byte_size(8)]
    pub deleter_: FnPtr<fn(Ptr<CFile>) -> i32>,
}
impl std___unique_ptr_data__IO_FILE_ptr__int__ptr___IO_FILE_ptr___false_ {
    pub fn __destroy(this: LvalueRef<Self>, mut p: Ptr<CFile>) {
        let this = this.as_pointer();
        ({ this.with(|__s| __s.deleter_.clone()).call((p).clone()) });
    }
}
impl std_unique_ptr_int__void__ptr__int_ptr__ {
    pub fn constructor_5_1(
        this: Ptr<Self>,
        mut p: Ptr<i32>,
        deleter: RvalueRef<FnPtr<fn(Ptr<i32>)>>,
    ) {
        let deleter = deleter.as_pointer();
        std___unique_ptr_data_int_ptr__void__ptr__int_ptr___false_::constructor_3_1(
            field_ptr!(this, data_),
            (p).clone(),
            RvalueRef::bind((deleter).clone()),
        );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_three_way_comparable]
#[derive(CppRecord)]
#[byte_size(16)]
pub struct std_unique_ptr_int__void__ptr__int_ptr__ {
    #[offset(0)]
    #[byte_size(16)]
    data_: std___unique_ptr_data_int_ptr__void__ptr__int_ptr___false_,
}
impl std_unique_ptr_int__void__ptr__int_ptr__ {
    pub fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<i32> {
        let this = this.const_cast();
        return LvalueRef::bind(this.with(|__s| __s.data_.pointer_.clone()));
    }
}
impl Destructible for std_unique_ptr_int__void__ptr__int_ptr__ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        if !((this.with(|__s| __s.data_.pointer_.clone())).is_null()) {
            ({
                std___unique_ptr_data_int_ptr__void__ptr__int_ptr___false_::__destroy(
                    LvalueRef::bind(field_ptr!(this, data_)),
                    this.with(|__s| __s.data_.pointer_.clone()),
                )
            });
        }
        field!(field!(this, data_), pointer_).write(Ptr::<i32>::null());
    }
}
impl std_unique_ptr__IO_FILE__Closer_ {
    pub fn constructor_3_1(this: Ptr<Self>, mut p: Ptr<CFile>) {
        std___unique_ptr_data__IO_FILE_ptr__Closer__true_::constructor_2(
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
pub struct std_unique_ptr__IO_FILE__Closer_ {
    #[offset(0)]
    #[byte_size(8)]
    data_: std___unique_ptr_data__IO_FILE_ptr__Closer__true_,
}
impl std_unique_ptr__IO_FILE__Closer_ {
    pub fn to_bool(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return !((this.with(|__s| __s.data_.pointer_.clone())).is_null());
    }
}
impl Destructible for std_unique_ptr__IO_FILE__Closer_ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        if !((this.with(|__s| __s.data_.pointer_.clone())).is_null()) {
            ({
                std___unique_ptr_data__IO_FILE_ptr__Closer__true_::__destroy(
                    LvalueRef::bind(field_ptr!(this, data_)),
                    this.with(|__s| __s.data_.pointer_.clone()),
                )
            });
        }
        field!(field!(this, data_), pointer_).write(Ptr::null());
    }
}
impl std_unique_ptr__IO_FILE__int__ptr___IO_FILE_ptr__ {
    pub fn constructor_5_1(
        this: Ptr<Self>,
        mut p: Ptr<CFile>,
        deleter: RvalueRef<FnPtr<fn(Ptr<CFile>) -> i32>>,
    ) {
        let deleter = deleter.as_pointer();
        std___unique_ptr_data__IO_FILE_ptr__int__ptr___IO_FILE_ptr___false_::constructor_3_1(
            field_ptr!(this, data_),
            (p).clone(),
            RvalueRef::bind((deleter).clone()),
        );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_three_way_comparable]
#[derive(CppRecord)]
#[byte_size(16)]
pub struct std_unique_ptr__IO_FILE__int__ptr___IO_FILE_ptr__ {
    #[offset(0)]
    #[byte_size(16)]
    data_: std___unique_ptr_data__IO_FILE_ptr__int__ptr___IO_FILE_ptr___false_,
}
impl std_unique_ptr__IO_FILE__int__ptr___IO_FILE_ptr__ {
    pub fn to_bool(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return !((this.with(|__s| __s.data_.pointer_.clone())).is_null());
    }
}
impl Destructible for std_unique_ptr__IO_FILE__int__ptr___IO_FILE_ptr__ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        if !((this.with(|__s| __s.data_.pointer_.clone())).is_null()) {
            ({
                std___unique_ptr_data__IO_FILE_ptr__int__ptr___IO_FILE_ptr___false_::__destroy(
                    LvalueRef::bind(field_ptr!(this, data_)),
                    this.with(|__s| __s.data_.pointer_.clone()),
                )
            });
        }
        field!(field!(this, data_), pointer_).write(Ptr::null());
    }
}
pub fn operator_eq_0(
    p: LvalueRef<Const<std_unique_ptr__IO_FILE__Closer_>>,
    mut _a1: AnyPtr,
) -> bool {
    let p = p.const_cast();
    return !({ std_unique_ptr__IO_FILE__Closer_::to_bool(LvalueRef::bind((p).clone())) });
}
impl std_shared_ptr_Node_ {
    pub fn constructor_3_1(this: Ptr<Self>, mut p: Ptr<Node>) {
        field!(this, pointer_).write((p).clone());
        field!(this, block_)
            .write(({ std_shared_ptr_Node_::__new_block_40_struct_Node((p).clone(), FalseType) }));
        ({
            std_shared_ptr_Node_::__share_this_44_struct_Node(
                LvalueRef::bind(this.clone()),
                (p).clone(),
            )
        });
    }
}
impl std_shared_ptr_Node_ {
    pub fn constructor_8_2(
        this: Ptr<Self>,
        other: LvalueRef<Const<std_shared_ptr_Node_>>,
        mut p: Ptr<Node>,
    ) {
        let other = other.const_cast();
        field!(this, pointer_).write((p).clone());
        field!(this, block_).write(other.with(|__s| __s.block_.clone()));
        ({ std___control_block::acquire(this.with(|__s| __s.block_.clone())) });
    }
}
impl std_shared_ptr_Node_ {
    pub fn constructor_14_3(this: Ptr<Self>, other: LvalueRef<Const<std_weak_ptr_Node_>>) {
        let other = other.const_cast();
        field!(this, pointer_).write(other.with(|__s| __s.pointer_.clone()));
        field!(this, block_).write(other.with(|__s| __s.block_.clone()));
        if ({ std_weak_ptr_Node_::expired(LvalueRef::bind((other).clone())) }) {
            ::libcc2rs::throw(
                {
                    let __p = Ptr::alloc(<std_bad_weak_ptr as ZeroInitialization>::zero_init());
                    std_bad_weak_ptr::constructor_1(__p.clone());
                    __p
                },
                "bad_weak_ptr",
                [
                    ("St12bad_weak_ptr", |__p| Box::new(__p)),
                    ("St9exception", |__p| {
                        Box::new((__p).map_non_null(|__p| field_ptr!(__p, __base)))
                    }),
                ],
            );
        }
        ({ std___control_block::acquire(this.with(|__s| __s.block_.clone())) });
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(CppRecord)]
#[byte_size(16)]
pub struct std_shared_ptr_Node_ {
    #[offset(0)]
    #[byte_size(8)]
    pointer_: Ptr<Node>,
    #[offset(8)]
    #[byte_size(8)]
    block_: Ptr<std___control_block>,
}
impl std_shared_ptr_Node_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn swap(this: LvalueRef<Self>, other: LvalueRef<std_shared_ptr_Node_>) {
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
            temporary!(__tmp_0: Value<std_shared_ptr_Node_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                std_shared_ptr_Node_::swap(
                    LvalueRef::bind(temporary!(
                        __tmp_0 = Rc::new(RefCell::new(<std_shared_ptr_Node_>::default()))
                    )),
                    LvalueRef::bind((this).clone()),
                )
            })
        };
    }
    pub fn get(this: LvalueRef<Const<Self>>) -> Ptr<Node> {
        let this = this.const_cast();
        return this.with(|__s| __s.pointer_.clone());
    }
    pub fn operator_arrow(this: LvalueRef<Const<Self>>) -> Ptr<Node> {
        let this = this.const_cast();
        return this.with(|__s| __s.pointer_.clone());
    }
    pub fn use_count(this: LvalueRef<Const<Self>>) -> i64 {
        let this = this.const_cast();
        return if (this.with(|__s| __s.block_.clone())).is_null() {
            0_i64
        } else {
            this.with(|__s| __s.block_.clone()).with(|__s| __s.uses)
        };
    }
    pub fn to_bool(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return !((this.with(|__s| __s.pointer_.clone())).is_null());
    }
    fn __new_block_40_struct_Node(mut p: Ptr<Node>, _a1: FalseType) -> Ptr<std___control_block> {
        let _a1: Value<FalseType> = Rc::new(RefCell::new(_a1));
        const _: () = assert!(true, "!is_void<U>::value");;
        const _: () = assert!((24usize > 0_usize), "sizeof(U) > 0");;
        match ::libcc2rs::catch::<Ptr<std___control_block>>(&["..."], || {
            return ::libcc2rs::Flow::Return(
                ({
                    let __p =
                        Ptr::alloc(<std___pointer_block_Node_ as ZeroInitialization>::zero_init());
                    std___pointer_block_Node_::constructor_1(__p.clone(), (p).clone());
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
    fn __share_42_struct_Node_class_std_enable_shared_from_this_struct_Node_(
        this: LvalueRef<Self>,
        mut p: Ptr<Node>,
        _a1: FalseType,
        mut _a2: i32,
    ) {
        let this = this.as_pointer();
        let _a1: Value<FalseType> = Rc::new(RefCell::new(_a1));
        let mut base: Ptr<std_enable_shared_from_this_Node_> =
            ({ __shared_from_this_base_1((p).map_non_null(|__p| field_ptr!(__p, __base))) });
        if !((base).is_null()) {
            {
                temporary!(__tmp_1: Value<std_shared_ptr_Node_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                ({
                    temporary!(
                        __tmp_1,
                        std_shared_ptr_Node_::constructor_8_2(
                            __tmp_1.as_pointer(),
                            LvalueRef::bind((this).clone()),
                            (p).clone()
                        )
                    );
                    std_enable_shared_from_this_Node_::__share_5_struct_Node(
                        LvalueRef::bind((base).clone()),
                        LvalueRef::bind(__tmp_1.as_pointer()),
                    )
                })
            };
        }
    }
    fn __share_this_44_struct_Node(this: LvalueRef<Self>, mut p: Ptr<Node>) {
        let this = this.as_pointer();
        ({
            std_shared_ptr_Node_::__share_42_struct_Node_class_std_enable_shared_from_this_struct_Node_ ( LvalueRef::bind(this.clone()) , (p ).clone() , FalseType , 0 , )
        });
    }
}
impl Destructible for std_shared_ptr_Node_ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        ({ std___control_block::release(this.with(|__s| __s.block_.clone())) });
    }
}
impl Default for std_shared_ptr_Node_ {
    fn default() -> Self {
        {
            std_shared_ptr_Node_ {
                pointer_: Ptr::<Node>::null(),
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
pub struct std_shared_ptr_const_Node_ {
    #[offset(0)]
    #[byte_size(8)]
    pointer_: Ptr<Node>,
    #[offset(8)]
    #[byte_size(8)]
    block_: Ptr<std___control_block>,
}
impl std_shared_ptr_const_Node_ {}
impl std_shared_ptr_int_ {
    pub fn constructor_4_1(this: Ptr<Self>, mut p: Ptr<i32>, deleter: FnPtr<fn(Ptr<i32>)>) {
        let deleter: Value<FnPtr<fn(Ptr<i32>)>> = Rc::new(RefCell::new(deleter));
        field!(this, pointer_).write((p).clone());
        field!(this, block_).write(({ let __p = Ptr::alloc(<std___deleter_block_int_ptr___lambda_at_smart_pointer_deleters_cpp_38_40__  as ZeroInitialization>::zero_init()); std___deleter_block_int_ptr___lambda_at_smart_pointer_deleters_cpp_38_40__::constructor_1(__p.clone(), (p ).clone() , LvalueRef::bind(deleter .as_pointer() )) ;
__p } ).map_non_null(|__p| field_ptr!(__p, __base)) );
        ({ std_shared_ptr_int_::__share_this_44_int(LvalueRef::bind(this.clone()), (p).clone()) });
    }
}
impl std_shared_ptr_int_ {
    pub fn constructor_4_2(this: Ptr<Self>, mut p: Ptr<i32>, deleter: FnPtr<fn(Ptr<i32>)>) {
        let deleter: Value<FnPtr<fn(Ptr<i32>)>> = Rc::new(RefCell::new(deleter));
        field!(this, pointer_).write((p).clone());
        field!(this, block_).write(({ let __p = Ptr::alloc(<std___deleter_block_int_ptr__void__ptr__int_ptr__  as ZeroInitialization>::zero_init()); std___deleter_block_int_ptr__void__ptr__int_ptr__::constructor_1(__p.clone(), (p ).clone() , LvalueRef::bind(deleter .as_pointer() )) ;
__p } ).map_non_null(|__p| field_ptr!(__p, __base)) );
        ({ std_shared_ptr_int_::__share_this_44_int(LvalueRef::bind(this.clone()), (p).clone()) });
    }
}
impl std_shared_ptr_int_ {
    pub fn constructor_8_3(
        this: Ptr<Self>,
        other: LvalueRef<Const<std_shared_ptr_Der_>>,
        mut p: Ptr<i32>,
    ) {
        let other = other.const_cast();
        field!(this, pointer_).write((p).clone());
        field!(this, block_).write(other.with(|__s| __s.block_.clone()));
        ({ std___control_block::acquire(this.with(|__s| __s.block_.clone())) });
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
    pub fn constructor_10(this: Ptr<Self>, other: LvalueRef<Const<std_shared_ptr_int_>>) {
        let other = other.const_cast();
        field!(this, pointer_).write(other.with(|__s| __s.pointer_.clone()));
        field!(this, block_).write(other.with(|__s| __s.block_.clone()));
        ({ std___control_block::acquire(this.with(|__s| __s.block_.clone())) });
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
        return LvalueRef::bind(this.with(|__s| __s.pointer_.clone()));
    }
    pub fn use_count(this: LvalueRef<Const<Self>>) -> i64 {
        let this = this.const_cast();
        return if (this.with(|__s| __s.block_.clone())).is_null() {
            0_i64
        } else {
            this.with(|__s| __s.block_.clone()).with(|__s| __s.uses)
        };
    }
    pub fn reset_27_int_void__ptr__int_ptr__void(
        this: LvalueRef<Self>,
        mut p: Ptr<i32>,
        mut deleter: FnPtr<fn(Ptr<i32>)>,
    ) {
        let this = this.as_pointer();
        {
            temporary!(__tmp_2: Value<std_shared_ptr_int_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                std_shared_ptr_int_::swap(
                    LvalueRef::bind(temporary!(
                        __tmp_2,
                        std_shared_ptr_int_::constructor_4_2(
                            __tmp_2.as_pointer(),
                            (p).clone(),
                            (deleter).clone()
                        )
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
impl std_shared_ptr_Base_ {
    pub fn constructor_8_1(
        this: Ptr<Self>,
        other: LvalueRef<Const<std_shared_ptr_const_Base_>>,
        mut p: Ptr<Base>,
    ) {
        let other = other.const_cast();
        field!(this, pointer_).write((p).clone());
        field!(this, block_).write(other.with(|__s| __s.block_.clone()));
        ({ std___control_block::acquire(this.with(|__s| __s.block_.clone())) });
    }
}
impl std_shared_ptr_Base_ {
    pub fn constructor_13_2(this: Ptr<Self>, other: RvalueRef<std_shared_ptr_Der_>) {
        let other = other.as_pointer();
        field!(this, pointer_).write(
            (other.with(|__s| __s.pointer_.clone())).map_non_null(|__p| field_ptr!(__p, __base)),
        );
        field!(this, block_).write(other.with(|__s| __s.block_.clone()));
        field!(other, pointer_).write(Ptr::<Der>::null());
        field!(other, block_).write(Ptr::<std___control_block>::null());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(CppRecord)]
#[byte_size(16)]
pub struct std_shared_ptr_Base_ {
    #[offset(0)]
    #[byte_size(8)]
    pointer_: Ptr<Base>,
    #[offset(8)]
    #[byte_size(8)]
    block_: Ptr<std___control_block>,
}
impl std_shared_ptr_Base_ {
    pub fn get(this: LvalueRef<Const<Self>>) -> Ptr<Base> {
        let this = this.const_cast();
        return this.with(|__s| __s.pointer_.clone());
    }
    pub fn operator_arrow(this: LvalueRef<Const<Self>>) -> Ptr<Base> {
        let this = this.const_cast();
        return this.with(|__s| __s.pointer_.clone());
    }
    pub fn use_count(this: LvalueRef<Const<Self>>) -> i64 {
        let this = this.const_cast();
        return if (this.with(|__s| __s.block_.clone())).is_null() {
            0_i64
        } else {
            this.with(|__s| __s.block_.clone()).with(|__s| __s.uses)
        };
    }
}
impl Destructible for std_shared_ptr_Base_ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        ({ std___control_block::release(this.with(|__s| __s.block_.clone())) });
    }
}
impl std_shared_ptr_Der_ {
    pub fn constructor_3_1(this: Ptr<Self>, mut p: Ptr<Der>) {
        field!(this, pointer_).write((p).clone());
        field!(this, block_)
            .write(({ std_shared_ptr_Der_::__new_block_40_struct_Der((p).clone(), FalseType) }));
        ({
            std_shared_ptr_Der_::__share_this_44_struct_Der(
                LvalueRef::bind(this.clone()),
                (p).clone(),
            )
        });
    }
}
impl std_shared_ptr_Der_ {
    pub fn constructor_8_2(
        this: Ptr<Self>,
        other: LvalueRef<Const<std_shared_ptr_Base_>>,
        mut p: Ptr<Der>,
    ) {
        let other = other.const_cast();
        field!(this, pointer_).write((p).clone());
        field!(this, block_).write(other.with(|__s| __s.block_.clone()));
        ({ std___control_block::acquire(this.with(|__s| __s.block_.clone())) });
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(CppRecord)]
#[byte_size(16)]
pub struct std_shared_ptr_Der_ {
    #[offset(0)]
    #[byte_size(8)]
    pointer_: Ptr<Der>,
    #[offset(8)]
    #[byte_size(8)]
    block_: Ptr<std___control_block>,
}
impl std_shared_ptr_Der_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn operator_arrow(this: LvalueRef<Const<Self>>) -> Ptr<Der> {
        let this = this.const_cast();
        return this.with(|__s| __s.pointer_.clone());
    }
    fn __new_block_40_struct_Der(mut p: Ptr<Der>, _a1: FalseType) -> Ptr<std___control_block> {
        let _a1: Value<FalseType> = Rc::new(RefCell::new(_a1));
        const _: () = assert!(true, "!is_void<U>::value");;
        const _: () = assert!((16usize > 0_usize), "sizeof(U) > 0");;
        match ::libcc2rs::catch::<Ptr<std___control_block>>(&["..."], || {
            return ::libcc2rs::Flow::Return(
                ({
                    let __p =
                        Ptr::alloc(<std___pointer_block_Der_ as ZeroInitialization>::zero_init());
                    std___pointer_block_Der_::constructor_1(__p.clone(), (p).clone());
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
    fn __share_43_struct_Der_struct_std_integral_constant__Bool__false_(
        this: LvalueRef<Self>,
        mut _a0: Ptr<Der>,
        _a1: FalseType,
        mut _a2: i64,
    ) {
        let this = this.as_pointer();
        let _a1: Value<FalseType> = Rc::new(RefCell::new(_a1));
    }
    fn __share_this_44_struct_Der(this: LvalueRef<Self>, mut p: Ptr<Der>) {
        let this = this.as_pointer();
        ({
            std_shared_ptr_Der_::__share_43_struct_Der_struct_std_integral_constant__Bool__false_(
                LvalueRef::bind(this.clone()),
                (p).clone(),
                FalseType,
                0_i64,
            )
        });
    }
}
impl Destructible for std_shared_ptr_Der_ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        ({ std___control_block::release(this.with(|__s| __s.block_.clone())) });
    }
}
impl Default for std_shared_ptr_Der_ {
    fn default() -> Self {
        {
            std_shared_ptr_Der_ {
                pointer_: Ptr::<Der>::null(),
                block_: Ptr::<std___control_block>::null(),
            }
        }
    }
}
impl std_shared_ptr_const_Base_ {
    pub fn constructor_11_1(this: Ptr<Self>, other: LvalueRef<Const<std_shared_ptr_Base_>>) {
        let other = other.const_cast();
        field!(this, pointer_).write(other.with(|__s| __s.pointer_.clone()));
        field!(this, block_).write(other.with(|__s| __s.block_.clone()));
        ({ std___control_block::acquire(this.with(|__s| __s.block_.clone())) });
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(CppRecord)]
#[byte_size(16)]
pub struct std_shared_ptr_const_Base_ {
    #[offset(0)]
    #[byte_size(8)]
    pointer_: Ptr<Base>,
    #[offset(8)]
    #[byte_size(8)]
    block_: Ptr<std___control_block>,
}
impl std_shared_ptr_const_Base_ {
    pub fn get(this: LvalueRef<Const<Self>>) -> Ptr<Base> {
        let this = this.const_cast();
        return this.with(|__s| __s.pointer_.clone());
    }
}
impl Destructible for std_shared_ptr_const_Base_ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        ({ std___control_block::release(this.with(|__s| __s.block_.clone())) });
    }
}
impl std_shared_ptr_intarrarr_ {
    pub fn constructor_3_1(this: Ptr<Self>, mut p: Ptr<i32>) {
        field!(this, pointer_).write((p).clone());
        field!(this, block_)
            .write(({ std_shared_ptr_intarrarr_::__new_block_41_int((p).clone(), TrueType) }));
        ({
            std_shared_ptr_intarrarr_::__share_this_44_int(
                LvalueRef::bind(this.clone()),
                (p).clone(),
            )
        });
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(CppRecord)]
#[byte_size(16)]
pub struct std_shared_ptr_intarrarr_ {
    #[offset(0)]
    #[byte_size(8)]
    pointer_: Ptr<i32>,
    #[offset(8)]
    #[byte_size(8)]
    block_: Ptr<std___control_block>,
}
impl std_shared_ptr_intarrarr_ {
    pub fn operator_index_32_int(this: LvalueRef<Const<Self>>, mut i: isize) -> LvalueRef<i32> {
        let this = this.const_cast();
        return LvalueRef::bind(this.with(|__s| __s.pointer_.clone()).offset((i) as isize));
    }
    fn __new_block_41_int(mut p: Ptr<i32>, _a1: TrueType) -> Ptr<std___control_block> {
        let _a1: Value<TrueType> = Rc::new(RefCell::new(_a1));
        match ::libcc2rs::catch::<Ptr<std___control_block>>(&["..."], || {
            return ::libcc2rs::Flow::Return(
                ({
                    let __p =
                        Ptr::alloc(<std___array_block_int_ as ZeroInitialization>::zero_init());
                    std___array_block_int_::constructor_1(__p.clone(), (p).clone());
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
    fn __share_43_int_struct_std_integral_constant__Bool__true_(
        this: LvalueRef<Self>,
        mut _a0: Ptr<i32>,
        _a1: TrueType,
        mut _a2: i64,
    ) {
        let this = this.as_pointer();
        let _a1: Value<TrueType> = Rc::new(RefCell::new(_a1));
    }
    fn __share_this_44_int(this: LvalueRef<Self>, mut p: Ptr<i32>) {
        let this = this.as_pointer();
        ({
            std_shared_ptr_intarrarr_::__share_43_int_struct_std_integral_constant__Bool__true_(
                LvalueRef::bind(this.clone()),
                (p).clone(),
                TrueType,
                0_i64,
            )
        });
    }
}
impl Destructible for std_shared_ptr_intarrarr_ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        ({ std___control_block::release(this.with(|__s| __s.block_.clone())) });
    }
}
impl std_shared_ptr_void_ {
    pub fn constructor_13_1(this: Ptr<Self>, other: RvalueRef<std_shared_ptr_Der_>) {
        let other = other.as_pointer();
        field!(this, pointer_).write((other.with(|__s| __s.pointer_.clone())).to_any());
        field!(this, block_).write(other.with(|__s| __s.block_.clone()));
        field!(other, pointer_).write(Ptr::<Der>::null());
        field!(other, block_).write(Ptr::<std___control_block>::null());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(CppRecord)]
#[byte_size(16)]
pub struct std_shared_ptr_void_ {
    #[offset(0)]
    #[byte_size(8)]
    pointer_: AnyPtr,
    #[offset(8)]
    #[byte_size(8)]
    block_: Ptr<std___control_block>,
}
impl std_shared_ptr_void_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn swap(this: LvalueRef<Self>, other: LvalueRef<std_shared_ptr_void_>) {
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
            temporary!(__tmp_3: Value<std_shared_ptr_void_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                std_shared_ptr_void_::swap(
                    LvalueRef::bind(temporary!(
                        __tmp_3 = Rc::new(RefCell::new(<std_shared_ptr_void_>::default()))
                    )),
                    LvalueRef::bind((this).clone()),
                )
            })
        };
    }
}
impl Destructible for std_shared_ptr_void_ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        ({ std___control_block::release(this.with(|__s| __s.block_.clone())) });
    }
}
impl Default for std_shared_ptr_void_ {
    fn default() -> Self {
        {
            std_shared_ptr_void_ {
                pointer_: AnyPtr::default(),
                block_: Ptr::<std___control_block>::null(),
            }
        }
    }
}
impl std_weak_ptr_Node_ {
    pub fn constructor_4_1(this: Ptr<Self>, other: LvalueRef<Const<std_shared_ptr_Node_>>) {
        let other = other.const_cast();
        field!(this, pointer_).write(other.with(|__s| __s.pointer_.clone()));
        field!(this, block_).write(other.with(|__s| __s.block_.clone()));
        ({ std___control_block::acquire_weak(this.with(|__s| __s.block_.clone())) });
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord)]
#[byte_size(16)]
pub struct std_weak_ptr_Node_ {
    #[offset(0)]
    #[byte_size(8)]
    pointer_: Ptr<Node>,
    #[offset(8)]
    #[byte_size(8)]
    block_: Ptr<std___control_block>,
}
impl std_weak_ptr_Node_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn swap(this: LvalueRef<Self>, other: LvalueRef<std_weak_ptr_Node_>) {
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
    pub fn use_count(this: LvalueRef<Const<Self>>) -> i64 {
        let this = this.const_cast();
        return if (this.with(|__s| __s.block_.clone())).is_null() {
            0_i64
        } else {
            this.with(|__s| __s.block_.clone()).with(|__s| __s.uses)
        };
    }
    pub fn expired(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return (({ std_weak_ptr_Node_::use_count(LvalueRef::bind(this.clone())) }) == 0_i64);
    }
    pub fn lock(this: LvalueRef<Const<Self>>, __return: Ptr<std_shared_ptr_Node_>) {
        let this = this.const_cast();
        if ({ std_weak_ptr_Node_::expired(LvalueRef::bind(this.clone())) }) {
            (__return.clone()).write(<std_shared_ptr_Node_>::default());
        } else {
            std_shared_ptr_Node_::constructor_14_3(
                __return.clone(),
                LvalueRef::bind((this).clone()),
            );
        };
        return;
    }
    pub fn operator_assign_10_struct_Node_void(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_shared_ptr_Node_>>,
    ) -> LvalueRef<std_weak_ptr_Node_> {
        let this = this.as_pointer();
        let other = other.const_cast();
        {
            temporary!(__tmp_4: Value<std_weak_ptr_Node_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                std_weak_ptr_Node_::swap(
                    LvalueRef::bind(temporary!(
                        __tmp_4,
                        std_weak_ptr_Node_::constructor_4_1(
                            __tmp_4.as_pointer(),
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
impl Destructible for std_weak_ptr_Node_ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        ({ std___control_block::release_weak(this.with(|__s| __s.block_.clone())) });
    }
}
impl Default for std_weak_ptr_Node_ {
    fn default() -> Self {
        {
            std_weak_ptr_Node_ {
                pointer_: Ptr::<Node>::null(),
                block_: Ptr::<std___control_block>::null(),
            }
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord)]
#[byte_size(16)]
pub struct std_weak_ptr_const_Node_ {
    #[offset(0)]
    #[byte_size(8)]
    pointer_: Ptr<Node>,
    #[offset(8)]
    #[byte_size(8)]
    block_: Ptr<std___control_block>,
}
impl std_weak_ptr_const_Node_ {}
pub fn __shared_from_this_base_1(
    mut base: Ptr<std_enable_shared_from_this_Node_>,
) -> Ptr<std_enable_shared_from_this_Node_> {
    return base;
}
#[derive(TypeTraits, CppRecord, MoveAssignable)]
#[byte_size(16)]
pub struct std_enable_shared_from_this_Node_ {
    #[offset(0)]
    #[byte_size(16)]
    weak_this_: std_weak_ptr_Node_,
}
impl std_enable_shared_from_this_Node_ {
    pub fn shared_from_this_1(this: LvalueRef<Self>, __return: Ptr<std_shared_ptr_Node_>) {
        let this = this.as_pointer();
        std_shared_ptr_Node_::constructor_14_3(
            __return.clone(),
            LvalueRef::bind(field_ptr!(this, weak_this_)),
        );
        return;
    }
    fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<std_enable_shared_from_this_Node_>>) {
        let _a0 = _a0.const_cast();
        field!(this, weak_this_).write(<std_weak_ptr_Node_>::default());
    }
    pub fn __share_5_struct_Node(
        this: LvalueRef<Const<Self>>,
        p: LvalueRef<Const<std_shared_ptr_Node_>>,
    ) {
        let this = this.const_cast();
        let p = p.const_cast();
        if ({ std_weak_ptr_Node_::expired(LvalueRef::bind(field_ptr!(this, weak_this_))) }) {
            std_weak_ptr_Node_::operator_assign_10_struct_Node_void(
                LvalueRef::bind(field_ptr!(this, weak_this_)),
                LvalueRef::bind((p).clone()),
            );
        }
    }
}
impl CopyAssignable for std_enable_shared_from_this_Node_ {
    fn copy_assign(
        this: LvalueRef<Self>,
        _a0: LvalueRef<Const<std_enable_shared_from_this_Node_>>,
    ) -> LvalueRef<std_enable_shared_from_this_Node_> {
        let this = this.as_pointer();
        let _a0 = _a0.const_cast();
        return LvalueRef::bind((this).clone());
    }
}
impl Destructible for std_enable_shared_from_this_Node_ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, weak_this_)));
    }
}
impl Default for std_enable_shared_from_this_Node_ {
    fn default() -> Self {
        {
            std_enable_shared_from_this_Node_ {
                weak_this_: <std_weak_ptr_Node_>::default(),
            }
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
#[byte_size(8)]
pub struct std_bad_weak_ptr {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std_exception,
}
impl std_bad_weak_ptr {
    const __VTABLE_0: std_exception_VTable = std_exception_VTable {
        __type: TypeInfo::of::<std_bad_weak_ptr>(c"St12bad_weak_ptr"),
        __cast: |__this, __type| {
            let __p = (__this)
                .derived_ptr::<std_bad_weak_ptr>(offset_of_field!(std_bad_weak_ptr, __base));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<std_bad_weak_ptr>() {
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
                .derived_ptr::<std_bad_weak_ptr>(offset_of_field!(std_bad_weak_ptr, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = (__this)
                .derived_ptr::<std_bad_weak_ptr>(offset_of_field!(std_bad_weak_ptr, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        what: |__this| {
            std_bad_weak_ptr::what(LvalueRef::bind(
                (__this.const_cast())
                    .derived_ptr::<std_bad_weak_ptr>(offset_of_field!(std_bad_weak_ptr, __base)),
            ))
        },
    };
    pub fn what_virtual(this: LvalueRef<Const<std_bad_weak_ptr>>) -> Ptr<i8> {
        std_exception::what_virtual(LvalueRef::bind(
            (this.const_cast()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
}
impl Upcast<std_exception> for std_bad_weak_ptr {
    fn upcast(__p: Ptr<std_bad_weak_ptr>) -> Ptr<std_exception> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std_bad_weak_ptr> for std_exception {
    fn downcast(__p: Ptr<std_exception>) -> Ptr<std_bad_weak_ptr> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std_bad_weak_ptr>(offset_of_field!(std_bad_weak_ptr, __base))
        })
    }
}
impl Polymorphic for std_bad_weak_ptr {
    fn dynamic_cast<__D: 'static>(__p: Ptr<std_bad_weak_ptr>) -> Ptr<__D> {
        if __p.is_null() {
            return Ptr::null();
        }
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__cast;
        __f(__p.clone(), ::std::any::TypeId::of::<__D>())
            .map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap())
    }
}
impl std_bad_weak_ptr {
    fn delete_virtual(__p: Ptr<std_bad_weak_ptr>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std_bad_weak_ptr {
    fn destroy_virtual(this: LvalueRef<std_bad_weak_ptr>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std_bad_weak_ptr {
    pub fn what(this: LvalueRef<Const<Self>>) -> Ptr<i8> {
        let this = this.const_cast();
        return Ptr::<i8>::from_string_literal(b"bad_weak_ptr");
    }
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<std_bad_weak_ptr>>) {
        let _a0 = _a0.const_cast();
        std_exception::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(&std_bad_weak_ptr::__VTABLE_0));
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<std_bad_weak_ptr>) {
        let _a0 = _a0.as_pointer();
        std_exception::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(&std_bad_weak_ptr::__VTABLE_0));
    }
    pub fn constructor_1(this: Ptr<Self>) {
        std_exception::constructor_1(field_ptr!(this, __base));
        field!(field!(this, __base), __vptr).write(VPtr::new(&std_bad_weak_ptr::__VTABLE_0));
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
#[byte_size(32)]
pub struct std___pointer_block_Node_ {
    #[offset(0)]
    #[byte_size(24)]
    pub __base: std___control_block,
    #[offset(24)]
    #[byte_size(8)]
    pointer_: Ptr<Node>,
}
impl std___pointer_block_Node_ {
    const __VTABLE_0: std___control_block_VTable = std___control_block_VTable {
        __type: TypeInfo::of::<std___pointer_block_Node_>(c"St15__pointer_blockI4NodeE"),
        __cast: |__this, __type| {
            let __p = (__this).derived_ptr::<std___pointer_block_Node_>(offset_of_field!(
                std___pointer_block_Node_,
                __base
            ));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<std___pointer_block_Node_>() {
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
            let __p = (__this).derived_ptr::<std___pointer_block_Node_>(offset_of_field!(
                std___pointer_block_Node_,
                __base
            ));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = (__this).derived_ptr::<std___pointer_block_Node_>(offset_of_field!(
                std___pointer_block_Node_,
                __base
            ));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        dispose: |__this| {
            std___pointer_block_Node_::dispose(LvalueRef::bind(
                (__this.as_pointer()).derived_ptr::<std___pointer_block_Node_>(offset_of_field!(
                    std___pointer_block_Node_,
                    __base
                )),
            ))
        },
        deleter: |__this, __a0| {
            std___control_block::deleter(LvalueRef::bind(__this.as_pointer()), __a0)
        },
    };
    pub fn dispose_virtual(this: LvalueRef<std___pointer_block_Node_>) {
        std___control_block::dispose_virtual(LvalueRef::bind(
            (this.as_pointer()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
}
impl Upcast<std___control_block> for std___pointer_block_Node_ {
    fn upcast(__p: Ptr<std___pointer_block_Node_>) -> Ptr<std___control_block> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std___pointer_block_Node_> for std___control_block {
    fn downcast(__p: Ptr<std___control_block>) -> Ptr<std___pointer_block_Node_> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std___pointer_block_Node_>(offset_of_field!(
                std___pointer_block_Node_,
                __base
            ))
        })
    }
}
impl Polymorphic for std___pointer_block_Node_ {
    fn dynamic_cast<__D: 'static>(__p: Ptr<std___pointer_block_Node_>) -> Ptr<__D> {
        if __p.is_null() {
            return Ptr::null();
        }
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__cast;
        __f(__p.clone(), ::std::any::TypeId::of::<__D>())
            .map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap())
    }
}
impl std___pointer_block_Node_ {
    fn delete_virtual(__p: Ptr<std___pointer_block_Node_>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std___pointer_block_Node_ {
    fn destroy_virtual(this: LvalueRef<std___pointer_block_Node_>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std___pointer_block_Node_ {
    pub fn constructor_1(this: Ptr<Self>, mut p: Ptr<Node>) {
        std___control_block::constructor_1(field_ptr!(this, __base));
        field!(field!(this, __base), __vptr)
            .write(VPtr::new(&std___pointer_block_Node_::__VTABLE_0));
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
    pub fn constructor_3(this: Ptr<Self>, _a0: LvalueRef<Const<std___pointer_block_Node_>>) {
        let _a0 = _a0.const_cast();
        std___control_block::constructor_3(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr)
            .write(VPtr::new(&std___pointer_block_Node_::__VTABLE_0));
        field!(this, pointer_).write(_a0.with(|__s| __s.pointer_.clone()));
    }
    pub fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<std___pointer_block_Node_>) {
        let _a0 = _a0.as_pointer();
        std___control_block::constructor_3(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr)
            .write(VPtr::new(&std___pointer_block_Node_::__VTABLE_0));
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
pub struct std___pointer_block_Der_ {
    #[offset(0)]
    #[byte_size(24)]
    pub __base: std___control_block,
    #[offset(24)]
    #[byte_size(8)]
    pointer_: Ptr<Der>,
}
impl std___pointer_block_Der_ {
    const __VTABLE_0: std___control_block_VTable = std___control_block_VTable {
        __type: TypeInfo::of::<std___pointer_block_Der_>(c"St15__pointer_blockI3DerE"),
        __cast: |__this, __type| {
            let __p = (__this).derived_ptr::<std___pointer_block_Der_>(offset_of_field!(
                std___pointer_block_Der_,
                __base
            ));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<std___pointer_block_Der_>() {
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
            let __p = (__this).derived_ptr::<std___pointer_block_Der_>(offset_of_field!(
                std___pointer_block_Der_,
                __base
            ));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = (__this).derived_ptr::<std___pointer_block_Der_>(offset_of_field!(
                std___pointer_block_Der_,
                __base
            ));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        dispose: |__this| {
            std___pointer_block_Der_::dispose(LvalueRef::bind(
                (__this.as_pointer()).derived_ptr::<std___pointer_block_Der_>(offset_of_field!(
                    std___pointer_block_Der_,
                    __base
                )),
            ))
        },
        deleter: |__this, __a0| {
            std___control_block::deleter(LvalueRef::bind(__this.as_pointer()), __a0)
        },
    };
    pub fn dispose_virtual(this: LvalueRef<std___pointer_block_Der_>) {
        std___control_block::dispose_virtual(LvalueRef::bind(
            (this.as_pointer()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
}
impl Upcast<std___control_block> for std___pointer_block_Der_ {
    fn upcast(__p: Ptr<std___pointer_block_Der_>) -> Ptr<std___control_block> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std___pointer_block_Der_> for std___control_block {
    fn downcast(__p: Ptr<std___control_block>) -> Ptr<std___pointer_block_Der_> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std___pointer_block_Der_>(offset_of_field!(
                std___pointer_block_Der_,
                __base
            ))
        })
    }
}
impl Polymorphic for std___pointer_block_Der_ {
    fn dynamic_cast<__D: 'static>(__p: Ptr<std___pointer_block_Der_>) -> Ptr<__D> {
        if __p.is_null() {
            return Ptr::null();
        }
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__cast;
        __f(__p.clone(), ::std::any::TypeId::of::<__D>())
            .map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap())
    }
}
impl std___pointer_block_Der_ {
    fn delete_virtual(__p: Ptr<std___pointer_block_Der_>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std___pointer_block_Der_ {
    fn destroy_virtual(this: LvalueRef<std___pointer_block_Der_>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std___pointer_block_Der_ {
    pub fn constructor_1(this: Ptr<Self>, mut p: Ptr<Der>) {
        std___control_block::constructor_1(field_ptr!(this, __base));
        field!(field!(this, __base), __vptr)
            .write(VPtr::new(&std___pointer_block_Der_::__VTABLE_0));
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
    pub fn constructor_3(this: Ptr<Self>, _a0: LvalueRef<Const<std___pointer_block_Der_>>) {
        let _a0 = _a0.const_cast();
        std___control_block::constructor_3(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr)
            .write(VPtr::new(&std___pointer_block_Der_::__VTABLE_0));
        field!(this, pointer_).write(_a0.with(|__s| __s.pointer_.clone()));
    }
    pub fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<std___pointer_block_Der_>) {
        let _a0 = _a0.as_pointer();
        std___control_block::constructor_3(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr)
            .write(VPtr::new(&std___pointer_block_Der_::__VTABLE_0));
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
pub struct std___array_block_int_ {
    #[offset(0)]
    #[byte_size(24)]
    pub __base: std___control_block,
    #[offset(24)]
    #[byte_size(8)]
    pointer_: Ptr<i32>,
}
impl std___array_block_int_ {
    const __VTABLE_0: std___control_block_VTable = std___control_block_VTable {
        __type: TypeInfo::of::<std___array_block_int_>(c"St13__array_blockIiE"),
        __cast: |__this, __type| {
            let __p = (__this).derived_ptr::<std___array_block_int_>(offset_of_field!(
                std___array_block_int_,
                __base
            ));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<std___array_block_int_>() {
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
            let __p = (__this).derived_ptr::<std___array_block_int_>(offset_of_field!(
                std___array_block_int_,
                __base
            ));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = (__this).derived_ptr::<std___array_block_int_>(offset_of_field!(
                std___array_block_int_,
                __base
            ));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        dispose: |__this| {
            std___array_block_int_::dispose(LvalueRef::bind(
                (__this.as_pointer()).derived_ptr::<std___array_block_int_>(offset_of_field!(
                    std___array_block_int_,
                    __base
                )),
            ))
        },
        deleter: |__this, __a0| {
            std___control_block::deleter(LvalueRef::bind(__this.as_pointer()), __a0)
        },
    };
    pub fn dispose_virtual(this: LvalueRef<std___array_block_int_>) {
        std___control_block::dispose_virtual(LvalueRef::bind(
            (this.as_pointer()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
}
impl Upcast<std___control_block> for std___array_block_int_ {
    fn upcast(__p: Ptr<std___array_block_int_>) -> Ptr<std___control_block> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std___array_block_int_> for std___control_block {
    fn downcast(__p: Ptr<std___control_block>) -> Ptr<std___array_block_int_> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std___array_block_int_>(offset_of_field!(
                std___array_block_int_,
                __base
            ))
        })
    }
}
impl Polymorphic for std___array_block_int_ {
    fn dynamic_cast<__D: 'static>(__p: Ptr<std___array_block_int_>) -> Ptr<__D> {
        if __p.is_null() {
            return Ptr::null();
        }
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__cast;
        __f(__p.clone(), ::std::any::TypeId::of::<__D>())
            .map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap())
    }
}
impl std___array_block_int_ {
    fn delete_virtual(__p: Ptr<std___array_block_int_>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std___array_block_int_ {
    fn destroy_virtual(this: LvalueRef<std___array_block_int_>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std___array_block_int_ {
    pub fn constructor_1(this: Ptr<Self>, mut p: Ptr<i32>) {
        std___control_block::constructor_1(field_ptr!(this, __base));
        field!(field!(this, __base), __vptr).write(VPtr::new(&std___array_block_int_::__VTABLE_0));
        field!(this, pointer_).write((p).clone());
    }
    pub fn dispose(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        this.with(|__s| __s.pointer_.clone()).delete();
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: LvalueRef<Const<std___array_block_int_>>) {
        let _a0 = _a0.const_cast();
        std___control_block::constructor_3(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(&std___array_block_int_::__VTABLE_0));
        field!(this, pointer_).write(_a0.with(|__s| __s.pointer_.clone()));
    }
    pub fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<std___array_block_int_>) {
        let _a0 = _a0.as_pointer();
        std___control_block::constructor_3(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(&std___array_block_int_::__VTABLE_0));
        field!(this, pointer_).write({ (*_a0.upgrade().deref()).pointer_.clone() });
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
#[byte_size(40)]
pub struct std___deleter_block_int_ptr___lambda_at_smart_pointer_deleters_cpp_38_40__ {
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
impl std___deleter_block_int_ptr___lambda_at_smart_pointer_deleters_cpp_38_40__ {
    const __VTABLE_0: std___control_block_VTable = std___control_block_VTable {
        __type: TypeInfo::of::<
            std___deleter_block_int_ptr___lambda_at_smart_pointer_deleters_cpp_38_40__,
        >(c"St15__deleter_blockIPiZ4mainE3$_0E"),
        __cast: |__this, __type| {
            let __p = (__this).derived_ptr::<std___deleter_block_int_ptr___lambda_at_smart_pointer_deleters_cpp_38_40__>(offset_of_field!(std___deleter_block_int_ptr___lambda_at_smart_pointer_deleters_cpp_38_40__, __base));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type
                == ::std::any::TypeId::of::<
                    std___deleter_block_int_ptr___lambda_at_smart_pointer_deleters_cpp_38_40__,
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
            let __p = (__this).derived_ptr::<std___deleter_block_int_ptr___lambda_at_smart_pointer_deleters_cpp_38_40__>(offset_of_field!(std___deleter_block_int_ptr___lambda_at_smart_pointer_deleters_cpp_38_40__, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = (__this).derived_ptr::<std___deleter_block_int_ptr___lambda_at_smart_pointer_deleters_cpp_38_40__>(offset_of_field!(std___deleter_block_int_ptr___lambda_at_smart_pointer_deleters_cpp_38_40__, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        dispose: |__this| {
            std___deleter_block_int_ptr___lambda_at_smart_pointer_deleters_cpp_38_40__::dispose(LvalueRef::bind((__this.as_pointer()).derived_ptr::<std___deleter_block_int_ptr___lambda_at_smart_pointer_deleters_cpp_38_40__>(offset_of_field!(std___deleter_block_int_ptr___lambda_at_smart_pointer_deleters_cpp_38_40__, __base))), )
        },
        deleter: |__this, __a0| {
            std___deleter_block_int_ptr___lambda_at_smart_pointer_deleters_cpp_38_40__::deleter(LvalueRef::bind((__this.as_pointer()).derived_ptr::<std___deleter_block_int_ptr___lambda_at_smart_pointer_deleters_cpp_38_40__>(offset_of_field!(std___deleter_block_int_ptr___lambda_at_smart_pointer_deleters_cpp_38_40__, __base))), __a0,)
        },
    };
    pub fn dispose_virtual(
        this: LvalueRef<std___deleter_block_int_ptr___lambda_at_smart_pointer_deleters_cpp_38_40__>,
    ) {
        std___control_block::dispose_virtual(LvalueRef::bind(
            (this.as_pointer()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
    pub fn deleter_virtual(
        this: LvalueRef<std___deleter_block_int_ptr___lambda_at_smart_pointer_deleters_cpp_38_40__>,
        __a0: LvalueRef<Const<std_type_info>>,
    ) -> AnyPtr {
        std___control_block::deleter_virtual(
            LvalueRef::bind((this.as_pointer()).map_non_null(|__p| field_ptr!(__p, __base))),
            __a0,
        )
    }
}
impl Upcast<std___control_block>
    for std___deleter_block_int_ptr___lambda_at_smart_pointer_deleters_cpp_38_40__
{
    fn upcast(
        __p: Ptr<std___deleter_block_int_ptr___lambda_at_smart_pointer_deleters_cpp_38_40__>,
    ) -> Ptr<std___control_block> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std___deleter_block_int_ptr___lambda_at_smart_pointer_deleters_cpp_38_40__>
    for std___control_block
{
    fn downcast(
        __p: Ptr<std___control_block>,
    ) -> Ptr<std___deleter_block_int_ptr___lambda_at_smart_pointer_deleters_cpp_38_40__> {
        (__p).map_non_null(|__p| __p.derived_ptr::<std___deleter_block_int_ptr___lambda_at_smart_pointer_deleters_cpp_38_40__>(offset_of_field!(std___deleter_block_int_ptr___lambda_at_smart_pointer_deleters_cpp_38_40__, __base)))
    }
}
impl Polymorphic for std___deleter_block_int_ptr___lambda_at_smart_pointer_deleters_cpp_38_40__ {
    fn dynamic_cast<__D: 'static>(
        __p: Ptr<std___deleter_block_int_ptr___lambda_at_smart_pointer_deleters_cpp_38_40__>,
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
impl std___deleter_block_int_ptr___lambda_at_smart_pointer_deleters_cpp_38_40__ {
    fn delete_virtual(
        __p: Ptr<std___deleter_block_int_ptr___lambda_at_smart_pointer_deleters_cpp_38_40__>,
    ) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std___deleter_block_int_ptr___lambda_at_smart_pointer_deleters_cpp_38_40__ {
    fn destroy_virtual(
        this: LvalueRef<std___deleter_block_int_ptr___lambda_at_smart_pointer_deleters_cpp_38_40__>,
    ) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std___deleter_block_int_ptr___lambda_at_smart_pointer_deleters_cpp_38_40__ {
    pub fn constructor_1(
        this: Ptr<Self>,
        mut p: Ptr<i32>,
        deleter: LvalueRef<FnPtr<fn(Ptr<i32>)>>,
    ) {
        let deleter = deleter.as_pointer();
        std___control_block::constructor_1(field_ptr!(this, __base));
        field!(field!(this, __base), __vptr).write(VPtr::new(
            &std___deleter_block_int_ptr___lambda_at_smart_pointer_deleters_cpp_38_40__::__VTABLE_0,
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
                    ({ type_info_of_2(Ptr::<i8>::from_string_literal(b"Z4mainE3$_0")) })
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
        _a0: LvalueRef<
            Const<std___deleter_block_int_ptr___lambda_at_smart_pointer_deleters_cpp_38_40__>,
        >,
    ) {
        let _a0 = _a0.const_cast();
        std___control_block::constructor_3(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(
            &std___deleter_block_int_ptr___lambda_at_smart_pointer_deleters_cpp_38_40__::__VTABLE_0,
        ));
        field!(this, pointer_).write(_a0.with(|__s| __s.pointer_.clone()));
        field!(this, deleter_).write((*_a0.upgrade().deref()).deleter_.copy_from());
    }
    pub fn constructor_4(
        this: Ptr<Self>,
        _a0: RvalueRef<std___deleter_block_int_ptr___lambda_at_smart_pointer_deleters_cpp_38_40__>,
    ) {
        let _a0 = _a0.as_pointer();
        std___control_block::constructor_3(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(
            &std___deleter_block_int_ptr___lambda_at_smart_pointer_deleters_cpp_38_40__::__VTABLE_0,
        ));
        field!(this, pointer_).write({ (*_a0.upgrade().deref()).pointer_.clone() });
        field!(this, deleter_).write((*_a0.upgrade().deref()).deleter_.move_from());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
#[byte_size(40)]
pub struct std___deleter_block_int_ptr__void__ptr__int_ptr__ {
    #[offset(0)]
    #[byte_size(24)]
    pub __base: std___control_block,
    #[offset(24)]
    #[byte_size(8)]
    pointer_: Ptr<i32>,
    #[offset(32)]
    #[byte_size(8)]
    deleter_: FnPtr<fn(Ptr<i32>)>,
}
impl std___deleter_block_int_ptr__void__ptr__int_ptr__ {
    const __VTABLE_0: std___control_block_VTable = std___control_block_VTable {
        __type: TypeInfo::of::<std___deleter_block_int_ptr__void__ptr__int_ptr__>(
            c"St15__deleter_blockIPiPFvS0_EE",
        ),
        __cast: |__this, __type| {
            let __p = (__this).derived_ptr::<std___deleter_block_int_ptr__void__ptr__int_ptr__>(
                offset_of_field!(std___deleter_block_int_ptr__void__ptr__int_ptr__, __base),
            );
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type
                == ::std::any::TypeId::of::<std___deleter_block_int_ptr__void__ptr__int_ptr__>()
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
            let __p = (__this).derived_ptr::<std___deleter_block_int_ptr__void__ptr__int_ptr__>(
                offset_of_field!(std___deleter_block_int_ptr__void__ptr__int_ptr__, __base),
            );
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = (__this).derived_ptr::<std___deleter_block_int_ptr__void__ptr__int_ptr__>(
                offset_of_field!(std___deleter_block_int_ptr__void__ptr__int_ptr__, __base),
            );
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        dispose: |__this| {
            std___deleter_block_int_ptr__void__ptr__int_ptr__::dispose(LvalueRef::bind(
                (__this.as_pointer())
                    .derived_ptr::<std___deleter_block_int_ptr__void__ptr__int_ptr__>(
                        offset_of_field!(std___deleter_block_int_ptr__void__ptr__int_ptr__, __base),
                    ),
            ))
        },
        deleter: |__this, __a0| {
            std___deleter_block_int_ptr__void__ptr__int_ptr__::deleter(
                LvalueRef::bind(
                    (__this.as_pointer())
                        .derived_ptr::<std___deleter_block_int_ptr__void__ptr__int_ptr__>(
                            offset_of_field!(
                                std___deleter_block_int_ptr__void__ptr__int_ptr__,
                                __base
                            ),
                        ),
                ),
                __a0,
            )
        },
    };
    pub fn dispose_virtual(this: LvalueRef<std___deleter_block_int_ptr__void__ptr__int_ptr__>) {
        std___control_block::dispose_virtual(LvalueRef::bind(
            (this.as_pointer()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
    pub fn deleter_virtual(
        this: LvalueRef<std___deleter_block_int_ptr__void__ptr__int_ptr__>,
        __a0: LvalueRef<Const<std_type_info>>,
    ) -> AnyPtr {
        std___control_block::deleter_virtual(
            LvalueRef::bind((this.as_pointer()).map_non_null(|__p| field_ptr!(__p, __base))),
            __a0,
        )
    }
}
impl Upcast<std___control_block> for std___deleter_block_int_ptr__void__ptr__int_ptr__ {
    fn upcast(
        __p: Ptr<std___deleter_block_int_ptr__void__ptr__int_ptr__>,
    ) -> Ptr<std___control_block> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std___deleter_block_int_ptr__void__ptr__int_ptr__> for std___control_block {
    fn downcast(
        __p: Ptr<std___control_block>,
    ) -> Ptr<std___deleter_block_int_ptr__void__ptr__int_ptr__> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std___deleter_block_int_ptr__void__ptr__int_ptr__>(offset_of_field!(
                std___deleter_block_int_ptr__void__ptr__int_ptr__,
                __base
            ))
        })
    }
}
impl Polymorphic for std___deleter_block_int_ptr__void__ptr__int_ptr__ {
    fn dynamic_cast<__D: 'static>(
        __p: Ptr<std___deleter_block_int_ptr__void__ptr__int_ptr__>,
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
impl std___deleter_block_int_ptr__void__ptr__int_ptr__ {
    fn delete_virtual(__p: Ptr<std___deleter_block_int_ptr__void__ptr__int_ptr__>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std___deleter_block_int_ptr__void__ptr__int_ptr__ {
    fn destroy_virtual(this: LvalueRef<std___deleter_block_int_ptr__void__ptr__int_ptr__>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std___deleter_block_int_ptr__void__ptr__int_ptr__ {
    pub fn constructor_1(
        this: Ptr<Self>,
        mut p: Ptr<i32>,
        deleter: LvalueRef<FnPtr<fn(Ptr<i32>)>>,
    ) {
        let deleter = deleter.as_pointer();
        std___control_block::constructor_1(field_ptr!(this, __base));
        field!(field!(this, __base), __vptr).write(VPtr::new(
            &std___deleter_block_int_ptr__void__ptr__int_ptr__::__VTABLE_0,
        ));
        field!(this, pointer_).write((p).clone());
        field!(this, deleter_).write((deleter.read()));
    }
    pub fn dispose(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        ({
            this.with(|__s| __s.deleter_.clone())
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
                    ({ type_info_of_2(Ptr::<i8>::from_string_literal(b"PFvPiE")) }).const_cast(),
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
        _a0: LvalueRef<Const<std___deleter_block_int_ptr__void__ptr__int_ptr__>>,
    ) {
        let _a0 = _a0.const_cast();
        std___control_block::constructor_3(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(
            &std___deleter_block_int_ptr__void__ptr__int_ptr__::__VTABLE_0,
        ));
        field!(this, pointer_).write(_a0.with(|__s| __s.pointer_.clone()));
        field!(this, deleter_).write(_a0.with(|__s| __s.deleter_.clone()));
    }
    pub fn constructor_4(
        this: Ptr<Self>,
        _a0: RvalueRef<std___deleter_block_int_ptr__void__ptr__int_ptr__>,
    ) {
        let _a0 = _a0.as_pointer();
        std___control_block::constructor_3(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(
            &std___deleter_block_int_ptr__void__ptr__int_ptr__::__VTABLE_0,
        ));
        field!(this, pointer_).write({ (*_a0.upgrade().deref()).pointer_.clone() });
        field!(this, deleter_).write({ (*_a0.upgrade().deref()).deleter_.clone() });
    }
}
impl std_shared_ptr_Node_ {}
impl std_shared_ptr_Node_ {}
impl std_shared_ptr_Node_ {}
impl std_shared_ptr_int_ {}
impl std_shared_ptr_int_ {}
impl std_shared_ptr_int_ {}
impl std_shared_ptr_Base_ {}
impl std_shared_ptr_Base_ {}
impl std_shared_ptr_Der_ {}
impl std_shared_ptr_Der_ {}
impl std_shared_ptr_const_Base_ {}
impl std_shared_ptr_intarrarr_ {}
impl std_shared_ptr_void_ {}
impl std_weak_ptr_Node_ {}
pub fn make_shared_3(__return: Ptr<std_shared_ptr_Node_>, args: RvalueRef<i32>) {
    let args = args.as_pointer();
    let mut p: Ptr<Node> = {
        let __p = Ptr::alloc(<Node as ZeroInitialization>::zero_init());
        Node::constructor_1(__p.clone(), (args.read()));
        __p
    };
    std_shared_ptr_Node_::constructor_3_1(__return.clone(), (p).clone());
    return;
}
pub fn make_shared_4(__return: Ptr<std_shared_ptr_Der_>) {
    let mut p: Ptr<Der> = {
        let __p = Ptr::alloc(<Der as ZeroInitialization>::zero_init());
        Der::constructor_1(__p.clone());
        __p
    };
    std_shared_ptr_Der_::constructor_3_1(__return.clone(), (p).clone());
    return;
}
pub fn static_pointer_cast_5(
    __return: Ptr<std_shared_ptr_Der_>,
    p: LvalueRef<Const<std_shared_ptr_Base_>>,
) {
    let p = p.const_cast();
    std_shared_ptr_Der_::constructor_8_2(
        __return.clone(),
        LvalueRef::bind((p).clone()),
        ({ std_shared_ptr_Base_::get(LvalueRef::bind((p).clone())) })
            .map_non_null(|__p| __p.derived_ptr::<Der>(offset_of_field!(Der, __base))),
    );
    return;
}
pub fn const_pointer_cast_6(
    __return: Ptr<std_shared_ptr_Base_>,
    p: LvalueRef<Const<std_shared_ptr_const_Base_>>,
) {
    let p = p.const_cast();
    std_shared_ptr_Base_::constructor_8_1(
        __return.clone(),
        LvalueRef::bind((p).clone()),
        ({ std_shared_ptr_const_Base_::get(LvalueRef::bind((p).clone())) }),
    );
    return;
}
pub fn dynamic_pointer_cast_7(
    __return: Ptr<std_shared_ptr_Der_>,
    p: LvalueRef<Const<std_shared_ptr_Base_>>,
) {
    let p = p.const_cast();
    let mut result: Ptr<Der> = {
        let __p = ({ std_shared_ptr_Base_::get(LvalueRef::bind((p).clone())) });
        if __p.is_null() {
            Ptr::<Der>::null()
        } else {
            let __p = __p.clone();
            let __f = __p.with(|__s| __s.__vptr).get().__cast;
            __f(__p.clone(), ::std::any::TypeId::of::<Der>())
                .map_or(Ptr::<Der>::null(), |__r| *__r.downcast().unwrap())
        }
    };
    if (result).is_null() {
        __return.write(<std_shared_ptr_Der_>::default());
        return;
    }
    std_shared_ptr_Der_::constructor_8_2(
        __return.clone(),
        LvalueRef::bind((p).clone()),
        (result).clone(),
    );
    return;
}
pub fn operator_eq_8(
    a: LvalueRef<Const<std_shared_ptr_Node_>>,
    b: LvalueRef<Const<std_shared_ptr_Node_>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return ({ ({ std_shared_ptr_Node_::get(LvalueRef::bind((a).clone())) }) } == {
        ({ std_shared_ptr_Node_::get(LvalueRef::bind((b).clone())) })
    });
}
pub fn operator_eq_9(p: LvalueRef<Const<std_shared_ptr_Node_>>, mut _a1: AnyPtr) -> bool {
    let p = p.const_cast();
    return !({ std_shared_ptr_Node_::to_bool(LvalueRef::bind((p).clone())) });
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(24)]
pub struct Node {
    #[offset(0)]
    #[byte_size(16)]
    pub __base: std_enable_shared_from_this_Node_,
    #[offset(16)]
    pub v: i32,
}
impl Upcast<std_enable_shared_from_this_Node_> for Node {
    fn upcast(__p: Ptr<Node>) -> Ptr<std_enable_shared_from_this_Node_> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<Node> for std_enable_shared_from_this_Node_ {
    fn downcast(__p: Ptr<std_enable_shared_from_this_Node_>) -> Ptr<Node> {
        (__p).map_non_null(|__p| __p.derived_ptr::<Node>(offset_of_field!(Node, __base)))
    }
}
impl Node {
    pub fn constructor_1(this: Ptr<Self>, mut v: i32) {
        field!(this, __base).write(<std_enable_shared_from_this_Node_>::default());
        field!(this, v).write(v);
    }
    pub fn self_(this: LvalueRef<Self>, __return: Ptr<std_shared_ptr_Node_>) {
        let this = this.as_pointer();
        ({
            std_enable_shared_from_this_Node_::shared_from_this_1(
                LvalueRef::bind(field_ptr!(this, __base)),
                __return.clone(),
            )
        });
        return;
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: LvalueRef<Const<Node>>) {
        let _a0 = _a0.const_cast();
        std_enable_shared_from_this_Node_::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(this, v).write(_a0.with(|__s| __s.v));
    }
}
impl Destructible for Node {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        printf!(b"~%d\n", this.with(|__s| __s.v));
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(8)]
pub struct Base {
    #[offset(0)]
    #[byte_size(8)]
    pub __vptr: VPtr<Base_VTable>,
}
pub struct Base_VTable {
    pub __type: TypeInfo,
    pub __cast: fn(Ptr<Base>, ::std::any::TypeId) -> Option<Box<dyn ::std::any::Any>>,
    pub __delete: fn(Ptr<Base>),
    pub __destroy: fn(Ptr<Base>),
    pub f: fn(LvalueRef<Const<Base>>) -> i32,
}
impl Base {
    const __VTABLE_0: Base_VTable = Base_VTable {
        __type: TypeInfo::of::<Base>(c"4Base"),
        __cast: |__this, __type| {
            let __p = __this;
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<Base>() {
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
        f: |__this| Base::f(LvalueRef::bind(__this.const_cast())),
    };
    pub fn f_virtual(this: LvalueRef<Const<Base>>) -> i32 {
        let __f = this.const_cast().with(|__s| __s.__vptr).get().f;
        __f(this)
    }
}
impl Polymorphic for Base {
    fn dynamic_cast<__D: 'static>(__p: Ptr<Base>) -> Ptr<__D> {
        if __p.is_null() {
            return Ptr::null();
        }
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__cast;
        __f(__p.clone(), ::std::any::TypeId::of::<__D>())
            .map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap())
    }
}
impl Base {
    fn delete_virtual(__p: Ptr<Base>) {
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl Base {
    fn destroy_virtual(this: LvalueRef<Base>) {
        let __p = this.as_pointer();
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl Base {
    pub fn f(this: LvalueRef<Const<Self>>) -> i32 {
        let this = this.const_cast();
        return 1;
    }
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<Base>>) {
        let _a0 = _a0.const_cast();
        field!(this, __vptr).write(VPtr::new(&Base::__VTABLE_0));
    }
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, __vptr).write(VPtr::new(&Base::__VTABLE_0));
    }
}
impl Destructible for Base {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        field!(this, __vptr).write(VPtr::new(&Base::__VTABLE_0));
        printf!(b"~Base\n");
    }
    fn delete_object(this: Ptr<Self>) {
        Self::delete_virtual(this)
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(16)]
pub struct Der {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: Base,
    #[offset(8)]
    pub x: i32,
}
impl Der {
    const __VTABLE_0: Base_VTable = Base_VTable {
        __type: TypeInfo::of::<Der>(c"3Der"),
        __cast: |__this, __type| {
            let __p = (__this).derived_ptr::<Der>(offset_of_field!(Der, __base));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<Der>() {
                return Some(Box::new(__p.clone()));
            }
            if __type == ::std::any::TypeId::of::<Base>() {
                return Some(Box::new(
                    (__p).map_non_null(|__p| field_ptr!(__p, __base)).clone(),
                ));
            }
            None
        },
        __delete: |__this| {
            let __p = (__this).derived_ptr::<Der>(offset_of_field!(Der, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = (__this).derived_ptr::<Der>(offset_of_field!(Der, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        f: |__this| {
            Der::f(LvalueRef::bind(
                (__this.const_cast()).derived_ptr::<Der>(offset_of_field!(Der, __base)),
            ))
        },
    };
    pub fn f_virtual(this: LvalueRef<Const<Der>>) -> i32 {
        Base::f_virtual(LvalueRef::bind(
            (this.const_cast()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
}
impl Upcast<Base> for Der {
    fn upcast(__p: Ptr<Der>) -> Ptr<Base> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<Der> for Base {
    fn downcast(__p: Ptr<Base>) -> Ptr<Der> {
        (__p).map_non_null(|__p| __p.derived_ptr::<Der>(offset_of_field!(Der, __base)))
    }
}
impl Polymorphic for Der {
    fn dynamic_cast<__D: 'static>(__p: Ptr<Der>) -> Ptr<__D> {
        if __p.is_null() {
            return Ptr::null();
        }
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__cast;
        __f(__p.clone(), ::std::any::TypeId::of::<__D>())
            .map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap())
    }
}
impl Der {
    fn delete_virtual(__p: Ptr<Der>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl Der {
    fn destroy_virtual(this: LvalueRef<Der>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl Der {
    pub fn f(this: LvalueRef<Const<Self>>) -> i32 {
        let this = this.const_cast();
        return this.with(|__s| __s.x);
    }
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<Der>>) {
        let _a0 = _a0.const_cast();
        Base::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(&Der::__VTABLE_0));
        field!(this, x).write(_a0.with(|__s| __s.x));
    }
    pub fn constructor_1(this: Ptr<Self>) {
        Base::constructor_1(field_ptr!(this, __base));
        field!(field!(this, __base), __vptr).write(VPtr::new(&Der::__VTABLE_0));
        field!(this, x).write(9);
    }
}
impl Destructible for Der {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        field!(field!(this, __base), __vptr).write(VPtr::new(&Der::__VTABLE_0));
        printf!(b"~Der\n");
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
    }
    fn delete_object(this: Ptr<Self>) {
        Self::delete_virtual(this)
    }
}
pub fn del_10(mut p: Ptr<i32>) {
    printf!(b"del %d\n", (p.read()));
    p.delete();
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct Closer {}
impl Closer {
    pub fn operator_call(this: LvalueRef<Const<Self>>, mut f: Ptr<CFile>) {
        let this = this.const_cast();
        printf!(b"close\n");
        libcc2rs::c_fclose(((f).clone()));
    }
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    object!(n, (std_shared_ptr_Node_), |n| {
        temporary!(__tmp_5: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(__tmp_5 = Rc::new(RefCell::new(1)));
            make_shared_3(n.clone(), RvalueRef::bind(__tmp_5.as_pointer()))
        })
    });
    object!(m, (std_shared_ptr_Node_), |m| ({
        Node::self_(
            LvalueRef::bind(
                ({ std_shared_ptr_Node_::operator_arrow(LvalueRef::bind(n.as_pointer())) }),
            ),
            m.clone(),
        )
    }));
    printf!(
        b"%ld %d\n",
        ({ std_shared_ptr_Node_::use_count(LvalueRef::bind(n.as_pointer()),) }),
        (({
            operator_eq_8(
                LvalueRef::bind(m.as_pointer()),
                LvalueRef::bind(n.as_pointer()),
            )
        }) as i32)
    );
    {
        object!(
            p,
            std_shared_ptr_int_::constructor_4_1(
                Ptr::alloc(5),
                FnPtr::<fn(Ptr<i32>)>::new(|mut q: Ptr<i32>| {
                    {
                        printf!(b"lambda %d\n", (q.read()));
                        q.delete();
                    }
                })
            )
        );
        object!(
            q,
            std_shared_ptr_int_::constructor_10(LvalueRef::bind(p.as_pointer()))
        );
        printf!(
            b"%d\n",
            (({ std_shared_ptr_int_::operator_deref(LvalueRef::bind(q.as_pointer()),) })
                .as_pointer()
                .read())
        );
    }
    {
        object!(
            p,
            std_shared_ptr_int_::constructor_4_2(Ptr::alloc(6), FnPtr::<fn(Ptr<i32>)>::new(del_10))
        );
        ({
            std_shared_ptr_int_::reset_27_int_void__ptr__int_ptr__void(
                LvalueRef::bind(p.as_pointer()),
                Ptr::alloc(7),
                FnPtr::<fn(Ptr<i32>)>::new(del_10),
            )
        });
        printf!(
            b"%d\n",
            (({ std_shared_ptr_int_::operator_deref(LvalueRef::bind(p.as_pointer()),) })
                .as_pointer()
                .read())
        );
    }
    {
        object!(u, (std_unique_ptr_int__void__ptr__int_ptr__), |u| {
            temporary!(__tmp_6: Value<FnPtr<fn(Ptr< i32 > ,)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            std_unique_ptr_int__void__ptr__int_ptr__::constructor_5_1(
                u.clone(),
                Ptr::alloc(8),
                RvalueRef::bind(temporary!(
                    __tmp_6 = Rc::new(RefCell::new(FnPtr::<fn(Ptr<i32>)>::new(del_10)))
                )),
            )
        });
        {
            ({
                std_unique_ptr_int__void__ptr__int_ptr__::operator_deref(LvalueRef::bind(
                    u.as_pointer(),
                ))
            })
            .as_pointer()
            .with_mut(|__v| *__v = *__v + 1)
        };
    }
    {
        object!(
            f,
            std_unique_ptr__IO_FILE__Closer_::constructor_3_1(
                match CFile::open(
                    &(Ptr::<i8>::from_string_literal(b"/dev/null")).to_c_u8_bytes(),
                    &(Ptr::<i8>::from_string_literal(b"r")).to_c_u8_bytes()
                ) {
                    Some(__f) => Ptr::alloc(__f),
                    None => Ptr::null(),
                }
            )
        );
        printf!(
            b"%d\n",
            (!({ operator_eq_0(LvalueRef::bind(f.as_pointer()), Ptr::<()>::null().to_any(),) })
                as i32)
        );
    }
    {
        object!(
            f,
            (std_unique_ptr__IO_FILE__int__ptr___IO_FILE_ptr__),
            |f| {
                temporary!(__tmp_7: Value<FnPtr<fn(Ptr<CFile> ,) -> i32 > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                std_unique_ptr__IO_FILE__int__ptr___IO_FILE_ptr__::constructor_5_1(
                    f.clone(),
                    match CFile::open(
                        &(Ptr::<i8>::from_string_literal(b"/dev/null")).to_c_u8_bytes(),
                        &(Ptr::<i8>::from_string_literal(b"r")).to_c_u8_bytes(),
                    ) {
                        Some(__f) => Ptr::alloc(__f),
                        None => Ptr::null(),
                    },
                    RvalueRef::bind(temporary!(
                        __tmp_7 = Rc::new(RefCell::new(
                            (FnPtr::<fn(Ptr<CFile>) -> i32>::new(fclose_pointer_11))
                        ))
                    )),
                )
            }
        );
        printf!(
            b"%d\n",
            (({
                std_unique_ptr__IO_FILE__int__ptr___IO_FILE_ptr__::to_bool(LvalueRef::bind(
                    f.as_pointer(),
                ))
            }) as i32)
        );
    }
    object!(b, (std_shared_ptr_Base_), |b| {
        temporary!(__tmp_8: Value<std_shared_ptr_Der_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        std_shared_ptr_Base_::constructor_13_2(
            b.clone(),
            RvalueRef::bind(temporary!(
                __tmp_8,
                ({ make_shared_4(__tmp_8.as_pointer(),) })
            )),
        )
    });
    object!(d, (std_shared_ptr_Der_), |d| ({
        dynamic_pointer_cast_7(d.clone(), LvalueRef::bind(b.as_pointer()))
    }));
    object!(s, (std_shared_ptr_Der_), |s| ({
        static_pointer_cast_5(s.clone(), LvalueRef::bind(b.as_pointer()))
    }));
    object!(
        cb,
        std_shared_ptr_const_Base_::constructor_11_1(LvalueRef::bind(b.as_pointer()))
    );
    object!(nc, (std_shared_ptr_Base_), |nc| ({
        const_pointer_cast_6(nc.clone(), LvalueRef::bind(cb.as_pointer()))
    }));
    printf!(
        b"%d %d %d %ld\n",
        ({ std_shared_ptr_Der_::operator_arrow(LvalueRef::bind(d.as_pointer()),) })
            .with(|__s| __s.x),
        ({
            Der::f_virtual(LvalueRef::bind(
                ({ std_shared_ptr_Der_::operator_arrow(LvalueRef::bind(s.as_pointer())) }),
            ))
        }),
        ({
            Base::f_virtual(LvalueRef::bind(
                ({ std_shared_ptr_Base_::operator_arrow(LvalueRef::bind(nc.as_pointer())) }),
            ))
        }),
        ({ std_shared_ptr_Base_::use_count(LvalueRef::bind(b.as_pointer()),) })
    );
    object!(
        alias,
        std_shared_ptr_int_::constructor_8_3(
            LvalueRef::bind(d.as_pointer()),
            (field_ptr!(
                ({ std_shared_ptr_Der_::operator_arrow(LvalueRef::bind(d.as_pointer()),) }),
                x
            ))
        )
    );
    ({ std_shared_ptr_int_::operator_deref(LvalueRef::bind(alias.as_pointer())) })
        .as_pointer()
        .write(4);
    printf!(
        b"%d %ld\n",
        ({
            Base::f_virtual(LvalueRef::bind(
                ({ std_shared_ptr_Base_::operator_arrow(LvalueRef::bind(b.as_pointer())) }),
            ))
        }),
        ({ std_shared_ptr_int_::use_count(LvalueRef::bind(alias.as_pointer()),) })
    );
    object!(
        w,
        std_weak_ptr_Node_::constructor_4_1(LvalueRef::bind(n.as_pointer()))
    );
    ({ std_shared_ptr_Node_::reset(LvalueRef::bind(n.as_pointer())) });
    ({ std_shared_ptr_Node_::reset(LvalueRef::bind(m.as_pointer())) });
    {
        temporary!(__tmp_9: Value<std_shared_ptr_Node_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        printf!(
            b"%d %d\n",
            (({ std_weak_ptr_Node_::expired(LvalueRef::bind(w.as_pointer()),) }) as i32),
            (({
                temporary!(
                    __tmp_9,
                    ({
                        std_weak_ptr_Node_::lock(
                            LvalueRef::bind(w.as_pointer()),
                            __tmp_9.as_pointer(),
                        )
                    })
                );
                operator_eq_9(
                    LvalueRef::bind(__tmp_9.as_pointer()),
                    Ptr::<()>::null().to_any(),
                )
            }) as i32)
        )
    };
    object!(
        arr,
        std_shared_ptr_intarrarr_::constructor_3_1(Ptr::alloc_array(Box::<[_]>::from([1, 2, 3,])))
    );
    printf!(
        b"%d\n",
        (({
            std_shared_ptr_intarrarr_::operator_index_32_int(
                LvalueRef::bind(arr.as_pointer()),
                2_isize,
            )
        })
        .as_pointer()
        .read())
    );
    object!(v, (std_shared_ptr_void_), |v| {
        temporary!(__tmp_10: Value<std_shared_ptr_Der_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        std_shared_ptr_void_::constructor_13_1(
            v.clone(),
            RvalueRef::bind(temporary!(
                __tmp_10,
                ({ make_shared_4(__tmp_10.as_pointer(),) })
            )),
        )
    });
    ({ std_shared_ptr_void_::reset(LvalueRef::bind(v.as_pointer())) });
    printf!(b"end\n");
    0
}
pub fn fclose_pointer_11(mut arg0: Ptr<CFile>) -> i32 {
    return libcc2rs::c_fclose(((arg0).clone()));
}
pub fn type_info_of_2(mut name: Ptr<i8>) -> LvalueRef<Const<std_type_info>> {
    if (name).is_null() {
        std::process::abort();
    }
    {
        let mut node: Ptr<Node_12> = (*first_13.with(Value::clone).borrow()).clone();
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
        let __p = Ptr::alloc(<Node_12 as ZeroInitialization>::zero_init());
        {
            std_type_info::constructor_1(field_ptr!(__p.clone(), info), (name).clone());
            (field_ptr!(__p.clone(), next)).write((*first_13.with(Value::clone).borrow()).clone());
        };
        __p
    };
    first_13.with(|rc| *rc.borrow_mut() = __rhs);
    return LvalueRef::bind(field_ptr!((*first_13.with(Value::clone).borrow()), info));
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct Node_12 {
    #[offset(0)]
    #[byte_size(8)]
    pub info: std_type_info,
    #[offset(8)]
    #[byte_size(8)]
    pub next: Ptr<Node_12>,
}
libcc2rs::shared_static!(
    static first_13: Value<Ptr<Node_12>> = Rc::new(RefCell::new(Ptr::<Node_12>::null()));
);
libcc2rs::foreign_struct!(sigval);
libcc2rs::foreign_struct!(itimerspec);
impl CopyAssignable for std_shared_ptr_Base_ {
    fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_shared_ptr_Base_::copy_assign is never defined")
    }
}
impl MoveAssignable for std_shared_ptr_Base_ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_shared_ptr_Base_::move_assign is never defined")
    }
}
impl CopyAssignable for std_shared_ptr_Der_ {
    fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_shared_ptr_Der_::copy_assign is never defined")
    }
}
impl MoveAssignable for std_shared_ptr_Der_ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_shared_ptr_Der_::move_assign is never defined")
    }
}
impl CopyAssignable for std_shared_ptr_Node_ {
    fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_shared_ptr_Node_::copy_assign is never defined")
    }
}
impl MoveAssignable for std_shared_ptr_Node_ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_shared_ptr_Node_::move_assign is never defined")
    }
}
impl CopyAssignable for std_shared_ptr_const_Base_ {
    fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_shared_ptr_const_Base_::copy_assign is never defined")
    }
}
impl MoveAssignable for std_shared_ptr_const_Base_ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_shared_ptr_const_Base_::move_assign is never defined")
    }
}
impl CopyAssignable for std_shared_ptr_const_Node_ {
    fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_shared_ptr_const_Node_::copy_assign is never defined")
    }
}
impl Destructible for std_shared_ptr_const_Node_ {
    fn destroy(this: LvalueRef<Self>) {
        unreachable!("std_shared_ptr_const_Node_::destroy is never defined")
    }
}
impl MoveAssignable for std_shared_ptr_const_Node_ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_shared_ptr_const_Node_::move_assign is never defined")
    }
}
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
impl CopyAssignable for std_shared_ptr_intarrarr_ {
    fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_shared_ptr_intarrarr_::copy_assign is never defined")
    }
}
impl MoveAssignable for std_shared_ptr_intarrarr_ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_shared_ptr_intarrarr_::move_assign is never defined")
    }
}
impl CopyAssignable for std_shared_ptr_void_ {
    fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_shared_ptr_void_::copy_assign is never defined")
    }
}
impl MoveAssignable for std_shared_ptr_void_ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_shared_ptr_void_::move_assign is never defined")
    }
}
impl MoveAssignable for std_unique_ptr__IO_FILE__Closer_ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_unique_ptr__IO_FILE__Closer_::move_assign is never defined")
    }
}
impl MoveAssignable for std_unique_ptr__IO_FILE__int__ptr___IO_FILE_ptr__ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_unique_ptr__IO_FILE__int__ptr___IO_FILE_ptr__::move_assign is never defined"
        )
    }
}
impl MoveAssignable for std_unique_ptr_int__void__ptr__int_ptr__ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_unique_ptr_int__void__ptr__int_ptr__::move_assign is never defined")
    }
}
impl CopyAssignable for std_weak_ptr_Node_ {
    fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_weak_ptr_Node_::copy_assign is never defined")
    }
}
impl MoveAssignable for std_weak_ptr_Node_ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_weak_ptr_Node_::move_assign is never defined")
    }
}
impl CopyAssignable for std_weak_ptr_const_Node_ {
    fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_weak_ptr_const_Node_::copy_assign is never defined")
    }
}
impl Destructible for std_weak_ptr_const_Node_ {
    fn destroy(this: LvalueRef<Self>) {
        unreachable!("std_weak_ptr_const_Node_::destroy is never defined")
    }
}
impl MoveAssignable for std_weak_ptr_const_Node_ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_weak_ptr_const_Node_::move_assign is never defined")
    }
}
pub fn __cpp2rust_init_globals() {}
