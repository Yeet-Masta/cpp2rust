extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
#[derive(TypeTraits, CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(8)]
pub struct Node {
    #[offset(0)]
    #[byte_size(8)]
    pub __vptr: VPtr<Node_VTable>,
}
pub struct Node_VTable {
    pub __type: TypeInfo,
    pub __cast: fn(Ptr<Node>, ::std::any::TypeId) -> Option<Box<dyn ::std::any::Any>>,
    pub __delete: fn(Ptr<Node>),
    pub eval: fn(LvalueRef<Const<Node>>) -> i32,
    pub clone: fn(LvalueRef<Const<Node>>) -> Ptr<Node>,
    pub label: fn(LvalueRef<Const<Node>>) -> LvalueRef<Const<Vec<i8>>>,
}
impl Node {
    const __VTABLE_0: Node_VTable = Node_VTable {
        __type: TypeInfo::of::<Node>(c"4Node"),
        __cast: |__this, __type| {
            let __p = __this;
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<Node>() {
                return Some(Box::new(__p.clone()));
            }
            None
        },
        __delete: |_| pure_virtual_call(),
        eval: |__this| pure_virtual_call(),
        clone: |__this| pure_virtual_call(),
        label: |__this| Node::label(LvalueRef::bind(__this.const_cast())),
    };
    pub fn eval_virtual(this: LvalueRef<Const<Node>>) -> i32 {
        let __f = this.const_cast().with(|__s| __s.__vptr).get().eval;
        __f(this)
    }
    pub fn clone_virtual(this: LvalueRef<Const<Node>>) -> Ptr<Node> {
        let __f = this.const_cast().with(|__s| __s.__vptr).get().clone;
        __f(this)
    }
    pub fn label_virtual(this: LvalueRef<Const<Node>>) -> LvalueRef<Const<Vec<i8>>> {
        let __f = this.const_cast().with(|__s| __s.__vptr).get().label;
        __f(this)
    }
}
impl Polymorphic for Node {
    fn dynamic_cast<__D: 'static>(__p: Ptr<Node>) -> Ptr<__D> {
        if __p.is_null() {
            return Ptr::null();
        }
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__cast;
        __f(__p.clone(), ::std::any::TypeId::of::<__D>())
            .map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap())
    }
}
impl Node {
    fn delete_virtual(__p: Ptr<Node>) {
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl Node {
    pub fn label(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<Vec<i8>>> {
        let this = this.const_cast();
        return LvalueRef::bind(s_0.with(|v| v.as_pointer()));
    }
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<Node>>) {
        let _a0 = _a0.const_cast();
        field!(this, __vptr).write(VPtr::new(&Node::__VTABLE_0));
    }
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, __vptr).write(VPtr::new(&Node::__VTABLE_0));
    }
}
impl Destructible for Node {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        field!(this, __vptr).write(VPtr::new(&Node::__VTABLE_0));
    }
    fn delete_object(this: Ptr<Self>) {
        Self::delete_virtual(this)
    }
}
thread_local!(
    static s_0: Value<Vec<i8>> = {
        let __static: Value<Vec<i8>> = Rc::new(RefCell::new({
            let mut __bytes = (Ptr::<i8>::from_string_literal(b"node")).to_c_bytes();
            __bytes.push(0);
            __bytes
        }));
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(ReferenceBinding::bind_lvalue(
                s_0.with(Value::clone).as_pointer(),
            ))
        });
        __static
    };
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
#[byte_size(16)]
pub struct Num {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: Node,
    #[offset(8)]
    pub v: i32,
}
impl Num {
    const __VTABLE_0: Node_VTable = Node_VTable {
        __type: TypeInfo::of::<Num>(c"3Num"),
        __cast: |__this, __type| {
            let __p = (__this).derived_ptr::<Num>(offset_of_field!(Num, __base));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<Num>() {
                return Some(Box::new(__p.clone()));
            }
            if __type == ::std::any::TypeId::of::<Node>() {
                return Some(Box::new(
                    (__p).map_non_null(|__p| field_ptr!(__p, __base)).clone(),
                ));
            }
            None
        },
        __delete: |__this| {
            let __p = (__this).derived_ptr::<Num>(offset_of_field!(Num, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        eval: |__this| {
            Num::eval(LvalueRef::bind(
                (__this.const_cast()).derived_ptr::<Num>(offset_of_field!(Num, __base)),
            ))
        },
        clone: |__this| {
            let __r = Num::clone(LvalueRef::bind(
                (__this.const_cast()).derived_ptr::<Num>(offset_of_field!(Num, __base)),
            ));
            (__r).map_non_null(|__p| field_ptr!(__p, __base))
        },
        label: |__this| Node::label(LvalueRef::bind(__this.const_cast())),
    };
    pub fn eval_virtual(this: LvalueRef<Const<Num>>) -> i32 {
        Node::eval_virtual(LvalueRef::bind(
            (this.const_cast()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
    pub fn clone_virtual(this: LvalueRef<Const<Num>>) -> Ptr<Num> {
        let __r = Node::clone_virtual(LvalueRef::bind(
            (this.const_cast()).map_non_null(|__p| field_ptr!(__p, __base)),
        ));
        (__r).map_non_null(|__p| __p.derived_ptr::<Num>(offset_of_field!(Num, __base)))
    }
}
impl Upcast<Node> for Num {
    fn upcast(__p: Ptr<Num>) -> Ptr<Node> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<Num> for Node {
    fn downcast(__p: Ptr<Node>) -> Ptr<Num> {
        (__p).map_non_null(|__p| __p.derived_ptr::<Num>(offset_of_field!(Num, __base)))
    }
}
impl Polymorphic for Num {
    fn dynamic_cast<__D: 'static>(__p: Ptr<Num>) -> Ptr<__D> {
        if __p.is_null() {
            return Ptr::null();
        }
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__cast;
        __f(__p.clone(), ::std::any::TypeId::of::<__D>())
            .map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap())
    }
}
impl Num {
    fn delete_virtual(__p: Ptr<Num>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl Num {
    pub fn constructor_1(this: Ptr<Self>, mut v: i32) {
        Node::constructor_1(field_ptr!(this, __base));
        field!(field!(this, __base), __vptr).write(VPtr::new(&Num::__VTABLE_0));
        field!(this, v).write(v);
    }
    pub fn eval(this: LvalueRef<Const<Self>>) -> i32 {
        let this = this.const_cast();
        return this.with(|__s| __s.v);
    }
    pub fn clone(this: LvalueRef<Const<Self>>) -> Ptr<Num> {
        let this = this.const_cast();
        return {
            let __p = Ptr::alloc(<Num>::zero_init());
            Num::constructor_1(__p.clone(), this.with(|__s| __s.v));
            __p
        };
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: LvalueRef<Const<Num>>) {
        let _a0 = _a0.const_cast();
        Node::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(&Num::__VTABLE_0));
        field!(this, v).write(_a0.with(|__s| __s.v));
    }
    pub fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<Num>) {
        let _a0 = _a0.as_pointer();
        Node::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(&Num::__VTABLE_0));
        field!(this, v).write({ (*_a0.upgrade().deref()).v });
    }
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(64)]
pub struct Bin {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: Node,
    #[offset(8)]
    #[byte_size(8)]
    pub l: Ptr<Node>,
    #[offset(16)]
    #[byte_size(8)]
    pub r: Ptr<Node>,
    #[offset(24)]
    pub op: i8,
    #[offset(32)]
    #[byte_size(32)]
    pub lab: Vec<i8>,
}
impl Bin {
    const __VTABLE_0: Node_VTable = Node_VTable {
        __type: TypeInfo::of::<Bin>(c"3Bin"),
        __cast: |__this, __type| {
            let __p = (__this).derived_ptr::<Bin>(offset_of_field!(Bin, __base));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<Bin>() {
                return Some(Box::new(__p.clone()));
            }
            if __type == ::std::any::TypeId::of::<Node>() {
                return Some(Box::new(
                    (__p).map_non_null(|__p| field_ptr!(__p, __base)).clone(),
                ));
            }
            None
        },
        __delete: |__this| {
            let __p = (__this).derived_ptr::<Bin>(offset_of_field!(Bin, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        eval: |__this| {
            Bin::eval(LvalueRef::bind(
                (__this.const_cast()).derived_ptr::<Bin>(offset_of_field!(Bin, __base)),
            ))
        },
        clone: |__this| {
            let __r = Bin::clone(LvalueRef::bind(
                (__this.const_cast()).derived_ptr::<Bin>(offset_of_field!(Bin, __base)),
            ));
            (__r).map_non_null(|__p| field_ptr!(__p, __base))
        },
        label: |__this| {
            Bin::label(LvalueRef::bind(
                (__this.const_cast()).derived_ptr::<Bin>(offset_of_field!(Bin, __base)),
            ))
        },
    };
    pub fn eval_virtual(this: LvalueRef<Const<Bin>>) -> i32 {
        Node::eval_virtual(LvalueRef::bind(
            (this.const_cast()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
    pub fn clone_virtual(this: LvalueRef<Const<Bin>>) -> Ptr<Bin> {
        let __r = Node::clone_virtual(LvalueRef::bind(
            (this.const_cast()).map_non_null(|__p| field_ptr!(__p, __base)),
        ));
        (__r).map_non_null(|__p| __p.derived_ptr::<Bin>(offset_of_field!(Bin, __base)))
    }
    pub fn label_virtual(this: LvalueRef<Const<Bin>>) -> LvalueRef<Const<Vec<i8>>> {
        Node::label_virtual(LvalueRef::bind(
            (this.const_cast()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
}
impl Upcast<Node> for Bin {
    fn upcast(__p: Ptr<Bin>) -> Ptr<Node> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<Bin> for Node {
    fn downcast(__p: Ptr<Node>) -> Ptr<Bin> {
        (__p).map_non_null(|__p| __p.derived_ptr::<Bin>(offset_of_field!(Bin, __base)))
    }
}
impl Polymorphic for Bin {
    fn dynamic_cast<__D: 'static>(__p: Ptr<Bin>) -> Ptr<__D> {
        if __p.is_null() {
            return Ptr::null();
        }
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__cast;
        __f(__p.clone(), ::std::any::TypeId::of::<__D>())
            .map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap())
    }
}
impl Bin {
    fn delete_virtual(__p: Ptr<Bin>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl Bin {
    pub fn constructor_1(this: Ptr<Self>, mut o: i8, mut a: Ptr<Node>, mut b: Ptr<Node>) {
        Node::constructor_1(field_ptr!(this, __base));
        field!(field!(this, __base), __vptr).write(VPtr::new(&Bin::__VTABLE_0));
        field!(this, l).write((a).clone());
        field!(this, r).write((b).clone());
        field!(this, op).write(o);
        field!(this, lab).write({
            let mut __bytes = (Ptr::<i8>::from_string_literal(b"bin")).to_c_bytes();
            __bytes.push(0);
            __bytes
        });
    }
    pub fn eval(this: LvalueRef<Const<Self>>) -> i32 {
        let this = this.const_cast();
        'switch: {
            match { (this.with(|__s| __s.op) as i32) } {
                __v if __v == (('+' as i8) as i32) => {
                    return ({
                        ({ Node::eval_virtual(LvalueRef::bind(this.with(|__s| __s.l.clone()))) })
                    } + {
                        ({ Node::eval_virtual(LvalueRef::bind(this.with(|__s| __s.r.clone()))) })
                    });
                }
                __v if __v == (('*' as i8) as i32) => {
                    return ({
                        ({ Node::eval_virtual(LvalueRef::bind(this.with(|__s| __s.l.clone()))) })
                    } * {
                        ({ Node::eval_virtual(LvalueRef::bind(this.with(|__s| __s.r.clone()))) })
                    });
                }
                _ => {
                    return 0;
                }
            }
        };
        panic!("ub: non-void function does not return a value")
    }
    pub fn clone(this: LvalueRef<Const<Self>>) -> Ptr<Bin> {
        let this = this.const_cast();
        return {
            let __p = Ptr::alloc(<Bin>::zero_init());
            Bin::constructor_1(
                __p.clone(),
                this.with(|__s| __s.op),
                ({ Node::clone_virtual(LvalueRef::bind(this.with(|__s| __s.l.clone()))) }),
                ({ Node::clone_virtual(LvalueRef::bind(this.with(|__s| __s.r.clone()))) }),
            );
            __p
        };
    }
    pub fn label(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<Vec<i8>>> {
        let this = this.const_cast();
        return LvalueRef::bind(field_ref!(this, lab).as_pointer());
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: LvalueRef<Const<Bin>>) {
        let _a0 = _a0.const_cast();
        Node::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(&Bin::__VTABLE_0));
        field!(this, l).write(_a0.with(|__s| __s.l.clone()));
        field!(this, r).write(_a0.with(|__s| __s.r.clone()));
        field!(this, op).write(_a0.with(|__s| __s.op));
        field!(this, lab).write(((*_a0.upgrade().deref()).lab).clone());
    }
}
impl Destructible for Bin {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        field!(field!(this, __base), __vptr).write(VPtr::new(&Bin::__VTABLE_0));
        {
            let __p = this.with(|__s| __s.l.clone());
            if !__p.is_null() {
                let __p = __p.clone();
                let __f = __p.with(|__s| __s.__vptr).get().__delete;
                __f(__p);
            }
        };
        {
            let __p = this.with(|__s| __s.r.clone());
            if !__p.is_null() {
                let __p = __p.clone();
                let __f = __p.with(|__s| __s.__vptr).get().__delete;
                __f(__p);
            }
        };
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, lab)));
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
    }
    fn delete_object(this: Ptr<Self>) {
        Self::delete_virtual(this)
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct CRTP_I1_ {}
impl CRTP_I1_ {
    pub fn call(this: LvalueRef<Self>) -> i32 {
        let this = this.as_pointer();
        return (({
            I1::impl_(LvalueRef::bind(
                (this).derived_ptr::<I1>(offset_of_field!(I1, __base)),
            ))
        }) + 1);
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(4)]
pub struct I1 {
    #[offset(0)]
    #[byte_size(1)]
    pub __base: CRTP_I1_,
    #[offset(0)]
    pub x: i32,
}
impl Upcast<CRTP_I1_> for I1 {
    fn upcast(__p: Ptr<I1>) -> Ptr<CRTP_I1_> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<I1> for CRTP_I1_ {
    fn downcast(__p: Ptr<CRTP_I1_>) -> Ptr<I1> {
        (__p).map_non_null(|__p| __p.derived_ptr::<I1>(offset_of_field!(I1, __base)))
    }
}
impl I1 {
    pub fn impl_(this: LvalueRef<Self>) -> i32 {
        let this = this.as_pointer();
        return (this.with(|__s| __s.x) * this.with(|__s| __s.x));
    }
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for I1 {
    fn default() -> Self {
        {
            I1 {
                __base: <CRTP_I1_>::default(),
                x: 4,
            }
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise, MoveAssignable)]
#[virtual_delete]
#[memberwise(copy_assign)]
#[byte_size(8)]
pub struct Handler_int_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __vptr: VPtr<Handler_int__VTable>,
}
pub struct Handler_int__VTable {
    pub __type: TypeInfo,
    pub __cast: fn(Ptr<Handler_int_>, ::std::any::TypeId) -> Option<Box<dyn ::std::any::Any>>,
    pub __delete: fn(Ptr<Handler_int_>),
    pub handle: fn(LvalueRef<Handler_int_>, i32) -> i32,
}
impl Handler_int_ {
    const __VTABLE_0: Handler_int__VTable = Handler_int__VTable {
        __type: TypeInfo::of::<Handler_int_>(c"7HandlerIiE"),
        __cast: |__this, __type| {
            let __p = __this;
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<Handler_int_>() {
                return Some(Box::new(__p.clone()));
            }
            None
        },
        __delete: |__this| {
            let __p = __this;
            __p.delete();
        },
        handle: |__this, __a0| Handler_int_::handle(LvalueRef::bind(__this.as_pointer()), __a0),
    };
    pub fn handle_virtual(this: LvalueRef<Handler_int_>, __a0: i32) -> i32 {
        let __f = this.as_pointer().with(|__s| __s.__vptr).get().handle;
        __f(this, __a0)
    }
}
impl Polymorphic for Handler_int_ {
    fn dynamic_cast<__D: 'static>(__p: Ptr<Handler_int_>) -> Ptr<__D> {
        if __p.is_null() {
            return Ptr::null();
        }
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__cast;
        __f(__p.clone(), ::std::any::TypeId::of::<__D>())
            .map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap())
    }
}
impl Handler_int_ {
    fn delete_virtual(__p: Ptr<Handler_int_>) {
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl Handler_int_ {
    pub fn handle(this: LvalueRef<Self>, mut t: i32) -> i32 {
        let this = this.as_pointer();
        return t;
    }
    pub fn run(this: LvalueRef<Self>, mut t: i32) -> i32 {
        let this = this.as_pointer();
        return (({ Handler_int_::handle_virtual(LvalueRef::bind(this.clone()), t) })
            + ({ Handler_int_::handle_virtual(LvalueRef::bind(this.clone()), t) }));
    }
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<Handler_int_>>) {
        let _a0 = _a0.const_cast();
        field!(this, __vptr).write(VPtr::new(&Handler_int_::__VTABLE_0));
    }
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, __vptr).write(VPtr::new(&Handler_int_::__VTABLE_0));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise, MoveAssignable)]
#[virtual_delete]
#[memberwise(copy_assign)]
#[byte_size(8)]
pub struct Handler_std_basic_string_char__ {
    #[offset(0)]
    #[byte_size(8)]
    pub __vptr: VPtr<Handler_std_basic_string_char___VTable>,
}
pub struct Handler_std_basic_string_char___VTable {
    pub __type: TypeInfo,
    pub __cast: fn(
        Ptr<Handler_std_basic_string_char__>,
        ::std::any::TypeId,
    ) -> Option<Box<dyn ::std::any::Any>>,
    pub __delete: fn(Ptr<Handler_std_basic_string_char__>),
    pub handle:
        fn(LvalueRef<Handler_std_basic_string_char__>, Ptr<Vec<i8>>, ParameterObject<Vec<i8>>),
}
impl Handler_std_basic_string_char__ {
    const __VTABLE_0: Handler_std_basic_string_char___VTable =
        Handler_std_basic_string_char___VTable {
            __type: TypeInfo::of::<Handler_std_basic_string_char__>(
                c"7HandlerINSt7__cxx1112basic_stringIcSt11char_traitsIcESaIcEEEE",
            ),
            __cast: |__this, __type| {
                let __p = __this;
                if __type == ::std::any::TypeId::of::<()>() {
                    return Some(Box::new(__p.to_any().clone()));
                }
                if __type == ::std::any::TypeId::of::<Handler_std_basic_string_char__>() {
                    return Some(Box::new(__p.clone()));
                }
                None
            },
            __delete: |__this| {
                let __p = __this;
                __p.delete();
            },
            handle: |__this, __a0, __a1| {
                Handler_std_basic_string_char__::handle(
                    LvalueRef::bind(__this.as_pointer()),
                    __a0,
                    __a1,
                )
            },
        };
    pub fn handle_virtual(
        this: LvalueRef<Handler_std_basic_string_char__>,
        __a0: Ptr<Vec<i8>>,
        __a1: ParameterObject<Vec<i8>>,
    ) {
        let __f = this.as_pointer().with(|__s| __s.__vptr).get().handle;
        __f(this, __a0, __a1)
    }
}
impl Polymorphic for Handler_std_basic_string_char__ {
    fn dynamic_cast<__D: 'static>(__p: Ptr<Handler_std_basic_string_char__>) -> Ptr<__D> {
        if __p.is_null() {
            return Ptr::null();
        }
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__cast;
        __f(__p.clone(), ::std::any::TypeId::of::<__D>())
            .map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap())
    }
}
impl Handler_std_basic_string_char__ {
    fn delete_virtual(__p: Ptr<Handler_std_basic_string_char__>) {
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl Handler_std_basic_string_char__ {
    pub fn handle(this: LvalueRef<Self>, __return: Ptr<Vec<i8>>, t: ParameterObject<Vec<i8>>) {
        let t = t.as_pointer();
        let this = this.as_pointer();
        __return.write(t.with_mut(|__v: &mut Vec<i8>| __v.take_chars()));
        return;
    }
    pub fn run(this: LvalueRef<Self>, __return: Ptr<Vec<i8>>, t: ParameterObject<Vec<i8>>) {
        let t = t.as_pointer();
        let this = this.as_pointer();
        __return .write ( { temporary!(__tmp_0: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_2: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_1: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));{let mut __s = ({ let __v: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); ( { temporary!(__tmp_0 = Rc::new(RefCell::new((((*t.upgrade().deref()) ) ).clone()))); Handler_std_basic_string_char__ :: handle_virtual ( LvalueRef::bind(this.clone()) , __v.as_pointer() , ParameterObject::bind(__tmp_0.as_pointer()) , ) } ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ); __s.append_chars(((*temporary!(__tmp_1, ( { temporary!(__tmp_2 = Rc::new(RefCell::new((((*t.upgrade().deref()) ) ).clone()))); Handler_std_basic_string_char__ :: handle_virtual ( LvalueRef::bind(this.clone()) , __tmp_1.as_pointer() , ParameterObject::bind(__tmp_2.as_pointer()) , ) } ) ) .upgrade().deref()) ).chars()); __s} } ) ;
        return;
    }
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<Handler_std_basic_string_char__>>) {
        let _a0 = _a0.const_cast();
        field!(this, __vptr).write(VPtr::new(&Handler_std_basic_string_char__::__VTABLE_0));
    }
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, __vptr).write(VPtr::new(&Handler_std_basic_string_char__::__VTABLE_0));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
#[byte_size(8)]
pub struct Dbl {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: Handler_int_,
}
impl Dbl {
    const __VTABLE_0: Handler_int__VTable = Handler_int__VTable {
        __type: TypeInfo::of::<Dbl>(c"3Dbl"),
        __cast: |__this, __type| {
            let __p = (__this).derived_ptr::<Dbl>(offset_of_field!(Dbl, __base));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<Dbl>() {
                return Some(Box::new(__p.clone()));
            }
            if __type == ::std::any::TypeId::of::<Handler_int_>() {
                return Some(Box::new(
                    (__p).map_non_null(|__p| field_ptr!(__p, __base)).clone(),
                ));
            }
            None
        },
        __delete: |__this| {
            let __p = (__this).derived_ptr::<Dbl>(offset_of_field!(Dbl, __base));
            __p.delete();
        },
        handle: |__this, __a0| {
            Dbl::handle(
                LvalueRef::bind(
                    (__this.as_pointer()).derived_ptr::<Dbl>(offset_of_field!(Dbl, __base)),
                ),
                __a0,
            )
        },
    };
    pub fn handle_virtual(this: LvalueRef<Dbl>, __a0: i32) -> i32 {
        Handler_int_::handle_virtual(
            LvalueRef::bind((this.as_pointer()).map_non_null(|__p| field_ptr!(__p, __base))),
            __a0,
        )
    }
}
impl Upcast<Handler_int_> for Dbl {
    fn upcast(__p: Ptr<Dbl>) -> Ptr<Handler_int_> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<Dbl> for Handler_int_ {
    fn downcast(__p: Ptr<Handler_int_>) -> Ptr<Dbl> {
        (__p).map_non_null(|__p| __p.derived_ptr::<Dbl>(offset_of_field!(Dbl, __base)))
    }
}
impl Polymorphic for Dbl {
    fn dynamic_cast<__D: 'static>(__p: Ptr<Dbl>) -> Ptr<__D> {
        if __p.is_null() {
            return Ptr::null();
        }
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__cast;
        __f(__p.clone(), ::std::any::TypeId::of::<__D>())
            .map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap())
    }
}
impl Dbl {
    fn delete_virtual(__p: Ptr<Dbl>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl Dbl {
    pub fn handle(this: LvalueRef<Self>, mut t: i32) -> i32 {
        let this = this.as_pointer();
        return (2 * t);
    }
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<Dbl>>) {
        let _a0 = _a0.const_cast();
        Handler_int_::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(&Dbl::__VTABLE_0));
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<Dbl>) {
        let _a0 = _a0.as_pointer();
        Handler_int_::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(&Dbl::__VTABLE_0));
    }
    pub fn constructor_1(this: Ptr<Self>) {
        Handler_int_::constructor_1(field_ptr!(this, __base));
        field!(field!(this, __base), __vptr).write(VPtr::new(&Dbl::__VTABLE_0));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
#[byte_size(8)]
pub struct Cat {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: Handler_std_basic_string_char__,
}
impl Cat {
    const __VTABLE_0: Handler_std_basic_string_char___VTable =
        Handler_std_basic_string_char___VTable {
            __type: TypeInfo::of::<Cat>(c"3Cat"),
            __cast: |__this, __type| {
                let __p = (__this).derived_ptr::<Cat>(offset_of_field!(Cat, __base));
                if __type == ::std::any::TypeId::of::<()>() {
                    return Some(Box::new(__p.to_any().clone()));
                }
                if __type == ::std::any::TypeId::of::<Cat>() {
                    return Some(Box::new(__p.clone()));
                }
                if __type == ::std::any::TypeId::of::<Handler_std_basic_string_char__>() {
                    return Some(Box::new(
                        (__p).map_non_null(|__p| field_ptr!(__p, __base)).clone(),
                    ));
                }
                None
            },
            __delete: |__this| {
                let __p = (__this).derived_ptr::<Cat>(offset_of_field!(Cat, __base));
                __p.delete();
            },
            handle: |__this, __a0, __a1| {
                Cat::handle(
                    LvalueRef::bind(
                        (__this.as_pointer()).derived_ptr::<Cat>(offset_of_field!(Cat, __base)),
                    ),
                    __a0,
                    __a1,
                )
            },
        };
    pub fn handle_virtual(
        this: LvalueRef<Cat>,
        __a0: Ptr<Vec<i8>>,
        __a1: ParameterObject<Vec<i8>>,
    ) {
        Handler_std_basic_string_char__::handle_virtual(
            LvalueRef::bind((this.as_pointer()).map_non_null(|__p| field_ptr!(__p, __base))),
            __a0,
            __a1,
        )
    }
}
impl Upcast<Handler_std_basic_string_char__> for Cat {
    fn upcast(__p: Ptr<Cat>) -> Ptr<Handler_std_basic_string_char__> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<Cat> for Handler_std_basic_string_char__ {
    fn downcast(__p: Ptr<Handler_std_basic_string_char__>) -> Ptr<Cat> {
        (__p).map_non_null(|__p| __p.derived_ptr::<Cat>(offset_of_field!(Cat, __base)))
    }
}
impl Polymorphic for Cat {
    fn dynamic_cast<__D: 'static>(__p: Ptr<Cat>) -> Ptr<__D> {
        if __p.is_null() {
            return Ptr::null();
        }
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__cast;
        __f(__p.clone(), ::std::any::TypeId::of::<__D>())
            .map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap())
    }
}
impl Cat {
    fn delete_virtual(__p: Ptr<Cat>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl Cat {
    pub fn handle(this: LvalueRef<Self>, __return: Ptr<Vec<i8>>, t: ParameterObject<Vec<i8>>) {
        let t = t.as_pointer();
        let this = this.as_pointer();
        __return.write({
            let mut r = ({ (*t.upgrade().deref()).clone() });
            r.pop();
            (Ptr::<i8>::from_string_literal(b"!")).with_c_str(|__s| r.extend_from_slice(__s));
            r.push(0);
            r
        });
        return;
    }
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<Cat>>) {
        let _a0 = _a0.const_cast();
        Handler_std_basic_string_char__::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(&Cat::__VTABLE_0));
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<Cat>) {
        let _a0 = _a0.as_pointer();
        Handler_std_basic_string_char__::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(&Cat::__VTABLE_0));
    }
    pub fn constructor_1(this: Ptr<Self>) {
        Handler_std_basic_string_char__::constructor_1(field_ptr!(this, __base));
        field!(field!(this, __base), __vptr).write(VPtr::new(&Cat::__VTABLE_0));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(8)]
pub struct Cmp {
    #[offset(0)]
    #[byte_size(8)]
    pub __vptr: VPtr<Cmp_VTable>,
}
pub struct Cmp_VTable {
    pub __type: TypeInfo,
    pub __cast: fn(Ptr<Cmp>, ::std::any::TypeId) -> Option<Box<dyn ::std::any::Any>>,
    pub __delete: fn(Ptr<Cmp>),
    pub operator_call: fn(LvalueRef<Const<Cmp>>, i32, i32) -> bool,
}
impl Cmp {
    const __VTABLE_0: Cmp_VTable = Cmp_VTable {
        __type: TypeInfo::of::<Cmp>(c"3Cmp"),
        __cast: |__this, __type| {
            let __p = __this;
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<Cmp>() {
                return Some(Box::new(__p.clone()));
            }
            None
        },
        __delete: |__this| {
            let __p = __this;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        operator_call: |__this, __a0, __a1| {
            Cmp::operator_call(LvalueRef::bind(__this.const_cast()), __a0, __a1)
        },
    };
    pub fn operator_call_virtual(this: LvalueRef<Const<Cmp>>, __a0: i32, __a1: i32) -> bool {
        let __f = this.const_cast().with(|__s| __s.__vptr).get().operator_call;
        __f(this, __a0, __a1)
    }
}
impl Polymorphic for Cmp {
    fn dynamic_cast<__D: 'static>(__p: Ptr<Cmp>) -> Ptr<__D> {
        if __p.is_null() {
            return Ptr::null();
        }
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__cast;
        __f(__p.clone(), ::std::any::TypeId::of::<__D>())
            .map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap())
    }
}
impl Cmp {
    fn delete_virtual(__p: Ptr<Cmp>) {
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl Cmp {
    pub fn operator_call(this: LvalueRef<Const<Self>>, mut a: i32, mut b: i32) -> bool {
        let this = this.const_cast();
        return (a < b);
    }
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<Cmp>>) {
        let _a0 = _a0.const_cast();
        field!(this, __vptr).write(VPtr::new(&Cmp::__VTABLE_0));
    }
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, __vptr).write(VPtr::new(&Cmp::__VTABLE_0));
    }
}
impl Destructible for Cmp {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        field!(this, __vptr).write(VPtr::new(&Cmp::__VTABLE_0));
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
pub struct Rev {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: Cmp,
}
impl Rev {
    const __VTABLE_0: Cmp_VTable = Cmp_VTable {
        __type: TypeInfo::of::<Rev>(c"3Rev"),
        __cast: |__this, __type| {
            let __p = (__this).derived_ptr::<Rev>(offset_of_field!(Rev, __base));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<Rev>() {
                return Some(Box::new(__p.clone()));
            }
            if __type == ::std::any::TypeId::of::<Cmp>() {
                return Some(Box::new(
                    (__p).map_non_null(|__p| field_ptr!(__p, __base)).clone(),
                ));
            }
            None
        },
        __delete: |__this| {
            let __p = (__this).derived_ptr::<Rev>(offset_of_field!(Rev, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        operator_call: |__this, __a0, __a1| {
            Rev::operator_call(
                LvalueRef::bind(
                    (__this.const_cast()).derived_ptr::<Rev>(offset_of_field!(Rev, __base)),
                ),
                __a0,
                __a1,
            )
        },
    };
    pub fn operator_call_virtual(this: LvalueRef<Const<Rev>>, __a0: i32, __a1: i32) -> bool {
        Cmp::operator_call_virtual(
            LvalueRef::bind((this.const_cast()).map_non_null(|__p| field_ptr!(__p, __base))),
            __a0,
            __a1,
        )
    }
}
impl Upcast<Cmp> for Rev {
    fn upcast(__p: Ptr<Rev>) -> Ptr<Cmp> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<Rev> for Cmp {
    fn downcast(__p: Ptr<Cmp>) -> Ptr<Rev> {
        (__p).map_non_null(|__p| __p.derived_ptr::<Rev>(offset_of_field!(Rev, __base)))
    }
}
impl Polymorphic for Rev {
    fn dynamic_cast<__D: 'static>(__p: Ptr<Rev>) -> Ptr<__D> {
        if __p.is_null() {
            return Ptr::null();
        }
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__cast;
        __f(__p.clone(), ::std::any::TypeId::of::<__D>())
            .map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap())
    }
}
impl Rev {
    fn delete_virtual(__p: Ptr<Rev>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl Rev {
    pub fn operator_call(this: LvalueRef<Const<Self>>, mut a: i32, mut b: i32) -> bool {
        let this = this.const_cast();
        return (a > b);
    }
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<Rev>>) {
        let _a0 = _a0.const_cast();
        Cmp::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(&Rev::__VTABLE_0));
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<Rev>) {
        let _a0 = _a0.as_pointer();
        Cmp::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(&Rev::__VTABLE_0));
    }
    pub fn constructor_1(this: Ptr<Self>) {
        Cmp::constructor_1(field_ptr!(this, __base));
        field!(field!(this, __base), __vptr).write(VPtr::new(&Rev::__VTABLE_0));
    }
}
pub fn ask_1(c: LvalueRef<Const<Cmp>>, mut a: i32, mut b: i32) -> bool {
    let c = c.const_cast();
    return ({ Cmp::operator_call_virtual(LvalueRef::bind((c).clone()), a, b) });
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(16)]
pub struct Acc {
    #[offset(0)]
    #[byte_size(8)]
    pub __vptr: VPtr<Acc_VTable>,
    #[offset(8)]
    bal: i32,
}
pub struct Acc_VTable {
    pub __type: TypeInfo,
    pub __cast: fn(Ptr<Acc>, ::std::any::TypeId) -> Option<Box<dyn ::std::any::Any>>,
    pub __delete: fn(Ptr<Acc>),
    pub fee: fn(LvalueRef<Const<Acc>>) -> i32,
    pub wd_3: fn(LvalueRef<Acc>, i32),
}
impl Acc {
    const __VTABLE_0: Acc_VTable = Acc_VTable {
        __type: TypeInfo::of::<Acc>(c"3Acc"),
        __cast: |__this, __type| {
            let __p = __this;
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<Acc>() {
                return Some(Box::new(__p.clone()));
            }
            None
        },
        __delete: |__this| {
            let __p = __this;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        fee: |__this| Acc::fee(LvalueRef::bind(__this.const_cast())),
        wd_3: |__this, __a0| Acc::wd_3(LvalueRef::bind(__this.as_pointer()), __a0),
    };
    pub fn fee_virtual(this: LvalueRef<Const<Acc>>) -> i32 {
        let __f = this.const_cast().with(|__s| __s.__vptr).get().fee;
        __f(this)
    }
    pub fn wd_3_virtual(this: LvalueRef<Acc>, __a0: i32) {
        let __f = this.as_pointer().with(|__s| __s.__vptr).get().wd_3;
        __f(this, __a0)
    }
}
impl Polymorphic for Acc {
    fn dynamic_cast<__D: 'static>(__p: Ptr<Acc>) -> Ptr<__D> {
        if __p.is_null() {
            return Ptr::null();
        }
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__cast;
        __f(__p.clone(), ::std::any::TypeId::of::<__D>())
            .map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap())
    }
}
impl Acc {
    fn delete_virtual(__p: Ptr<Acc>) {
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl Acc {
    fn fee(this: LvalueRef<Const<Self>>) -> i32 {
        let this = this.const_cast();
        return 1;
    }
    pub fn constructor_1(this: Ptr<Self>, mut b: i32) {
        field!(this, __vptr).write(VPtr::new(&Acc::__VTABLE_0));
        field!(this, bal).write(b);
    }
    pub fn wd_3(this: LvalueRef<Self>, mut x: i32) {
        let this = this.as_pointer();
        let __rhs = (x + ({ Acc::fee_virtual(LvalueRef::bind(this.clone())) }));
        {
            field!(this, bal).with_mut(|__v| *__v = *__v - __rhs)
        };
    }
    pub fn get(this: LvalueRef<Const<Self>>) -> i32 {
        let this = this.const_cast();
        return this.with(|__s| __s.bal);
    }
    pub fn wd_5(this: LvalueRef<Self>, mut d: f64) {
        let this = this.as_pointer();
        {
            field!(this, bal).with_mut(|__v| *__v = *__v - (d as i32))
        };
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: LvalueRef<Const<Acc>>) {
        let _a0 = _a0.const_cast();
        field!(this, __vptr).write(VPtr::new(&Acc::__VTABLE_0));
        field!(this, bal).write(_a0.with(|__s| __s.bal));
    }
}
impl Destructible for Acc {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        field!(this, __vptr).write(VPtr::new(&Acc::__VTABLE_0));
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
#[byte_size(16)]
pub struct Sav {
    #[offset(0)]
    #[byte_size(16)]
    pub __base: Acc,
}
impl Sav {
    const __VTABLE_0: Acc_VTable = Acc_VTable {
        __type: TypeInfo::of::<Sav>(c"3Sav"),
        __cast: |__this, __type| {
            let __p = (__this).derived_ptr::<Sav>(offset_of_field!(Sav, __base));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<Sav>() {
                return Some(Box::new(__p.clone()));
            }
            if __type == ::std::any::TypeId::of::<Acc>() {
                return Some(Box::new(
                    (__p).map_non_null(|__p| field_ptr!(__p, __base)).clone(),
                ));
            }
            None
        },
        __delete: |__this| {
            let __p = (__this).derived_ptr::<Sav>(offset_of_field!(Sav, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        fee: |__this| {
            Sav::fee(LvalueRef::bind(
                (__this.const_cast()).derived_ptr::<Sav>(offset_of_field!(Sav, __base)),
            ))
        },
        wd_3: |__this, __a0| {
            Sav::wd(
                LvalueRef::bind(
                    (__this.as_pointer()).derived_ptr::<Sav>(offset_of_field!(Sav, __base)),
                ),
                __a0,
            )
        },
    };
    pub fn fee_virtual(this: LvalueRef<Const<Sav>>) -> i32 {
        Acc::fee_virtual(LvalueRef::bind(
            (this.const_cast()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
    pub fn wd_virtual(this: LvalueRef<Sav>, __a0: i32) {
        Acc::wd_3_virtual(
            LvalueRef::bind((this.as_pointer()).map_non_null(|__p| field_ptr!(__p, __base))),
            __a0,
        )
    }
}
impl Upcast<Acc> for Sav {
    fn upcast(__p: Ptr<Sav>) -> Ptr<Acc> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<Sav> for Acc {
    fn downcast(__p: Ptr<Acc>) -> Ptr<Sav> {
        (__p).map_non_null(|__p| __p.derived_ptr::<Sav>(offset_of_field!(Sav, __base)))
    }
}
impl Polymorphic for Sav {
    fn dynamic_cast<__D: 'static>(__p: Ptr<Sav>) -> Ptr<__D> {
        if __p.is_null() {
            return Ptr::null();
        }
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__cast;
        __f(__p.clone(), ::std::any::TypeId::of::<__D>())
            .map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap())
    }
}
impl Sav {
    fn delete_virtual(__p: Ptr<Sav>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl Sav {
    fn fee(this: LvalueRef<Const<Self>>) -> i32 {
        let this = this.const_cast();
        return 5;
    }
    pub fn wd(this: LvalueRef<Self>, mut x: i32) {
        let this = this.as_pointer();
        if (x > 10) {
            ({ Acc::wd_3(LvalueRef::bind(field_ptr!(this, __base)), x) });
        } else {
            {
                field!(field!(this, __base), bal).with_mut(|__v| *__v = *__v - 1)
            };
        }
    }
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<Sav>>) {
        let _a0 = _a0.const_cast();
        Acc::constructor_3(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(&Sav::__VTABLE_0));
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<Sav>) {
        let _a0 = _a0.as_pointer();
        Acc::constructor_3(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(&Sav::__VTABLE_0));
    }
    pub fn constructor_4(this: Ptr<Self>, mut __a0: i32) {
        Acc::constructor_1(field_ptr!(this, __base), __a0);
        field!(field!(this, __base), __vptr).write(VPtr::new(&Sav::__VTABLE_0));
    }
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(8)]
pub struct Log {
    #[offset(0)]
    #[byte_size(8)]
    pub __vptr: VPtr<Log_VTable>,
}
pub struct Log_VTable {
    pub __type: TypeInfo,
    pub __cast: fn(Ptr<Log>, ::std::any::TypeId) -> Option<Box<dyn ::std::any::Any>>,
    pub __delete: fn(Ptr<Log>),
    pub id: fn(LvalueRef<Log>) -> i32,
}
impl Log {
    const __VTABLE_0: Log_VTable = Log_VTable {
        __type: TypeInfo::of::<Log>(c"3Log"),
        __cast: |__this, __type| {
            let __p = __this;
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<Log>() {
                return Some(Box::new(__p.clone()));
            }
            None
        },
        __delete: |__this| {
            let __p = __this;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        id: |__this| Log::id(LvalueRef::bind(__this.as_pointer())),
    };
    pub fn id_virtual(this: LvalueRef<Log>) -> i32 {
        let __f = this.as_pointer().with(|__s| __s.__vptr).get().id;
        __f(this)
    }
}
impl Polymorphic for Log {
    fn dynamic_cast<__D: 'static>(__p: Ptr<Log>) -> Ptr<__D> {
        if __p.is_null() {
            return Ptr::null();
        }
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__cast;
        __f(__p.clone(), ::std::any::TypeId::of::<__D>())
            .map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap())
    }
}
impl Log {
    fn delete_virtual(__p: Ptr<Log>) {
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl Log {
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, __vptr).write(VPtr::new(&Log::__VTABLE_0));
        (*cnt_2.with(Value::clone).borrow_mut()).postfix_inc();
    }
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<Log>>) {
        let _a0 = _a0.const_cast();
        field!(this, __vptr).write(VPtr::new(&Log::__VTABLE_0));
        (*cnt_2.with(Value::clone).borrow_mut()).postfix_inc();
    }
    pub fn id(this: LvalueRef<Self>) -> i32 {
        let this = this.as_pointer();
        return 1;
    }
}
impl Destructible for Log {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        field!(this, __vptr).write(VPtr::new(&Log::__VTABLE_0));
        (*cnt_2.with(Value::clone).borrow_mut()).postfix_dec();
    }
    fn delete_object(this: Ptr<Self>) {
        Self::delete_virtual(this)
    }
}
thread_local!(
    pub static cnt_2: Value<i32> = Rc::new(RefCell::new(0));
);
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
#[byte_size(8)]
pub struct Log2 {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: Log,
}
impl Log2 {
    const __VTABLE_0: Log_VTable = Log_VTable {
        __type: TypeInfo::of::<Log2>(c"4Log2"),
        __cast: |__this, __type| {
            let __p = (__this).derived_ptr::<Log2>(offset_of_field!(Log2, __base));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<Log2>() {
                return Some(Box::new(__p.clone()));
            }
            if __type == ::std::any::TypeId::of::<Log>() {
                return Some(Box::new(
                    (__p).map_non_null(|__p| field_ptr!(__p, __base)).clone(),
                ));
            }
            None
        },
        __delete: |__this| {
            let __p = (__this).derived_ptr::<Log2>(offset_of_field!(Log2, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        id: |__this| {
            Log2::id(LvalueRef::bind(
                (__this.as_pointer()).derived_ptr::<Log2>(offset_of_field!(Log2, __base)),
            ))
        },
    };
    pub fn id_virtual(this: LvalueRef<Log2>) -> i32 {
        Log::id_virtual(LvalueRef::bind(
            (this.as_pointer()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
}
impl Upcast<Log> for Log2 {
    fn upcast(__p: Ptr<Log2>) -> Ptr<Log> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<Log2> for Log {
    fn downcast(__p: Ptr<Log>) -> Ptr<Log2> {
        (__p).map_non_null(|__p| __p.derived_ptr::<Log2>(offset_of_field!(Log2, __base)))
    }
}
impl Polymorphic for Log2 {
    fn dynamic_cast<__D: 'static>(__p: Ptr<Log2>) -> Ptr<__D> {
        if __p.is_null() {
            return Ptr::null();
        }
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__cast;
        __f(__p.clone(), ::std::any::TypeId::of::<__D>())
            .map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap())
    }
}
impl Log2 {
    fn delete_virtual(__p: Ptr<Log2>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl Log2 {
    pub fn id(this: LvalueRef<Self>) -> i32 {
        let this = this.as_pointer();
        return 2;
    }
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<Log2>>) {
        let _a0 = _a0.const_cast();
        Log::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(&Log2::__VTABLE_0));
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<Log2>) {
        let _a0 = _a0.as_pointer();
        Log::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(&Log2::__VTABLE_0));
    }
    pub fn constructor_1(this: Ptr<Self>) {
        Log::constructor_1(field_ptr!(this, __base));
        field!(field!(this, __base), __vptr).write(VPtr::new(&Log2::__VTABLE_0));
    }
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let mut n: Ptr<Node> = ({
        let __p = Ptr::alloc(<Bin>::zero_init());
        Bin::constructor_1(
            __p.clone(),
            ('+' as i8),
            ({
                let __p = Ptr::alloc(<Num>::zero_init());
                Num::constructor_1(__p.clone(), 3);
                __p
            })
            .map_non_null(|__p| field_ptr!(__p, __base)),
            ({
                let __p = Ptr::alloc(<Bin>::zero_init());
                Bin::constructor_1(
                    __p.clone(),
                    ('*' as i8),
                    ({
                        let __p = Ptr::alloc(<Num>::zero_init());
                        Num::constructor_1(__p.clone(), 4);
                        __p
                    })
                    .map_non_null(|__p| field_ptr!(__p, __base)),
                    ({
                        let __p = Ptr::alloc(<Num>::zero_init());
                        Num::constructor_1(__p.clone(), 5);
                        __p
                    })
                    .map_non_null(|__p| field_ptr!(__p, __base)),
                );
                __p
            })
            .map_non_null(|__p| field_ptr!(__p, __base)),
        );
        __p
    })
    .map_non_null(|__p| field_ptr!(__p, __base));
    let mut c: Ptr<Node> = ({ Node::clone_virtual(LvalueRef::bind((n).clone())) });
    printf!(
        b"%d ",
        ({ Node::eval_virtual(LvalueRef::bind((n).clone()),) })
    );
    {
        let __p = (n).clone();
        if !__p.is_null() {
            let __p = __p.clone();
            let __f = __p.with(|__s| __s.__vptr).get().__delete;
            __f(__p);
        }
    };
    printf!(
        b"%d %s\n",
        ({ Node::eval_virtual(LvalueRef::bind((c).clone()),) }),
        (({ Node::label_virtual(LvalueRef::bind((c).clone()),) })
            .const_cast()
            .decay())
    );
    let mut b: Ptr<Bin> =
        (c).map_non_null(|__p| __p.derived_ptr::<Bin>(offset_of_field!(Bin, __base)));
    let mut b2: Ptr<Bin> = ({ Bin::clone_virtual(LvalueRef::bind((b).clone())) });
    printf!(
        b"%c %d %s\n",
        (b2.with(|__s| __s.op) as i32),
        ({ Node::eval_virtual(LvalueRef::bind(b2.with(|__s| __s.l.clone())),) }),
        (({ Node::label_virtual(LvalueRef::bind(b2.with(|__s| __s.l.clone())),) })
            .const_cast()
            .decay())
    );
    {
        let __p = (b2).clone();
        if !__p.is_null() {
            let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
            let __f = __p.with(|__s| __s.__vptr).get().__delete;
            __f(__p);
        }
    };
    {
        let __p = (c).clone();
        if !__p.is_null() {
            let __p = __p.clone();
            let __f = __p.with(|__s| __s.__vptr).get().__delete;
            __f(__p);
        }
    };
    let i: Value<I1> = Rc::new(RefCell::new(<I1>::default()));
    printf!(
        b"%d\n",
        ({ CRTP_I1_::call(LvalueRef::bind(field_ptr!(i.as_pointer(), __base)),) })
    );
    object!(d, Dbl::constructor_1());
    object!(k, Cat::constructor_1());
    {
        temporary!(__tmp_4: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_3: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        printf!(
            b"%d %s\n",
            ({ Handler_int_::run(LvalueRef::bind(field_ptr!(d.as_pointer(), __base)), 3,) }),
            (temporary!(
                __tmp_3,
                ({
                    temporary!(
                        __tmp_4 = Rc::new(RefCell::new({
                            let mut __bytes = (Ptr::<i8>::from_string_literal(b"a")).to_c_bytes();
                            __bytes.push(0);
                            __bytes
                        }))
                    );
                    Handler_std_basic_string_char__::run(
                        LvalueRef::bind(field_ptr!(k.as_pointer(), __base)),
                        __tmp_3.as_pointer(),
                        ParameterObject::bind(__tmp_4.as_pointer()),
                    )
                })
            )
            .decay())
        )
    };
    let h: Ptr<Handler_int_> = field_ptr!(d.as_pointer(), __base);
    printf!(
        b"%d\n",
        ({ Handler_int_::handle_virtual(LvalueRef::bind((h).clone()), 5,) })
    );
    object!(r, Rev::constructor_1());
    object!(q, Cmp::constructor_1());
    printf!(
        b"%d %d\n",
        (({ ask_1(LvalueRef::bind(field_ptr!(r.as_pointer(), __base)), 1, 2,) }) as i32),
        (({ ask_1(LvalueRef::bind(q.as_pointer()), 1, 2,) }) as i32)
    );
    object!(s, Sav::constructor_4(100));
    let mut a: Ptr<Acc> = (field_ptr!(s.as_pointer(), __base));
    ({ Acc::wd_3_virtual(LvalueRef::bind((a).clone()), 20) });
    ({ Acc::wd_3_virtual(LvalueRef::bind((a).clone()), 5) });
    ({ Acc::wd_5(LvalueRef::bind((a).clone()), 2.5_f64) });
    printf!(b"%d\n", ({ Acc::get(LvalueRef::bind((a).clone()),) }));
    {
        object!(l, Log2::constructor_1());
        object!(
            m,
            Log::constructor_2(LvalueRef::bind(field_ptr!(l.as_pointer(), __base)))
        );
        let mut p: Ptr<Log> = (field_ptr!(l.as_pointer(), __base));
        printf!(
            b"%d %d %d\n",
            cnt_2.with(|rc| *rc.borrow()),
            ({ Log::id_virtual(LvalueRef::bind((p).clone()),) }),
            ({ Log::id(LvalueRef::bind(m.as_pointer()),) })
        );
        let arr: Value<Box<[Log2]>> = Rc::new(RefCell::new(
            (0..3).map(|_| ZeroInitialization::zero_init()).collect(),
        ));
        for __tmp_5 in 0..3 {
            Log2::constructor_1(arr.as_pointer().decay().offset(__tmp_5));
        }
        let _dtor_arr = DestroyGuard::new(&arr);
        let z: Ptr<Log> = field_ptr!(arr.decay().offset(1), __base);
        printf!(
            b"%d %d\n",
            cnt_2.with(|rc| *rc.borrow()),
            ({ Log::id_virtual(LvalueRef::bind((z).clone()),) })
        );
    }
    printf!(b"%d\n", cnt_2.with(|rc| *rc.borrow()));
    let mm: Value<Map<i32, (Value<i32>, Value<Ptr<Node>>)>> = Rc::new(RefCell::new(Map::new()));
    let _dtor_mm = DestroyGuard::new(&mm);
    {
        temporary!(__tmp_7: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        let __rhs = ({
            let __p = Ptr::alloc(<Num>::zero_init());
            Num::constructor_1(__p.clone(), 9);
            __p
        })
        .map_non_null(|__p| field_ptr!(__p, __base));
        match (temporary!(__tmp_7 = Rc::new(RefCell::new(1))),) {
            (__tmp_6,) => {
                ({ (*mm.borrow_mut()).subscript_move((__tmp_6), || Ptr::<Node>::null()) })
            }
        }
        .write(__rhs)
    };
    {
        temporary!(__tmp_9: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        printf!(
            b"%d\n",
            ({
                Node::eval_virtual(LvalueRef::bind(
                    (match (temporary!(__tmp_9 = Rc::new(RefCell::new(1))),) {
                        (__tmp_8,) => {
                            ({
                                (*mm.borrow_mut()).subscript_move((__tmp_8), || Ptr::<Node>::null())
                            })
                        }
                    }
                    .read()),
                ))
            })
        )
    };
    {
        temporary!(__tmp_11: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __p = (match (temporary!(__tmp_11 = Rc::new(RefCell::new(1))),) {
                (__tmp_10,) => {
                    ({ (*mm.borrow_mut()).subscript_move((__tmp_10), || Ptr::<Node>::null()) })
                }
            }
            .read());
            if !__p.is_null() {
                let __p = __p.clone();
                let __f = __p.with(|__s| __s.__vptr).get().__delete;
                __f(__p);
            }
        }
    };
    0
}
pub fn __cpp2rust_init_globals() {
    let _ = cnt_2.with(|_| ());
}
