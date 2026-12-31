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
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_default_delete_A_ {}
impl std_default_delete_A_ {
    pub fn operator_call(this: LvalueRef<Const<Self>>, mut p: Ptr<A>) {
        let this = this.const_cast();
        const _: () = assert!(true, "!is_void<T>::value");;
        const _: () = assert!((4usize > 0_usize), "sizeof(T) > 0");;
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
pub struct std___unique_ptr_data_A_ptr__std_default_delete_A___true_ {
    #[offset(0)]
    #[byte_size(8)]
    pub pointer_: Ptr<A>,
}
impl std___unique_ptr_data_A_ptr__std_default_delete_A___true_ {
    pub fn constructor_2(this: Ptr<Self>, mut p: Ptr<A>) {
        field!(this, pointer_).write((p).clone());
    }
    pub fn __get(this: LvalueRef<Const<Self>>) -> LvalueRef<std_default_delete_A_> {
        let this = this.const_cast();
        return LvalueRef::bind(deleter_0.with(|v| v.as_pointer()));
    }
    pub fn __destroy(this: LvalueRef<Self>, mut p: Ptr<A>) {
        let this = this.as_pointer();
        let deleter: Value<std_default_delete_A_> =
            Rc::new(RefCell::new(<std_default_delete_A_>::default()));
        std_default_delete_A_::operator_call(LvalueRef::bind(deleter.as_pointer()), (p).clone());
    }
}
impl std_unique_ptr_A__std_default_delete_A__ {
    pub fn constructor_3_1(this: Ptr<Self>, mut p: Ptr<A>) {
        std___unique_ptr_data_A_ptr__std_default_delete_A___true_::constructor_2(
            field_ptr!(this, data_),
            (p).clone(),
        );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
#[byte_size(8)]
pub struct std_unique_ptr_A__std_default_delete_A__ {
    #[offset(0)]
    #[byte_size(8)]
    data_: std___unique_ptr_data_A_ptr__std_default_delete_A___true_,
}
impl std_unique_ptr_A__std_default_delete_A__ {
    pub fn get(this: LvalueRef<Const<Self>>) -> Ptr<A> {
        let this = this.const_cast();
        return this.with(|__s| __s.data_.pointer_.clone());
    }
    pub fn get_deleter_17(this: LvalueRef<Self>) -> LvalueRef<std_default_delete_A_> {
        let this = this.as_pointer();
        return LvalueRef::bind(
            ({
                std___unique_ptr_data_A_ptr__std_default_delete_A___true_::__get(LvalueRef::bind(
                    field_ptr!(this, data_),
                ))
            })
            .as_pointer(),
        );
    }
    pub fn release(this: LvalueRef<Self>) -> Ptr<A> {
        let this = this.as_pointer();
        let mut p: Ptr<A> = this.with(|__s| __s.data_.pointer_.clone());
        field!(field!(this, data_), pointer_).write(Ptr::<A>::null());
        return p;
    }
}
impl Destructible for std_unique_ptr_A__std_default_delete_A__ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        if !((this.with(|__s| __s.data_.pointer_.clone())).is_null()) {
            ({
                std___unique_ptr_data_A_ptr__std_default_delete_A___true_::__destroy(
                    LvalueRef::bind(field_ptr!(this, data_)),
                    this.with(|__s| __s.data_.pointer_.clone()),
                )
            });
        }
        field!(field!(this, data_), pointer_).write(Ptr::<A>::null());
    }
}
pub fn make_unique_1(
    __return: Ptr<std_unique_ptr_A__std_default_delete_A__>,
    args: RvalueRef<i32>,
) {
    let args = args.as_pointer();
    std_unique_ptr_A__std_default_delete_A__::constructor_3_1(__return.clone(), {
        let __p = Ptr::alloc(<A as ZeroInitialization>::zero_init());
        A::constructor_1(__p.clone(), (args.read()));
        __p
    });
    return;
}
libcc2rs::shared_static!(
    static deleter_0: Value<std_default_delete_A_> =
        Rc::new(RefCell::new(<std_default_delete_A_>::default()));
);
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
    pub fn operator_ne(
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
        }) != 0);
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
impl std_shared_ptr_Node_ {
    pub fn constructor_3_1(this: Ptr<Self>, mut p: Ptr<Node>) {
        field!(this, pointer_).write((p).clone());
        field!(this, block_)
            .write(({ std_shared_ptr_Node_::__new_block_39_struct_Node((p).clone(), FalseType) }));
        ({
            std_shared_ptr_Node_::__share_this_43_struct_Node(
                LvalueRef::bind(this.clone()),
                (p).clone(),
            )
        });
    }
}
impl std_shared_ptr_Node_ {
    pub fn constructor_13_2(this: Ptr<Self>, other: LvalueRef<Const<std_weak_ptr_Node_>>) {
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
    pub fn constructor_2(this: Ptr<Self>, mut _a0: AnyPtr) {
        field!(this, pointer_).write(Ptr::<Node>::null());
        field!(this, block_).write(Ptr::<std___control_block>::null());
    }
    pub fn constructor_9(this: Ptr<Self>, other: LvalueRef<Const<std_shared_ptr_Node_>>) {
        let other = other.const_cast();
        field!(this, pointer_).write(other.with(|__s| __s.pointer_.clone()));
        field!(this, block_).write(other.with(|__s| __s.block_.clone()));
        ({ std___control_block::acquire(this.with(|__s| __s.block_.clone())) });
    }
    pub fn constructor_11(this: Ptr<Self>, other: RvalueRef<std_shared_ptr_Node_>) {
        let other = other.as_pointer();
        field!(this, pointer_).write(other.with(|__s| __s.pointer_.clone()));
        field!(this, block_).write(other.with(|__s| __s.block_.clone()));
        field!(other, pointer_).write(Ptr::<Node>::null());
        field!(other, block_).write(Ptr::<std___control_block>::null());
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
    fn __new_block_39_struct_Node(mut p: Ptr<Node>, _a1: FalseType) -> Ptr<std___control_block> {
        let _a1: Value<FalseType> = Rc::new(RefCell::new(_a1));
        const _: () = assert!(true, "!is_void<U>::value");;
        const _: () = assert!((40usize > 0_usize), "sizeof(U) > 0");;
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
    fn __share_42_struct_Node_struct_std_integral_constant__Bool__false_(
        this: LvalueRef<Self>,
        mut _a0: Ptr<Node>,
        _a1: FalseType,
        mut _a2: i64,
    ) {
        let this = this.as_pointer();
        let _a1: Value<FalseType> = Rc::new(RefCell::new(_a1));
    }
    fn __share_this_43_struct_Node(this: LvalueRef<Self>, mut p: Ptr<Node>) {
        let this = this.as_pointer();
        ({
            std_shared_ptr_Node_::__share_42_struct_Node_struct_std_integral_constant__Bool__false_(
                LvalueRef::bind(this.clone()),
                (p).clone(),
                FalseType,
                0_i64,
            )
        });
    }
}
impl Destructible for std_shared_ptr_Node_ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        ({ std___control_block::release(this.with(|__s| __s.block_.clone())) });
    }
}
impl CopyAssignable for std_shared_ptr_Node_ {
    fn copy_assign(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_shared_ptr_Node_>>,
    ) -> LvalueRef<std_shared_ptr_Node_> {
        let this = this.as_pointer();
        let other = other.const_cast();
        {
            temporary!(__tmp_0: Value<std_shared_ptr_Node_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                std_shared_ptr_Node_::swap(
                    LvalueRef::bind(temporary!(
                        __tmp_0,
                        std_shared_ptr_Node_::constructor_9(
                            __tmp_0.as_pointer(),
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
impl MoveAssignable for std_shared_ptr_Node_ {
    fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<std_shared_ptr_Node_>,
    ) -> LvalueRef<std_shared_ptr_Node_> {
        let this = this.as_pointer();
        let other = other.as_pointer();
        {
            temporary!(__tmp_1: Value<std_shared_ptr_Node_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                std_shared_ptr_Node_::swap(
                    LvalueRef::bind(temporary!(
                        __tmp_1,
                        std_shared_ptr_Node_::constructor_11(
                            __tmp_1.as_pointer(),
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
impl std_shared_ptr_A_ {
    pub fn constructor_3_1(this: Ptr<Self>, mut p: Ptr<A>) {
        field!(this, pointer_).write((p).clone());
        field!(this, block_)
            .write(({ std_shared_ptr_A_::__new_block_39_struct_A((p).clone(), FalseType) }));
        ({
            std_shared_ptr_A_::__share_this_43_struct_A(LvalueRef::bind(this.clone()), (p).clone())
        });
    }
}
impl std_shared_ptr_A_ {
    pub fn constructor_15_2(
        this: Ptr<Self>,
        other: RvalueRef<std_unique_ptr_A__std_default_delete_A__>,
    ) {
        let other = other.as_pointer();
        field!(this, pointer_).write(Ptr::<A>::null());
        field!(this, block_).write(Ptr::<std___control_block>::null());
        if !(({ std_unique_ptr_A__std_default_delete_A__::get(LvalueRef::bind((other).clone())) })
            .is_null())
        {
            let copy: Value<std_default_delete_A_> = Rc::new(RefCell::new(
                (*({
                    std_unique_ptr_A__std_default_delete_A__::get_deleter_17(LvalueRef::bind(
                        (other).clone(),
                    ))
                })
                .as_pointer()
                .upgrade()
                .deref()),
            ));
            let __rhs = ({ let __p = Ptr::alloc(<std___deleter_block_A_ptr__std_default_delete_A__  as ZeroInitialization>::zero_init()); std___deleter_block_A_ptr__std_default_delete_A__::constructor_1(__p.clone(), ( { std_unique_ptr_A__std_default_delete_A__::get ( LvalueRef::bind((other ).clone()) , ) } ) , LvalueRef::bind(copy .as_pointer() )) ;
__p } ).map_non_null(|__p| field_ptr!(__p, __base)) ;
            field!(this, block_).write(__rhs);
            let __rhs = ({
                std_unique_ptr_A__std_default_delete_A__::get(LvalueRef::bind((other).clone()))
            });
            field!(this, pointer_).write(__rhs);
            ({
                std_shared_ptr_A_::__share_this_43_struct_A(
                    LvalueRef::bind(this.clone()),
                    ({
                        std_unique_ptr_A__std_default_delete_A__::release(LvalueRef::bind(
                            (other).clone(),
                        ))
                    }),
                )
            });
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord)]
#[byte_size(16)]
pub struct std_shared_ptr_A_ {
    #[offset(0)]
    #[byte_size(8)]
    pointer_: Ptr<A>,
    #[offset(8)]
    #[byte_size(8)]
    block_: Ptr<std___control_block>,
}
impl std_shared_ptr_A_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_9(this: Ptr<Self>, other: LvalueRef<Const<std_shared_ptr_A_>>) {
        let other = other.const_cast();
        field!(this, pointer_).write(other.with(|__s| __s.pointer_.clone()));
        field!(this, block_).write(other.with(|__s| __s.block_.clone()));
        ({ std___control_block::acquire(this.with(|__s| __s.block_.clone())) });
    }
    pub fn constructor_11(this: Ptr<Self>, other: RvalueRef<std_shared_ptr_A_>) {
        let other = other.as_pointer();
        field!(this, pointer_).write(other.with(|__s| __s.pointer_.clone()));
        field!(this, block_).write(other.with(|__s| __s.block_.clone()));
        field!(other, pointer_).write(Ptr::<A>::null());
        field!(other, block_).write(Ptr::<std___control_block>::null());
    }
    pub fn swap(this: LvalueRef<Self>, other: LvalueRef<std_shared_ptr_A_>) {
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
            temporary!(__tmp_2: Value<std_shared_ptr_A_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                std_shared_ptr_A_::swap(
                    LvalueRef::bind(temporary!(
                        __tmp_2 = Rc::new(RefCell::new(<std_shared_ptr_A_>::default()))
                    )),
                    LvalueRef::bind((this).clone()),
                )
            })
        };
    }
    pub fn get(this: LvalueRef<Const<Self>>) -> Ptr<A> {
        let this = this.const_cast();
        return this.with(|__s| __s.pointer_.clone());
    }
    pub fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<A> {
        let this = this.const_cast();
        return LvalueRef::bind(this.with(|__s| __s.pointer_.clone()));
    }
    pub fn operator_arrow(this: LvalueRef<Const<Self>>) -> Ptr<A> {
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
    pub fn reset_25_struct_A_void(this: LvalueRef<Self>, mut p: Ptr<A>) {
        let this = this.as_pointer();
        {
            temporary!(__tmp_3: Value<std_shared_ptr_A_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                std_shared_ptr_A_::swap(
                    LvalueRef::bind(temporary!(
                        __tmp_3,
                        std_shared_ptr_A_::constructor_3_1(__tmp_3.as_pointer(), (p).clone())
                    )),
                    LvalueRef::bind((this).clone()),
                )
            })
        };
    }
    fn __new_block_39_struct_A(mut p: Ptr<A>, _a1: FalseType) -> Ptr<std___control_block> {
        let _a1: Value<FalseType> = Rc::new(RefCell::new(_a1));
        const _: () = assert!(true, "!is_void<U>::value");;
        const _: () = assert!((4usize > 0_usize), "sizeof(U) > 0");;
        match ::libcc2rs::catch::<Ptr<std___control_block>>(&["..."], || {
            return ::libcc2rs::Flow::Return(
                ({
                    let __p =
                        Ptr::alloc(<std___pointer_block_A_ as ZeroInitialization>::zero_init());
                    std___pointer_block_A_::constructor_1(__p.clone(), (p).clone());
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
    fn __share_42_struct_A_struct_std_integral_constant__Bool__false_(
        this: LvalueRef<Self>,
        mut _a0: Ptr<A>,
        _a1: FalseType,
        mut _a2: i64,
    ) {
        let this = this.as_pointer();
        let _a1: Value<FalseType> = Rc::new(RefCell::new(_a1));
    }
    fn __share_this_43_struct_A(this: LvalueRef<Self>, mut p: Ptr<A>) {
        let this = this.as_pointer();
        ({
            std_shared_ptr_A_::__share_42_struct_A_struct_std_integral_constant__Bool__false_(
                LvalueRef::bind(this.clone()),
                (p).clone(),
                FalseType,
                0_i64,
            )
        });
    }
}
impl Destructible for std_shared_ptr_A_ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        ({ std___control_block::release(this.with(|__s| __s.block_.clone())) });
    }
}
impl CopyAssignable for std_shared_ptr_A_ {
    fn copy_assign(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_shared_ptr_A_>>,
    ) -> LvalueRef<std_shared_ptr_A_> {
        let this = this.as_pointer();
        let other = other.const_cast();
        {
            temporary!(__tmp_4: Value<std_shared_ptr_A_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                std_shared_ptr_A_::swap(
                    LvalueRef::bind(temporary!(
                        __tmp_4,
                        std_shared_ptr_A_::constructor_9(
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
impl MoveAssignable for std_shared_ptr_A_ {
    fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<std_shared_ptr_A_>,
    ) -> LvalueRef<std_shared_ptr_A_> {
        let this = this.as_pointer();
        let other = other.as_pointer();
        {
            temporary!(__tmp_5: Value<std_shared_ptr_A_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                std_shared_ptr_A_::swap(
                    LvalueRef::bind(temporary!(
                        __tmp_5,
                        std_shared_ptr_A_::constructor_11(
                            __tmp_5.as_pointer(),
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
impl Default for std_shared_ptr_A_ {
    fn default() -> Self {
        {
            std_shared_ptr_A_ {
                pointer_: Ptr::<A>::null(),
                block_: Ptr::<std___control_block>::null(),
            }
        }
    }
}
impl std_shared_ptr_Base_ {
    pub fn constructor_3_1(this: Ptr<Self>, mut p: Ptr<Der>) {
        field!(this, pointer_).write((p).map_non_null(|__p| field_ptr!(__p, __base)));
        field!(this, block_)
            .write(({ std_shared_ptr_Base_::__new_block_39_struct_Der((p).clone(), FalseType) }));
        ({
            std_shared_ptr_Base_::__share_this_43_struct_Der(
                LvalueRef::bind(this.clone()),
                (p).clone(),
            )
        });
    }
}
impl std_shared_ptr_Base_ {
    pub fn constructor_12_2(this: Ptr<Self>, other: RvalueRef<std_shared_ptr_Der_>) {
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
    pub fn constructor_9(this: Ptr<Self>, other: LvalueRef<Const<std_shared_ptr_Base_>>) {
        let other = other.const_cast();
        field!(this, pointer_).write(other.with(|__s| __s.pointer_.clone()));
        field!(this, block_).write(other.with(|__s| __s.block_.clone()));
        ({ std___control_block::acquire(this.with(|__s| __s.block_.clone())) });
    }
    pub fn swap(this: LvalueRef<Self>, other: LvalueRef<std_shared_ptr_Base_>) {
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
    fn __new_block_39_struct_Der(mut p: Ptr<Der>, _a1: FalseType) -> Ptr<std___control_block> {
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
    fn __share_42_struct_Der_struct_std_integral_constant__Bool__false_(
        this: LvalueRef<Self>,
        mut _a0: Ptr<Der>,
        _a1: FalseType,
        mut _a2: i64,
    ) {
        let this = this.as_pointer();
        let _a1: Value<FalseType> = Rc::new(RefCell::new(_a1));
    }
    fn __share_this_43_struct_Der(this: LvalueRef<Self>, mut p: Ptr<Der>) {
        let this = this.as_pointer();
        ({
            std_shared_ptr_Base_::__share_42_struct_Der_struct_std_integral_constant__Bool__false_(
                LvalueRef::bind(this.clone()),
                (p).clone(),
                FalseType,
                0_i64,
            )
        });
    }
}
impl Destructible for std_shared_ptr_Base_ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        ({ std___control_block::release(this.with(|__s| __s.block_.clone())) });
    }
}
impl CopyAssignable for std_shared_ptr_Base_ {
    fn copy_assign(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_shared_ptr_Base_>>,
    ) -> LvalueRef<std_shared_ptr_Base_> {
        let this = this.as_pointer();
        let other = other.const_cast();
        {
            temporary!(__tmp_6: Value<std_shared_ptr_Base_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                std_shared_ptr_Base_::swap(
                    LvalueRef::bind(temporary!(
                        __tmp_6,
                        std_shared_ptr_Base_::constructor_9(
                            __tmp_6.as_pointer(),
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
impl std_shared_ptr_Der_ {
    pub fn constructor_3_1(this: Ptr<Self>, mut p: Ptr<Der>) {
        field!(this, pointer_).write((p).clone());
        field!(this, block_)
            .write(({ std_shared_ptr_Der_::__new_block_39_struct_Der((p).clone(), FalseType) }));
        ({
            std_shared_ptr_Der_::__share_this_43_struct_Der(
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
    fn __new_block_39_struct_Der(mut p: Ptr<Der>, _a1: FalseType) -> Ptr<std___control_block> {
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
    fn __share_42_struct_Der_struct_std_integral_constant__Bool__false_(
        this: LvalueRef<Self>,
        mut _a0: Ptr<Der>,
        _a1: FalseType,
        mut _a2: i64,
    ) {
        let this = this.as_pointer();
        let _a1: Value<FalseType> = Rc::new(RefCell::new(_a1));
    }
    fn __share_this_43_struct_Der(this: LvalueRef<Self>, mut p: Ptr<Der>) {
        let this = this.as_pointer();
        ({
            std_shared_ptr_Der_::__share_42_struct_Der_struct_std_integral_constant__Bool__false_(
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
impl std_shared_ptr_const_A_ {
    pub fn constructor_10_1(this: Ptr<Self>, other: LvalueRef<Const<std_shared_ptr_A_>>) {
        let other = other.const_cast();
        field!(this, pointer_).write(other.with(|__s| __s.pointer_.clone()));
        field!(this, block_).write(other.with(|__s| __s.block_.clone()));
        ({ std___control_block::acquire(this.with(|__s| __s.block_.clone())) });
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord)]
#[byte_size(16)]
pub struct std_shared_ptr_const_A_ {
    #[offset(0)]
    #[byte_size(8)]
    pointer_: Ptr<A>,
    #[offset(8)]
    #[byte_size(8)]
    block_: Ptr<std___control_block>,
}
impl std_shared_ptr_const_A_ {
    pub fn operator_arrow(this: LvalueRef<Const<Self>>) -> Ptr<A> {
        let this = this.const_cast();
        return this.with(|__s| __s.pointer_.clone());
    }
}
impl Destructible for std_shared_ptr_const_A_ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        ({ std___control_block::release(this.with(|__s| __s.block_.clone())) });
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
    pub fn constructor_2(this: Ptr<Self>, other: LvalueRef<Const<std_weak_ptr_Node_>>) {
        let other = other.const_cast();
        field!(this, pointer_).write(other.with(|__s| __s.pointer_.clone()));
        field!(this, block_).write(other.with(|__s| __s.block_.clone()));
        ({ std___control_block::acquire_weak(this.with(|__s| __s.block_.clone())) });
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
            std_shared_ptr_Node_::constructor_13_2(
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
            temporary!(__tmp_7: Value<std_weak_ptr_Node_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                std_weak_ptr_Node_::swap(
                    LvalueRef::bind(temporary!(
                        __tmp_7,
                        std_weak_ptr_Node_::constructor_4_1(
                            __tmp_7.as_pointer(),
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
impl CopyAssignable for std_weak_ptr_Node_ {
    fn copy_assign(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_weak_ptr_Node_>>,
    ) -> LvalueRef<std_weak_ptr_Node_> {
        let this = this.as_pointer();
        let other = other.const_cast();
        {
            temporary!(__tmp_8: Value<std_weak_ptr_Node_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                std_weak_ptr_Node_::swap(
                    LvalueRef::bind(temporary!(
                        __tmp_8,
                        std_weak_ptr_Node_::constructor_2(
                            __tmp_8.as_pointer(),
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
pub struct std___pointer_block_A_ {
    #[offset(0)]
    #[byte_size(24)]
    pub __base: std___control_block,
    #[offset(24)]
    #[byte_size(8)]
    pointer_: Ptr<A>,
}
impl std___pointer_block_A_ {
    const __VTABLE_0: std___control_block_VTable = std___control_block_VTable {
        __type: TypeInfo::of::<std___pointer_block_A_>(c"St15__pointer_blockI1AE"),
        __cast: |__this, __type| {
            let __p = (__this).derived_ptr::<std___pointer_block_A_>(offset_of_field!(
                std___pointer_block_A_,
                __base
            ));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<std___pointer_block_A_>() {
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
            let __p = (__this).derived_ptr::<std___pointer_block_A_>(offset_of_field!(
                std___pointer_block_A_,
                __base
            ));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = (__this).derived_ptr::<std___pointer_block_A_>(offset_of_field!(
                std___pointer_block_A_,
                __base
            ));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        dispose: |__this| {
            std___pointer_block_A_::dispose(LvalueRef::bind(
                (__this.as_pointer()).derived_ptr::<std___pointer_block_A_>(offset_of_field!(
                    std___pointer_block_A_,
                    __base
                )),
            ))
        },
        deleter: |__this, __a0| {
            std___control_block::deleter(LvalueRef::bind(__this.as_pointer()), __a0)
        },
    };
    pub fn dispose_virtual(this: LvalueRef<std___pointer_block_A_>) {
        std___control_block::dispose_virtual(LvalueRef::bind(
            (this.as_pointer()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
}
impl Upcast<std___control_block> for std___pointer_block_A_ {
    fn upcast(__p: Ptr<std___pointer_block_A_>) -> Ptr<std___control_block> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std___pointer_block_A_> for std___control_block {
    fn downcast(__p: Ptr<std___control_block>) -> Ptr<std___pointer_block_A_> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std___pointer_block_A_>(offset_of_field!(
                std___pointer_block_A_,
                __base
            ))
        })
    }
}
impl Polymorphic for std___pointer_block_A_ {
    fn dynamic_cast<__D: 'static>(__p: Ptr<std___pointer_block_A_>) -> Ptr<__D> {
        if __p.is_null() {
            return Ptr::null();
        }
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__cast;
        __f(__p.clone(), ::std::any::TypeId::of::<__D>())
            .map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap())
    }
}
impl std___pointer_block_A_ {
    fn delete_virtual(__p: Ptr<std___pointer_block_A_>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std___pointer_block_A_ {
    fn destroy_virtual(this: LvalueRef<std___pointer_block_A_>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std___pointer_block_A_ {
    pub fn constructor_1(this: Ptr<Self>, mut p: Ptr<A>) {
        std___control_block::constructor_1(field_ptr!(this, __base));
        field!(field!(this, __base), __vptr).write(VPtr::new(&std___pointer_block_A_::__VTABLE_0));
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
    pub fn constructor_3(this: Ptr<Self>, _a0: LvalueRef<Const<std___pointer_block_A_>>) {
        let _a0 = _a0.const_cast();
        std___control_block::constructor_3(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(&std___pointer_block_A_::__VTABLE_0));
        field!(this, pointer_).write(_a0.with(|__s| __s.pointer_.clone()));
    }
    pub fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<std___pointer_block_A_>) {
        let _a0 = _a0.as_pointer();
        std___control_block::constructor_3(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(&std___pointer_block_A_::__VTABLE_0));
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
#[byte_size(40)]
pub struct std___deleter_block_A_ptr__std_default_delete_A__ {
    #[offset(0)]
    #[byte_size(24)]
    pub __base: std___control_block,
    #[offset(24)]
    #[byte_size(8)]
    pointer_: Ptr<A>,
    #[offset(32)]
    #[byte_size(1)]
    deleter_: std_default_delete_A_,
}
impl std___deleter_block_A_ptr__std_default_delete_A__ {
    const __VTABLE_0: std___control_block_VTable = std___control_block_VTable {
        __type: TypeInfo::of::<std___deleter_block_A_ptr__std_default_delete_A__>(
            c"St15__deleter_blockIP1ASt14default_deleteIS0_EE",
        ),
        __cast: |__this, __type| {
            let __p = (__this).derived_ptr::<std___deleter_block_A_ptr__std_default_delete_A__>(
                offset_of_field!(std___deleter_block_A_ptr__std_default_delete_A__, __base),
            );
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type
                == ::std::any::TypeId::of::<std___deleter_block_A_ptr__std_default_delete_A__>()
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
            let __p = (__this).derived_ptr::<std___deleter_block_A_ptr__std_default_delete_A__>(
                offset_of_field!(std___deleter_block_A_ptr__std_default_delete_A__, __base),
            );
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = (__this).derived_ptr::<std___deleter_block_A_ptr__std_default_delete_A__>(
                offset_of_field!(std___deleter_block_A_ptr__std_default_delete_A__, __base),
            );
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        dispose: |__this| {
            std___deleter_block_A_ptr__std_default_delete_A__::dispose(LvalueRef::bind(
                (__this.as_pointer())
                    .derived_ptr::<std___deleter_block_A_ptr__std_default_delete_A__>(
                        offset_of_field!(std___deleter_block_A_ptr__std_default_delete_A__, __base),
                    ),
            ))
        },
        deleter: |__this, __a0| {
            std___deleter_block_A_ptr__std_default_delete_A__::deleter(
                LvalueRef::bind(
                    (__this.as_pointer())
                        .derived_ptr::<std___deleter_block_A_ptr__std_default_delete_A__>(
                            offset_of_field!(
                                std___deleter_block_A_ptr__std_default_delete_A__,
                                __base
                            ),
                        ),
                ),
                __a0,
            )
        },
    };
    pub fn dispose_virtual(this: LvalueRef<std___deleter_block_A_ptr__std_default_delete_A__>) {
        std___control_block::dispose_virtual(LvalueRef::bind(
            (this.as_pointer()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
    pub fn deleter_virtual(
        this: LvalueRef<std___deleter_block_A_ptr__std_default_delete_A__>,
        __a0: LvalueRef<Const<std_type_info>>,
    ) -> AnyPtr {
        std___control_block::deleter_virtual(
            LvalueRef::bind((this.as_pointer()).map_non_null(|__p| field_ptr!(__p, __base))),
            __a0,
        )
    }
}
impl Upcast<std___control_block> for std___deleter_block_A_ptr__std_default_delete_A__ {
    fn upcast(
        __p: Ptr<std___deleter_block_A_ptr__std_default_delete_A__>,
    ) -> Ptr<std___control_block> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std___deleter_block_A_ptr__std_default_delete_A__> for std___control_block {
    fn downcast(
        __p: Ptr<std___control_block>,
    ) -> Ptr<std___deleter_block_A_ptr__std_default_delete_A__> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std___deleter_block_A_ptr__std_default_delete_A__>(offset_of_field!(
                std___deleter_block_A_ptr__std_default_delete_A__,
                __base
            ))
        })
    }
}
impl Polymorphic for std___deleter_block_A_ptr__std_default_delete_A__ {
    fn dynamic_cast<__D: 'static>(
        __p: Ptr<std___deleter_block_A_ptr__std_default_delete_A__>,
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
impl std___deleter_block_A_ptr__std_default_delete_A__ {
    fn delete_virtual(__p: Ptr<std___deleter_block_A_ptr__std_default_delete_A__>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std___deleter_block_A_ptr__std_default_delete_A__ {
    fn destroy_virtual(this: LvalueRef<std___deleter_block_A_ptr__std_default_delete_A__>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std___deleter_block_A_ptr__std_default_delete_A__ {
    pub fn constructor_1(
        this: Ptr<Self>,
        mut p: Ptr<A>,
        deleter: LvalueRef<std_default_delete_A_>,
    ) {
        let deleter = deleter.as_pointer();
        std___control_block::constructor_1(field_ptr!(this, __base));
        field!(field!(this, __base), __vptr).write(VPtr::new(
            &std___deleter_block_A_ptr__std_default_delete_A__::__VTABLE_0,
        ));
        field!(this, pointer_).write((p).clone());
        field!(this, deleter_).write((*deleter.upgrade().deref()));
    }
    pub fn dispose(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        std_default_delete_A_::operator_call(
            LvalueRef::bind(field_ptr!(this, deleter_)),
            this.with(|__s| __s.pointer_.clone()),
        );
    }
    pub fn deleter(this: LvalueRef<Self>, type_: LvalueRef<Const<std_type_info>>) -> AnyPtr {
        let this = this.as_pointer();
        let type_ = type_.const_cast();
        return if ({
            std_type_info::operator_eq(
                LvalueRef::bind((type_).clone()),
                LvalueRef::bind(
                    ({ type_info_of_2(Ptr::<i8>::from_string_literal(b"St14default_deleteI1AE")) })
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
        _a0: LvalueRef<Const<std___deleter_block_A_ptr__std_default_delete_A__>>,
    ) {
        let _a0 = _a0.const_cast();
        std___control_block::constructor_3(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(
            &std___deleter_block_A_ptr__std_default_delete_A__::__VTABLE_0,
        ));
        field!(this, pointer_).write(_a0.with(|__s| __s.pointer_.clone()));
        field!(this, deleter_).write(_a0.with(|__s| __s.deleter_));
    }
    pub fn constructor_4(
        this: Ptr<Self>,
        _a0: RvalueRef<std___deleter_block_A_ptr__std_default_delete_A__>,
    ) {
        let _a0 = _a0.as_pointer();
        std___control_block::constructor_3(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(
            &std___deleter_block_A_ptr__std_default_delete_A__::__VTABLE_0,
        ));
        field!(this, pointer_).write({ (*_a0.upgrade().deref()).pointer_.clone() });
        field!(this, deleter_).write({ (*_a0.upgrade().deref()).deleter_ });
    }
}
impl std_shared_ptr_Node_ {}
impl std_shared_ptr_Node_ {}
impl std_shared_ptr_A_ {}
impl std_shared_ptr_A_ {}
impl std_shared_ptr_Base_ {}
impl std_shared_ptr_Base_ {}
impl std_shared_ptr_Der_ {}
impl std_shared_ptr_Der_ {}
impl std_shared_ptr_const_A_ {}
impl std_weak_ptr_Node_ {}
pub fn make_shared_3(__return: Ptr<std_shared_ptr_A_>, args: LvalueRef<i32>) {
    let args = args.as_pointer();
    let mut p: Ptr<A> = {
        let __p = Ptr::alloc(<A as ZeroInitialization>::zero_init());
        A::constructor_1(__p.clone(), (args.read()));
        __p
    };
    std_shared_ptr_A_::constructor_3_1(__return.clone(), (p).clone());
    return;
}
pub fn make_shared_4(__return: Ptr<std_shared_ptr_Node_>, args: RvalueRef<i32>) {
    let args = args.as_pointer();
    let mut p: Ptr<Node> = {
        let __p = Ptr::alloc(<Node as ZeroInitialization>::zero_init());
        Node::constructor_1(__p.clone(), (args.read()));
        __p
    };
    std_shared_ptr_Node_::constructor_3_1(__return.clone(), (p).clone());
    return;
}
pub fn make_shared_5(__return: Ptr<std_shared_ptr_Der_>) {
    let mut p: Ptr<Der> = {
        let __p = Ptr::alloc(<Der as ZeroInitialization>::zero_init());
        Der::constructor_1(__p.clone());
        __p
    };
    std_shared_ptr_Der_::constructor_3_1(__return.clone(), (p).clone());
    return;
}
pub fn static_pointer_cast_6(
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
    a: LvalueRef<Const<std_shared_ptr_A_>>,
    b: LvalueRef<Const<std_shared_ptr_A_>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return ({ ({ std_shared_ptr_A_::get(LvalueRef::bind((a).clone())) }) } == {
        ({ std_shared_ptr_A_::get(LvalueRef::bind((b).clone())) })
    });
}
pub fn operator_eq_9(p: LvalueRef<Const<std_shared_ptr_A_>>, mut _a1: AnyPtr) -> bool {
    let p = p.const_cast();
    return !({ std_shared_ptr_A_::to_bool(LvalueRef::bind((p).clone())) });
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(4)]
pub struct A {
    #[offset(0)]
    pub k: i32,
}
impl A {
    pub fn constructor_1(this: Ptr<Self>, mut k: i32) {
        field!(this, k).write(k);
        printf!(b"A%d ", k);
    }
}
impl Destructible for A {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        printf!(b"~A%d ", this.with(|__s| __s.k));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(40)]
pub struct Node {
    #[offset(0)]
    pub v: i32,
    #[offset(8)]
    #[byte_size(16)]
    pub next: std_shared_ptr_Node_,
    #[offset(24)]
    #[byte_size(16)]
    pub prev: std_weak_ptr_Node_,
}
impl Node {
    pub fn constructor_1(this: Ptr<Self>, mut v: i32) {
        field!(this, v).write(v);
        field!(this, next).write(<std_shared_ptr_Node_>::default());
        field!(this, prev).write(<std_weak_ptr_Node_>::default());
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: LvalueRef<Const<Node>>) {
        let _a0 = _a0.const_cast();
        field!(this, v).write(_a0.with(|__s| __s.v));
        std_shared_ptr_Node_::constructor_9(
            field_ptr!(this, next),
            LvalueRef::bind(field_ptr!(_a0, next)),
        );
        std_weak_ptr_Node_::constructor_2(
            field_ptr!(this, prev),
            LvalueRef::bind(field_ptr!(_a0, prev)),
        );
    }
}
impl Destructible for Node {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        printf!(b"~N%d ", this.with(|__s| __s.v));
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, prev)));
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, next)));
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
        printf!(b"~Base ");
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
        field!(this, x).write(5);
    }
}
impl Destructible for Der {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        field!(field!(this, __base), __vptr).write(VPtr::new(&Der::__VTABLE_0));
        printf!(b"~Der ");
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
    }
    fn delete_object(this: Ptr<Self>) {
        Self::delete_virtual(this)
    }
}
pub fn by_10(p: ParameterObject<std_shared_ptr_A_>) {
    let p = p.as_pointer();
    printf!(
        b"c%ld ",
        ({ std_shared_ptr_A_::use_count(LvalueRef::bind((p).clone()),) })
    );
}
pub fn mk_11(__return: Ptr<std_shared_ptr_A_>, i: i32) {
    let i: Value<i32> = Rc::new(RefCell::new(i));
    object!(p, (std_shared_ptr_A_), |p| ({
        make_shared_3(p.clone(), LvalueRef::bind(i.as_pointer()))
    }));
    std_shared_ptr_A_::constructor_11(__return.clone(), RvalueRef::bind(p.as_pointer()));
    return;
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    {
        object!(
            p,
            std_shared_ptr_A_::constructor_3_1({
                let __p = Ptr::alloc(<A as ZeroInitialization>::zero_init());
                A::constructor_1(__p.clone(), 1);
                __p
            })
        );
        object!(
            q,
            std_shared_ptr_A_::constructor_9(LvalueRef::bind(p.as_pointer()))
        );
        printf!(
            b"%ld %d ",
            ({ std_shared_ptr_A_::use_count(LvalueRef::bind(p.as_pointer()),) }),
            ({ std_shared_ptr_A_::operator_arrow(LvalueRef::bind(q.as_pointer()),) })
                .with(|__s| __s.k)
        );
        {
            temporary!(__tmp_9: Value<std_shared_ptr_A_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(
                    __tmp_9,
                    std_shared_ptr_A_::constructor_9(
                        __tmp_9.as_pointer(),
                        LvalueRef::bind(p.as_pointer())
                    )
                );
                by_10(ParameterObject::bind(__tmp_9.as_pointer()))
            })
        };
        {
            temporary!(__tmp_10: Value<std_shared_ptr_A_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(
                    __tmp_10,
                    std_shared_ptr_A_::constructor_11(
                        __tmp_10.as_pointer(),
                        RvalueRef::bind(q.as_pointer())
                    )
                );
                by_10(ParameterObject::bind(__tmp_10.as_pointer()))
            })
        };
        printf!(
            b"%ld %d ",
            ({ std_shared_ptr_A_::use_count(LvalueRef::bind(p.as_pointer()),) }),
            (({ operator_eq_9(LvalueRef::bind(q.as_pointer()), Ptr::<()>::null().to_any(),) })
                as i32)
        );
        {
            temporary!(__tmp_11: Value<std_shared_ptr_A_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(__tmp_11, ({ mk_11(__tmp_11.as_pointer(), 2,) }));
                assign!(p = RvalueRef(__tmp_11))
            })
        };
        printf!(
            b"%d ",
            ({ std_shared_ptr_A_::operator_deref(LvalueRef::bind(p.as_pointer()),) })
                .as_pointer()
                .with(|__s| (__s).k)
        );
        ({ std_shared_ptr_A_::reset(LvalueRef::bind(p.as_pointer())) });
        printf!(
            b"%d ",
            (({ std_shared_ptr_A_::to_bool(LvalueRef::bind(p.as_pointer()),) }) as i32)
        );
        ({
            std_shared_ptr_A_::reset_25_struct_A_void(LvalueRef::bind(p.as_pointer()), {
                let __p = Ptr::alloc(<A as ZeroInitialization>::zero_init());
                A::constructor_1(__p.clone(), 3);
                __p
            })
        });
        if ({ std_shared_ptr_A_::to_bool(LvalueRef::bind(p.as_pointer())) }) {
            printf!(b"yes ");
        }
    }
    printf!(b"\n");
    {
        object!(a, (std_shared_ptr_Node_), |a| {
            temporary!(__tmp_12: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(__tmp_12 = Rc::new(RefCell::new(1)));
                make_shared_4(a.clone(), RvalueRef::bind(__tmp_12.as_pointer()))
            })
        });
        {
            temporary!(__tmp_14: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_13: Value<std_shared_ptr_Node_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(
                    __tmp_13,
                    ({
                        temporary!(__tmp_14 = Rc::new(RefCell::new(2)));
                        make_shared_4(
                            __tmp_13.as_pointer(),
                            RvalueRef::bind(__tmp_14.as_pointer()),
                        )
                    })
                );
                assign!(
                    *field_ptr!(
                        ({
                            std_shared_ptr_Node_::operator_arrow(LvalueRef::bind(a.as_pointer()))
                        }),
                        next
                    ) = RvalueRef(__tmp_13)
                )
            })
        };
        std_weak_ptr_Node_::operator_assign_10_struct_Node_void(
            LvalueRef::bind(field_ptr!(
                ({
                    std_shared_ptr_Node_::operator_arrow(LvalueRef::bind(field_ptr!(
                        ({
                            std_shared_ptr_Node_::operator_arrow(LvalueRef::bind(a.as_pointer()))
                        }),
                        next
                    )))
                }),
                prev
            )),
            LvalueRef::bind(a.as_pointer()),
        );
        printf!(
            b"%ld %ld ",
            ({ std_shared_ptr_Node_::use_count(LvalueRef::bind(a.as_pointer()),) }),
            ({
                std_shared_ptr_Node_::use_count(LvalueRef::bind(field_ptr!(
                    ({ std_shared_ptr_Node_::operator_arrow(LvalueRef::bind(a.as_pointer()),) }),
                    next
                )))
            })
        );
        {
            object!(s, (std_shared_ptr_Node_), |s| ({
                std_weak_ptr_Node_::lock(
                    LvalueRef::bind(field_ptr!(
                        ({
                            std_shared_ptr_Node_::operator_arrow(LvalueRef::bind(field_ptr!(
                                ({
                                    std_shared_ptr_Node_::operator_arrow(LvalueRef::bind(
                                        a.as_pointer(),
                                    ))
                                }),
                                next
                            )))
                        }),
                        prev
                    )),
                    s.clone(),
                )
            }));
            if ({ std_shared_ptr_Node_::to_bool(LvalueRef::bind(s.as_pointer())) }) {
                printf!(
                    b"%d %ld ",
                    ({ std_shared_ptr_Node_::operator_arrow(LvalueRef::bind(s.as_pointer()),) })
                        .with(|__s| __s.v),
                    ({ std_shared_ptr_Node_::use_count(LvalueRef::bind(s.as_pointer()),) })
                );
            }
        }
        object!(
            w,
            std_weak_ptr_Node_::constructor_4_1(LvalueRef::bind(a.as_pointer()))
        );
        {
            temporary!(__tmp_15: Value<std_shared_ptr_Node_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(
                    __tmp_15,
                    std_shared_ptr_Node_::constructor_2(
                        __tmp_15.as_pointer(),
                        Ptr::<()>::null().to_any()
                    )
                );
                assign!(a = RvalueRef(__tmp_15))
            })
        };
        printf!(
            b"exp%d ",
            (({ std_weak_ptr_Node_::expired(LvalueRef::bind(w.as_pointer()),) }) as i32)
        );
    }
    printf!(b"\n");
    {
        object!(b, (std_shared_ptr_Base_), |b| {
            temporary!(__tmp_16: Value<std_shared_ptr_Der_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            std_shared_ptr_Base_::constructor_12_2(
                b.clone(),
                RvalueRef::bind(temporary!(
                    __tmp_16,
                    ({ make_shared_5(__tmp_16.as_pointer(),) })
                )),
            )
        });
        printf!(
            b"%d ",
            ({
                Base::f_virtual(LvalueRef::bind(
                    ({ std_shared_ptr_Base_::operator_arrow(LvalueRef::bind(b.as_pointer())) }),
                ))
            })
        );
        object!(d, (std_shared_ptr_Der_), |d| ({
            dynamic_pointer_cast_7(d.clone(), LvalueRef::bind(b.as_pointer()))
        }));
        printf!(
            b"%d %ld ",
            ({ std_shared_ptr_Der_::operator_arrow(LvalueRef::bind(d.as_pointer()),) })
                .with(|__s| __s.x),
            ({ std_shared_ptr_Base_::use_count(LvalueRef::bind(b.as_pointer()),) })
        );
        object!(s, (std_shared_ptr_Der_), |s| ({
            static_pointer_cast_6(s.clone(), LvalueRef::bind(b.as_pointer()))
        }));
        field!(
            ({ std_shared_ptr_Der_::operator_arrow(LvalueRef::bind(s.as_pointer()),) }),
            x
        )
        .write(9);
        printf!(
            b"%d ",
            ({
                Base::f_virtual(LvalueRef::bind(
                    ({ std_shared_ptr_Base_::operator_arrow(LvalueRef::bind(b.as_pointer())) }),
                ))
            })
        );
        object!(
            raw_,
            std_shared_ptr_Base_::constructor_3_1({
                let __p = Ptr::alloc(<Der as ZeroInitialization>::zero_init());
                Der::constructor_1(__p.clone());
                __p
            })
        );
        assign!(b = raw_);
    }
    printf!(b"\n");
    {
        object!(v, (CxxVector<std_shared_ptr_A_>), |v| CxxVector::construct(
            (v.clone()),
            ()
        ));
        {
            let i: Value<i32> = Rc::new(RefCell::new(0));
            'loop_: while ((*i.borrow()) < 3) {
                'for_body: {
                    {
                        temporary!(__tmp_17: Value<std_shared_ptr_A_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                        CxxVector::push_back(
                            (v.as_pointer()).bind_lvalue(),
                            (temporary!(
                                __tmp_17,
                                ({
                                    make_shared_3(
                                        __tmp_17.as_pointer(),
                                        LvalueRef::bind(i.as_pointer()),
                                    )
                                })
                            ))
                            .bind_rvalue(),
                        )
                    };
                }
                (*i.borrow_mut()).postfix_inc();
            }
        }
        object!(w, (CxxVector<std_shared_ptr_A_>), |w| CxxVector::construct(
            (w.clone()),
            ((v.as_pointer()).bind_lvalue_const(),)
        ));
        printf!(
            b"%ld ",
            ({
                std_shared_ptr_A_::use_count(LvalueRef::bind(
                    ({ (*v.borrow()).element((0_usize)) }),
                ))
            })
        );
        CxxVector::clear((v.as_pointer()).bind_lvalue());
        printf!(
            b"%ld ",
            ({
                std_shared_ptr_A_::use_count(LvalueRef::bind(
                    ({ (*w.borrow()).element((1_usize)) }),
                ))
            })
        );
        {
            temporary!(__tmp_18: Value<RandomAccessIterator<std_shared_ptr_A_> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            CxxVector::erase(
                (w.as_pointer()).bind_lvalue(),
                (temporary!(
                    __tmp_18,
                    Constructor::construct(
                        (__tmp_18.as_pointer()),
                        (
                            (({ Rc::new(RefCell::new((*w.borrow()).begin())) }).as_pointer())
                                .bind_lvalue_const(),
                        )
                    )
                ))
                .bind_parameter_object(),
            )
        };
        CxxVector::pop_back((w.as_pointer()).bind_lvalue());
    }
    printf!(b"\n");
    {
        object!(u, (std_unique_ptr_A__std_default_delete_A__), |u| {
            temporary!(__tmp_19: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(__tmp_19 = Rc::new(RefCell::new(7)));
                make_unique_1(u.clone(), RvalueRef::bind(__tmp_19.as_pointer()))
            })
        });
        object!(
            s,
            std_shared_ptr_A_::constructor_15_2(RvalueRef::bind(u.as_pointer()))
        );
        printf!(
            b"%d ",
            ({ std_shared_ptr_A_::operator_arrow(LvalueRef::bind(s.as_pointer()),) })
                .with(|__s| __s.k)
        );
        let t: Value<std_shared_ptr_A_> = Rc::new(RefCell::new(<std_shared_ptr_A_>::default()));
        let _dtor_t = DestroyGuard::new(&t);
        assign!(t = s);
        ({
            std_shared_ptr_A_::swap(
                LvalueRef::bind(t.as_pointer()),
                LvalueRef::bind(s.as_pointer()),
            )
        });
        printf!(
            b"%d ",
            (({
                operator_eq_8(
                    LvalueRef::bind(s.as_pointer()),
                    LvalueRef::bind(t.as_pointer()),
                )
            }) as i32)
        );
        object!(
            c,
            std_shared_ptr_const_A_::constructor_10_1(LvalueRef::bind(s.as_pointer()))
        );
        printf!(
            b"%d ",
            ({ std_shared_ptr_const_A_::operator_arrow(LvalueRef::bind(c.as_pointer()),) })
                .with(|__s| __s.k)
        );
    }
    printf!(b"\n");
    0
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
impl Constructor<(RvalueRef<Self>,)> for std_shared_ptr_A_ {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        std_shared_ptr_A_::constructor_11(__return.clone(), RvalueRef::bind((args).clone()));
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for std_shared_ptr_A_ {
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        std_shared_ptr_A_::constructor_9(__return.clone(), LvalueRef::bind((args).clone()));
    }
}
libcc2rs::foreign_struct!(sigval);
libcc2rs::foreign_struct!(itimerspec);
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
impl CopyAssignable for std_shared_ptr_const_A_ {
    fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_shared_ptr_const_A_::copy_assign is never defined")
    }
}
impl MoveAssignable for std_shared_ptr_const_A_ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_shared_ptr_const_A_::move_assign is never defined")
    }
}
impl MoveAssignable for std_unique_ptr_A__std_default_delete_A__ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_unique_ptr_A__std_default_delete_A__::move_assign is never defined")
    }
}
impl MoveAssignable for std_weak_ptr_Node_ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_weak_ptr_Node_::move_assign is never defined")
    }
}
pub fn __cpp2rust_init_globals() {}
