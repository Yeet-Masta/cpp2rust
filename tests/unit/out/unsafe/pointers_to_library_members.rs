#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub unsafe fn __cpp2rust_invoke_memfun_ref_0(
    f: LvalueRef<
        Const<MemberFunctionPointer<Option<unsafe fn(LvalueRef<Const<Vec<libc::c_char>>>) -> u64>>>,
    >,
    object: LvalueRef<Vec<libc::c_char>>,
) -> u64 {
    let f = (f.as_ptr()
        as *const MemberFunctionPointer<
            Option<unsafe fn(LvalueRef<Const<Vec<libc::c_char>>>) -> u64>,
        >);
    let object = (object.as_ptr() as *mut Vec<libc::c_char>);
    return (*f).call(LvalueRef::bind(object));
}
pub unsafe fn __invoke_1(
    f: LvalueRef<
        Const<MemberFunctionPointer<Option<unsafe fn(LvalueRef<Const<Vec<libc::c_char>>>) -> u64>>>,
    >,
    args: LvalueRef<Vec<libc::c_char>>,
) -> u64 {
    let f = (f.as_ptr()
        as *const MemberFunctionPointer<
            Option<unsafe fn(LvalueRef<Const<Vec<libc::c_char>>>) -> u64>,
        >);
    let args = (args.as_ptr() as *mut Vec<libc::c_char>);
    {
        {
            return __cpp2rust_invoke_memfun_ref_0(LvalueRef::bind(f), LvalueRef::bind(args));
        }
    }
    panic!("ub: non-void function does not return a value")
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_mem_fn_unsigned_long__std_basic_string_char__ptr____const_noexcept_ {
    member_: MemberFunctionPointer<Option<unsafe fn(LvalueRef<Const<Vec<libc::c_char>>>) -> u64>>,
}
impl std___cpp2rust_mem_fn_unsigned_long__std_basic_string_char__ptr____const_noexcept_ {
    pub unsafe fn constructor_1(
        this: *mut Self,
        mut member: MemberFunctionPointer<
            Option<unsafe fn(LvalueRef<Const<Vec<libc::c_char>>>) -> u64>,
        >,
    ) {
        (&raw mut (*this).member_).write(member);
    }
    pub unsafe fn operator_call_2_class_std_basic_string_char__ref(
        this: LvalueRef<Const<Self>>,
        args: LvalueRef<Vec<libc::c_char>>,
    ) -> u64 {
        let this = (this.as_ptr() as *const std___cpp2rust_mem_fn_unsigned_long__std_basic_string_char__ptr____const_noexcept_ );
        let args = (args.as_ptr() as *mut Vec<libc::c_char>);
        return __invoke_1(LvalueRef::bind(&(*this).member_), LvalueRef::bind(args));
    }
}
pub unsafe fn mem_fn_2(
    mut member: MemberFunctionPointer<
        Option<unsafe fn(LvalueRef<Const<Vec<libc::c_char>>>) -> u64>,
    >,
) -> std___cpp2rust_mem_fn_unsigned_long__std_basic_string_char__ptr____const_noexcept_ {
    return {
        let mut __v: std___cpp2rust_mem_fn_unsigned_long__std_basic_string_char__ptr____const_noexcept_  = ZeroInitialization::zero_init();
        std___cpp2rust_mem_fn_unsigned_long__std_basic_string_char__ptr____const_noexcept_::constructor_1(&raw mut __v, member ) ;
        __v
    };
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct itimerspec {
    pub it_interval: ::libc::timespec,
    pub it_value: ::libc::timespec,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub union sigval {
    pub sival_int: i32,
    pub sival_ptr: *mut ::libc::c_void,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct B {
    pub __vptr: VPtr<B_VTable>,
    pub a: i32,
}
pub struct B_VTable {
    pub __type: TypeInfo,
    pub __cast: unsafe fn(*mut B, ::std::any::TypeId) -> *mut (),
    pub f: unsafe fn(LvalueRef<B>, i32) -> i32,
}
impl B {
    const __VTABLE_0: B_VTable = B_VTable {
        __type: TypeInfo::of::<B>(c"1B"),
        __cast: |__this, __type| unsafe {
            let __p = __this;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<B>() {
                return __p.cast();
            }
            ::core::ptr::null_mut()
        },
        f: |__this, __a0| unsafe { B::f(LvalueRef::bind((__this.as_ptr() as *mut B)), __a0) },
    };
    pub unsafe fn f_virtual(this: LvalueRef<B>, __a0: i32) -> i32 {
        let __f = (*(this.as_ptr() as *mut B)).__vptr.get().f;
        __f(this, __a0)
    }
}
impl Polymorphic for B {
    unsafe fn dynamic_cast<__D: 'static>(__p: *mut B) -> *mut __D {
        if __p.is_null() {
            return ::std::ptr::null_mut();
        }
        let __p = (__p as *mut B);
        let __f = (*__p).__vptr.get().__cast;
        __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D
    }
}
impl B {
    pub unsafe fn f(this: LvalueRef<Self>, mut x: i32) -> i32 {
        let this = (this.as_ptr() as *mut B);
        return ((x) + ((*this).a));
    }
    pub unsafe fn g(this: LvalueRef<Const<Self>>) -> i32 {
        let this = (this.as_ptr() as *const B);
        return (((*this).a) * (2));
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).__vptr).write(VPtr::new(&B::__VTABLE_0));
        (&raw mut (*this).a).write(1);
    }
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<B>>) {
        let _a0 = (_a0.as_ptr() as *const B);
        (&raw mut (*this).__vptr).write(VPtr::new(&B::__VTABLE_0));
        (&raw mut (*this).a).write((*_a0).a);
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<B>) {
        let _a0 = (_a0.as_ptr() as *mut B);
        (&raw mut (*this).__vptr).write(VPtr::new(&B::__VTABLE_0));
        (&raw mut (*this).a).write((*_a0).a);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct D {
    pub __base: B,
    pub b: i32,
}
impl D {
    const __VTABLE_0: B_VTable = B_VTable {
        __type: TypeInfo::of::<D>(c"1D"),
        __cast: |__this, __type| unsafe {
            let __p = (derived_ptr!(__this, D, __base) as *mut D);
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<D>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<B>() {
                return (base_ptr!(__p, __base) as *mut B).cast();
            }
            ::core::ptr::null_mut()
        },
        f: |__this, __a0| unsafe {
            D::f(
                LvalueRef::bind((derived_ptr!((__this.as_ptr() as *mut B), D, __base) as *mut D)),
                __a0,
            )
        },
    };
    pub unsafe fn f_virtual(this: LvalueRef<D>, __a0: i32) -> i32 {
        B::f_virtual(
            LvalueRef::bind((base_ptr!((this.as_ptr() as *mut D), __base) as *mut B)),
            __a0,
        )
    }
}
impl Upcast<B> for D {
    unsafe fn upcast(__p: *mut D) -> *mut B {
        (base_ptr!(__p, __base) as *mut B)
    }
}
impl Downcast<D> for B {
    unsafe fn downcast(__p: *mut B) -> *mut D {
        (derived_ptr!(__p, D, __base) as *mut D)
    }
}
impl Polymorphic for D {
    unsafe fn dynamic_cast<__D: 'static>(__p: *mut D) -> *mut __D {
        if __p.is_null() {
            return ::std::ptr::null_mut();
        }
        let __p = (base_ptr!(__p, __base) as *mut B);
        let __f = (*__p).__vptr.get().__cast;
        __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D
    }
}
impl D {
    pub unsafe fn f(this: LvalueRef<Self>, mut x: i32) -> i32 {
        let this = (this.as_ptr() as *mut D);
        return ((x) - ((*this).b));
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        B::constructor_1(&raw mut (*this).__base);
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&D::__VTABLE_0));
        (&raw mut (*this).b).write(2);
    }
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<D>>) {
        let _a0 = (_a0.as_ptr() as *const D);
        B::constructor_2(&raw mut (*this).__base, LvalueRef::bind(&(*_a0).__base));
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&D::__VTABLE_0));
        (&raw mut (*this).b).write((*_a0).b);
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<D>) {
        let _a0 = (_a0.as_ptr() as *mut D);
        B::constructor_3(&raw mut (*this).__base, RvalueRef::bind(&mut (*_a0).__base));
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&D::__VTABLE_0));
        (&raw mut (*this).b).write((*_a0).b);
    }
}
pub unsafe fn sum_3(mut n: i32, __args: Box<[VaArg]>) -> i32 {
    let mut ap: *const VaArg = ::std::ptr::null();
    ap = __args.as_ptr();
    let mut s: i32 = 0;
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (n)) {
            'for_body: {
                s += ap.arg::<i32>();
            }
            i.prefix_inc();
        }
    };
    return s;
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut pf: MemberFunctionPointer<Option<unsafe fn(LvalueRef<B>, i32) -> i32>> =
        MemberFunctionPointer::new(Some(B::f_virtual as unsafe fn(LvalueRef<B>, i32) -> i32));
    object!(d, D::constructor_1());
    let mut b: *mut B = (&mut d.__base as *mut B);
    libc::printf(
        c"%d %d\n".as_ptr() as *const libc::c_char,
        (pf.call(LvalueRef::bind(&mut (*b)), 10)),
        (pf.call(LvalueRef::bind(&mut d.__base), 3)),
    );
    let mut pg: MemberFunctionPointer<Option<unsafe fn(LvalueRef<Const<D>>) -> i32>> =
        (MemberFunctionPointer::new(Some(B::g as unsafe fn(LvalueRef<Const<B>>) -> i32)))
            .convert::<unsafe fn(LvalueRef<Const<D>>) -> i32>(
            ((::std::mem::offset_of!(D, __base)) as isize),
        );
    libc::printf(
        c"%d\n".as_ptr() as *const libc::c_char,
        (pg.call(LvalueRef::bind(&d))),
    );
    let mut pm: DataMemberPointer =
        DataMemberPointer::from_offset(::std::mem::offset_of!(B, a) as isize);
    let mut pd: DataMemberPointer = (pm).convert(((::std::mem::offset_of!(D, __base)) as isize));
    (*(&mut d as *mut D)
        .wrapping_byte_offset((pd).offset())
        .cast::<i32>()) = 9;
    libc::printf(
        c"%d %d\n".as_ptr() as *const libc::c_char,
        (d.__base.a),
        (*(b).wrapping_byte_offset((pm).offset()).cast::<i32>()),
    );
    let mut ps: Option<unsafe fn(i32, Box<[VaArg]>) -> i32> =
        Some(sum_3 as unsafe fn(i32, Box<[VaArg]>) -> i32);
    libc::printf(
        c"%d\n".as_ptr() as *const libc::c_char,
        ((ps).unwrap()(3, Box::new([(1).into(), (2).into(), (3).into()]))),
    );
    let mut pp: Option<unsafe fn(*const libc::c_char, Box<[VaArg]>) -> i32> =
        Some(printf_pointer_4 as unsafe fn(*const libc::c_char, Box<[VaArg]>) -> i32);
    (pp).unwrap()(c"%s\n".as_ptr(), Box::new([(c"hi".as_ptr()).into()]));
    let mut sz: MemberFunctionPointer<
        Option<unsafe fn(LvalueRef<Const<Vec<libc::c_char>>>) -> usize>,
    > = MemberFunctionPointer::new(Some(
        size_pointer_5 as unsafe fn(LvalueRef<Const<Vec<libc::c_char>>>) -> usize,
    ));
    let mut s: Vec<libc::c_char> = std::slice::from_raw_parts(
        (c"abc".as_ptr()),
        (0..)
            .take_while(|&i| *(c"abc".as_ptr()).add(i) != 0)
            .count()
            + 1,
    )
    .to_vec();
    let _dtor_s = DestroyGuard::new(&raw mut s);
    libc::printf(
        c"%zu\n".as_ptr() as *const libc::c_char,
        (sz.call(LvalueRef::bind(&s))),
    );
    let mut pb: MemberFunctionPointer<
        Option<unsafe fn(LvalueRef<CxxVector<i32>>, LvalueRef<Const<i32>>)>,
    > = MemberFunctionPointer::new(Some(
        push_back_pointer_6 as unsafe fn(LvalueRef<CxxVector<i32>>, LvalueRef<Const<i32>>),
    ));
    object!(v, (CxxVector<i32>), |v| Constructor::construct((v), ()));
    {
        temporary!(__tmp_0: i32 = ZeroInitialization::zero_init());
        ({
            temporary!(__tmp_0 = 4);
            pb.call(LvalueRef::bind(&mut v), LvalueRef::bind(&mut __tmp_0))
        })
    };
    libc::printf(
        c"%d\n".as_ptr() as *const libc::c_char,
        (*(v).element((0_usize))),
    );
    let mut mf: std___cpp2rust_mem_fn_unsigned_long__std_basic_string_char__ptr____const_noexcept_ =
        mem_fn_2(
            (MemberFunctionPointer::new(Some(
                length_pointer_7 as unsafe fn(LvalueRef<Const<Vec<libc::c_char>>>) -> usize,
            )))
            .convert::<unsafe fn(LvalueRef<Const<Vec<libc::c_char>>>) -> u64>(0),
        );
    libc:: printf ( c"%zu\n" .as_ptr() as *const libc::c_char , ( std___cpp2rust_mem_fn_unsigned_long__std_basic_string_char__ptr____const_noexcept_ :: operator_call_2_class_std_basic_string_char__ref ( LvalueRef::bind(&raw const mf ) , LvalueRef ::bind ( & mut s ) , ) ) , ) ;
    libc::printf(
        c"%d %d\n".as_ptr() as *const libc::c_char,
        (((pf)
            == (MemberFunctionPointer::new(Some(
                B::f_virtual as unsafe fn(LvalueRef<B>, i32) -> i32,
            )))) as i32),
        ((!((pf).is_null())) as i32),
    );
    0
}
pub unsafe fn printf_pointer_4(mut arg0: *const libc::c_char, __args: Box<[VaArg]>) -> i32 {
    let mut list: *const VaArg = ::std::ptr::null();
    list = __args.as_ptr();
    return libcc2rs::unsafe_va::vprintf((arg0), (list));
}
pub unsafe fn size_pointer_5(arg0: LvalueRef<Const<Vec<libc::c_char>>>) -> usize {
    let arg0 = (arg0.as_ptr() as *const Vec<libc::c_char>);
    return ((*arg0).len() - 1);
}
pub unsafe fn push_back_pointer_6(arg0: LvalueRef<CxxVector<i32>>, arg1: LvalueRef<Const<i32>>) {
    let arg0 = (arg0.as_ptr() as *mut CxxVector<i32>);
    let arg1 = (arg1.as_ptr() as *const i32);
    CxxVector::push_back((arg0).bind_lvalue(), (*arg1));
    return;
}
pub unsafe fn length_pointer_7(arg0: LvalueRef<Const<Vec<libc::c_char>>>) -> usize {
    let arg0 = (arg0.as_ptr() as *const Vec<libc::c_char>);
    return ((*arg0).len() - 1);
}
pub unsafe fn __cpp2rust_init_globals() {}
