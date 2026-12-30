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
#[derive(TypeTraits, CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct Node {
    pub __vptr: VPtr<Node_VTable>,
}
pub struct Node_VTable {
    pub __type: TypeInfo,
    pub __cast: unsafe fn(*mut Node, ::std::any::TypeId) -> *mut (),
    pub __delete: unsafe fn(*mut Node),
    pub eval: unsafe fn(LvalueRef<Const<Node>>) -> i32,
    pub clone: unsafe fn(LvalueRef<Const<Node>>) -> *mut Node,
    pub label: unsafe fn(LvalueRef<Const<Node>>) -> LvalueRef<Const<Vec<libc::c_char>>>,
}
impl Node {
    const __VTABLE_0: Node_VTable = Node_VTable {
        __type: TypeInfo::of::<Node>(c"4Node"),
        __cast: |__this, __type| unsafe {
            let __p = __this;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<Node>() {
                return __p.cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |_| pure_virtual_call(),
        eval: |__this| pure_virtual_call(),
        clone: |__this| pure_virtual_call(),
        label: |__this| unsafe { Node::label(LvalueRef::bind((__this.as_ptr() as *const Node))) },
    };
    pub unsafe fn eval_virtual(this: LvalueRef<Const<Node>>) -> i32 {
        let __f = (*(this.as_ptr() as *const Node)).__vptr.get().eval;
        __f(this)
    }
    pub unsafe fn clone_virtual(this: LvalueRef<Const<Node>>) -> *mut Node {
        let __f = (*(this.as_ptr() as *const Node)).__vptr.get().clone;
        __f(this)
    }
    pub unsafe fn label_virtual(
        this: LvalueRef<Const<Node>>,
    ) -> LvalueRef<Const<Vec<libc::c_char>>> {
        let __f = (*(this.as_ptr() as *const Node)).__vptr.get().label;
        __f(this)
    }
}
impl Polymorphic for Node {
    unsafe fn dynamic_cast<__D: 'static>(__p: *mut Node) -> *mut __D {
        if __p.is_null() {
            return ::std::ptr::null_mut();
        }
        let __p = (__p as *mut Node);
        let __f = (*__p).__vptr.get().__cast;
        __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D
    }
}
impl Node {
    unsafe fn delete_virtual(__p: *mut Node) {
        let __p = (__p as *mut Node);
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl Node {
    pub unsafe fn label(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<Vec<libc::c_char>>> {
        let this = (this.as_ptr() as *const Node);
        return LvalueRef::bind(&(*std::cell::LazyCell::force_mut(&mut *&raw mut s_0)));
    }
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<Node>>) {
        let _a0 = (_a0.as_ptr() as *const Node);
        (&raw mut (*this).__vptr).write(VPtr::new(&Node::__VTABLE_0));
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).__vptr).write(VPtr::new(&Node::__VTABLE_0));
    }
}
impl Destructible for Node {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut Node);
        (&raw mut (*this).__vptr).write(VPtr::new(&Node::__VTABLE_0));
    }
    unsafe fn delete_object(this: *mut Self) {
        Self::delete_virtual(this)
    }
}
static mut s_0: std::cell::LazyCell<Vec<libc::c_char>> = std::cell::LazyCell::new(|| unsafe {
    {
        let __static: Vec<libc::c_char> = std::slice::from_raw_parts(
            (c"node".as_ptr()),
            (0..)
                .take_while(|&i| *(c"node".as_ptr()).add(i) != 0)
                .count()
                + 1,
        )
        .to_vec();
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(ReferenceBinding::bind_lvalue(
                std::cell::LazyCell::force_mut(&mut *&raw mut s_0),
            ))
        });
        __static
    }
});
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
pub struct Num {
    pub __base: Node,
    pub v: i32,
}
impl Num {
    const __VTABLE_0: Node_VTable = Node_VTable {
        __type: TypeInfo::of::<Num>(c"3Num"),
        __cast: |__this, __type| unsafe {
            let __p = (derived_ptr!(__this, Num, __base) as *mut Num);
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<Num>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<Node>() {
                return (base_ptr!(__p, __base) as *mut Node).cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = (derived_ptr!(__this, Num, __base) as *mut Num);
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        eval: |__this| unsafe {
            Num::eval(LvalueRef::bind(
                (derived_ptr!((__this.as_ptr() as *const Node), Num, __base) as *const Num),
            ))
        },
        clone: |__this| unsafe {
            let __r = Num::clone(LvalueRef::bind(
                (derived_ptr!((__this.as_ptr() as *const Node), Num, __base) as *const Num),
            ));
            (base_ptr!(__r, __base) as *mut Node)
        },
        label: |__this| unsafe { Node::label(LvalueRef::bind((__this.as_ptr() as *const Node))) },
    };
    pub unsafe fn eval_virtual(this: LvalueRef<Const<Num>>) -> i32 {
        Node::eval_virtual(LvalueRef::bind(
            (base_ptr!((this.as_ptr() as *const Num), __base) as *const Node),
        ))
    }
    pub unsafe fn clone_virtual(this: LvalueRef<Const<Num>>) -> *mut Num {
        let __r = Node::clone_virtual(LvalueRef::bind(
            (base_ptr!((this.as_ptr() as *const Num), __base) as *const Node),
        ));
        (derived_ptr!(__r, Num, __base) as *mut Num)
    }
}
impl Upcast<Node> for Num {
    unsafe fn upcast(__p: *mut Num) -> *mut Node {
        (base_ptr!(__p, __base) as *mut Node)
    }
}
impl Downcast<Num> for Node {
    unsafe fn downcast(__p: *mut Node) -> *mut Num {
        (derived_ptr!(__p, Num, __base) as *mut Num)
    }
}
impl Polymorphic for Num {
    unsafe fn dynamic_cast<__D: 'static>(__p: *mut Num) -> *mut __D {
        if __p.is_null() {
            return ::std::ptr::null_mut();
        }
        let __p = (base_ptr!(__p, __base) as *mut Node);
        let __f = (*__p).__vptr.get().__cast;
        __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D
    }
}
impl Num {
    unsafe fn delete_virtual(__p: *mut Num) {
        let __p = (base_ptr!(__p, __base) as *mut Node);
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl Num {
    pub unsafe fn constructor_1(this: *mut Self, mut v: i32) {
        Node::constructor_1(&raw mut (*this).__base);
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&Num::__VTABLE_0));
        (&raw mut (*this).v).write(v);
    }
    pub unsafe fn eval(this: LvalueRef<Const<Self>>) -> i32 {
        let this = (this.as_ptr() as *const Num);
        return (*this).v;
    }
    pub unsafe fn clone(this: LvalueRef<Const<Self>>) -> *mut Num {
        let this = (this.as_ptr() as *const Num);
        return {
            let __p: *mut Num = Box::leak(Box::new(<Num>::zero_init()));
            Num::constructor_1(__p, (*this).v);
            __p
        };
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: LvalueRef<Const<Num>>) {
        let _a0 = (_a0.as_ptr() as *const Num);
        Node::constructor_2(&raw mut (*this).__base, LvalueRef::bind(&(*_a0).__base));
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&Num::__VTABLE_0));
        (&raw mut (*this).v).write((*_a0).v);
    }
    pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<Num>) {
        let _a0 = (_a0.as_ptr() as *mut Num);
        Node::constructor_2(&raw mut (*this).__base, LvalueRef::bind(&mut (*_a0).__base));
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&Num::__VTABLE_0));
        (&raw mut (*this).v).write((*_a0).v);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct Bin {
    pub __base: Node,
    pub l: *mut Node,
    pub r: *mut Node,
    pub op: libc::c_char,
    pub lab: Vec<libc::c_char>,
}
impl Bin {
    const __VTABLE_0: Node_VTable = Node_VTable {
        __type: TypeInfo::of::<Bin>(c"3Bin"),
        __cast: |__this, __type| unsafe {
            let __p = (derived_ptr!(__this, Bin, __base) as *mut Bin);
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<Bin>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<Node>() {
                return (base_ptr!(__p, __base) as *mut Node).cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = (derived_ptr!(__this, Bin, __base) as *mut Bin);
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        eval: |__this| unsafe {
            Bin::eval(LvalueRef::bind(
                (derived_ptr!((__this.as_ptr() as *const Node), Bin, __base) as *const Bin),
            ))
        },
        clone: |__this| unsafe {
            let __r = Bin::clone(LvalueRef::bind(
                (derived_ptr!((__this.as_ptr() as *const Node), Bin, __base) as *const Bin),
            ));
            (base_ptr!(__r, __base) as *mut Node)
        },
        label: |__this| unsafe {
            Bin::label(LvalueRef::bind(
                (derived_ptr!((__this.as_ptr() as *const Node), Bin, __base) as *const Bin),
            ))
        },
    };
    pub unsafe fn eval_virtual(this: LvalueRef<Const<Bin>>) -> i32 {
        Node::eval_virtual(LvalueRef::bind(
            (base_ptr!((this.as_ptr() as *const Bin), __base) as *const Node),
        ))
    }
    pub unsafe fn clone_virtual(this: LvalueRef<Const<Bin>>) -> *mut Bin {
        let __r = Node::clone_virtual(LvalueRef::bind(
            (base_ptr!((this.as_ptr() as *const Bin), __base) as *const Node),
        ));
        (derived_ptr!(__r, Bin, __base) as *mut Bin)
    }
    pub unsafe fn label_virtual(
        this: LvalueRef<Const<Bin>>,
    ) -> LvalueRef<Const<Vec<libc::c_char>>> {
        Node::label_virtual(LvalueRef::bind(
            (base_ptr!((this.as_ptr() as *const Bin), __base) as *const Node),
        ))
    }
}
impl Upcast<Node> for Bin {
    unsafe fn upcast(__p: *mut Bin) -> *mut Node {
        (base_ptr!(__p, __base) as *mut Node)
    }
}
impl Downcast<Bin> for Node {
    unsafe fn downcast(__p: *mut Node) -> *mut Bin {
        (derived_ptr!(__p, Bin, __base) as *mut Bin)
    }
}
impl Polymorphic for Bin {
    unsafe fn dynamic_cast<__D: 'static>(__p: *mut Bin) -> *mut __D {
        if __p.is_null() {
            return ::std::ptr::null_mut();
        }
        let __p = (base_ptr!(__p, __base) as *mut Node);
        let __f = (*__p).__vptr.get().__cast;
        __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D
    }
}
impl Bin {
    unsafe fn delete_virtual(__p: *mut Bin) {
        let __p = (base_ptr!(__p, __base) as *mut Node);
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl Bin {
    pub unsafe fn constructor_1(
        this: *mut Self,
        mut o: libc::c_char,
        mut a: *mut Node,
        mut b: *mut Node,
    ) {
        Node::constructor_1(&raw mut (*this).__base);
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&Bin::__VTABLE_0));
        (&raw mut (*this).l).write(a);
        (&raw mut (*this).r).write(b);
        (&raw mut (*this).op).write(o);
        (&raw mut (*this).lab).write(
            std::slice::from_raw_parts(
                (c"bin".as_ptr()),
                (0..)
                    .take_while(|&i| *(c"bin".as_ptr()).add(i) != 0)
                    .count()
                    + 1,
            )
            .to_vec(),
        );
    }
    pub unsafe fn eval(this: LvalueRef<Const<Self>>) -> i32 {
        let this = (this.as_ptr() as *const Bin);
        'switch: {
            match { ((*this).op as i32) } {
                __v if __v == (('+' as libc::c_char) as i32) => {
                    return ((Node::eval_virtual(LvalueRef::bind(
                        &raw const (*((*this).l).cast_const()),
                    ))) + (Node::eval_virtual(LvalueRef::bind(
                        &raw const (*((*this).r).cast_const()),
                    ))));
                }
                __v if __v == (('*' as libc::c_char) as i32) => {
                    return ((Node::eval_virtual(LvalueRef::bind(
                        &raw const (*((*this).l).cast_const()),
                    ))) * (Node::eval_virtual(LvalueRef::bind(
                        &raw const (*((*this).r).cast_const()),
                    ))));
                }
                _ => {
                    return 0;
                }
            }
        };
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn clone(this: LvalueRef<Const<Self>>) -> *mut Bin {
        let this = (this.as_ptr() as *const Bin);
        return {
            let __p: *mut Bin = Box::leak(Box::new(<Bin>::zero_init()));
            Bin::constructor_1(
                __p,
                (*this).op,
                Node::clone_virtual(LvalueRef::bind(&raw const (*((*this).l).cast_const()))),
                Node::clone_virtual(LvalueRef::bind(&raw const (*((*this).r).cast_const()))),
            );
            __p
        };
    }
    pub unsafe fn label(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<Vec<libc::c_char>>> {
        let this = (this.as_ptr() as *const Bin);
        return LvalueRef::bind(&(*this).lab);
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: LvalueRef<Const<Bin>>) {
        let _a0 = (_a0.as_ptr() as *const Bin);
        Node::constructor_2(&raw mut (*this).__base, LvalueRef::bind(&(*_a0).__base));
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&Bin::__VTABLE_0));
        (&raw mut (*this).l).write((*_a0).l);
        (&raw mut (*this).r).write((*_a0).r);
        (&raw mut (*this).op).write((*_a0).op);
        (&raw mut (*this).lab).write(((*_a0).lab).clone());
    }
}
impl Destructible for Bin {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut Bin);
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&Bin::__VTABLE_0));
        {
            let __p = (*this).l;
            if !__p.is_null() {
                let __p = (__p as *mut Node);
                let __f = (*__p).__vptr.get().__delete;
                __f(__p);
            }
        };
        {
            let __p = (*this).r;
            if !__p.is_null() {
                let __p = (__p as *mut Node);
                let __f = (*__p).__vptr.get().__delete;
                __f(__p);
            }
        };
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).lab));
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
    }
    unsafe fn delete_object(this: *mut Self) {
        Self::delete_virtual(this)
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct CRTP_I1_ {
    __empty: u8,
}
impl CRTP_I1_ {
    pub unsafe fn call(this: LvalueRef<Self>) -> i32 {
        let this = (this.as_ptr() as *mut CRTP_I1_);
        return ((I1::impl_(LvalueRef::bind(
            &raw mut (*(derived_ptr!(this, I1, __base) as *mut I1)),
        ))) + (1));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct I1 {
    pub __base: CRTP_I1_,
    pub x: i32,
}
impl Upcast<CRTP_I1_> for I1 {
    unsafe fn upcast(__p: *mut I1) -> *mut CRTP_I1_ {
        (base_ptr!(__p, __base) as *mut CRTP_I1_)
    }
}
impl Downcast<I1> for CRTP_I1_ {
    unsafe fn downcast(__p: *mut CRTP_I1_) -> *mut I1 {
        (derived_ptr!(__p, I1, __base) as *mut I1)
    }
}
impl I1 {
    pub unsafe fn impl_(this: LvalueRef<Self>) -> i32 {
        let this = (this.as_ptr() as *mut I1);
        return (((*this).x) * ((*this).x));
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default for I1 {
    fn default() -> Self {
        unsafe {
            I1 {
                __base: <CRTP_I1_>::default(),
                x: 4,
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise, MoveAssignable)]
#[virtual_delete]
#[memberwise(copy_assign)]
pub struct Handler_int_ {
    pub __vptr: VPtr<Handler_int__VTable>,
}
pub struct Handler_int__VTable {
    pub __type: TypeInfo,
    pub __cast: unsafe fn(*mut Handler_int_, ::std::any::TypeId) -> *mut (),
    pub __delete: unsafe fn(*mut Handler_int_),
    pub handle: unsafe fn(LvalueRef<Handler_int_>, i32) -> i32,
}
impl Handler_int_ {
    const __VTABLE_0: Handler_int__VTable = Handler_int__VTable {
        __type: TypeInfo::of::<Handler_int_>(c"7HandlerIiE"),
        __cast: |__this, __type| unsafe {
            let __p = __this;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<Handler_int_>() {
                return __p.cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = __this;
            ::std::mem::drop(Box::from_raw(__p));
        },
        handle: |__this, __a0| unsafe {
            Handler_int_::handle(
                LvalueRef::bind((__this.as_ptr() as *mut Handler_int_)),
                __a0,
            )
        },
    };
    pub unsafe fn handle_virtual(this: LvalueRef<Handler_int_>, __a0: i32) -> i32 {
        let __f = (*(this.as_ptr() as *mut Handler_int_)).__vptr.get().handle;
        __f(this, __a0)
    }
}
impl Polymorphic for Handler_int_ {
    unsafe fn dynamic_cast<__D: 'static>(__p: *mut Handler_int_) -> *mut __D {
        if __p.is_null() {
            return ::std::ptr::null_mut();
        }
        let __p = (__p as *mut Handler_int_);
        let __f = (*__p).__vptr.get().__cast;
        __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D
    }
}
impl Handler_int_ {
    unsafe fn delete_virtual(__p: *mut Handler_int_) {
        let __p = (__p as *mut Handler_int_);
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl Handler_int_ {
    pub unsafe fn handle(this: LvalueRef<Self>, mut t: i32) -> i32 {
        let this = (this.as_ptr() as *mut Handler_int_);
        return t;
    }
    pub unsafe fn run(this: LvalueRef<Self>, mut t: i32) -> i32 {
        let this = (this.as_ptr() as *mut Handler_int_);
        return ((Handler_int_::handle_virtual(LvalueRef::bind(this), t))
            + (Handler_int_::handle_virtual(LvalueRef::bind(this), t)));
    }
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<Handler_int_>>) {
        let _a0 = (_a0.as_ptr() as *const Handler_int_);
        (&raw mut (*this).__vptr).write(VPtr::new(&Handler_int_::__VTABLE_0));
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).__vptr).write(VPtr::new(&Handler_int_::__VTABLE_0));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise, MoveAssignable)]
#[virtual_delete]
#[memberwise(copy_assign)]
pub struct Handler_std_basic_string_char__ {
    pub __vptr: VPtr<Handler_std_basic_string_char___VTable>,
}
pub struct Handler_std_basic_string_char___VTable {
    pub __type: TypeInfo,
    pub __cast: unsafe fn(*mut Handler_std_basic_string_char__, ::std::any::TypeId) -> *mut (),
    pub __delete: unsafe fn(*mut Handler_std_basic_string_char__),
    pub handle: unsafe fn(
        LvalueRef<Handler_std_basic_string_char__>,
        *mut Vec<libc::c_char>,
        ParameterObject<Vec<libc::c_char>>,
    ),
}
impl Handler_std_basic_string_char__ {
    const __VTABLE_0: Handler_std_basic_string_char___VTable =
        Handler_std_basic_string_char___VTable {
            __type: TypeInfo::of::<Handler_std_basic_string_char__>(
                c"7HandlerINSt7__cxx1112basic_stringIcSt11char_traitsIcESaIcEEEE",
            ),
            __cast: |__this, __type| unsafe {
                let __p = __this;
                if __type == ::std::any::TypeId::of::<()>() {
                    return __p.cast();
                }
                if __type == ::std::any::TypeId::of::<Handler_std_basic_string_char__>() {
                    return __p.cast();
                }
                ::core::ptr::null_mut()
            },
            __delete: |__this| unsafe {
                let __p = __this;
                ::std::mem::drop(Box::from_raw(__p));
            },
            handle: |__this, __a0, __a1| unsafe {
                Handler_std_basic_string_char__::handle(
                    LvalueRef::bind((__this.as_ptr() as *mut Handler_std_basic_string_char__)),
                    __a0,
                    __a1,
                )
            },
        };
    pub unsafe fn handle_virtual(
        this: LvalueRef<Handler_std_basic_string_char__>,
        __a0: *mut Vec<libc::c_char>,
        __a1: ParameterObject<Vec<libc::c_char>>,
    ) {
        let __f = (*(this.as_ptr() as *mut Handler_std_basic_string_char__))
            .__vptr
            .get()
            .handle;
        __f(this, __a0, __a1)
    }
}
impl Polymorphic for Handler_std_basic_string_char__ {
    unsafe fn dynamic_cast<__D: 'static>(__p: *mut Handler_std_basic_string_char__) -> *mut __D {
        if __p.is_null() {
            return ::std::ptr::null_mut();
        }
        let __p = (__p as *mut Handler_std_basic_string_char__);
        let __f = (*__p).__vptr.get().__cast;
        __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D
    }
}
impl Handler_std_basic_string_char__ {
    unsafe fn delete_virtual(__p: *mut Handler_std_basic_string_char__) {
        let __p = (__p as *mut Handler_std_basic_string_char__);
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl Handler_std_basic_string_char__ {
    pub unsafe fn handle(
        this: LvalueRef<Self>,
        __return: *mut Vec<libc::c_char>,
        t: ParameterObject<Vec<libc::c_char>>,
    ) {
        let t = (t.as_ptr() as *mut Vec<libc::c_char>);
        let this = (this.as_ptr() as *mut Handler_std_basic_string_char__);
        __return.write(std::mem::replace((&mut (*t)), vec![0]));
        return;
    }
    pub unsafe fn run(
        this: LvalueRef<Self>,
        __return: *mut Vec<libc::c_char>,
        t: ParameterObject<Vec<libc::c_char>>,
    ) {
        let t = (t.as_ptr() as *mut Vec<libc::c_char>);
        let this = (this.as_ptr() as *mut Handler_std_basic_string_char__);
        __return.write({
            temporary!(__tmp_0: Vec<libc::c_char> = ZeroInitialization::zero_init());
            temporary!(__tmp_2: Vec<libc::c_char> = ZeroInitialization::zero_init());
            temporary!(__tmp_1: Vec<libc::c_char> = ZeroInitialization::zero_init());
            {
                let mut __s = ({
                    let mut __v: Vec<libc::c_char> = ZeroInitialization::zero_init();
                    ({
                        temporary!(__tmp_0 = (*t).clone());
                        Handler_std_basic_string_char__::handle_virtual(
                            LvalueRef::bind(this),
                            &raw mut __v,
                            ParameterObject::bind(&mut __tmp_0),
                        )
                    });
                    __v
                });
                __s.append_chars(
                    (*temporary!(
                        __tmp_1,
                        ({
                            temporary!(__tmp_2 = (*t).clone());
                            Handler_std_basic_string_char__::handle_virtual(
                                LvalueRef::bind(this),
                                &raw mut __tmp_1,
                                ParameterObject::bind(&mut __tmp_2),
                            )
                        })
                    ))
                    .chars(),
                );
                __s
            }
        });
        return;
    }
    pub unsafe fn constructor_2(
        this: *mut Self,
        _a0: LvalueRef<Const<Handler_std_basic_string_char__>>,
    ) {
        let _a0 = (_a0.as_ptr() as *const Handler_std_basic_string_char__);
        (&raw mut (*this).__vptr).write(VPtr::new(&Handler_std_basic_string_char__::__VTABLE_0));
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).__vptr).write(VPtr::new(&Handler_std_basic_string_char__::__VTABLE_0));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
pub struct Dbl {
    pub __base: Handler_int_,
}
impl Dbl {
    const __VTABLE_0: Handler_int__VTable = Handler_int__VTable {
        __type: TypeInfo::of::<Dbl>(c"3Dbl"),
        __cast: |__this, __type| unsafe {
            let __p = (derived_ptr!(__this, Dbl, __base) as *mut Dbl);
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<Dbl>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<Handler_int_>() {
                return (base_ptr!(__p, __base) as *mut Handler_int_).cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = (derived_ptr!(__this, Dbl, __base) as *mut Dbl);
            ::std::mem::drop(Box::from_raw(__p));
        },
        handle: |__this, __a0| unsafe {
            Dbl::handle(
                LvalueRef::bind(
                    (derived_ptr!((__this.as_ptr() as *mut Handler_int_), Dbl, __base) as *mut Dbl),
                ),
                __a0,
            )
        },
    };
    pub unsafe fn handle_virtual(this: LvalueRef<Dbl>, __a0: i32) -> i32 {
        Handler_int_::handle_virtual(
            LvalueRef::bind((base_ptr!((this.as_ptr() as *mut Dbl), __base) as *mut Handler_int_)),
            __a0,
        )
    }
}
impl Upcast<Handler_int_> for Dbl {
    unsafe fn upcast(__p: *mut Dbl) -> *mut Handler_int_ {
        (base_ptr!(__p, __base) as *mut Handler_int_)
    }
}
impl Downcast<Dbl> for Handler_int_ {
    unsafe fn downcast(__p: *mut Handler_int_) -> *mut Dbl {
        (derived_ptr!(__p, Dbl, __base) as *mut Dbl)
    }
}
impl Polymorphic for Dbl {
    unsafe fn dynamic_cast<__D: 'static>(__p: *mut Dbl) -> *mut __D {
        if __p.is_null() {
            return ::std::ptr::null_mut();
        }
        let __p = (base_ptr!(__p, __base) as *mut Handler_int_);
        let __f = (*__p).__vptr.get().__cast;
        __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D
    }
}
impl Dbl {
    unsafe fn delete_virtual(__p: *mut Dbl) {
        let __p = (base_ptr!(__p, __base) as *mut Handler_int_);
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl Dbl {
    pub unsafe fn handle(this: LvalueRef<Self>, mut t: i32) -> i32 {
        let this = (this.as_ptr() as *mut Dbl);
        return ((2) * (t));
    }
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<Dbl>>) {
        let _a0 = (_a0.as_ptr() as *const Dbl);
        Handler_int_::constructor_2(&raw mut (*this).__base, LvalueRef::bind(&(*_a0).__base));
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&Dbl::__VTABLE_0));
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<Dbl>) {
        let _a0 = (_a0.as_ptr() as *mut Dbl);
        Handler_int_::constructor_2(&raw mut (*this).__base, LvalueRef::bind(&mut (*_a0).__base));
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&Dbl::__VTABLE_0));
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        Handler_int_::constructor_1(&raw mut (*this).__base);
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&Dbl::__VTABLE_0));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
pub struct Cat {
    pub __base: Handler_std_basic_string_char__,
}
impl Cat {
    const __VTABLE_0: Handler_std_basic_string_char___VTable =
        Handler_std_basic_string_char___VTable {
            __type: TypeInfo::of::<Cat>(c"3Cat"),
            __cast: |__this, __type| unsafe {
                let __p = (derived_ptr!(__this, Cat, __base) as *mut Cat);
                if __type == ::std::any::TypeId::of::<()>() {
                    return __p.cast();
                }
                if __type == ::std::any::TypeId::of::<Cat>() {
                    return __p.cast();
                }
                if __type == ::std::any::TypeId::of::<Handler_std_basic_string_char__>() {
                    return (base_ptr!(__p, __base) as *mut Handler_std_basic_string_char__).cast();
                }
                ::core::ptr::null_mut()
            },
            __delete: |__this| unsafe {
                let __p = (derived_ptr!(__this, Cat, __base) as *mut Cat);
                ::std::mem::drop(Box::from_raw(__p));
            },
            handle: |__this, __a0, __a1| unsafe {
                Cat::handle(
                    LvalueRef::bind(
                        (derived_ptr!(
                            (__this.as_ptr() as *mut Handler_std_basic_string_char__),
                            Cat,
                            __base
                        ) as *mut Cat),
                    ),
                    __a0,
                    __a1,
                )
            },
        };
    pub unsafe fn handle_virtual(
        this: LvalueRef<Cat>,
        __a0: *mut Vec<libc::c_char>,
        __a1: ParameterObject<Vec<libc::c_char>>,
    ) {
        Handler_std_basic_string_char__::handle_virtual(
            LvalueRef::bind(
                (base_ptr!((this.as_ptr() as *mut Cat), __base)
                    as *mut Handler_std_basic_string_char__),
            ),
            __a0,
            __a1,
        )
    }
}
impl Upcast<Handler_std_basic_string_char__> for Cat {
    unsafe fn upcast(__p: *mut Cat) -> *mut Handler_std_basic_string_char__ {
        (base_ptr!(__p, __base) as *mut Handler_std_basic_string_char__)
    }
}
impl Downcast<Cat> for Handler_std_basic_string_char__ {
    unsafe fn downcast(__p: *mut Handler_std_basic_string_char__) -> *mut Cat {
        (derived_ptr!(__p, Cat, __base) as *mut Cat)
    }
}
impl Polymorphic for Cat {
    unsafe fn dynamic_cast<__D: 'static>(__p: *mut Cat) -> *mut __D {
        if __p.is_null() {
            return ::std::ptr::null_mut();
        }
        let __p = (base_ptr!(__p, __base) as *mut Handler_std_basic_string_char__);
        let __f = (*__p).__vptr.get().__cast;
        __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D
    }
}
impl Cat {
    unsafe fn delete_virtual(__p: *mut Cat) {
        let __p = (base_ptr!(__p, __base) as *mut Handler_std_basic_string_char__);
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl Cat {
    pub unsafe fn handle(
        this: LvalueRef<Self>,
        __return: *mut Vec<libc::c_char>,
        t: ParameterObject<Vec<libc::c_char>>,
    ) {
        let t = (t.as_ptr() as *mut Vec<libc::c_char>);
        let this = (this.as_ptr() as *mut Cat);
        __return.write({
            let mut __tmp2 = ((*t).clone());
            __tmp2.pop();
            __tmp2.extend_from_slice(::std::slice::from_raw_parts(
                (c"!".as_ptr()),
                (0..).position(|i| *(c"!".as_ptr()).add(i) == 0).unwrap(),
            ));
            __tmp2.push(0);
            __tmp2
        });
        return;
    }
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<Cat>>) {
        let _a0 = (_a0.as_ptr() as *const Cat);
        Handler_std_basic_string_char__::constructor_2(
            &raw mut (*this).__base,
            LvalueRef::bind(&(*_a0).__base),
        );
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&Cat::__VTABLE_0));
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<Cat>) {
        let _a0 = (_a0.as_ptr() as *mut Cat);
        Handler_std_basic_string_char__::constructor_2(
            &raw mut (*this).__base,
            LvalueRef::bind(&mut (*_a0).__base),
        );
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&Cat::__VTABLE_0));
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        Handler_std_basic_string_char__::constructor_1(&raw mut (*this).__base);
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&Cat::__VTABLE_0));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct Cmp {
    pub __vptr: VPtr<Cmp_VTable>,
}
pub struct Cmp_VTable {
    pub __type: TypeInfo,
    pub __cast: unsafe fn(*mut Cmp, ::std::any::TypeId) -> *mut (),
    pub __delete: unsafe fn(*mut Cmp),
    pub operator_call: unsafe fn(LvalueRef<Const<Cmp>>, i32, i32) -> bool,
}
impl Cmp {
    const __VTABLE_0: Cmp_VTable = Cmp_VTable {
        __type: TypeInfo::of::<Cmp>(c"3Cmp"),
        __cast: |__this, __type| unsafe {
            let __p = __this;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<Cmp>() {
                return __p.cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = __this;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        operator_call: |__this, __a0, __a1| unsafe {
            Cmp::operator_call(LvalueRef::bind((__this.as_ptr() as *const Cmp)), __a0, __a1)
        },
    };
    pub unsafe fn operator_call_virtual(this: LvalueRef<Const<Cmp>>, __a0: i32, __a1: i32) -> bool {
        let __f = (*(this.as_ptr() as *const Cmp)).__vptr.get().operator_call;
        __f(this, __a0, __a1)
    }
}
impl Polymorphic for Cmp {
    unsafe fn dynamic_cast<__D: 'static>(__p: *mut Cmp) -> *mut __D {
        if __p.is_null() {
            return ::std::ptr::null_mut();
        }
        let __p = (__p as *mut Cmp);
        let __f = (*__p).__vptr.get().__cast;
        __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D
    }
}
impl Cmp {
    unsafe fn delete_virtual(__p: *mut Cmp) {
        let __p = (__p as *mut Cmp);
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl Cmp {
    pub unsafe fn operator_call(this: LvalueRef<Const<Self>>, mut a: i32, mut b: i32) -> bool {
        let this = (this.as_ptr() as *const Cmp);
        return ((a) < (b));
    }
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<Cmp>>) {
        let _a0 = (_a0.as_ptr() as *const Cmp);
        (&raw mut (*this).__vptr).write(VPtr::new(&Cmp::__VTABLE_0));
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).__vptr).write(VPtr::new(&Cmp::__VTABLE_0));
    }
}
impl Destructible for Cmp {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut Cmp);
        (&raw mut (*this).__vptr).write(VPtr::new(&Cmp::__VTABLE_0));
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
pub struct Rev {
    pub __base: Cmp,
}
impl Rev {
    const __VTABLE_0: Cmp_VTable = Cmp_VTable {
        __type: TypeInfo::of::<Rev>(c"3Rev"),
        __cast: |__this, __type| unsafe {
            let __p = (derived_ptr!(__this, Rev, __base) as *mut Rev);
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<Rev>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<Cmp>() {
                return (base_ptr!(__p, __base) as *mut Cmp).cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = (derived_ptr!(__this, Rev, __base) as *mut Rev);
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        operator_call: |__this, __a0, __a1| unsafe {
            Rev::operator_call(
                LvalueRef::bind(
                    (derived_ptr!((__this.as_ptr() as *const Cmp), Rev, __base) as *const Rev),
                ),
                __a0,
                __a1,
            )
        },
    };
    pub unsafe fn operator_call_virtual(this: LvalueRef<Const<Rev>>, __a0: i32, __a1: i32) -> bool {
        Cmp::operator_call_virtual(
            LvalueRef::bind((base_ptr!((this.as_ptr() as *const Rev), __base) as *const Cmp)),
            __a0,
            __a1,
        )
    }
}
impl Upcast<Cmp> for Rev {
    unsafe fn upcast(__p: *mut Rev) -> *mut Cmp {
        (base_ptr!(__p, __base) as *mut Cmp)
    }
}
impl Downcast<Rev> for Cmp {
    unsafe fn downcast(__p: *mut Cmp) -> *mut Rev {
        (derived_ptr!(__p, Rev, __base) as *mut Rev)
    }
}
impl Polymorphic for Rev {
    unsafe fn dynamic_cast<__D: 'static>(__p: *mut Rev) -> *mut __D {
        if __p.is_null() {
            return ::std::ptr::null_mut();
        }
        let __p = (base_ptr!(__p, __base) as *mut Cmp);
        let __f = (*__p).__vptr.get().__cast;
        __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D
    }
}
impl Rev {
    unsafe fn delete_virtual(__p: *mut Rev) {
        let __p = (base_ptr!(__p, __base) as *mut Cmp);
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl Rev {
    pub unsafe fn operator_call(this: LvalueRef<Const<Self>>, mut a: i32, mut b: i32) -> bool {
        let this = (this.as_ptr() as *const Rev);
        return ((a) > (b));
    }
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<Rev>>) {
        let _a0 = (_a0.as_ptr() as *const Rev);
        Cmp::constructor_2(&raw mut (*this).__base, LvalueRef::bind(&(*_a0).__base));
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&Rev::__VTABLE_0));
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<Rev>) {
        let _a0 = (_a0.as_ptr() as *mut Rev);
        Cmp::constructor_2(&raw mut (*this).__base, LvalueRef::bind(&mut (*_a0).__base));
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&Rev::__VTABLE_0));
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        Cmp::constructor_1(&raw mut (*this).__base);
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&Rev::__VTABLE_0));
    }
}
pub unsafe fn ask_1(c: LvalueRef<Const<Cmp>>, mut a: i32, mut b: i32) -> bool {
    let c = (c.as_ptr() as *const Cmp);
    return Cmp::operator_call_virtual(LvalueRef::bind(&raw const (*c)), a, b);
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct Acc {
    pub __vptr: VPtr<Acc_VTable>,
    bal: i32,
}
pub struct Acc_VTable {
    pub __type: TypeInfo,
    pub __cast: unsafe fn(*mut Acc, ::std::any::TypeId) -> *mut (),
    pub __delete: unsafe fn(*mut Acc),
    pub fee: unsafe fn(LvalueRef<Const<Acc>>) -> i32,
    pub wd_3: unsafe fn(LvalueRef<Acc>, i32),
}
impl Acc {
    const __VTABLE_0: Acc_VTable = Acc_VTable {
        __type: TypeInfo::of::<Acc>(c"3Acc"),
        __cast: |__this, __type| unsafe {
            let __p = __this;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<Acc>() {
                return __p.cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = __this;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        fee: |__this| unsafe { Acc::fee(LvalueRef::bind((__this.as_ptr() as *const Acc))) },
        wd_3: |__this, __a0| unsafe {
            Acc::wd_3(LvalueRef::bind((__this.as_ptr() as *mut Acc)), __a0)
        },
    };
    pub unsafe fn fee_virtual(this: LvalueRef<Const<Acc>>) -> i32 {
        let __f = (*(this.as_ptr() as *const Acc)).__vptr.get().fee;
        __f(this)
    }
    pub unsafe fn wd_3_virtual(this: LvalueRef<Acc>, __a0: i32) {
        let __f = (*(this.as_ptr() as *mut Acc)).__vptr.get().wd_3;
        __f(this, __a0)
    }
}
impl Polymorphic for Acc {
    unsafe fn dynamic_cast<__D: 'static>(__p: *mut Acc) -> *mut __D {
        if __p.is_null() {
            return ::std::ptr::null_mut();
        }
        let __p = (__p as *mut Acc);
        let __f = (*__p).__vptr.get().__cast;
        __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D
    }
}
impl Acc {
    unsafe fn delete_virtual(__p: *mut Acc) {
        let __p = (__p as *mut Acc);
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl Acc {
    unsafe fn fee(this: LvalueRef<Const<Self>>) -> i32 {
        let this = (this.as_ptr() as *const Acc);
        return 1;
    }
    pub unsafe fn constructor_1(this: *mut Self, mut b: i32) {
        (&raw mut (*this).__vptr).write(VPtr::new(&Acc::__VTABLE_0));
        (&raw mut (*this).bal).write(b);
    }
    pub unsafe fn wd_3(this: LvalueRef<Self>, mut x: i32) {
        let this = (this.as_ptr() as *mut Acc);
        (*this).bal -= ((x) + (Acc::fee_virtual(LvalueRef::bind((this).cast_const()))));
    }
    pub unsafe fn get(this: LvalueRef<Const<Self>>) -> i32 {
        let this = (this.as_ptr() as *const Acc);
        return (*this).bal;
    }
    pub unsafe fn wd_5(this: LvalueRef<Self>, mut d: f64) {
        let this = (this.as_ptr() as *mut Acc);
        (*this).bal -= (d as i32);
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: LvalueRef<Const<Acc>>) {
        let _a0 = (_a0.as_ptr() as *const Acc);
        (&raw mut (*this).__vptr).write(VPtr::new(&Acc::__VTABLE_0));
        (&raw mut (*this).bal).write((*_a0).bal);
    }
}
impl Destructible for Acc {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut Acc);
        (&raw mut (*this).__vptr).write(VPtr::new(&Acc::__VTABLE_0));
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
pub struct Sav {
    pub __base: Acc,
}
impl Sav {
    const __VTABLE_0: Acc_VTable = Acc_VTable {
        __type: TypeInfo::of::<Sav>(c"3Sav"),
        __cast: |__this, __type| unsafe {
            let __p = (derived_ptr!(__this, Sav, __base) as *mut Sav);
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<Sav>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<Acc>() {
                return (base_ptr!(__p, __base) as *mut Acc).cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = (derived_ptr!(__this, Sav, __base) as *mut Sav);
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        fee: |__this| unsafe {
            Sav::fee(LvalueRef::bind(
                (derived_ptr!((__this.as_ptr() as *const Acc), Sav, __base) as *const Sav),
            ))
        },
        wd_3: |__this, __a0| unsafe {
            Sav::wd(
                LvalueRef::bind(
                    (derived_ptr!((__this.as_ptr() as *mut Acc), Sav, __base) as *mut Sav),
                ),
                __a0,
            )
        },
    };
    pub unsafe fn fee_virtual(this: LvalueRef<Const<Sav>>) -> i32 {
        Acc::fee_virtual(LvalueRef::bind(
            (base_ptr!((this.as_ptr() as *const Sav), __base) as *const Acc),
        ))
    }
    pub unsafe fn wd_virtual(this: LvalueRef<Sav>, __a0: i32) {
        Acc::wd_3_virtual(
            LvalueRef::bind((base_ptr!((this.as_ptr() as *mut Sav), __base) as *mut Acc)),
            __a0,
        )
    }
}
impl Upcast<Acc> for Sav {
    unsafe fn upcast(__p: *mut Sav) -> *mut Acc {
        (base_ptr!(__p, __base) as *mut Acc)
    }
}
impl Downcast<Sav> for Acc {
    unsafe fn downcast(__p: *mut Acc) -> *mut Sav {
        (derived_ptr!(__p, Sav, __base) as *mut Sav)
    }
}
impl Polymorphic for Sav {
    unsafe fn dynamic_cast<__D: 'static>(__p: *mut Sav) -> *mut __D {
        if __p.is_null() {
            return ::std::ptr::null_mut();
        }
        let __p = (base_ptr!(__p, __base) as *mut Acc);
        let __f = (*__p).__vptr.get().__cast;
        __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D
    }
}
impl Sav {
    unsafe fn delete_virtual(__p: *mut Sav) {
        let __p = (base_ptr!(__p, __base) as *mut Acc);
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl Sav {
    unsafe fn fee(this: LvalueRef<Const<Self>>) -> i32 {
        let this = (this.as_ptr() as *const Sav);
        return 5;
    }
    pub unsafe fn wd(this: LvalueRef<Self>, mut x: i32) {
        let this = (this.as_ptr() as *mut Sav);
        if ((x) > (10)) {
            Acc::wd_3(LvalueRef::bind(&raw mut (*this).__base), x);
        } else {
            (*this).__base.bal -= 1;
        }
    }
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<Sav>>) {
        let _a0 = (_a0.as_ptr() as *const Sav);
        Acc::constructor_3(&raw mut (*this).__base, LvalueRef::bind(&(*_a0).__base));
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&Sav::__VTABLE_0));
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<Sav>) {
        let _a0 = (_a0.as_ptr() as *mut Sav);
        Acc::constructor_3(&raw mut (*this).__base, LvalueRef::bind(&mut (*_a0).__base));
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&Sav::__VTABLE_0));
    }
    pub unsafe fn constructor_4(this: *mut Self, mut __a0: i32) {
        Acc::constructor_1(&raw mut (*this).__base, __a0);
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&Sav::__VTABLE_0));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct Log {
    pub __vptr: VPtr<Log_VTable>,
}
pub struct Log_VTable {
    pub __type: TypeInfo,
    pub __cast: unsafe fn(*mut Log, ::std::any::TypeId) -> *mut (),
    pub __delete: unsafe fn(*mut Log),
    pub id: unsafe fn(LvalueRef<Log>) -> i32,
}
impl Log {
    const __VTABLE_0: Log_VTable = Log_VTable {
        __type: TypeInfo::of::<Log>(c"3Log"),
        __cast: |__this, __type| unsafe {
            let __p = __this;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<Log>() {
                return __p.cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = __this;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        id: |__this| unsafe { Log::id(LvalueRef::bind((__this.as_ptr() as *mut Log))) },
    };
    pub unsafe fn id_virtual(this: LvalueRef<Log>) -> i32 {
        let __f = (*(this.as_ptr() as *mut Log)).__vptr.get().id;
        __f(this)
    }
}
impl Polymorphic for Log {
    unsafe fn dynamic_cast<__D: 'static>(__p: *mut Log) -> *mut __D {
        if __p.is_null() {
            return ::std::ptr::null_mut();
        }
        let __p = (__p as *mut Log);
        let __f = (*__p).__vptr.get().__cast;
        __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D
    }
}
impl Log {
    unsafe fn delete_virtual(__p: *mut Log) {
        let __p = (__p as *mut Log);
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl Log {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).__vptr).write(VPtr::new(&Log::__VTABLE_0));
        (*std::cell::LazyCell::force_mut(&mut *&raw mut cnt_2)).postfix_inc();
    }
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<Log>>) {
        let _a0 = (_a0.as_ptr() as *const Log);
        (&raw mut (*this).__vptr).write(VPtr::new(&Log::__VTABLE_0));
        (*std::cell::LazyCell::force_mut(&mut *&raw mut cnt_2)).postfix_inc();
    }
    pub unsafe fn id(this: LvalueRef<Self>) -> i32 {
        let this = (this.as_ptr() as *mut Log);
        return 1;
    }
}
impl Destructible for Log {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut Log);
        (&raw mut (*this).__vptr).write(VPtr::new(&Log::__VTABLE_0));
        (*std::cell::LazyCell::force_mut(&mut *&raw mut cnt_2)).postfix_dec();
    }
    unsafe fn delete_object(this: *mut Self) {
        Self::delete_virtual(this)
    }
}
pub static mut cnt_2: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
pub struct Log2 {
    pub __base: Log,
}
impl Log2 {
    const __VTABLE_0: Log_VTable = Log_VTable {
        __type: TypeInfo::of::<Log2>(c"4Log2"),
        __cast: |__this, __type| unsafe {
            let __p = (derived_ptr!(__this, Log2, __base) as *mut Log2);
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<Log2>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<Log>() {
                return (base_ptr!(__p, __base) as *mut Log).cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = (derived_ptr!(__this, Log2, __base) as *mut Log2);
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        id: |__this| unsafe {
            Log2::id(LvalueRef::bind(
                (derived_ptr!((__this.as_ptr() as *mut Log), Log2, __base) as *mut Log2),
            ))
        },
    };
    pub unsafe fn id_virtual(this: LvalueRef<Log2>) -> i32 {
        Log::id_virtual(LvalueRef::bind(
            (base_ptr!((this.as_ptr() as *mut Log2), __base) as *mut Log),
        ))
    }
}
impl Upcast<Log> for Log2 {
    unsafe fn upcast(__p: *mut Log2) -> *mut Log {
        (base_ptr!(__p, __base) as *mut Log)
    }
}
impl Downcast<Log2> for Log {
    unsafe fn downcast(__p: *mut Log) -> *mut Log2 {
        (derived_ptr!(__p, Log2, __base) as *mut Log2)
    }
}
impl Polymorphic for Log2 {
    unsafe fn dynamic_cast<__D: 'static>(__p: *mut Log2) -> *mut __D {
        if __p.is_null() {
            return ::std::ptr::null_mut();
        }
        let __p = (base_ptr!(__p, __base) as *mut Log);
        let __f = (*__p).__vptr.get().__cast;
        __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D
    }
}
impl Log2 {
    unsafe fn delete_virtual(__p: *mut Log2) {
        let __p = (base_ptr!(__p, __base) as *mut Log);
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl Log2 {
    pub unsafe fn id(this: LvalueRef<Self>) -> i32 {
        let this = (this.as_ptr() as *mut Log2);
        return 2;
    }
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<Log2>>) {
        let _a0 = (_a0.as_ptr() as *const Log2);
        Log::constructor_2(&raw mut (*this).__base, LvalueRef::bind(&(*_a0).__base));
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&Log2::__VTABLE_0));
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<Log2>) {
        let _a0 = (_a0.as_ptr() as *mut Log2);
        Log::constructor_2(&raw mut (*this).__base, LvalueRef::bind(&mut (*_a0).__base));
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&Log2::__VTABLE_0));
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        Log::constructor_1(&raw mut (*this).__base);
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&Log2::__VTABLE_0));
    }
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut n: *mut Node = (base_ptr!(
        {
            let __p: *mut Bin = Box::leak(Box::new(<Bin>::zero_init()));
            Bin::constructor_1(
                __p,
                ('+' as libc::c_char),
                (base_ptr!(
                    {
                        let __p: *mut Num = Box::leak(Box::new(<Num>::zero_init()));
                        Num::constructor_1(__p, 3);
                        __p
                    },
                    __base
                ) as *mut Node),
                (base_ptr!(
                    {
                        let __p: *mut Bin = Box::leak(Box::new(<Bin>::zero_init()));
                        Bin::constructor_1(
                            __p,
                            ('*' as libc::c_char),
                            (base_ptr!(
                                {
                                    let __p: *mut Num = Box::leak(Box::new(<Num>::zero_init()));
                                    Num::constructor_1(__p, 4);
                                    __p
                                },
                                __base
                            ) as *mut Node),
                            (base_ptr!(
                                {
                                    let __p: *mut Num = Box::leak(Box::new(<Num>::zero_init()));
                                    Num::constructor_1(__p, 5);
                                    __p
                                },
                                __base
                            ) as *mut Node),
                        );
                        __p
                    },
                    __base
                ) as *mut Node),
            );
            __p
        },
        __base
    ) as *mut Node);
    let mut c: *mut Node = Node::clone_virtual(LvalueRef::bind(&raw const (*(n).cast_const())));
    libc::printf(
        c"%d ".as_ptr() as *const libc::c_char,
        (Node::eval_virtual(LvalueRef::bind(&raw const (*(n).cast_const())))),
    );
    {
        let __p = n;
        if !__p.is_null() {
            let __p = (__p as *mut Node);
            let __f = (*__p).__vptr.get().__delete;
            __f(__p);
        }
    };
    libc::printf(
        c"%d %s\n".as_ptr() as *const libc::c_char,
        (Node::eval_virtual(LvalueRef::bind(&raw const (*(c).cast_const())))),
        ((*((Node::label_virtual(LvalueRef::bind(&raw const (*(c).cast_const())))).as_ptr()
            as *const Vec<libc::c_char>))
            .as_ptr()),
    );
    let mut b: *mut Bin = (derived_ptr!(c, Bin, __base) as *mut Bin);
    let mut b2: *mut Bin = Bin::clone_virtual(LvalueRef::bind(&raw const (*(b).cast_const())));
    libc::printf(
        c"%c %d %s\n".as_ptr() as *const libc::c_char,
        ((*b2).op as i32),
        (Node::eval_virtual(LvalueRef::bind(&raw const (*((*b2).l).cast_const())))),
        ((*((Node::label_virtual(LvalueRef::bind(&raw const (*((*b2).l).cast_const())))).as_ptr()
            as *const Vec<libc::c_char>))
            .as_ptr()),
    );
    {
        let __p = b2;
        if !__p.is_null() {
            let __p = (base_ptr!(__p, __base) as *mut Node);
            let __f = (*__p).__vptr.get().__delete;
            __f(__p);
        }
    };
    {
        let __p = c;
        if !__p.is_null() {
            let __p = (__p as *mut Node);
            let __f = (*__p).__vptr.get().__delete;
            __f(__p);
        }
    };
    let mut i: I1 = <I1>::default();
    libc::printf(
        c"%d\n".as_ptr() as *const libc::c_char,
        (CRTP_I1_::call(LvalueRef::bind(&raw mut i.__base))),
    );
    object!(d, Dbl::constructor_1());
    object!(k, Cat::constructor_1());
    {
        temporary!(__tmp_4: Vec<libc::c_char> = ZeroInitialization::zero_init());
        temporary!(__tmp_3: Vec<libc::c_char> = ZeroInitialization::zero_init());
        libc::printf(
            c"%d %s\n".as_ptr() as *const libc::c_char,
            (Handler_int_::run(LvalueRef::bind(&raw mut d.__base), 3)),
            ((*temporary!(
                __tmp_3,
                ({
                    temporary!(
                        __tmp_4 = std::slice::from_raw_parts(
                            (c"a".as_ptr()),
                            (0..).take_while(|&i| *(c"a".as_ptr()).add(i) != 0).count() + 1
                        )
                        .to_vec()
                    );
                    Handler_std_basic_string_char__::run(
                        LvalueRef::bind(&raw mut k.__base),
                        &raw mut __tmp_3,
                        ParameterObject::bind(&mut __tmp_4),
                    )
                })
            ))
            .as_ptr()),
        )
    };
    let h: *mut Handler_int_ = &mut d.__base;
    libc::printf(
        c"%d\n".as_ptr() as *const libc::c_char,
        (Handler_int_::handle_virtual(LvalueRef::bind(&raw mut (*h)), 5)),
    );
    object!(r, Rev::constructor_1());
    object!(q, Cmp::constructor_1());
    libc::printf(
        c"%d %d\n".as_ptr() as *const libc::c_char,
        (ask_1(LvalueRef::bind(&r.__base), 1, 2) as i32),
        (ask_1(LvalueRef::bind(&q), 1, 2) as i32),
    );
    object!(s, Sav::constructor_4(100));
    let mut a: *mut Acc = (&mut s.__base as *mut Acc);
    Acc::wd_3_virtual(LvalueRef::bind(&raw mut (*a)), 20);
    Acc::wd_3_virtual(LvalueRef::bind(&raw mut (*a)), 5);
    Acc::wd_5(LvalueRef::bind(&raw mut (*a)), 2.5_f64);
    libc::printf(
        c"%d\n".as_ptr() as *const libc::c_char,
        (Acc::get(LvalueRef::bind(&raw const (*(a).cast_const())))),
    );
    {
        object!(l, Log2::constructor_1());
        object!(m, Log::constructor_2(LvalueRef::bind(&l.__base)));
        let mut p: *mut Log = (&mut l.__base as *mut Log);
        libc::printf(
            c"%d %d %d\n".as_ptr() as *const libc::c_char,
            (*std::cell::LazyCell::force_mut(&mut *&raw mut cnt_2)),
            (Log::id_virtual(LvalueRef::bind(&raw mut (*p)))),
            (Log::id(LvalueRef::bind(&raw mut m))),
        );
        let mut arr: [Log2; 3] = ZeroInitialization::zero_init();
        for __tmp_5 in 0..3 {
            Log2::constructor_1(&raw mut (*&raw mut arr)[__tmp_5]);
        }
        let _dtor_arr = DestroyGuard::new(&raw mut arr);
        let z: *mut Log = &mut arr[(1) as usize].__base;
        libc::printf(
            c"%d %d\n".as_ptr() as *const libc::c_char,
            (*std::cell::LazyCell::force_mut(&mut *&raw mut cnt_2)),
            (Log::id_virtual(LvalueRef::bind(&raw mut (*z)))),
        );
    }
    libc::printf(
        c"%d\n".as_ptr() as *const libc::c_char,
        (*std::cell::LazyCell::force_mut(&mut *&raw mut cnt_2)),
    );
    let mut mm: Map<i32, (i32, *mut Node)> = Map::new();
    let _dtor_mm = DestroyGuard::new(&raw mut mm);
    (*(mm).subscript_move((&mut (1)), || std::ptr::null_mut())) = (base_ptr!(
        {
            let __p: *mut Num = Box::leak(Box::new(<Num>::zero_init()));
            Num::constructor_1(__p, 9);
            __p
        },
        __base
    ) as *mut Node);
    libc::printf(
        c"%d\n".as_ptr() as *const libc::c_char,
        (Node::eval_virtual(LvalueRef::bind(
            &raw const (*(*(mm).subscript_move((&mut (1)), || std::ptr::null_mut())).cast_const()),
        ))),
    );
    {
        let __p = (*(mm).subscript_move((&mut (1)), || std::ptr::null_mut()));
        if !__p.is_null() {
            let __p = (__p as *mut Node);
            let __f = (*__p).__vptr.get().__delete;
            __f(__p);
        }
    };
    0
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const cnt_2);
}
