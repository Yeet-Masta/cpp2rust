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
pub struct Base {
    #[offset(0)]
    #[byte_size(8)]
    pub __vptr: VPtr<Base_VTable>,
    #[offset(8)]
    pub value: i32,
    #[offset(16)]
    #[byte_size(8)]
    pub self_: Ptr<Base>,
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
    };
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
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<Base>>) {
        let _a0 = _a0.const_cast();
        field!(this, __vptr).write(VPtr::new(&Base::__VTABLE_0));
        field!(this, value).write(_a0.with(|__s| __s.value));
        field!(this, self_).write(_a0.with(|__s| __s.self_.clone()));
    }
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, __vptr).write(VPtr::new(&Base::__VTABLE_0));
        field!(this, value).write(7);
        field!(this, self_).write((this).clone());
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
#[byte_size(40)]
pub struct Derived {
    #[offset(0)]
    #[byte_size(8)]
    #[not_assigned]
    pub __vbase_ptr: Ptr<Base>,
    #[offset(8)]
    #[byte_size(24)]
    pub __vbase: VirtualBase<Base>,
    #[offset(32)]
    pub added: i32,
}
impl Derived {
    const __VTABLE_0: Base_VTable = Base_VTable {
        __type: TypeInfo::of::<Derived>(c"7Derived"),
        __cast: |__this, __type| {
            let __p = VirtualBase::<Base>::owner::<Derived>(&(__this));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<Derived>() {
                return Some(Box::new(__p.clone()));
            }
            if __type == ::std::any::TypeId::of::<Base>() {
                return Some(Box::new(
                    (__p)
                        .map_non_null(|__p| __p.with(|__s| __s.__vbase_ptr.clone()))
                        .clone(),
                ));
            }
            None
        },
        __delete: |__this| {
            let __p = VirtualBase::<Base>::owner::<Derived>(&(__this));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = VirtualBase::<Base>::owner::<Derived>(&(__this));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
    };
}
impl Upcast<Base> for Derived {
    fn upcast(__p: Ptr<Derived>) -> Ptr<Base> {
        (__p).map_non_null(|__p| __p.with(|__s| __s.__vbase_ptr.clone()))
    }
}
impl Polymorphic for Derived {
    fn dynamic_cast<__D: 'static>(__p: Ptr<Derived>) -> Ptr<__D> {
        if __p.is_null() {
            return Ptr::null();
        }
        let __p = (__p).map_non_null(|__p| __p.with(|__s| __s.__vbase_ptr.clone()));
        let __f = __p.with(|__s| __s.__vptr).get().__cast;
        __f(__p.clone(), ::std::any::TypeId::of::<__D>())
            .map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap())
    }
}
impl Derived {
    fn delete_virtual(__p: Ptr<Derived>) {
        let __p = (__p).map_non_null(|__p| __p.with(|__s| __s.__vbase_ptr.clone()));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl Derived {
    fn destroy_virtual(this: LvalueRef<Derived>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| __p.with(|__s| __s.__vbase_ptr.clone()));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl Derived {
    pub fn constructor_1(this: Ptr<Self>, mut added: i32) {
        Self::constructor_1_base(this, true, added)
    }
    pub fn constructor_1_base(this: Ptr<Self>, __complete: bool, mut added: i32) {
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
        field!(this.with(|__s| __s.__vbase_ptr.clone()), __vptr)
            .write(VPtr::new(&Derived::__VTABLE_0));
        field!(this, added).write(added);
    }
    pub fn sum(this: LvalueRef<Const<Self>>) -> i32 {
        let this = this.const_cast();
        return if (this
            .with(|__s| __s.__vbase_ptr.clone())
            .with(|__s| __s.self_.clone())
            == (this.with(|__s| __s.__vbase_ptr.clone())))
        {
            (this
                .with(|__s| __s.__vbase_ptr.clone())
                .with(|__s| __s.value)
                + this.with(|__s| __s.added))
        } else {
            -1_i32
        };
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: LvalueRef<Const<Derived>>) {
        Self::constructor_3_base(this, true, _a0)
    }
    pub fn constructor_3_base(this: Ptr<Self>, __complete: bool, _a0: LvalueRef<Const<Derived>>) {
        let _a0 = _a0.const_cast();
        field!(this, __vbase_ptr).write(VirtualBase::init(
            field_ptr!(this, __vbase),
            __complete,
            this.clone().with(|__s| __s.__vbase_ptr.clone()),
        ));
        if __complete {
            Base::constructor_2(
                this.clone().with(|__s| __s.__vbase_ptr.clone()),
                LvalueRef::bind(_a0.with(|__s| __s.__vbase_ptr.clone())),
            );
        }
        VirtualBase::set_owner(
            this.clone().with(|__s| __s.__vbase_ptr.clone()),
            this.clone(),
        );
        field!(this.with(|__s| __s.__vbase_ptr.clone()), __vptr)
            .write(VPtr::new(&Derived::__VTABLE_0));
        field!(this, added).write(_a0.with(|__s| __s.added));
    }
    pub fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<Derived>) {
        Self::constructor_4_base(this, true, _a0)
    }
    pub fn constructor_4_base(this: Ptr<Self>, __complete: bool, _a0: RvalueRef<Derived>) {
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
        field!(this.with(|__s| __s.__vbase_ptr.clone()), __vptr)
            .write(VPtr::new(&Derived::__VTABLE_0));
        field!(this, added).write({ (*_a0.upgrade().deref()).added });
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct List {
    #[offset(0)]
    #[byte_size(8)]
    pub next: Ptr<List>,
    #[offset(8)]
    #[byte_size(8)]
    pub previous: Ptr<List>,
}
impl List {
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, next).write((this).clone());
        field!(this, previous).write((this).clone());
    }
    pub fn empty(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return (this.with(|__s| __s.next.clone()) == this);
    }
    pub fn insert(this: LvalueRef<Self>, node: LvalueRef<List>) {
        let this = this.as_pointer();
        let node = node.as_pointer();
        field!(node, next).write(this.with(|__s| __s.next.clone()));
        field!(node, previous).write((this).clone());
        field!(this.with(|__s| __s.next.clone()), previous).write((node).clone());
        field!(this, next).write((node).clone());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct Buffer {
    #[offset(0)]
    #[byte_size(4)]
    #[array_len(4)]
    pub chars: Box<[i8]>,
    #[offset(8)]
    #[byte_size(8)]
    pub end: Ptr<i8>,
}
impl Buffer {
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, chars).write(Box::<[_]>::from([0_i8; 4]));
        field!(this, end).write(array_field_ptr!(this, chars));
    }
    pub fn push(this: LvalueRef<Self>, mut c: i8) {
        let this = this.as_pointer();
        field!(this, end).with_mut(|__v| __v.postfix_inc()).write(c);
    }
    pub fn size(this: LvalueRef<Const<Self>>) -> i64 {
        let this = this.const_cast();
        return (this.with(|__s| __s.end.clone()) - array_field_ptr!(this, chars)) as i64;
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(24)]
pub struct Holder {
    #[offset(0)]
    pub id: i32,
    #[offset(8)]
    #[byte_size(16)]
    pub buffer: Buffer,
}
impl Holder {
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, id).write(1);
        Buffer::constructor_1(field_ptr!(this, buffer));
    }
}
thread_local!(
    pub static first_0: Value<Ptr<Registered>> = Rc::new(RefCell::new(Ptr::<Registered>::null()));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(16)]
pub struct Registered {
    #[offset(0)]
    #[byte_size(8)]
    pub next: Ptr<Registered>,
    #[offset(8)]
    pub id: i32,
}
impl Registered {
    pub fn constructor_1(this: Ptr<Self>, mut id: i32) {
        field!(this, next).write((*first_0.with(Value::clone).borrow()).clone());
        field!(this, id).write(id);
        first_0.with(|rc| *rc.borrow_mut() = (this).clone());
    }
}
impl Destructible for Registered {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        first_0.with(|rc| *rc.borrow_mut() = Ptr::<Registered>::null());
    }
}
thread_local!(
    pub static one_1: Value<Derived> = {
        let __static: Value<Derived> = {
            let __v: Value<Derived> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            Derived::constructor_1(__v.as_pointer(), 3);
            __v
        };
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(ReferenceBinding::bind_lvalue(
                one_1.with(Value::clone).as_pointer(),
            ))
        });
        __static
    };
);
thread_local!(
    pub static two_2: Value<Derived> = {
        let __static: Value<Derived> = {
            let __v: Value<Derived> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            Derived::constructor_1(__v.as_pointer(), 4);
            __v
        };
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(ReferenceBinding::bind_lvalue(
                two_2.with(Value::clone).as_pointer(),
            ))
        });
        __static
    };
);
thread_local!(
    pub static list_3: Value<List> = {
        let __v: Value<List> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        List::constructor_1(__v.as_pointer());
        __v
    };
);
thread_local!(
    pub static pair_4: Value<Box<[List]>> = {
        let __v: Value<Box<[List]>> = Rc::new(RefCell::new(
            (0..2).map(|_| ZeroInitialization::zero_init()).collect(),
        ));
        for __tmp_0 in 0..2 {
            List::constructor_1(__v.as_pointer().decay().offset(__tmp_0));
        }
        __v
    };
);
thread_local!(
    pub static holder_5: Value<Holder> = {
        let __v: Value<Holder> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        Holder::constructor_1(__v.as_pointer());
        __v
    };
);
thread_local!(
    pub static r1_6: Value<Registered> = {
        let __static: Value<Registered> = {
            let __v: Value<Registered> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            Registered::constructor_1(__v.as_pointer(), 1);
            __v
        };
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(ReferenceBinding::bind_lvalue(
                r1_6.with(Value::clone).as_pointer(),
            ))
        });
        __static
    };
);
thread_local!(
    pub static r2_7: Value<Registered> = {
        let __static: Value<Registered> = {
            let __v: Value<Registered> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            Registered::constructor_1(__v.as_pointer(), 2);
            __v
        };
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(ReferenceBinding::bind_lvalue(
                r2_7.with(Value::clone).as_pointer(),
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
pub struct Class {}
thread_local!(
    pub static list_8: Value<List> = {
        let __v: Value<List> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        List::constructor_1(__v.as_pointer());
        __v
    };
);
pub fn count_9() -> i32 {
    let _ = buffer_10.with(|_| ());
    ({
        Buffer::push(
            LvalueRef::bind(buffer_10.with(|v| v.as_pointer())),
            ('a' as i8),
        )
    });
    return (({ Buffer::size(LvalueRef::bind(buffer_10.with(|v| v.as_pointer()))) }) as i32);
}
thread_local!(
    static buffer_10: Value<Buffer> = {
        let __v: Value<Buffer> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        Buffer::constructor_1(__v.as_pointer());
        __v
    };
);
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    assert!((({ Derived::sum(LvalueRef::bind(one_1.with(|v| v.as_pointer())),) }) == 10));
    assert!((({ Derived::sum(LvalueRef::bind(two_2.with(|v| v.as_pointer())),) }) == 11));
    assert!(({ List::empty(LvalueRef::bind(list_3.with(|v| v.as_pointer())),) }));
    object!(node, List::constructor_1());
    ({
        List::insert(
            LvalueRef::bind(list_3.with(|v| v.as_pointer())),
            LvalueRef::bind(node.as_pointer()),
        )
    });
    assert!(
        ((!({ List::empty(LvalueRef::bind(list_3.with(|v| v.as_pointer())),) }))
            && ({ { (*node.borrow()).next.clone() } } == { (list_3.with(|v| v.as_pointer())) })
            && ({ { (*list_3.with(Value::clone).borrow()).previous.clone() } } == {
                (node.as_pointer())
            }))
    );
    assert!(
        (({ List::empty(LvalueRef::bind(pair_4.with(|v| v.decay()).offset(0)),) })
            && ({ List::empty(LvalueRef::bind(pair_4.with(|v| v.decay()).offset(1)),) }))
    );
    assert!(({ List::empty(LvalueRef::bind(list_8.with(|v| v.as_pointer())),) }));
    ({
        Buffer::push(
            LvalueRef::bind(field_ptr!(holder_5.with(|v| v.as_pointer()), buffer)),
            ('x' as i8),
        )
    });
    assert!(
        ((({
            Buffer::size(LvalueRef::bind(field_ptr!(
                holder_5.with(|v| v.as_pointer()),
                buffer
            )))
        }) == 1_i64)
            && (((array_elem!(
                field_ptr!(holder_5.with(|v| v.as_pointer()), buffer),
                chars,
                0
            )
            .read()) as i32)
                == (('x' as i8) as i32)))
    );
    assert!(
        ({
            ({ (*first_0.with(Value::clone).borrow()).clone() } == {
                (r2_7.with(|v| v.as_pointer()))
            }) && ({ { (*r2_7.with(Value::clone).borrow()).next.clone() } } == {
                (r1_6.with(|v| v.as_pointer()))
            }) && (({ (*r1_6.with(Value::clone).borrow()).next.clone() }).is_null())
        })
    );
    assert!(((({ count_9() }) == 1) && (({ count_9() }) == 2)));
    return 0;
}
pub fn __cpp2rust_init_globals() {
    let _ = first_0.with(|_| ());
    let _ = one_1.with(|_| ());
    let _ = two_2.with(|_| ());
    let _ = list_3.with(|_| ());
    let _ = pair_4.with(|_| ());
    let _ = holder_5.with(|_| ());
    let _ = r1_6.with(|_| ());
    let _ = r2_7.with(|_| ());
    let _ = list_8.with(|_| ());
}
