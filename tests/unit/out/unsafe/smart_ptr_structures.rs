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
#[derive(TypeTraits, CppRecord)]
pub struct W {
    p: UniquePtr<W_I>,
}
impl W {
    pub unsafe fn constructor_1(this: *mut Self, mut v: i32) {
        (&raw mut (*this).p).write(UniquePtr::new(
            (Box::leak(Box::new(W_I { v: v })) as *mut W_I),
        ));
    }
    pub unsafe fn constructor_2(this: *mut Self, _a0: RvalueRef<W>) {
        let _a0 = (_a0.as_ptr() as *mut W);
        (&raw mut (*this).p).write(((*_a0).p).take());
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, TriviallyDefaultConstructible, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
struct W_I {
    pub v: i32,
}
impl Destructible for W_I {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut W_I);
        libc::printf(c"~I%d ".as_ptr() as *const libc::c_char, ((*this).v));
    }
}
impl W {}
impl Destructible for W {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut W);
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).p));
    }
}
impl W {}
impl W {
    pub unsafe fn get(this: LvalueRef<Const<Self>>) -> i32 {
        let this = (this.as_ptr() as *const W);
        return if !((*this).p).is_null() {
            (*((*this).p).get()).v
        } else {
            -1_i32
        };
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
pub struct T {
    pub k: i32,
    pub l: UniquePtr<T>,
    pub r: UniquePtr<T>,
}
impl T {
    pub unsafe fn constructor_1(this: *mut Self, mut k: i32) {
        (&raw mut (*this).k).write(k);
        (&raw mut (*this).l).write(UniquePtr::default());
        (&raw mut (*this).r).write(UniquePtr::default());
    }
    pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<T>) {
        let _a0 = (_a0.as_ptr() as *mut T);
        (&raw mut (*this).k).write((*_a0).k);
        (&raw mut (*this).l).write(((*_a0).l).take());
        (&raw mut (*this).r).write(((*_a0).r).take());
    }
}
pub unsafe fn ins_0(t: LvalueRef<UniquePtr<T>>, mut k: i32) {
    let t = (t.as_ptr() as *mut UniquePtr<T>);
    if !(!(*t).is_null()) {
        {
            temporary!(__tmp_0: UniquePtr<T> = ZeroInitialization::zero_init());
            {
                let __p = (*(temporary!(
                    __tmp_0 = UniquePtr::<T>::make((<LvalueRef<i32>>::bind(&mut k),))
                )))
                .release();
                UniquePtr::reset((t).bind_lvalue(), __p);
            }
        };
    } else if ((k) < ((*(*t).get()).k)) {
        ins_0(LvalueRef::bind(&mut (*(*t).get()).l), k);
    } else {
        ins_0(LvalueRef::bind(&mut (*(*t).get()).r), k);
    }
}
pub unsafe fn sum_1(mut t: *const T) -> i32 {
    return if !(t).is_null() {
        ((((*t).k) + (sum_1((((*t).l).get()).cast_const())))
            + (sum_1((((*t).r).get()).cast_const())))
    } else {
        0
    };
}
pub unsafe fn walk_2(t: LvalueRef<Const<UniquePtr<T>>>) {
    let t = (t.as_ptr() as *const UniquePtr<T>);
    if !(*t).is_null() {
        walk_2(LvalueRef::bind(&(*(*t).get()).l));
        libc::printf(c"%d ".as_ptr() as *const libc::c_char, ((*(*t).get()).k));
        walk_2(LvalueRef::bind(&(*(*t).get()).r));
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct Obs {
    pub __vptr: VPtr<Obs_VTable>,
}
pub struct Obs_VTable {
    pub __type: TypeInfo,
    pub __cast: unsafe fn(*mut Obs, ::std::any::TypeId) -> *mut (),
    pub __delete: unsafe fn(*mut Obs),
    pub on: unsafe fn(LvalueRef<Obs>, i32),
}
impl Obs {
    const __VTABLE_0: Obs_VTable = Obs_VTable {
        __type: TypeInfo::of::<Obs>(c"3Obs"),
        __cast: |__this, __type| unsafe {
            let __p = __this;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<Obs>() {
                return __p.cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |_| pure_virtual_call(),
        on: |__this, __a0| pure_virtual_call(),
    };
    pub unsafe fn on_virtual(this: LvalueRef<Obs>, __a0: i32) {
        let __f = (*(this.as_ptr() as *mut Obs)).__vptr.get().on;
        __f(this, __a0)
    }
}
impl Polymorphic for Obs {
    unsafe fn dynamic_cast<__D: 'static>(__p: *mut Obs) -> *mut __D {
        if __p.is_null() {
            return ::std::ptr::null_mut();
        }
        let __p = (__p as *mut Obs);
        let __f = (*__p).__vptr.get().__cast;
        __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D
    }
}
impl Obs {
    unsafe fn delete_virtual(__p: *mut Obs) {
        let __p = (__p as *mut Obs);
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl Obs {
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<Obs>>) {
        let _a0 = (_a0.as_ptr() as *const Obs);
        (&raw mut (*this).__vptr).write(VPtr::new(&Obs::__VTABLE_0));
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).__vptr).write(VPtr::new(&Obs::__VTABLE_0));
    }
}
impl Destructible for Obs {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut Obs);
        (&raw mut (*this).__vptr).write(VPtr::new(&Obs::__VTABLE_0));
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
#[memberwise(copy_assign, move_assign)]
pub struct Sub {
    pub o: CxxVector<WeakPtr<Obs>>,
}
impl Sub {
    pub unsafe fn fire(this: LvalueRef<Self>, mut x: i32) {
        let this = (this.as_ptr() as *mut Sub);
        {
            let mut __begin1: RandomAccessIterator<WeakPtr<Obs>> = ((*this).o).begin();
            let mut __end1: RandomAccessIterator<WeakPtr<Obs>> = ((*this).o).end();
            'loop_: for _ in Iterator::new(
                (&mut __begin1).bind_lvalue(),
                (&mut __end1).bind_lvalue_const(),
            ) {
                let w: *mut WeakPtr<Obs> = &mut (*((Indirection::indirection(
                    (&mut __begin1).bind_lvalue_const(),
                ))
                .as_ptr() as *mut WeakPtr<Obs>));
                {
                    let mut s: SharedPtr<Obs> = (*w).lock();
                    let _dtor_s = DestroyGuard::new(&raw mut s);
                    if !(s).is_null() {
                        Obs::on_virtual(LvalueRef::bind(&raw mut (*(s).get())), x);
                    } else {
                        libc::printf(c"gone ".as_ptr() as *const libc::c_char);
                    }
                }
            }
        }
    }
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<Sub>>) {
        let _a0 = (_a0.as_ptr() as *const Sub);
        Constructor::construct((&raw mut (*this).o), ((&(*_a0).o).bind_lvalue_const(),));
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<Sub>) {
        let _a0 = (_a0.as_ptr() as *mut Sub);
        Constructor::construct((&raw mut (*this).o), ((&mut (*_a0).o).bind_rvalue(),));
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        Constructor::construct((&raw mut (*this).o), ());
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct P {
    pub __base: Obs,
    pub n: Vec<libc::c_char>,
    pub t: i32,
}
impl P {
    const __VTABLE_0: Obs_VTable = Obs_VTable {
        __type: TypeInfo::of::<P>(c"1P"),
        __cast: |__this, __type| unsafe {
            let __p = (derived_ptr!(__this, P, __base) as *mut P);
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<P>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<Obs>() {
                return (base_ptr!(__p, __base) as *mut Obs).cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = (derived_ptr!(__this, P, __base) as *mut P);
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        on: |__this, __a0| unsafe {
            P::on(
                LvalueRef::bind((derived_ptr!((__this.as_ptr() as *mut Obs), P, __base) as *mut P)),
                __a0,
            )
        },
    };
    pub unsafe fn on_virtual(this: LvalueRef<P>, __a0: i32) {
        Obs::on_virtual(
            LvalueRef::bind((base_ptr!((this.as_ptr() as *mut P), __base) as *mut Obs)),
            __a0,
        )
    }
}
impl Upcast<Obs> for P {
    unsafe fn upcast(__p: *mut P) -> *mut Obs {
        (base_ptr!(__p, __base) as *mut Obs)
    }
}
impl Downcast<P> for Obs {
    unsafe fn downcast(__p: *mut Obs) -> *mut P {
        (derived_ptr!(__p, P, __base) as *mut P)
    }
}
impl Polymorphic for P {
    unsafe fn dynamic_cast<__D: 'static>(__p: *mut P) -> *mut __D {
        if __p.is_null() {
            return ::std::ptr::null_mut();
        }
        let __p = (base_ptr!(__p, __base) as *mut Obs);
        let __f = (*__p).__vptr.get().__cast;
        __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D
    }
}
impl P {
    unsafe fn delete_virtual(__p: *mut P) {
        let __p = (base_ptr!(__p, __base) as *mut Obs);
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl P {
    pub unsafe fn constructor_1(this: *mut Self, n: ParameterObject<Vec<libc::c_char>>) {
        let n = (n.as_ptr() as *mut Vec<libc::c_char>);
        Obs::constructor_1(&raw mut (*this).__base);
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&P::__VTABLE_0));
        (&raw mut (*this).n).write((*n).clone());
        (&raw mut (*this).t).write(0);
    }
    pub unsafe fn on(this: LvalueRef<Self>, mut x: i32) {
        let this = (this.as_ptr() as *mut P);
        (*this).t += x;
        libc::printf(
            c"%s%d ".as_ptr() as *const libc::c_char,
            (((*this).n).as_ptr()),
            ((*this).t),
        );
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: LvalueRef<Const<P>>) {
        let _a0 = (_a0.as_ptr() as *const P);
        Obs::constructor_2(&raw mut (*this).__base, LvalueRef::bind(&(*_a0).__base));
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&P::__VTABLE_0));
        (&raw mut (*this).n).write(((*_a0).n).clone());
        (&raw mut (*this).t).write((*_a0).t);
    }
}
impl Destructible for P {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut P);
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&P::__VTABLE_0));
        libc::printf(
            c"~P%s ".as_ptr() as *const libc::c_char,
            (((*this).n).as_ptr()),
        );
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).n));
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
    }
    unsafe fn delete_object(this: *mut Self) {
        Self::delete_virtual(this)
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
pub struct L {
    pub v: i32,
    pub next: UniquePtr<L>,
}
impl L {
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<L>) {
        let _a0 = (_a0.as_ptr() as *mut L);
        (&raw mut (*this).v).write((*_a0).v);
        (&raw mut (*this).next).write(((*_a0).next).take());
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).v).write(0_i32);
        (&raw mut (*this).next).write(UniquePtr::default());
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct S {
    pub s: SharedPtr<Vec<libc::c_char>>,
    pub n: i32,
}
impl S {
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<S>) {
        let _a0 = (_a0.as_ptr() as *mut S);
        (&raw mut (*this).s).write(std::mem::take((&mut (*_a0).s)));
        (&raw mut (*this).n).write((*_a0).n);
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).s).write(SharedPtr::default());
        (&raw mut (*this).n).write(0_i32);
    }
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    {
        object!(a, W::constructor_1(3));
        object!(b, W::constructor_2(RvalueRef::bind(&mut a)));
        libc::printf(
            c"%d %d ".as_ptr() as *const libc::c_char,
            (W::get(LvalueRef::bind(&raw const a))),
            (W::get(LvalueRef::bind(&raw const b))),
        );
    }
    libc::printf(c"\n".as_ptr() as *const libc::c_char);
    {
        let mut t: UniquePtr<T> = UniquePtr::default();
        let _dtor_t = DestroyGuard::new(&raw mut t);
        {
            temporary!(__tmp_2: [ i32 ; 5] = ZeroInitialization::zero_init());
            temporary!(__tmp_1: CxxInitializerList<i32> = ZeroInitialization::zero_init());
            let __range1: *mut CxxInitializerList<i32> = temporary!(
                __tmp_1 = CxxInitializerList::new(
                    (temporary!(__tmp_2 = [5, 2, 8, 1, 9,]) as *const i32),
                    5
                )
            );
            let mut __begin1: *const i32 = (*__range1).begin();
            let mut __end1: *const i32 = (*__range1).end();
            'loop_: for _ in Iterator::new(
                (&mut __begin1).bind_lvalue(),
                (&mut __end1).bind_lvalue_const(),
            ) {
                let mut k: i32 = (*__begin1);
                ins_0(LvalueRef::bind(&mut t), k);
            }
        }
        walk_2(LvalueRef::bind(&t));
        libc::printf(
            c"%d ".as_ptr() as *const libc::c_char,
            (sum_1(((t).get()).cast_const())),
        );
        let mut x: UniquePtr<T> = ((*(t).get()).l).take();
        let _dtor_x = DestroyGuard::new(&raw mut x);
        libc::printf(
            c"%d".as_ptr() as *const libc::c_char,
            (sum_1(((t).get()).cast_const())),
        );
    }
    libc::printf(c"\n".as_ptr() as *const libc::c_char);
    {
        object!(s, Sub::constructor_1());
        let mut a: SharedPtr<P> = SharedPtr::<P>::make((
            (c"a".as_ptr().cast::<[libc::c_char; 2]>() as *const [libc::c_char; 2]),
        ));
        let _dtor_a = DestroyGuard::new(&raw mut a);
        {
            temporary!(__tmp_3: WeakPtr<Obs> = ZeroInitialization::zero_init());
            CxxVector::push_back(
                (&mut s.o).bind_lvalue(),
                (temporary!(__tmp_3 = (a).clone().cast::<Obs>().downgrade())).bind_rvalue(),
            )
        };
        {
            let mut b: SharedPtr<P> = SharedPtr::<P>::make(((c"b"
                .as_ptr()
                .cast::<[libc::c_char; 2]>()
                as *const [libc::c_char; 2]),));
            let _dtor_b = DestroyGuard::new(&raw mut b);
            {
                temporary!(__tmp_4: WeakPtr<Obs> = ZeroInitialization::zero_init());
                CxxVector::push_back(
                    (&mut s.o).bind_lvalue(),
                    (temporary!(__tmp_4 = (b).clone().cast::<Obs>().downgrade())).bind_rvalue(),
                )
            };
            Sub::fire(LvalueRef::bind(&raw mut s), 1);
        }
        Sub::fire(LvalueRef::bind(&raw mut s), 2);
    }
    libc::printf(c"\n".as_ptr() as *const libc::c_char);
    {
        let mut h: UniquePtr<L> = UniquePtr::default();
        let _dtor_h = DestroyGuard::new(&raw mut h);
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < (3)) {
                'for_body: {
                    let mut n: UniquePtr<L> = UniquePtr::<L>::make(());
                    let _dtor_n = DestroyGuard::new(&raw mut n);
                    (*(n).get()).v = i;
                    match ((&mut (*(n).get()).next as *mut UniquePtr<L>),) {
                        (__tmp_5,) => {
                            let __p = (h).release();
                            UniquePtr::reset((__tmp_5).bind_lvalue(), __p);
                        }
                    };
                    {
                        let __p = (n).release();
                        UniquePtr::reset((&mut h).bind_lvalue(), __p);
                    };
                }
                i.postfix_inc();
            }
        }
        {
            let mut p: *mut L = (h).get();
            'loop_: while !(p).is_null() {
                'for_body: {
                    libc::printf(c"%d ".as_ptr() as *const libc::c_char, ((*p).v));
                }
                p = ((*p).next).get();
            }
        }
        {
            let __p = ((*(h).get()).next).release();
            UniquePtr::reset((&mut h).bind_lvalue(), __p);
        };
        libc::printf(c"%d".as_ptr() as *const libc::c_char, ((*(h).get()).v));
    }
    libc::printf(c"\n".as_ptr() as *const libc::c_char);
    {
        let mut a: S = S {
            s: SharedPtr::<Vec<libc::c_char>>::make((
                (c"hi".as_ptr().cast::<[libc::c_char; 3]>() as *const [libc::c_char; 3]),
            )),
            n: 1,
        };
        let _dtor_a = DestroyGuard::new(&raw mut a);
        let mut b: S = a.clone();
        let _dtor_b = DestroyGuard::new(&raw mut b);
        {
            let mut __tmp_6 = { (b.s).get() };
            let __s = ::std::slice::from_raw_parts((c"!".as_ptr()), libc::strlen((c"!".as_ptr())))
                .to_vec();
            (*__tmp_6).append_chars(&__s);
        };
        libc::printf(
            c"%s %ld ".as_ptr() as *const libc::c_char,
            ((*((a.s).get()).cast_const()).as_ptr()),
            ((a.s).use_count()),
        );
        {
            temporary!(__tmp_7: S = ZeroInitialization::zero_init());
            ({
                temporary!(
                    __tmp_7 = S {
                        s: SharedPtr::default(),
                        n: 2,
                    }
                );
                assign!(b = RvalueRef(__tmp_7))
            })
        };
        libc::printf(c"%ld".as_ptr() as *const libc::c_char, ((a.s).use_count()));
    }
    libc::printf(c"\n".as_ptr() as *const libc::c_char);
    {
        let mut m: Map<Vec<libc::c_char>, (Vec<libc::c_char>, SharedPtr<P>)> = Map::new();
        let _dtor_m = DestroyGuard::new(&raw mut m);
        {
            temporary!(__tmp_9: Vec<libc::c_char> = ZeroInitialization::zero_init());
            temporary!(__tmp_11: SharedPtr<P> = ZeroInitialization::zero_init());
            match (
                (&mut (*(m).subscript_move(
                    (temporary!(
                        __tmp_9 = std::slice::from_raw_parts(
                            (c"x".as_ptr()),
                            (0..).take_while(|&i| *(c"x".as_ptr()).add(i) != 0).count() + 1
                        )
                        .to_vec()
                    )),
                    || SharedPtr::default(),
                )) as *mut SharedPtr<P>),
                (temporary!(
                    __tmp_11 = SharedPtr::<P>::make((
                        (c"x".as_ptr().cast::<[libc::c_char; 2]>() as *const [libc::c_char; 2]),
                    ))
                ) as *mut SharedPtr<P>),
            ) {
                (__tmp_8, __tmp_10) => {
                    let __p = std::mem::take((&mut (*__tmp_10)));
                    SharedPtr::assign((__tmp_8).bind_lvalue(), __p);
                }
            }
        };
        {
            temporary!(__tmp_12: Vec<libc::c_char> = ZeroInitialization::zero_init());
            P::on_virtual(
                LvalueRef::bind(
                    &raw mut (*(*(m).subscript_move(
                        (temporary!(
                            __tmp_12 = std::slice::from_raw_parts(
                                (c"x".as_ptr()),
                                (0..).take_while(|&i| *(c"x".as_ptr()).add(i) != 0).count() + 1
                            )
                            .to_vec()
                        )),
                        || SharedPtr::default(),
                    ))
                    .get()),
                ),
                4,
            )
        };
        {
            temporary!(__tmp_14: Vec<libc::c_char> = ZeroInitialization::zero_init());
            temporary!(__tmp_16: SharedPtr<P> = ZeroInitialization::zero_init());
            match (
                (&mut (*(m).subscript_move(
                    (temporary!(
                        __tmp_14 = std::slice::from_raw_parts(
                            (c"x".as_ptr()),
                            (0..).take_while(|&i| *(c"x".as_ptr()).add(i) != 0).count() + 1
                        )
                        .to_vec()
                    )),
                    || SharedPtr::default(),
                )) as *mut SharedPtr<P>),
                (temporary!(__tmp_16 = SharedPtr::default()) as *mut SharedPtr<P>),
            ) {
                (__tmp_13, __tmp_15) => {
                    let __p = std::mem::take((&mut (*__tmp_15)));
                    SharedPtr::assign((__tmp_13).bind_lvalue(), __p);
                }
            }
        };
        libc::printf(c"%zu".as_ptr() as *const libc::c_char, ((m).len()));
    }
    libc::printf(c"\n".as_ptr() as *const libc::c_char);
    0
}
pub struct OrphanRuleMarker;
impl ConstructibleFrom<(LvalueRef<i32>,), OrphanRuleMarker> for T {
    unsafe fn construct_from(p: *mut Self, __args: (LvalueRef<i32>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut i32);
        &({
            let __p: *mut Self = (p as *mut ::libc::c_void).cast();
            T::constructor_1(__p, (*args));
            __p
        });
    }
}
impl ConstructibleFrom<(*const [libc::c_char; 2],), OrphanRuleMarker> for P {
    unsafe fn construct_from(p: *mut Self, __args: (*const [libc::c_char; 2],)) {
        let (args,) = __args;
        &({
            let __p: *mut Self = (p as *mut ::libc::c_void).cast();
            {
                temporary!(__tmp_17: Vec<libc::c_char> = ZeroInitialization::zero_init());
                P::constructor_1(
                    __p,
                    ParameterObject::bind(temporary!(
                        __tmp_17 = {
                            let mut __tmp_18 = { (*args).as_ptr() };
                            std::slice::from_raw_parts(
                                (__tmp_18),
                                (0..).take_while(|&i| *(__tmp_18).add(i) != 0).count() + 1,
                            )
                            .to_vec()
                        }
                    )),
                )
            };
            __p
        });
    }
}
impl ConstructibleFrom<(), OrphanRuleMarker> for L {
    unsafe fn construct_from(p: *mut Self, __args: ()) {
        let () = __args;
        &({
            let __p: *mut Self = (p as *mut ::libc::c_void).cast();
            L::constructor_1(__p);
            __p
        });
    }
}
impl ConstructibleFrom<(*const [libc::c_char; 3],), OrphanRuleMarker> for Vec<libc::c_char> {
    unsafe fn construct_from(p: *mut Vec<libc::c_char>, __args: (*const [libc::c_char; 3],)) {
        let (args,) = __args;
        &({
            let __p: *mut Vec<libc::c_char> = (p as *mut ::libc::c_void).cast();
            (__p).write({
                let mut __tmp_19 = { (*args).as_ptr() };
                std::slice::from_raw_parts(
                    (__tmp_19),
                    (0..).take_while(|&i| *(__tmp_19).add(i) != 0).count() + 1,
                )
                .to_vec()
            });
            __p
        });
    }
}
pub unsafe fn __cpp2rust_init_globals() {}
