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
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_default_delete_int_ {
    __empty: EmptyObject,
}
impl std_default_delete_int_ {
    pub unsafe fn operator_call(this: LvalueRef<Const<Self>>, mut p: *mut i32) {
        let this = this.as_ptr() as *const std_default_delete_int_;
        const _: () = assert!(true, "!is_void<T>::value");;
        const _: () = assert!((::std::mem::size_of::<i32>()) > (0_usize), "sizeof(T) > 0");;
        {
            let __p = p;
            if !__p.is_null() {
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
    }
}
impl std___unique_ptr_data_int_ptr__std_default_delete_int___true_ {
    pub unsafe fn constructor_4_1(
        this: *mut Self,
        mut p: *mut i32,
        _a1: LvalueRef<std___unique_ptr_data_int_ptr__std_default_delete_int___true_>,
        mut _a2: TrueType,
    ) {
        let _a1 =
            _a1.as_ptr() as *mut std___unique_ptr_data_int_ptr__std_default_delete_int___true_;
        (&raw mut (*this).pointer_).write(p);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___unique_ptr_data_int_ptr__std_default_delete_int___true_ {
    pub pointer_: *mut i32,
}
impl std___unique_ptr_data_int_ptr__std_default_delete_int___true_ {
    pub unsafe fn constructor_2(this: *mut Self, mut p: *mut i32) {
        (&raw mut (*this).pointer_).write(p);
    }
    pub unsafe fn __destroy(this: LvalueRef<Self>, mut p: *mut i32) {
        let this =
            this.as_ptr() as *mut std___unique_ptr_data_int_ptr__std_default_delete_int___true_;
        let mut deleter: std_default_delete_int_ = <std_default_delete_int_>::default();
        std_default_delete_int_::operator_call(LvalueRef::bind(&raw const deleter), p);
    }
}
impl std_unique_ptr_int__std_default_delete_int__ {
    pub unsafe fn constructor_3_1(this: *mut Self, mut p: *mut i32) {
        std___unique_ptr_data_int_ptr__std_default_delete_int___true_::constructor_2(
            &raw mut (*this).data_,
            p,
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
pub struct std_unique_ptr_int__std_default_delete_int__ {
    data_: std___unique_ptr_data_int_ptr__std_default_delete_int___true_,
}
impl std_unique_ptr_int__std_default_delete_int__ {
    pub unsafe fn constructor_6(
        this: *mut Self,
        other: RvalueRef<std_unique_ptr_int__std_default_delete_int__>,
    ) {
        let other = other.as_ptr() as *mut std_unique_ptr_int__std_default_delete_int__;
        std___unique_ptr_data_int_ptr__std_default_delete_int___true_::constructor_4_1(
            &raw mut (*this).data_,
            std_unique_ptr_int__std_default_delete_int__::release(LvalueRef::bind(
                &raw mut (*other),
            )),
            LvalueRef::bind(&mut (*other).data_),
            TrueType,
        );
    }
    pub unsafe fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<i32> {
        let this = this.as_ptr() as *const std_unique_ptr_int__std_default_delete_int__;
        return LvalueRef::bind(&mut (*(*this).data_.pointer_));
    }
    pub unsafe fn release(this: LvalueRef<Self>) -> *mut i32 {
        let this = this.as_ptr() as *mut std_unique_ptr_int__std_default_delete_int__;
        let mut p: *mut i32 = (*this).data_.pointer_;
        (*this).data_.pointer_ = std::ptr::null_mut();
        return p;
    }
}
impl Destructible for std_unique_ptr_int__std_default_delete_int__ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_unique_ptr_int__std_default_delete_int__;
        if !(((*this).data_.pointer_).is_null()) {
            {
                let _p: *mut i32 = (*this).data_.pointer_;
                std___unique_ptr_data_int_ptr__std_default_delete_int___true_::__destroy(
                    LvalueRef::bind(&raw mut (*this).data_),
                    _p,
                )
            };
        }
        (*this).data_.pointer_ = std::ptr::null_mut();
    }
}
pub unsafe fn make_unique_0(
    __return: *mut std_unique_ptr_int__std_default_delete_int__,
    args: RvalueRef<i32>,
) {
    let args = args.as_ptr() as *mut i32;
    std_unique_ptr_int__std_default_delete_int__::constructor_3_1(
        __return,
        Box::leak(Box::new(*args)) as *mut i32,
    );
    return;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible)]
pub struct T {
    pub s: Vec<libc::c_char>,
}
impl T {
    pub unsafe fn constructor_1(this: *mut Self, mut c: *const libc::c_char) {
        (&raw mut (*this).s).write(
            std::slice::from_raw_parts(c, (0..).take_while(|&i| *(c).add(i) != 0).count() + 1)
                .to_vec(),
        );
    }
    pub unsafe fn constructor_2(this: *mut Self, o: LvalueRef<Const<T>>) {
        let o = o.as_ptr() as *const T;
        (&raw mut (*this).s).write({
            let mut __tmp2 = ((*o).s).clone();
            __tmp2.pop();
            __tmp2.extend_from_slice(::std::slice::from_raw_parts(
                c"\'".as_ptr(),
                (0..).position(|i| *(c"\'".as_ptr()).add(i) == 0).unwrap(),
            ));
            __tmp2.push(0);
            __tmp2
        });
    }
    pub unsafe fn constructor_3(this: *mut Self, o: RvalueRef<T>) {
        let o = o.as_ptr() as *mut T;
        (&raw mut (*this).s).write(std::mem::replace(&mut (*o).s, vec![0]));
        {
            let __s =
                ::std::slice::from_raw_parts(c"m".as_ptr(), libc::strlen(c"m".as_ptr())).to_vec();
            ((*this).s).append_chars(&__s);
        };
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord, Destructible)]
pub struct G {
    pub t: [[T; 2]; 2],
    pub u: [std_unique_ptr_int__std_default_delete_int__; 2],
}
impl G {
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<G>) {
        let _a0 = _a0.as_ptr() as *mut G;
        for __tmp_0 in 0..2 {
            for __tmp_1 in 0..2 {
                T::constructor_3(
                    &raw mut (*&raw mut (*&raw mut (*this).t)[__tmp_0])[__tmp_1],
                    RvalueRef::bind(&mut (*_a0).t[__tmp_0][__tmp_1]),
                );
            }
        }
        for __tmp_2 in 0..2 {
            std_unique_ptr_int__std_default_delete_int__::constructor_6(
                &raw mut (*&raw mut (*this).u)[__tmp_2],
                RvalueRef::bind(&mut (*_a0).u[__tmp_2]),
            );
        }
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        {
            {
                T::constructor_1(
                    &raw mut (*&raw mut (*&raw mut (*this).t)[0])[0],
                    c"a".as_ptr(),
                );
                T::constructor_1(
                    &raw mut (*&raw mut (*&raw mut (*this).t)[0])[1],
                    c"b".as_ptr(),
                );
            };
            {
                T::constructor_1(
                    &raw mut (*&raw mut (*&raw mut (*this).t)[1])[0],
                    c"c".as_ptr(),
                );
                T::constructor_1(
                    &raw mut (*&raw mut (*&raw mut (*this).t)[1])[1],
                    c"d".as_ptr(),
                );
            };
        };
        {
            temporary!(__tmp_3: i32 = ZeroInitialization::zero_init());
            temporary!(__tmp_4: i32 = ZeroInitialization::zero_init());
            {
                {
                    temporary!(__tmp_3 = 1);
                    make_unique_0(
                        &raw mut (*&raw mut (*this).u)[0],
                        RvalueRef::bind(&mut __tmp_3),
                    )
                };
                {
                    temporary!(__tmp_4 = 2);
                    make_unique_0(
                        &raw mut (*&raw mut (*this).u)[1],
                        RvalueRef::bind(&mut __tmp_4),
                    )
                };
            }
        };
    }
}
pub static mut calls_2: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub unsafe fn g_3() -> LvalueRef<G> {
    std::cell::LazyCell::force(&*&raw const x_4);
    (*std::cell::LazyCell::force_mut(&mut *&raw mut calls_2)).prefix_inc();
    return LvalueRef::bind(&mut (*&mut **std::cell::LazyCell::force_mut(&mut *&raw mut x_4)));
}
static mut x_4: std::cell::LazyCell<Box<G>> = std::cell::LazyCell::new(|| unsafe {
    {
        let __static: Box<G> = {
            let mut __v: Box<G> = Box::new(ZeroInitialization::zero_init());
            G::constructor_1(&raw mut *__v);
            __v
        };
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(ReferenceBinding::bind_lvalue(
                &mut **std::cell::LazyCell::force_mut(&mut *&raw mut x_4),
            ))
        });
        __static
    }
});
pub unsafe fn mk_5(__return: *mut G) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut calls_2)).prefix_inc();
    G::constructor_1(__return);
    return;
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut __decomp_6: [[T; 2]; 2] = ZeroInitialization::zero_init();
    {
        let __tmp_5 = &mut (*((g_3()).as_ptr() as *mut G)).t;
        for __tmp_6 in 0..2 {
            for __tmp_7 in 0..2 {
                T::constructor_2(
                    &raw mut (*&raw mut (*&raw mut __decomp_6)[__tmp_6])[__tmp_7],
                    LvalueRef::bind(
                        (*__tmp_5)[__tmp_6].as_mut_ptr().offset((__tmp_7) as isize) as *const T
                    ),
                );
            }
        }
    };
    let _dtor___decomp_6 = DestroyGuard::new(&raw mut __decomp_6);
    libc::printf(
        c"%s%s%s%s %d\n".as_ptr() as *const libc::c_char,
        (__decomp_6[(0) as usize][(0) as usize].s).as_ptr(),
        (__decomp_6[(0) as usize][(1) as usize].s).as_ptr(),
        (__decomp_6[(1) as usize][(0) as usize].s).as_ptr(),
        (__decomp_6[(1) as usize][(1) as usize].s).as_ptr(),
        *std::cell::LazyCell::force_mut(&mut *&raw mut calls_2),
    );
    let mut __decomp_7: [std_unique_ptr_int__std_default_delete_int__; 2] =
        ZeroInitialization::zero_init();
    {
        temporary!(__tmp_9: G = ZeroInitialization::zero_init());
        {
            let __tmp_8 = &mut (*(temporary!(__tmp_9, mk_5(&raw mut __tmp_9,)))).u;
            for __tmp_10 in 0..2 {
                std_unique_ptr_int__std_default_delete_int__::constructor_6(
                    &raw mut (*&raw mut __decomp_7)[__tmp_10],
                    RvalueRef::bind(&mut (*__tmp_8)[__tmp_10]),
                );
            }
        }
    };
    let _dtor___decomp_7 = DestroyGuard::new(&raw mut __decomp_7);
    libc::printf(
        c"%d %d %d\n".as_ptr() as *const libc::c_char,
        *((std_unique_ptr_int__std_default_delete_int__::operator_deref(LvalueRef::bind(
            &raw const __decomp_7[(0) as usize],
        )))
        .as_ptr() as *mut i32),
        *((std_unique_ptr_int__std_default_delete_int__::operator_deref(LvalueRef::bind(
            &raw const __decomp_7[(1) as usize],
        )))
        .as_ptr() as *mut i32),
        *std::cell::LazyCell::force_mut(&mut *&raw mut calls_2),
    );
    let mut __decomp_8: [[T; 2]; 2] = ZeroInitialization::zero_init();
    {
        let __tmp_11 = &mut (*((g_3()).as_ptr() as *mut G)).t;
        for __tmp_12 in 0..2 {
            for __tmp_13 in 0..2 {
                T::constructor_3(
                    &raw mut (*&raw mut (*&raw mut __decomp_8)[__tmp_12])[__tmp_13],
                    RvalueRef::bind(&mut (*__tmp_11)[__tmp_12][__tmp_13]),
                );
            }
        }
    };
    let _dtor___decomp_8 = DestroyGuard::new(&raw mut __decomp_8);
    libc::printf(
        c"%s%s%s%s %d\n".as_ptr() as *const libc::c_char,
        (__decomp_8[(0) as usize][(0) as usize].s).as_ptr(),
        (__decomp_8[(0) as usize][(1) as usize].s).as_ptr(),
        (__decomp_8[(1) as usize][(0) as usize].s).as_ptr(),
        (__decomp_8[(1) as usize][(1) as usize].s).as_ptr(),
        *std::cell::LazyCell::force_mut(&mut *&raw mut calls_2),
    );
    object!(v, CxxVector<G>, |v| Constructor::construct(v, (2_usize,)));
    let mut i: i32 = 0;
    let mut __decomp_9: [[T; 2]; 2] = ZeroInitialization::zero_init();
    {
        let __tmp_14 = &mut (*(v).element(i.postfix_inc() as usize)).t;
        for __tmp_15 in 0..2 {
            for __tmp_16 in 0..2 {
                T::constructor_2(
                    &raw mut (*&raw mut (*&raw mut __decomp_9)[__tmp_15])[__tmp_16],
                    LvalueRef::bind(
                        (*__tmp_14)[__tmp_15]
                            .as_mut_ptr()
                            .offset((__tmp_16) as isize) as *const T,
                    ),
                );
            }
        }
    };
    let _dtor___decomp_9 = DestroyGuard::new(&raw mut __decomp_9);
    libc::printf(
        c"%s %s %d\n".as_ptr() as *const libc::c_char,
        (__decomp_9[(0) as usize][(1) as usize].s).as_ptr(),
        (__decomp_9[(1) as usize][(0) as usize].s).as_ptr(),
        i,
    );
    let mut __decomp_10: [[T; 2]; 2] = ZeroInitialization::zero_init();
    {
        temporary!(__tmp_18: G = ZeroInitialization::zero_init());
        {
            let __tmp_17 = &mut (*(temporary!(__tmp_18, mk_5(&raw mut __tmp_18,)))).t;
            for __tmp_19 in 0..2 {
                for __tmp_20 in 0..2 {
                    T::constructor_3(
                        &raw mut (*&raw mut (*&raw mut __decomp_10)[__tmp_19])[__tmp_20],
                        RvalueRef::bind(&mut (*__tmp_17)[__tmp_19][__tmp_20]),
                    );
                }
            }
        }
    };
    let _dtor___decomp_10 = DestroyGuard::new(&raw mut __decomp_10);
    libc::printf(
        c"%s %s %d\n".as_ptr() as *const libc::c_char,
        (__decomp_10[(0) as usize][(1) as usize].s).as_ptr(),
        (__decomp_10[(1) as usize][(0) as usize].s).as_ptr(),
        *std::cell::LazyCell::force_mut(&mut *&raw mut calls_2),
    );
    0
}
pub unsafe fn allocator_allocate_11(
    self_: LvalueRef<CxxAllocator<G>>,
    mut n: usize,
    mut _a2: *const ::libc::c_void,
) -> *mut G {
    let self_ = self_.as_ptr() as *mut CxxAllocator<G>;
    return <CxxAllocator<G> as Cpp17Allocator>::allocate((self_).bind_lvalue(), n);
}
pub unsafe fn allocator_max_size_12(_a0: LvalueRef<Const<CxxAllocator<G>>>) -> usize {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<G>;
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<G>() as u64) as usize;
}
pub unsafe fn allocator_construct_13(_a0: LvalueRef<CxxAllocator<G>>, mut object: *mut G) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<G>;
    {
        let __p: *mut G = (object as *mut ::libc::c_void).cast();
        G::constructor_1(__p);
        __p
    };
}
pub unsafe fn allocator_destroy_14(_a0: LvalueRef<CxxAllocator<G>>, mut object: *mut G) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<G>;
    Destructible::destroy(ReferenceBinding::bind_lvalue(object));
}
impl Constructor<()> for G {
    unsafe fn construct(__return: *mut Self, __args: ()) {
        let () = __args;
        G::constructor_1(__return);
    }
}
impl MoveAssignable for std_unique_ptr_int__std_default_delete_int__ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_unique_ptr_int__std_default_delete_int__::move_assign is never defined")
    }
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const calls_2);
}
