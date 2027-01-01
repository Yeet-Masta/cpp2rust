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
#[byte_size(24)]
pub struct Env {
    #[offset(0)]
    #[byte_size(8)]
    pub __vptr: VPtr<Env_VTable>,
    #[offset(8)]
    pub value: i32,
    #[offset(16)]
    #[byte_size(8)]
    pub self_: Ptr<i32>,
}
pub struct Env_VTable {
    pub __type: TypeInfo,
    pub __cast: fn(Ptr<Env>, ::std::any::TypeId) -> Option<Box<dyn ::std::any::Any>>,
    pub __delete: fn(Ptr<Env>),
    pub __destroy: fn(Ptr<Env>),
    pub get: fn(LvalueRef<Env>) -> i32,
}
impl Env {
    const __VTABLE_0: Env_VTable = Env_VTable {
        __type: TypeInfo::of::<Env>(c"3Env"),
        __cast: |__this, __type| {
            let __p = __this;
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<Env>() {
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
        get: |__this| Env::get(LvalueRef::bind(__this.as_pointer())),
    };
    pub fn get_virtual(this: LvalueRef<Env>) -> i32 {
        let __f = this.as_pointer().with(|__s| __s.__vptr).get().get;
        __f(this)
    }
}
impl Env {
    fn delete_virtual(__p: Ptr<Env>) {
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl Env {
    fn destroy_virtual(this: LvalueRef<Env>) {
        let __p = this.as_pointer();
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl Env {
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, __vptr).write(VPtr::new(&Env::__VTABLE_0));
        field!(this, value).write(7);
        field!(this, self_).write((field_ptr!(this, value)));
    }
    pub fn get(this: LvalueRef<Self>) -> i32 {
        let this = this.as_pointer();
        return (field!(this, self_).cloned().read());
    }
    pub fn set(this: LvalueRef<Self>, mut v: i32) {
        let this = this.as_pointer();
        field!(this, value).write(v);
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: LvalueRef<Const<Env>>) {
        let _a0 = _a0.const_cast();
        field!(this, __vptr).write(VPtr::new(&Env::__VTABLE_0));
        field!(this, value).write(field!(_a0, value).read());
        field!(this, self_).write(field!(_a0, self_).cloned());
    }
}
impl Destructible for Env {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        field!(this, __vptr).write(VPtr::new(&Env::__VTABLE_0));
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
#[byte_size(24)]
pub struct Derived {
    #[offset(0)]
    #[byte_size(24)]
    pub __base: Env,
}
impl Derived {
    const __VTABLE_0: Env_VTable = Env_VTable {
        __type: TypeInfo::of::<Derived>(c"7Derived"),
        __cast: |__this, __type| {
            let __p = (__this).derived_ptr::<Derived>(offset_of_field!(Derived, __base));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<Derived>() {
                return Some(Box::new(__p.clone()));
            }
            if __type == ::std::any::TypeId::of::<Env>() {
                return Some(Box::new(
                    (__p).map_non_null(|__p| field_ptr!(__p, __base)).clone(),
                ));
            }
            None
        },
        __delete: |__this| {
            let __p = (__this).derived_ptr::<Derived>(offset_of_field!(Derived, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = (__this).derived_ptr::<Derived>(offset_of_field!(Derived, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        get: |__this| {
            Derived::get(LvalueRef::bind(
                (__this.as_pointer()).derived_ptr::<Derived>(offset_of_field!(Derived, __base)),
            ))
        },
    };
    pub fn get_virtual(this: LvalueRef<Derived>) -> i32 {
        Env::get_virtual(LvalueRef::bind(
            (this.as_pointer()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
}
impl Derived {
    fn delete_virtual(__p: Ptr<Derived>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl Derived {
    fn destroy_virtual(this: LvalueRef<Derived>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl Derived {
    pub fn get(this: LvalueRef<Self>) -> i32 {
        let this = this.as_pointer();
        return (({ Env::get(LvalueRef::bind(field_ptr!(this, __base))) }) * 10);
    }
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<Derived>>) {
        let _a0 = _a0.const_cast();
        Env::constructor_3(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(&Derived::__VTABLE_0));
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<Derived>) {
        let _a0 = _a0.as_pointer();
        Env::constructor_3(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(&Derived::__VTABLE_0));
    }
    pub fn constructor_1(this: Ptr<Self>) {
        Env::constructor_1(field_ptr!(this, __base));
        field!(field!(this, __base), __vptr).write(VPtr::new(&Derived::__VTABLE_0));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(24)]
pub struct Single_Derived_ {
    #[offset(0)]
    #[byte_size(24)]
    storage_: std_aligned_storage_24__8__type,
}
impl Single_Derived_ {
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, storage_).write(<std_aligned_storage_24__8__type>::default());
        {
            let __p = ((field_ptr!(this, storage_)).to_any()).reinterpret_cast::<Derived>();
            Derived::constructor_1(__p.clone());
            __p
        };
    }
    pub fn env(this: LvalueRef<Self>) -> Ptr<Env> {
        let this = this.as_pointer();
        return (field_ptr!(this, storage_)).reinterpret_cast::<Env>();
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(24)]
pub struct Bytes_Derived_ {
    #[offset(0)]
    #[byte_size(24)]
    #[array_len(24)]
    storage_: Box<[u8]>,
}
impl Bytes_Derived_ {
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, storage_).write((0..24).map(|_| 0_u8).collect::<Box<[u8]>>());
        {
            let __p = ((array_field_ptr!(this, storage_)).to_any()).reinterpret_cast::<Derived>();
            Derived::constructor_1(__p.clone());
            __p
        };
    }
    pub fn env(this: LvalueRef<Self>) -> Ptr<Derived> {
        let this = this.as_pointer();
        return array_field_ptr!(this, storage_).reinterpret_cast::<Derived>();
    }
}
pub fn first_1() -> Ptr<Env> {
    let _ = s_2.with(|_| ());
    return ({ Single_Derived_::env(LvalueRef::bind(s_2.with(|v| v.as_pointer()))) });
}
thread_local!(
    static s_2: Value<Single_Derived_> = {
        let __v: Value<Single_Derived_> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        Single_Derived_::constructor_1(__v.as_pointer());
        __v
    };
);
pub fn second_3() -> Ptr<Env> {
    let _ = s_4.with(|_| ());
    return ({ Bytes_Derived_::env(LvalueRef::bind(s_4.with(|v| v.as_pointer()))) })
        .map_non_null(|__p| field_ptr!(__p, __base));
}
thread_local!(
    static s_4: Value<Bytes_Derived_> = {
        let __v: Value<Bytes_Derived_> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        Bytes_Derived_::constructor_1(__v.as_pointer());
        __v
    };
);
#[derive(TypeTraits, CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(8)]
pub struct Compare_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __vptr: VPtr<Compare__VTable>,
}
pub struct Compare__VTable {
    pub __type: TypeInfo,
    pub __cast: fn(Ptr<Compare_>, ::std::any::TypeId) -> Option<Box<dyn ::std::any::Any>>,
    pub __delete: fn(Ptr<Compare_>),
    pub __destroy: fn(Ptr<Compare_>),
    pub compare: fn(LvalueRef<Const<Compare_>>, i32, i32) -> i32,
    pub base: fn(LvalueRef<Const<Compare_>>) -> i32,
}
impl Compare_ {
    const __VTABLE_0: Compare__VTable = Compare__VTable {
        __type: TypeInfo::of::<Compare_>(c"7Compare"),
        __cast: |__this, __type| {
            let __p = __this;
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<Compare_>() {
                return Some(Box::new(__p.clone()));
            }
            None
        },
        __delete: |_| pure_virtual_call(),
        __destroy: |_| pure_virtual_call(),
        compare: |__this, __a0, __a1| pure_virtual_call(),
        base: |__this| Compare_::base(LvalueRef::bind(__this.const_cast())),
    };
    pub fn compare_virtual(this: LvalueRef<Const<Compare_>>, __a0: i32, __a1: i32) -> i32 {
        let __f = this.const_cast().with(|__s| __s.__vptr).get().compare;
        __f(this, __a0, __a1)
    }
    pub fn base_virtual(this: LvalueRef<Const<Compare_>>) -> i32 {
        let __f = this.const_cast().with(|__s| __s.__vptr).get().base;
        __f(this)
    }
}
impl Compare_ {
    fn delete_virtual(__p: Ptr<Compare_>) {
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl Compare_ {
    fn destroy_virtual(this: LvalueRef<Compare_>) {
        let __p = this.as_pointer();
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl Compare_ {
    pub fn base(this: LvalueRef<Const<Self>>) -> i32 {
        let this = this.const_cast();
        return 1;
    }
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<Compare_>>) {
        let _a0 = _a0.const_cast();
        field!(this, __vptr).write(VPtr::new(&Compare_::__VTABLE_0));
    }
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, __vptr).write(VPtr::new(&Compare_::__VTABLE_0));
    }
}
impl Destructible for Compare_ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        field!(this, __vptr).write(VPtr::new(&Compare_::__VTABLE_0));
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
#[byte_size(8)]
pub struct Less {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: Compare_,
}
impl Less {
    const __VTABLE_0: Compare__VTable = Compare__VTable {
        __type: TypeInfo::of::<Less>(c"4Less"),
        __cast: |__this, __type| {
            let __p = (__this).derived_ptr::<Less>(offset_of_field!(Less, __base));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<Less>() {
                return Some(Box::new(__p.clone()));
            }
            if __type == ::std::any::TypeId::of::<Compare_>() {
                return Some(Box::new(
                    (__p).map_non_null(|__p| field_ptr!(__p, __base)).clone(),
                ));
            }
            None
        },
        __delete: |__this| {
            let __p = (__this).derived_ptr::<Less>(offset_of_field!(Less, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = (__this).derived_ptr::<Less>(offset_of_field!(Less, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        compare: |__this, __a0, __a1| {
            Less::compare(
                LvalueRef::bind(
                    (__this.const_cast()).derived_ptr::<Less>(offset_of_field!(Less, __base)),
                ),
                __a0,
                __a1,
            )
        },
        base: |__this| Compare_::base(LvalueRef::bind(__this.const_cast())),
    };
    pub fn compare_virtual(this: LvalueRef<Const<Less>>, __a0: i32, __a1: i32) -> i32 {
        Compare_::compare_virtual(
            LvalueRef::bind((this.const_cast()).map_non_null(|__p| field_ptr!(__p, __base))),
            __a0,
            __a1,
        )
    }
}
impl Less {
    fn delete_virtual(__p: Ptr<Less>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl Less {
    fn destroy_virtual(this: LvalueRef<Less>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl Less {
    pub fn compare(this: LvalueRef<Const<Self>>, mut a: i32, mut b: i32) -> i32 {
        let this = this.const_cast();
        return ((a < b) as i32);
    }
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<Less>>) {
        let _a0 = _a0.const_cast();
        Compare_::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(&Less::__VTABLE_0));
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<Less>) {
        let _a0 = _a0.as_pointer();
        Compare_::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(&Less::__VTABLE_0));
    }
    pub fn constructor_1(this: Ptr<Self>) {
        Compare_::constructor_1(field_ptr!(this, __base));
        field!(field!(this, __base), __vptr).write(VPtr::new(&Less::__VTABLE_0));
    }
}
impl Forever_Less_ {
    pub fn constructor_1_1(this: Ptr<Self>) {
        field!(this, storage_).write(<std_aligned_storage_8__8__type>::default());
        {
            let __p = ((field_ptr!(this, storage_)).to_any()).reinterpret_cast::<Less>();
            Less::constructor_1(__p.clone());
            __p
        };
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct Forever_Less_ {
    #[offset(0)]
    #[byte_size(8)]
    storage_: std_aligned_storage_8__8__type,
}
impl Forever_Less_ {
    pub fn get(this: LvalueRef<Self>) -> Ptr<Less> {
        let this = this.as_pointer();
        return (field_ptr!(this, storage_)).reinterpret_cast::<Less>();
    }
}
pub fn less_6() -> Ptr<Compare_> {
    let _ = s_7.with(|_| ());
    return ({ Forever_Less_::get(LvalueRef::bind(s_7.with(|v| v.as_pointer()))) })
        .map_non_null(|__p| field_ptr!(__p, __base));
}
thread_local!(
    static s_7: Value<Forever_Less_> = {
        let __v: Value<Forever_Less_> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        Forever_Less_::constructor_1_1(__v.as_pointer());
        __v
    };
);
thread_local!(
    pub static global_8: Value<Bytes_Derived_> = {
        let __v: Value<Bytes_Derived_> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        Bytes_Derived_::constructor_1(__v.as_pointer());
        __v
    };
);
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    printf!(
        b"%d %d\n",
        ({ Compare_::compare_virtual(LvalueRef::bind(({ less_6() })), 1, 2,) }),
        ({ Compare_::base_virtual(LvalueRef::bind(({ less_6() })),) })
    );
    ({ Env::set(LvalueRef::bind(({ first_1() })), 3) });
    ({ Env::set(LvalueRef::bind(({ second_3() })), 4) });
    ({
        Env::set(
            LvalueRef::bind(field_ptr!(
                ({ Bytes_Derived_::env(LvalueRef::bind(global_8.with(|v| v.as_pointer())),) }),
                __base
            )),
            5,
        )
    });
    printf!(
        b"%d %d %d\n",
        ({ Env::get_virtual(LvalueRef::bind(({ first_1() })),) }),
        ({ Env::get_virtual(LvalueRef::bind(({ second_3() })),) }),
        ({
            Derived::get_virtual(LvalueRef::bind(
                ({ Bytes_Derived_::env(LvalueRef::bind(global_8.with(|v| v.as_pointer()))) }),
            ))
        })
    );
    object!(local, Bytes_Derived_::constructor_1());
    ({
        Env::set(
            LvalueRef::bind(field_ptr!(
                ({ Bytes_Derived_::env(LvalueRef::bind(local.as_pointer()),) }),
                __base
            )),
            6,
        )
    });
    printf!(
        b"%d\n",
        ({
            Derived::get_virtual(LvalueRef::bind(
                ({ Bytes_Derived_::env(LvalueRef::bind(local.as_pointer())) }),
            ))
        })
    );
    0
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(8)]
pub struct anon_0 {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(VaArg, FnPtrArg, Trivial, ByteRepr, Clone, ZeroInitialization)]
#[byte_size(24)]
pub struct std_aligned_storage_24__8__type {
    #[offset(0)]
    #[byte_size(24)]
    #[array_len(24)]
    __bytes: Box<[u8]>,
}
impl std_aligned_storage_24__8__type {
    pub fn __data(this: Ptr<Self>) -> Ptr<u8> {
        this.reinterpret_cast()
    }
    pub fn __align(this: Ptr<Self>) -> Ptr<anon_0> {
        this.reinterpret_cast()
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(8)]
pub struct anon_5 {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(VaArg, FnPtrArg, Trivial, ByteRepr, Clone, ZeroInitialization)]
#[byte_size(8)]
pub struct std_aligned_storage_8__8__type {
    #[offset(0)]
    #[byte_size(8)]
    #[array_len(8)]
    __bytes: Box<[u8]>,
}
impl std_aligned_storage_8__8__type {
    pub fn __data(this: Ptr<Self>) -> Ptr<u8> {
        this.reinterpret_cast()
    }
    pub fn __align(this: Ptr<Self>) -> Ptr<anon_5> {
        this.reinterpret_cast()
    }
}
libcc2rs::foreign_struct!(std_aligned_storage_24__8__type);
libcc2rs::foreign_struct!(anon_0);
libcc2rs::foreign_struct!(std_aligned_storage_8__8__type);
libcc2rs::foreign_struct!(anon_5);
pub fn __cpp2rust_init_globals() {
    let _ = global_8.with(|_| ());
}
