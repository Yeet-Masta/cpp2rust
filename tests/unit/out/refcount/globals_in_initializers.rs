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
#[byte_size(16)]
pub struct Obj {
    #[offset(0)]
    #[byte_size(8)]
    pub __vptr: VPtr<Obj_VTable>,
    #[offset(8)]
    pub n: i32,
}
pub struct Obj_VTable {
    pub __type: TypeInfo,
    pub __cast: fn(Ptr<Obj>, ::std::any::TypeId) -> Option<Box<dyn ::std::any::Any>>,
    pub __delete: fn(Ptr<Obj>),
    pub __destroy: fn(Ptr<Obj>),
    pub hi: fn(LvalueRef<Obj>),
}
impl Obj {
    const __VTABLE_0: Obj_VTable = Obj_VTable {
        __type: TypeInfo::of::<Obj>(c"3Obj"),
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
        hi: |__this| Obj::hi(LvalueRef::bind(__this.as_pointer())),
    };
    pub fn hi_virtual(this: LvalueRef<Obj>) {
        let __f = this.as_pointer().with(|__s| __s.__vptr).get().hi;
        __f(this)
    }
}
impl Obj {
    fn delete_virtual(__p: Ptr<Obj>) {
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl Obj {
    fn destroy_virtual(this: LvalueRef<Obj>) {
        let __p = this.as_pointer();
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl Obj {
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, __vptr).write(VPtr::new(&Obj::__VTABLE_0));
        field!(this, n).write({ next_1() });
        inst_0.with(|rc| *rc.borrow_mut() = (this).clone());
        {
            field!(*inst_0.with(Value::clone).borrow(), n).with_mut(|__v| *__v = *__v + 10)
        };
    }
    pub fn hi(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        printf!(b"hi %d\n", field!(this, n).read());
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: LvalueRef<Const<Obj>>) {
        let _a0 = _a0.const_cast();
        field!(this, __vptr).write(VPtr::new(&Obj::__VTABLE_0));
        field!(this, n).write(field!(_a0, n).read());
    }
}
impl Destructible for Obj {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        field!(this, __vptr).write(VPtr::new(&Obj::__VTABLE_0));
    }
    fn delete_object(this: Ptr<Self>) {
        Self::delete_virtual(this)
    }
}
thread_local!(
    pub static counter_2: Value<i32> = Rc::new(RefCell::new(0_i32));
);
pub fn next_1() -> i32 {
    return *(*counter_2.with(Value::clone).borrow_mut()).prefix_inc();
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct Reg {
    #[offset(0)]
    #[byte_size(8)]
    pub nx: Ptr<Reg>,
    #[offset(8)]
    pub id: i32,
}
impl Reg {
    pub fn constructor_1(this: Ptr<Self>, mut i: i32) {
        field!(this, nx).write((*list_3.with(Value::clone).borrow()).clone());
        field!(this, id).write(i);
        list_3.with(|rc| *rc.borrow_mut() = (this).clone());
    }
}
thread_local!(
    pub static inst_0: Value<Ptr<Obj>> = <Value<Ptr<Obj>> as ZeroInitialization>::zero_init();
);
fn __init_inst_0() {
    (inst_0.with(Value::clone).as_pointer()).write({
        let __p = Ptr::alloc(<Obj as ZeroInitialization>::zero_init());
        Obj::constructor_1(__p.clone());
        __p
    });
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct Self_ {
    #[offset(0)]
    #[byte_size(8)]
    pub me: Ptr<Self_>,
    #[offset(8)]
    pub v: i32,
}
impl Self_ {
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, me).write(Ptr::<Self_>::null());
        field!(this, v).write(5);
        {
            Self_::set(LvalueRef::bind(this.clone()))
        };
    }
}
impl Self_ {
    pub fn set(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        (*self_4.with(Value::clone).borrow_mut()).v.postfix_inc();
        field!(this, me).write(self_4.with(|v| v.as_pointer()));
    }
}
thread_local!(
    pub static self_4: Value<Self_> = <Value<Self_> as ZeroInitialization>::zero_init();
);
fn __init_self_4() {
    Self_::constructor_1(self_4.with(Value::clone).as_pointer());
}
thread_local!(
    pub static list_3: Value<Ptr<Reg>> = Rc::new(RefCell::new(Ptr::<Reg>::null()));
);
thread_local!(
    pub static r1_5: Value<Reg> = {
        let __v: Value<Reg> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        Reg::constructor_1(__v.as_pointer(), 1);
        __v
    };
);
thread_local!(
    pub static r2_6: Value<Reg> = {
        let __v: Value<Reg> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        Reg::constructor_1(__v.as_pointer(), 2);
        __v
    };
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(4)]
pub struct C1 {
    #[offset(0)]
    pub mp: i32,
}
impl C1 {
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, mp).write(3);
        (*gd_7.with(Value::clone).borrow_mut()).count.postfix_inc();
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(4)]
pub struct D1 {
    #[offset(0)]
    pub count: i32,
}
impl D1 {
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, count).write(0);
        if { gc_8.with(|rc| *rc.borrow()).mp } != 0 {
            printf!(b"bad\n");
        }
    }
}
thread_local!(
    pub static gd_7: Value<D1> = Rc::new(RefCell::new({
        let __v: Value<D1> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        D1::constructor_1(__v.as_pointer());
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    }));
);
thread_local!(
    pub static gc_8: Value<C1> = <Value<C1> as ZeroInitialization>::zero_init();
);
fn __init_gc_8() {
    C1::constructor_1(gc_8.with(Value::clone).as_pointer());
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    {
        Obj::hi_virtual(LvalueRef::bind({
            (*inst_0.with(Value::clone).borrow()).clone()
        }))
    };
    printf!(
        b"%d %d\n",
        { (*self_4.with(Value::clone).borrow()).v },
        ({ { (*self_4.with(Value::clone).borrow()).me.clone() } } == {
            self_4.with(|v| v.as_pointer())
        }) as i32
    );
    {
        let mut r: Ptr<Reg> = (*list_3.with(Value::clone).borrow()).clone();
        'loop_: while !(r).is_null() {
            'for_body: {
                printf!(b"reg %d\n", field!(r, id).read());
            }
            r = field!(r, nx).cloned();
        }
    }
    printf!(b"%d %d\n", { gd_7.with(|rc| *rc.borrow()).count }, {
        gc_8.with(|rc| *rc.borrow()).mp
    });
    0
}
pub fn __cpp2rust_init_globals() {
    let _ = counter_2.with(|_| ());
    let _ = inst_0.with(|_| ());
    __init_inst_0();
    let _ = self_4.with(|_| ());
    __init_self_4();
    let _ = list_3.with(|_| ());
    let _ = r1_5.with(|_| ());
    let _ = r2_6.with(|_| ());
    let _ = gd_7.with(|_| ());
    let _ = gc_8.with(|_| ());
    __init_gc_8();
}
