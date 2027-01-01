extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
thread_local!(
    pub static count_0: Value<i32> = Rc::new(RefCell::new(0_i32));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(4)]
pub struct Tmp {
    #[offset(0)]
    pub v: i32,
}
impl Tmp {
    pub fn constructor_1(this: Ptr<Self>, mut v: i32) {
        field!(this, v).write(v);
        printf!(b"tmp %d\n", v);
    }
    pub fn addr(this: LvalueRef<Self>) -> Ptr<i32> {
        let this = this.as_pointer();
        return field_ptr!(this, v);
    }
}
impl Destructible for Tmp {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        printf!(b"~tmp %d\n", field!(this, v).read());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(4)]
pub struct Held {
    #[offset(0)]
    pub v: i32,
}
impl Held {
    pub fn constructor_1(this: Ptr<Self>, mut p: Ptr<i32>) {
        field!(this, v).write(p.read());
    }
    pub fn operator_new(mut n: usize) -> AnyPtr {
        printf!(b"new\n");
        return libcc2rs::c_malloc(n);
    }
    pub fn operator_delete(mut p: AnyPtr) {
        printf!(b"delete\n");
        libcc2rs::c_free((p).clone());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(4)]
pub struct Plain {
    #[offset(0)]
    pub v: i32,
}
impl Plain {
    pub fn constructor_1(this: Ptr<Self>, mut p: Ptr<i32>) {
        field!(this, v).write(p.read());
    }
}
pub fn use_1(mut p: Ptr<Held>) {
    printf!(b"use %d\n", field!(p, v).read());
    {
        let __p = (p).clone();
        if !__p.is_null() {
            {
                Held::operator_delete(__p.to_any())
            };
        }
    };
}
pub fn use_2(mut p: Ptr<Plain>) {
    printf!(b"use %d\n", field!(p, v).read());
    p.delete();
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible, MoveAssignable)]
#[byte_size(4)]
pub struct Over {
    #[offset(0)]
    pub v: i32,
}
impl Over {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_2(this: Ptr<Self>, o: LvalueRef<Over>) {
        let o = o.as_pointer();
        field!(this, v).write(field!(o, v).read() + 1);
    }
    pub fn constructor_3(this: Ptr<Self>, o: LvalueRef<Const<Over>>) {
        let o = o.const_cast();
        field!(this, v).write(field!(o, v).read() + 2);
    }
    pub fn operator_assign_4(this: LvalueRef<Self>, o: LvalueRef<Over>) -> LvalueRef<Over> {
        let this = this.as_pointer();
        let o = o.as_pointer();
        field!(this, v).write(field!(o, v).read() + 10);
        return LvalueRef::bind((this).clone());
    }
}
impl CopyAssignable for Over {
    fn copy_assign(this: LvalueRef<Self>, o: LvalueRef<Const<Over>>) -> LvalueRef<Over> {
        let this = this.as_pointer();
        let o = o.const_cast();
        field!(this, v).write(field!(o, v).read() + 20);
        return LvalueRef::bind((this).clone());
    }
}
impl Default for Over {
    fn default() -> Self {
        { Over { v: 0 } }
    }
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(4)]
pub struct HasOver {
    #[offset(0)]
    #[byte_size(4)]
    pub o: Over,
}
impl HasOver {
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<HasOver>>) {
        let _a0 = _a0.const_cast();
        Over::constructor_3(field_ptr!(this, o), LvalueRef::bind(field_ptr!(_a0, o)));
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<HasOver>) {
        let _a0 = _a0.as_pointer();
        Over::constructor_3(field_ptr!(this, o), LvalueRef::bind(field_ptr!(_a0, o)));
    }
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for HasOver {
    fn default() -> Self {
        {
            HasOver {
                o: <Over>::default(),
            }
        }
    }
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(4)]
pub struct DerOver {
    #[offset(0)]
    #[byte_size(4)]
    pub __base: Over,
}
impl DerOver {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: LvalueRef<Const<DerOver>>) {
        let _a0 = _a0.const_cast();
        Over::constructor_3(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
    }
    pub fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<DerOver>) {
        let _a0 = _a0.as_pointer();
        Over::constructor_3(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
    }
}
impl Default for DerOver {
    fn default() -> Self {
        {
            DerOver {
                __base: <Over>::default(),
            }
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(4)]
pub struct Explicit {
    #[offset(0)]
    pub v: i32,
}
impl Explicit {
    pub fn to_i32(self_: LvalueRef<Const<Explicit>>) -> i32 {
        let self_ = self_.const_cast();
        return 42;
    }
    pub fn get(self_: LvalueRef<Const<Explicit>>, mut k: i32) -> i32 {
        let self_ = self_.const_cast();
        return { field!(self_, v).read() } * { k };
    }
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for Explicit {
    fn default() -> Self {
        { Explicit { v: 3 } }
    }
}
pub fn id_3(__args: Box<[VaArg]>) -> i32 {
    let __args: Value<Box<[VaArg]>> = Rc::new(RefCell::new(__args.into()));
    return 1;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(16)]
pub struct Base {
    #[offset(0)]
    #[byte_size(8)]
    pub __vptr: VPtr<Base_VTable>,
    #[offset(8)]
    pub x: i32,
}
pub struct Base_VTable {
    pub __type: TypeInfo,
    pub __cast: fn(Ptr<Base>, ::std::any::TypeId) -> Option<Box<dyn ::std::any::Any>>,
    pub __delete: fn(Ptr<Base>),
    pub __destroy: fn(Ptr<Base>),
}
impl Base {
    const __VTABLE_0: Base_VTable = Base_VTable {
        __type: TypeInfo::of::<Base>(c"4Base"),
        __cast: |__this, __type| {
            let __p = __this;
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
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
    };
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
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<Base>>) {
        let _a0 = _a0.const_cast();
        field!(this, __vptr).write(VPtr::new(&Base::__VTABLE_0));
        field!(this, x).write(field!(_a0, x).read());
    }
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, __vptr).write(VPtr::new(&Base::__VTABLE_0));
        field!(this, x).write(1);
    }
}
impl Destructible for Base {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        field!(this, __vptr).write(VPtr::new(&Base::__VTABLE_0));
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
pub struct Der {
    #[offset(0)]
    #[byte_size(8)]
    #[not_assigned]
    pub __vbase_ptr: Ptr<Base>,
    #[offset(8)]
    #[byte_size(16)]
    pub __vbase: VirtualBase<Base>,
}
impl Der {
    const __VTABLE_0: Base_VTable = Base_VTable {
        __type: TypeInfo::of::<Der>(c"3Der"),
        __cast: |__this, __type| {
            let __p = VirtualBase::<Base>::owner::<Der>(&(__this));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<Der>() {
                return Some(Box::new(__p.clone()));
            }
            None
        },
        __delete: |__this| {
            let __p = VirtualBase::<Base>::owner::<Der>(&(__this));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = VirtualBase::<Base>::owner::<Der>(&(__this));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
    };
}
impl Der {
    fn delete_virtual(__p: Ptr<Der>) {
        let __p = (__p).map_non_null(|__p| __p.with(|__s| __s.__vbase_ptr.clone()));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl Der {
    fn destroy_virtual(this: LvalueRef<Der>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| __p.with(|__s| __s.__vbase_ptr.clone()));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl Der {
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<Der>>) {
        Self::constructor_2_base(this, true, _a0)
    }
    pub fn constructor_2_base(this: Ptr<Self>, __complete: bool, _a0: LvalueRef<Const<Der>>) {
        let _a0 = _a0.const_cast();
        field!(this, __vbase_ptr).write(VirtualBase::init(
            field_ptr!(this, __vbase),
            __complete,
            this.clone().with(|__s| __s.__vbase_ptr.clone()),
        ));
        if __complete {
            Base::constructor_2(
                this.clone().with(|__s| __s.__vbase_ptr.clone()),
                LvalueRef::bind(field!(_a0, __vbase_ptr).cloned()),
            );
        }
        VirtualBase::set_owner(
            this.clone().with(|__s| __s.__vbase_ptr.clone()),
            this.clone(),
        );
        field!(this.with(|__s| __s.__vbase_ptr.clone()), __vptr).write(VPtr::new(&Der::__VTABLE_0));
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<Der>) {
        Self::constructor_3_base(this, true, _a0)
    }
    pub fn constructor_3_base(this: Ptr<Self>, __complete: bool, _a0: RvalueRef<Der>) {
        let _a0 = _a0.as_pointer();
        field!(this, __vbase_ptr).write(VirtualBase::init(
            field_ptr!(this, __vbase),
            __complete,
            this.clone().with(|__s| __s.__vbase_ptr.clone()),
        ));
        if __complete {
            Base::constructor_2(
                this.clone().with(|__s| __s.__vbase_ptr.clone()),
                LvalueRef::bind({ (*_a0.upgrade().deref()).__vbase_ptr.clone() }),
            );
        }
        VirtualBase::set_owner(
            this.clone().with(|__s| __s.__vbase_ptr.clone()),
            this.clone(),
        );
        field!(this.with(|__s| __s.__vbase_ptr.clone()), __vptr).write(VPtr::new(&Der::__VTABLE_0));
    }
    pub fn constructor_1(this: Ptr<Self>) {
        Self::constructor_1_base(this, true)
    }
    pub fn constructor_1_base(this: Ptr<Self>, __complete: bool) {
        field!(this, __vbase_ptr).write(VirtualBase::init(
            field_ptr!(this, __vbase),
            __complete,
            this.clone().with(|__s| __s.__vbase_ptr.clone()),
        ));
        if __complete {
            Base::constructor_1(this.clone().with(|__s| __s.__vbase_ptr.clone()));
        }
        VirtualBase::set_owner(
            this.clone().with(|__s| __s.__vbase_ptr.clone()),
            this.clone(),
        );
        field!(this.with(|__s| __s.__vbase_ptr.clone()), __vptr).write(VPtr::new(&Der::__VTABLE_0));
    }
}
thread_local!(
    pub static base_ptr_4: Value<Ptr<Base>> = Rc::new(RefCell::new(Ptr::<Base>::null()));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(12)]
pub struct Pad {
    #[offset(0)]
    pub c: i8,
    #[offset(4)]
    pub i: i32,
    #[offset(8)]
    #[bits(64, 5)]
    pub s: i16,
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(VaArg, FnPtrArg, Trivial, Record, Clone, ZeroInitialization)]
#[byte_size(4)]
pub struct anon_5 {
    #[offset(0)]
    #[byte_size(4)]
    #[array_len(4)]
    __bytes: Box<[u8]>,
}
impl anon_5 {
    pub fn gi(this: Ptr<Self>) -> Ptr<i32> {
        this.reinterpret_cast()
    }
    pub fn gf(this: Ptr<Self>) -> Ptr<f32> {
        this.reinterpret_cast()
    }
}
thread_local!(
    pub static anon_5: Value<anon_5> = Rc::new(RefCell::new(<anon_5>::default()));
);
pub fn hash_6(mut d: f64) -> u32 {
    anon_7::asdouble(anon_7.with(|v| v.as_pointer())).write(d);
    return (elem!(anon_7::asint(anon_7.with(|v| v.as_pointer())), 0).read())
        ^ (elem!(anon_7::asint(anon_7.with(|v| v.as_pointer())), 1).read());
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(VaArg, FnPtrArg, Trivial, Record, Clone, ZeroInitialization)]
#[byte_size(8)]
pub struct anon_7 {
    #[offset(0)]
    #[byte_size(8)]
    #[array_len(8)]
    __bytes: Box<[u8]>,
}
impl anon_7 {
    pub fn asint(this: Ptr<Self>) -> Ptr<u32> {
        this.reinterpret_cast()
    }
    pub fn asdouble(this: Ptr<Self>) -> Ptr<f64> {
        this.reinterpret_cast()
    }
}
thread_local!(
    static anon_7: Value<anon_7> = Rc::new(RefCell::new(<anon_7>::default()));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct Static {}
impl Static {
    pub fn operator_call(mut x: i32) -> i32 {
        return x + 1;
    }
}
pub fn make_static_8() -> Static {
    printf!(b"made\n");
    return <Static>::default();
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let arr: Value<Box<[i32]>> = Rc::new(RefCell::new(Box::<[_]>::from([1, 2, 3, 4])));
    let mut n: usize =
        ((arr.decay().offset(1)).to_int()).wrapping_sub((arr.decay().offset(0)).to_int());
    printf!(b"%d\n", n as i32);
    anon_5::gi(anon_5.with(|v| v.as_pointer())).write(7);
    printf!(b"%d\n", anon_5::gi(anon_5.with(|v| v.as_pointer())).read());
    let mut q: Ptr<i32> = <Ptr<i32>>::from_int((arr.decay().offset(2)).to_int());
    printf!(b"%d\n", q.read());
    {
        temporary!(__tmp_0: Value<Tmp > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            use_1({
                let __m = { Held::operator_new((4_usize) as usize) };
                let __p = __m.offset(0).reinterpret_cast::<Held>();
                Held::constructor_1(__p.clone(), {
                    Tmp::addr(LvalueRef::bind(temporary!(
                        __tmp_0,
                        Tmp::constructor_1(__tmp_0.as_pointer(), 1)
                    )))
                });
                __p
            })
        }
    };
    {
        temporary!(__tmp_1: Value<Tmp > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            use_2({
                let __p = Ptr::alloc(<Plain as ZeroInitialization>::zero_init());
                Plain::constructor_1(__p.clone(), {
                    Tmp::addr(LvalueRef::bind(temporary!(
                        __tmp_1,
                        Tmp::constructor_1(__tmp_1.as_pointer(), 2)
                    )))
                });
                __p
            })
        }
    };
    let c: Value<Over> = Rc::new(RefCell::new(<Over>::default()));
    let m: Value<Over> = Rc::new(RefCell::new(<Over>::default()));
    object!(r1, Over::constructor_3(LvalueRef::bind(c.as_pointer())));
    object!(r2, Over::constructor_2(LvalueRef::bind(m.as_pointer())));
    printf!(b"%d %d\n", { (*r1.borrow()).v }, { (*r2.borrow()).v });
    assign!(r1 = c);
    Over::operator_assign_4(
        LvalueRef::bind(r2.as_pointer()),
        LvalueRef::bind(m.as_pointer()),
    );
    printf!(b"%d %d\n", { (*r1.borrow()).v }, { (*r2.borrow()).v });
    let h1: Value<HasOver> = Rc::new(RefCell::new(<HasOver>::default()));
    object!(h2, HasOver::constructor_2(LvalueRef::bind(h1.as_pointer())));
    let h3: Value<HasOver> = Rc::new(RefCell::new(<HasOver>::default()));
    assign!(h2 = h3);
    printf!(b"%d\n", { (*h2.borrow()).o.v });
    assign!(h2 = h1);
    printf!(b"%d\n", { (*h2.borrow()).o.v });
    let d1: Value<DerOver> = Rc::new(RefCell::new(<DerOver>::default()));
    object!(d2, DerOver::constructor_3(LvalueRef::bind(d1.as_pointer())));
    printf!(b"%d ", { (*d2.borrow()).__base.v });
    assign!(d2 = d1);
    printf!(b"%d\n", { (*d2.borrow()).__base.v });
    let e: Value<Explicit> = Rc::new(RefCell::new(<Explicit>::default()));
    printf!(
        b"%d %d\n",
        { Explicit::to_i32(LvalueRef::bind(e.as_pointer()),) },
        { Explicit::get(LvalueRef::bind(e.as_pointer()), 2,) }
    );
    printf!(b"%d\n", {
        id_3(Box::new([(AnyPtr::default()).into(), (0_i64).into()]))
    });
    base_ptr_4.with(|rc| {
        *rc.borrow_mut() =
            (Ptr::<Der>::null()).map_non_null(|__p| __p.with(|__s| __s.__vbase_ptr.clone()))
    });
    printf!(
        b"%d\n",
        ((*base_ptr_4.with(Value::clone).borrow()).is_null()) as i32
    );
    let mut b: bool = false;
    printf!(b"%d\n", b as i32);
    let mut pp: Ptr<Ptr<i32>> = Ptr::alloc(Ptr::<i32>::null());
    printf!(b"%d\n", ((pp.read()).is_null()) as i32);
    pp.delete();
    let mut l: Ptr<i32> = arr.decay().offset(0);
    printf!(b"%d %d\n", l.read(), arr.decay().offset(1).read());
    let p: Value<Pad> = Rc::new(RefCell::new(<Pad>::default()));
    (*p.borrow_mut()).c = 1_i8;
    (*p.borrow_mut()).i = 2;
    {
        match ({ 3_i16 }, { p.as_pointer() }) {
            (__tmp_2, __tmp_3) => __tmp_3.with_mut(|__tmp_3| {
                (*__tmp_3).s = ((__tmp_2) << 11) >> 11;
            }),
        }
    };
    {
        let _ = p.as_pointer();
    };
    printf!(
        b"%d %d %d\n",
        { (*p.borrow()).c } as i32,
        { (*p.borrow()).i },
        { (*p.borrow()).s } as i32
    );
    printf!(b"%u\n", { hash_6(3.1415_f64,) });
    printf!(b"%d\n", {
        {
            make_static_8()
        };
        { Static::operator_call(4) }
    });
    0
}
pub fn __cpp2rust_init_globals() {
    let _ = count_0.with(|_| ());
    let _ = base_ptr_4.with(|_| ());
    let _ = anon_5.with(|_| ());
}
