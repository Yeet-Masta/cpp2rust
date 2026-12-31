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
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_default_delete_Edgearrarr_ {
    __empty: u8,
}
impl std_default_delete_Edgearrarr_ {
    pub unsafe fn operator_call_3_struct_Edge(this: LvalueRef<Const<Self>>, mut p: *mut Edge) {
        let this = (this.as_ptr() as *const std_default_delete_Edgearrarr_);
        const _: () = assert!(
            ((::std::mem::size_of::<Edge>()) > (0_usize)),
            "sizeof(T) > 0"
        );;
        {
            let __p = p;
            if !__p.is_null() {
                ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(
                    __p,
                    libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void)
                        / ::std::mem::size_of::<Edge>(),
                )))
            }
        };
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_default_delete_intarrarr_ {
    __empty: u8,
}
impl std_default_delete_intarrarr_ {
    pub unsafe fn operator_call_3_int(this: LvalueRef<Const<Self>>, mut p: *mut i32) {
        let this = (this.as_ptr() as *const std_default_delete_intarrarr_);
        const _: () = assert!(
            ((::std::mem::size_of::<i32>()) > (0_usize)),
            "sizeof(T) > 0"
        );;
        {
            let __p = p;
            if !__p.is_null() {
                ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(
                    __p,
                    libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void)
                        / ::std::mem::size_of::<i32>(),
                )))
            }
        };
    }
}
impl std___unique_ptr_data_Edge_ptr__std_default_delete_Edgearrarr___true_ {
    pub unsafe fn constructor_4_1(
        this: *mut Self,
        mut p: *mut Edge,
        _a1: LvalueRef<std___unique_ptr_data_Edge_ptr__std_default_delete_Edgearrarr___true_>,
        mut _a2: TrueType,
    ) {
        let _a1 = (_a1.as_ptr()
            as *mut std___unique_ptr_data_Edge_ptr__std_default_delete_Edgearrarr___true_);
        (&raw mut (*this).pointer_).write(p);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___unique_ptr_data_Edge_ptr__std_default_delete_Edgearrarr___true_ {
    pub pointer_: *mut Edge,
}
impl std___unique_ptr_data_Edge_ptr__std_default_delete_Edgearrarr___true_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(this: *mut Self, mut p: *mut Edge) {
        (&raw mut (*this).pointer_).write(p);
    }
    pub unsafe fn __destroy(this: LvalueRef<Self>, mut p: *mut Edge) {
        let this = (this.as_ptr()
            as *mut std___unique_ptr_data_Edge_ptr__std_default_delete_Edgearrarr___true_);
        let mut deleter: std_default_delete_Edgearrarr_ =
            <std_default_delete_Edgearrarr_>::default();
        std_default_delete_Edgearrarr_::operator_call_3_struct_Edge(
            LvalueRef::bind(&raw const deleter),
            p,
        );
    }
    pub unsafe fn __reset(this: LvalueRef<Self>, mut p: *mut Edge) {
        let this = (this.as_ptr()
            as *mut std___unique_ptr_data_Edge_ptr__std_default_delete_Edgearrarr___true_);
        let mut old: *mut Edge = (*this).pointer_;
        (*this).pointer_ = p;
        if !((old).is_null()) {
            std___unique_ptr_data_Edge_ptr__std_default_delete_Edgearrarr___true_::__destroy(
                LvalueRef::bind(this),
                old,
            );
        }
    }
    pub unsafe fn __assign_8_struct_Edge_ptr_struct_std_default_delete_struct_Edgearrarr__1(
        this: LvalueRef<Self>,
        mut p: *mut Edge,
        _a1: LvalueRef<std___unique_ptr_data_Edge_ptr__std_default_delete_Edgearrarr___true_>,
    ) {
        let this = (this.as_ptr()
            as *mut std___unique_ptr_data_Edge_ptr__std_default_delete_Edgearrarr___true_);
        let _a1 = (_a1.as_ptr()
            as *mut std___unique_ptr_data_Edge_ptr__std_default_delete_Edgearrarr___true_);
        std___unique_ptr_data_Edge_ptr__std_default_delete_Edgearrarr___true_::__reset(
            LvalueRef::bind(this),
            p,
        );
    }
}
impl Default for std___unique_ptr_data_Edge_ptr__std_default_delete_Edgearrarr___true_ {
    fn default() -> Self {
        unsafe {
            std___unique_ptr_data_Edge_ptr__std_default_delete_Edgearrarr___true_ {
                pointer_: std::ptr::null_mut(),
            }
        }
    }
}
impl std___unique_ptr_data_int_ptr__std_default_delete_intarrarr___true_ {
    pub unsafe fn constructor_4_1(
        this: *mut Self,
        mut p: *mut i32,
        _a1: LvalueRef<std___unique_ptr_data_int_ptr__std_default_delete_intarrarr___true_>,
        mut _a2: TrueType,
    ) {
        let _a1 = (_a1.as_ptr()
            as *mut std___unique_ptr_data_int_ptr__std_default_delete_intarrarr___true_);
        (&raw mut (*this).pointer_).write(p);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___unique_ptr_data_int_ptr__std_default_delete_intarrarr___true_ {
    pub pointer_: *mut i32,
}
impl std___unique_ptr_data_int_ptr__std_default_delete_intarrarr___true_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(this: *mut Self, mut p: *mut i32) {
        (&raw mut (*this).pointer_).write(p);
    }
    pub unsafe fn __destroy(this: LvalueRef<Self>, mut p: *mut i32) {
        let this = (this.as_ptr()
            as *mut std___unique_ptr_data_int_ptr__std_default_delete_intarrarr___true_);
        let mut deleter: std_default_delete_intarrarr_ = <std_default_delete_intarrarr_>::default();
        std_default_delete_intarrarr_::operator_call_3_int(LvalueRef::bind(&raw const deleter), p);
    }
    pub unsafe fn __reset(this: LvalueRef<Self>, mut p: *mut i32) {
        let this = (this.as_ptr()
            as *mut std___unique_ptr_data_int_ptr__std_default_delete_intarrarr___true_);
        let mut old: *mut i32 = (*this).pointer_;
        (*this).pointer_ = p;
        if !((old).is_null()) {
            std___unique_ptr_data_int_ptr__std_default_delete_intarrarr___true_::__destroy(
                LvalueRef::bind(this),
                old,
            );
        }
    }
    pub unsafe fn __assign_8_int_ptr_struct_std_default_delete_intarrarr__1(
        this: LvalueRef<Self>,
        mut p: *mut i32,
        _a1: LvalueRef<std___unique_ptr_data_int_ptr__std_default_delete_intarrarr___true_>,
    ) {
        let this = (this.as_ptr()
            as *mut std___unique_ptr_data_int_ptr__std_default_delete_intarrarr___true_);
        let _a1 = (_a1.as_ptr()
            as *mut std___unique_ptr_data_int_ptr__std_default_delete_intarrarr___true_);
        std___unique_ptr_data_int_ptr__std_default_delete_intarrarr___true_::__reset(
            LvalueRef::bind(this),
            p,
        );
    }
}
impl Default for std___unique_ptr_data_int_ptr__std_default_delete_intarrarr___true_ {
    fn default() -> Self {
        unsafe {
            std___unique_ptr_data_int_ptr__std_default_delete_intarrarr___true_ {
                pointer_: std::ptr::null_mut(),
            }
        }
    }
}
impl std_unique_ptr_Edgearrarr__std_default_delete_Edgearrarr__ {
    pub unsafe fn constructor_1_1(this: *mut Self) {
        (&raw mut (*this).data_).write(
            <std___unique_ptr_data_Edge_ptr__std_default_delete_Edgearrarr___true_>::default(),
        );
    }
}
impl std_unique_ptr_Edgearrarr__std_default_delete_Edgearrarr__ {
    pub unsafe fn constructor_3_2(this: *mut Self, mut p: *mut Edge) {
        std___unique_ptr_data_Edge_ptr__std_default_delete_Edgearrarr___true_::constructor_2(
            &raw mut (*this).data_,
            p,
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
pub struct std_unique_ptr_Edgearrarr__std_default_delete_Edgearrarr__ {
    data_: std___unique_ptr_data_Edge_ptr__std_default_delete_Edgearrarr___true_,
}
impl std_unique_ptr_Edgearrarr__std_default_delete_Edgearrarr__ {
    pub unsafe fn constructor_6(
        this: *mut Self,
        other: RvalueRef<std_unique_ptr_Edgearrarr__std_default_delete_Edgearrarr__>,
    ) {
        let other =
            (other.as_ptr() as *mut std_unique_ptr_Edgearrarr__std_default_delete_Edgearrarr__);
        std___unique_ptr_data_Edge_ptr__std_default_delete_Edgearrarr___true_::constructor_4_1(
            &raw mut (*this).data_,
            std_unique_ptr_Edgearrarr__std_default_delete_Edgearrarr__::release(LvalueRef::bind(
                &raw mut (*other),
            )),
            LvalueRef::bind(&mut (*other).data_),
            TrueType,
        );
    }
    pub unsafe fn operator_index(this: LvalueRef<Const<Self>>, mut i: usize) -> LvalueRef<Edge> {
        let this =
            (this.as_ptr() as *const std_unique_ptr_Edgearrarr__std_default_delete_Edgearrarr__);
        return LvalueRef::bind(&mut (*(*this).data_.pointer_.offset((i) as isize)));
    }
    pub unsafe fn release(this: LvalueRef<Self>) -> *mut Edge {
        let this =
            (this.as_ptr() as *mut std_unique_ptr_Edgearrarr__std_default_delete_Edgearrarr__);
        let mut p: *mut Edge = (*this).data_.pointer_;
        (*this).data_.pointer_ = std::ptr::null_mut();
        return p;
    }
}
impl Destructible for std_unique_ptr_Edgearrarr__std_default_delete_Edgearrarr__ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this =
            (this.as_ptr() as *mut std_unique_ptr_Edgearrarr__std_default_delete_Edgearrarr__);
        if !(((*this).data_.pointer_).is_null()) {
            ({
                let _p: *mut Edge = (*this).data_.pointer_;
                std___unique_ptr_data_Edge_ptr__std_default_delete_Edgearrarr___true_::__destroy(
                    LvalueRef::bind(&raw mut (*this).data_),
                    _p,
                )
            });
        }
        (*this).data_.pointer_ = std::ptr::null_mut();
    }
}
impl MoveAssignable for std_unique_ptr_Edgearrarr__std_default_delete_Edgearrarr__ {
    unsafe fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<std_unique_ptr_Edgearrarr__std_default_delete_Edgearrarr__>,
    ) -> LvalueRef<std_unique_ptr_Edgearrarr__std_default_delete_Edgearrarr__> {
        let this =
            (this.as_ptr() as *mut std_unique_ptr_Edgearrarr__std_default_delete_Edgearrarr__);
        let other =
            (other.as_ptr() as *mut std_unique_ptr_Edgearrarr__std_default_delete_Edgearrarr__);
        ({
            let _p: *mut Edge = std_unique_ptr_Edgearrarr__std_default_delete_Edgearrarr__::release(
                LvalueRef::bind(&raw mut (*other)),
            );
            let _arg1: *mut std___unique_ptr_data_Edge_ptr__std_default_delete_Edgearrarr___true_ =
                &mut (*other).data_;
            std___unique_ptr_data_Edge_ptr__std_default_delete_Edgearrarr___true_::__assign_8_struct_Edge_ptr_struct_std_default_delete_struct_Edgearrarr__1 ( LvalueRef::bind(&raw mut ( * this ) . data_ ) , _p , LvalueRef ::bind ( _arg1 ) , )
        });
        return LvalueRef::bind(&mut (*this));
    }
}
impl std_unique_ptr_intarrarr__std_default_delete_intarrarr__ {
    pub unsafe fn constructor_1_1(this: *mut Self) {
        (&raw mut (*this).data_).write(
            <std___unique_ptr_data_int_ptr__std_default_delete_intarrarr___true_>::default(),
        );
    }
}
impl std_unique_ptr_intarrarr__std_default_delete_intarrarr__ {
    pub unsafe fn constructor_3_2(this: *mut Self, mut p: *mut i32) {
        std___unique_ptr_data_int_ptr__std_default_delete_intarrarr___true_::constructor_2(
            &raw mut (*this).data_,
            p,
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
pub struct std_unique_ptr_intarrarr__std_default_delete_intarrarr__ {
    data_: std___unique_ptr_data_int_ptr__std_default_delete_intarrarr___true_,
}
impl std_unique_ptr_intarrarr__std_default_delete_intarrarr__ {
    pub unsafe fn constructor_6(
        this: *mut Self,
        other: RvalueRef<std_unique_ptr_intarrarr__std_default_delete_intarrarr__>,
    ) {
        let other =
            (other.as_ptr() as *mut std_unique_ptr_intarrarr__std_default_delete_intarrarr__);
        std___unique_ptr_data_int_ptr__std_default_delete_intarrarr___true_::constructor_4_1(
            &raw mut (*this).data_,
            std_unique_ptr_intarrarr__std_default_delete_intarrarr__::release(LvalueRef::bind(
                &raw mut (*other),
            )),
            LvalueRef::bind(&mut (*other).data_),
            TrueType,
        );
    }
    pub unsafe fn operator_index(this: LvalueRef<Const<Self>>, mut i: usize) -> LvalueRef<i32> {
        let this =
            (this.as_ptr() as *const std_unique_ptr_intarrarr__std_default_delete_intarrarr__);
        return LvalueRef::bind(&mut (*(*this).data_.pointer_.offset((i) as isize)));
    }
    pub unsafe fn release(this: LvalueRef<Self>) -> *mut i32 {
        let this = (this.as_ptr() as *mut std_unique_ptr_intarrarr__std_default_delete_intarrarr__);
        let mut p: *mut i32 = (*this).data_.pointer_;
        (*this).data_.pointer_ = std::ptr::null_mut();
        return p;
    }
}
impl Destructible for std_unique_ptr_intarrarr__std_default_delete_intarrarr__ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std_unique_ptr_intarrarr__std_default_delete_intarrarr__);
        if !(((*this).data_.pointer_).is_null()) {
            ({
                let _p: *mut i32 = (*this).data_.pointer_;
                std___unique_ptr_data_int_ptr__std_default_delete_intarrarr___true_::__destroy(
                    LvalueRef::bind(&raw mut (*this).data_),
                    _p,
                )
            });
        }
        (*this).data_.pointer_ = std::ptr::null_mut();
    }
}
impl MoveAssignable for std_unique_ptr_intarrarr__std_default_delete_intarrarr__ {
    unsafe fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<std_unique_ptr_intarrarr__std_default_delete_intarrarr__>,
    ) -> LvalueRef<std_unique_ptr_intarrarr__std_default_delete_intarrarr__> {
        let this = (this.as_ptr() as *mut std_unique_ptr_intarrarr__std_default_delete_intarrarr__);
        let other =
            (other.as_ptr() as *mut std_unique_ptr_intarrarr__std_default_delete_intarrarr__);
        ({
            let _p: *mut i32 = std_unique_ptr_intarrarr__std_default_delete_intarrarr__::release(
                LvalueRef::bind(&raw mut (*other)),
            );
            let _arg1: *mut std___unique_ptr_data_int_ptr__std_default_delete_intarrarr___true_ =
                &mut (*other).data_;
            std___unique_ptr_data_int_ptr__std_default_delete_intarrarr___true_::__assign_8_int_ptr_struct_std_default_delete_intarrarr__1 ( LvalueRef::bind(&raw mut ( * this ) . data_ ) , _p , LvalueRef ::bind ( _arg1 ) , )
        });
        return LvalueRef::bind(&mut (*this));
    }
}
pub unsafe fn make_unique_0(
    __return: *mut std_unique_ptr_intarrarr__std_default_delete_intarrarr__,
    mut size: usize,
) {
    std_unique_ptr_intarrarr__std_default_delete_intarrarr__::constructor_3_2(
        __return,
        Box::leak((0..size).map(|_| 0_i32).collect::<Box<[i32]>>()).as_mut_ptr(),
    );
    return;
}
pub unsafe fn make_unique_1(
    __return: *mut std_unique_ptr_Edgearrarr__std_default_delete_Edgearrarr__,
    mut size: usize,
) {
    std_unique_ptr_Edgearrarr__std_default_delete_Edgearrarr__::constructor_3_2(
        __return,
        Box::leak(
            (0..size)
                .map(|_| <Edge>::default())
                .collect::<Box<[Edge]>>(),
        )
        .as_mut_ptr(),
    );
    return;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Edge {
    pub u: i32,
    pub v: i32,
    pub weight: f64,
}
pub unsafe fn partition_2(
    arr: LvalueRef<std_unique_ptr_Edgearrarr__std_default_delete_Edgearrarr__>,
    mut start: i32,
    mut end: i32,
) -> i32 {
    let arr = (arr.as_ptr() as *mut std_unique_ptr_Edgearrarr__std_default_delete_Edgearrarr__);
    let pivot: *mut Edge =
        &mut (*((std_unique_ptr_Edgearrarr__std_default_delete_Edgearrarr__::operator_index(
            LvalueRef::bind(&raw const (*arr)),
            (start as usize),
        ))
        .as_ptr() as *mut Edge));
    let mut count: i32 = 0;
    {
        let mut i: i32 = ((start) + (1));
        'loop_: while ((i) <= (end)) {
            'for_body: {
                if ( ( ( * ((std_unique_ptr_Edgearrarr__std_default_delete_Edgearrarr__ :: operator_index ( LvalueRef::bind(&raw const ( * arr ) ) , ( i as usize ) , ) ).as_ptr() as *mut Edge ) ) . weight ) <= ( ( * pivot ) . weight ) ) { count .postfix_inc() ;
}
            }
            i.prefix_inc();
        }
    }
    let mut pidx: i32 = ((start) + (count));
    let mut tmp: Edge = Edge {
        u: (*((std_unique_ptr_Edgearrarr__std_default_delete_Edgearrarr__::operator_index(
            LvalueRef::bind(&raw const (*arr)),
            (pidx as usize),
        ))
        .as_ptr() as *mut Edge))
            .u,
        v: (*((std_unique_ptr_Edgearrarr__std_default_delete_Edgearrarr__::operator_index(
            LvalueRef::bind(&raw const (*arr)),
            (pidx as usize),
        ))
        .as_ptr() as *mut Edge))
            .v,
        weight: (*((std_unique_ptr_Edgearrarr__std_default_delete_Edgearrarr__::operator_index(
            LvalueRef::bind(&raw const (*arr)),
            (pidx as usize),
        ))
        .as_ptr() as *mut Edge))
            .weight,
    };
    (*((std_unique_ptr_Edgearrarr__std_default_delete_Edgearrarr__::operator_index(
        LvalueRef::bind(&raw const (*arr)),
        (pidx as usize),
    ))
    .as_ptr() as *mut Edge)) = Edge {
        u: (*((std_unique_ptr_Edgearrarr__std_default_delete_Edgearrarr__::operator_index(
            LvalueRef::bind(&raw const (*arr)),
            (start as usize),
        ))
        .as_ptr() as *mut Edge))
            .u,
        v: (*((std_unique_ptr_Edgearrarr__std_default_delete_Edgearrarr__::operator_index(
            LvalueRef::bind(&raw const (*arr)),
            (start as usize),
        ))
        .as_ptr() as *mut Edge))
            .v,
        weight: (*((std_unique_ptr_Edgearrarr__std_default_delete_Edgearrarr__::operator_index(
            LvalueRef::bind(&raw const (*arr)),
            (start as usize),
        ))
        .as_ptr() as *mut Edge))
            .weight,
    };
    (*((std_unique_ptr_Edgearrarr__std_default_delete_Edgearrarr__::operator_index(
        LvalueRef::bind(&raw const (*arr)),
        (start as usize),
    ))
    .as_ptr() as *mut Edge)) = Edge {
        u: tmp.u,
        v: tmp.v,
        weight: tmp.weight,
    };
    let mut i: i32 = start;
    let mut j: i32 = end;
    'loop_: while ((i) < (pidx)) && ((j) > (pidx)) {
        'loop_: while
            (((*((std_unique_ptr_Edgearrarr__std_default_delete_Edgearrarr__::operator_index(
                LvalueRef::bind(&raw const (*arr)),
                (i as usize),
            ))
            .as_ptr() as *mut Edge))
                .weight)
                <= ((*pivot).weight))
        {
            i.prefix_inc();
        }
        'loop_: while
            (((*((std_unique_ptr_Edgearrarr__std_default_delete_Edgearrarr__::operator_index(
                LvalueRef::bind(&raw const (*arr)),
                (j as usize),
            ))
            .as_ptr() as *mut Edge))
                .weight)
                > ((*pivot).weight))
        {
            j.prefix_dec();
        }
        if ((i) < (pidx)) && ((j) > (pidx)) {
            tmp = Edge {
                u: (*((std_unique_ptr_Edgearrarr__std_default_delete_Edgearrarr__::operator_index(
                    LvalueRef::bind(&raw const (*arr)),
                    (i as usize),
                ))
                .as_ptr() as *mut Edge))
                    .u,
                v: (*((std_unique_ptr_Edgearrarr__std_default_delete_Edgearrarr__::operator_index(
                    LvalueRef::bind(&raw const (*arr)),
                    (i as usize),
                ))
                .as_ptr() as *mut Edge))
                    .v,
                weight:
                    (*((std_unique_ptr_Edgearrarr__std_default_delete_Edgearrarr__::operator_index(
                        LvalueRef::bind(&raw const (*arr)),
                        (i as usize),
                    ))
                    .as_ptr() as *mut Edge))
                        .weight,
            };
            (*((std_unique_ptr_Edgearrarr__std_default_delete_Edgearrarr__::operator_index(
                LvalueRef::bind(&raw const (*arr)),
                (i as usize),
            ))
            .as_ptr() as *mut Edge)) = Edge {
                u: (*((std_unique_ptr_Edgearrarr__std_default_delete_Edgearrarr__::operator_index(
                    LvalueRef::bind(&raw const (*arr)),
                    (j as usize),
                ))
                .as_ptr() as *mut Edge))
                    .u,
                v: (*((std_unique_ptr_Edgearrarr__std_default_delete_Edgearrarr__::operator_index(
                    LvalueRef::bind(&raw const (*arr)),
                    (j as usize),
                ))
                .as_ptr() as *mut Edge))
                    .v,
                weight:
                    (*((std_unique_ptr_Edgearrarr__std_default_delete_Edgearrarr__::operator_index(
                        LvalueRef::bind(&raw const (*arr)),
                        (j as usize),
                    ))
                    .as_ptr() as *mut Edge))
                        .weight,
            };
            (*((std_unique_ptr_Edgearrarr__std_default_delete_Edgearrarr__::operator_index(
                LvalueRef::bind(&raw const (*arr)),
                (j as usize),
            ))
            .as_ptr() as *mut Edge)) = Edge {
                u: tmp.u,
                v: tmp.v,
                weight: tmp.weight,
            };
            i.postfix_inc();
            j.postfix_dec();
        }
    }
    return pidx;
}
pub unsafe fn quicksort_3(
    arr: LvalueRef<std_unique_ptr_Edgearrarr__std_default_delete_Edgearrarr__>,
    mut start: i32,
    mut end: i32,
) {
    let arr = (arr.as_ptr() as *mut std_unique_ptr_Edgearrarr__std_default_delete_Edgearrarr__);
    if ((start) >= (end)) {
        return;
    }
    let mut p: i32 = partition_2(LvalueRef::bind(arr), start, end);
    quicksort_3(LvalueRef::bind(arr), start, ((p) - (1)));
    quicksort_3(LvalueRef::bind(arr), ((p) + (1)), end);
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
pub struct DisjointSet {
    pub rank: std_unique_ptr_intarrarr__std_default_delete_intarrarr__,
    pub parent: std_unique_ptr_intarrarr__std_default_delete_intarrarr__,
    pub n: i32,
}
impl DisjointSet {
    pub unsafe fn makeSet(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut DisjointSet);
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < ((*this).n)) {
                'for_body: {
                    (*((std_unique_ptr_intarrarr__std_default_delete_intarrarr__::operator_index(
                        LvalueRef::bind(&raw const (*this).parent),
                        (i as usize),
                    ))
                    .as_ptr() as *mut i32)) = i;
                    (*((std_unique_ptr_intarrarr__std_default_delete_intarrarr__::operator_index(
                        LvalueRef::bind(&raw const (*this).rank),
                        (i as usize),
                    ))
                    .as_ptr() as *mut i32)) = 1;
                }
                i.postfix_inc();
            }
        }
    }
    pub unsafe fn find(this: LvalueRef<Self>, mut x: i32) -> i32 {
        let this = (this.as_ptr() as *mut DisjointSet);
        if ((*((std_unique_ptr_intarrarr__std_default_delete_intarrarr__::operator_index(
            LvalueRef::bind(&raw const (*this).parent),
            (x as usize),
        ))
        .as_ptr() as *mut i32))
            != (x))
        {
            (*((std_unique_ptr_intarrarr__std_default_delete_intarrarr__::operator_index(
                LvalueRef::bind(&raw const (*this).parent),
                (x as usize),
            ))
            .as_ptr() as *mut i32)) = ({
                let _x: i32 =
                    (*((std_unique_ptr_intarrarr__std_default_delete_intarrarr__::operator_index(
                        LvalueRef::bind(&raw const (*this).parent),
                        (x as usize),
                    ))
                    .as_ptr() as *mut i32));
                DisjointSet::find(LvalueRef::bind(this), _x)
            });
        }
        return (*((std_unique_ptr_intarrarr__std_default_delete_intarrarr__::operator_index(
            LvalueRef::bind(&raw const (*this).parent),
            (x as usize),
        ))
        .as_ptr() as *mut i32));
    }
    pub unsafe fn merge(this: LvalueRef<Self>, mut x: i32, mut y: i32) {
        let this = (this.as_ptr() as *mut DisjointSet);
        let mut xset: i32 = DisjointSet::find(LvalueRef::bind(this), x);
        let mut yset: i32 = DisjointSet::find(LvalueRef::bind(this), y);
        if ((xset) == (yset)) {
            return;
        }
        if ((*((std_unique_ptr_intarrarr__std_default_delete_intarrarr__::operator_index(
            LvalueRef::bind(&raw const (*this).rank),
            (xset as usize),
        ))
        .as_ptr() as *mut i32))
            < (*((std_unique_ptr_intarrarr__std_default_delete_intarrarr__::operator_index(
                LvalueRef::bind(&raw const (*this).rank),
                (yset as usize),
            ))
            .as_ptr() as *mut i32)))
        {
            (*((std_unique_ptr_intarrarr__std_default_delete_intarrarr__::operator_index(
                LvalueRef::bind(&raw const (*this).parent),
                (xset as usize),
            ))
            .as_ptr() as *mut i32)) = yset;
        } else if ((*((std_unique_ptr_intarrarr__std_default_delete_intarrarr__::operator_index(
            LvalueRef::bind(&raw const (*this).rank),
            (xset as usize),
        ))
        .as_ptr() as *mut i32))
            > (*((std_unique_ptr_intarrarr__std_default_delete_intarrarr__::operator_index(
                LvalueRef::bind(&raw const (*this).rank),
                (yset as usize),
            ))
            .as_ptr() as *mut i32)))
        {
            (*((std_unique_ptr_intarrarr__std_default_delete_intarrarr__::operator_index(
                LvalueRef::bind(&raw const (*this).parent),
                (yset as usize),
            ))
            .as_ptr() as *mut i32)) = xset;
        } else {
            (*((std_unique_ptr_intarrarr__std_default_delete_intarrarr__::operator_index(
                LvalueRef::bind(&raw const (*this).parent),
                (yset as usize),
            ))
            .as_ptr() as *mut i32)) = xset;
            (*((std_unique_ptr_intarrarr__std_default_delete_intarrarr__::operator_index(
                LvalueRef::bind(&raw const (*this).rank),
                (xset as usize),
            ))
            .as_ptr() as *mut i32)) =
                ((*((std_unique_ptr_intarrarr__std_default_delete_intarrarr__::operator_index(
                    LvalueRef::bind(&raw const (*this).rank),
                    (xset as usize),
                ))
                .as_ptr() as *mut i32))
                    + (1));
        }
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<DisjointSet>) {
        let _a0 = (_a0.as_ptr() as *mut DisjointSet);
        std_unique_ptr_intarrarr__std_default_delete_intarrarr__::constructor_6(
            &raw mut (*this).rank,
            RvalueRef::bind(&mut (*_a0).rank),
        );
        std_unique_ptr_intarrarr__std_default_delete_intarrarr__::constructor_6(
            &raw mut (*this).parent,
            RvalueRef::bind(&mut (*_a0).parent),
        );
        (&raw mut (*this).n).write((*_a0).n);
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        std_unique_ptr_intarrarr__std_default_delete_intarrarr__::constructor_1_1(
            &raw mut (*this).rank,
        );
        std_unique_ptr_intarrarr__std_default_delete_intarrarr__::constructor_1_1(
            &raw mut (*this).parent,
        );
        (&raw mut (*this).n).write(0_i32);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
pub struct Graph {
    pub edges: std_unique_ptr_Edgearrarr__std_default_delete_Edgearrarr__,
    pub V: i32,
    pub E: i32,
}
impl Graph {
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<Graph>) {
        let _a0 = (_a0.as_ptr() as *mut Graph);
        std_unique_ptr_Edgearrarr__std_default_delete_Edgearrarr__::constructor_6(
            &raw mut (*this).edges,
            RvalueRef::bind(&mut (*_a0).edges),
        );
        (&raw mut (*this).V).write((*_a0).V);
        (&raw mut (*this).E).write((*_a0).E);
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        std_unique_ptr_Edgearrarr__std_default_delete_Edgearrarr__::constructor_1_1(
            &raw mut (*this).edges,
        );
        (&raw mut (*this).V).write(0_i32);
        (&raw mut (*this).E).write(0_i32);
    }
}
pub unsafe fn MSTKruskal_4(graph: LvalueRef<Graph>) -> f64 {
    let graph = (graph.as_ptr() as *mut Graph);
    ({
        let _arr: *mut std_unique_ptr_Edgearrarr__std_default_delete_Edgearrarr__ =
            &mut (*graph).edges;
        let _end: i32 = (((*graph).E) - (1));
        quicksort_3(LvalueRef::bind(_arr), 0, _end)
    });
    object!(set, (DisjointSet), |set| {
        make_unique_0(&raw mut (*set).rank, ((*graph).V as usize));
        make_unique_0(&raw mut (*set).parent, ((*graph).V as usize));
        (&raw mut (*set).n).write((*graph).V);
    });
    DisjointSet::makeSet(LvalueRef::bind(&raw mut set));
    let mut total_weight: f64 = 0_f64;
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < ((*graph).E)) {
            'for_body: {
                let mut x: i32 =
                    (*((std_unique_ptr_Edgearrarr__std_default_delete_Edgearrarr__::operator_index(
                        LvalueRef::bind(&raw const (*graph).edges),
                        (i as usize),
                    ))
                    .as_ptr() as *mut Edge))
                        .u;
                let mut y: i32 =
                    (*((std_unique_ptr_Edgearrarr__std_default_delete_Edgearrarr__::operator_index(
                        LvalueRef::bind(&raw const (*graph).edges),
                        (i as usize),
                    ))
                    .as_ptr() as *mut Edge))
                        .v;
                let mut w: f64 =
                    (*((std_unique_ptr_Edgearrarr__std_default_delete_Edgearrarr__::operator_index(
                        LvalueRef::bind(&raw const (*graph).edges),
                        (i as usize),
                    ))
                    .as_ptr() as *mut Edge))
                        .weight;
                if ((DisjointSet::find(LvalueRef::bind(&raw mut set), x))
                    != (DisjointSet::find(LvalueRef::bind(&raw mut set), y)))
                {
                    DisjointSet::merge(LvalueRef::bind(&raw mut set), x, y);
                    total_weight += w;
                }
            }
            i.prefix_inc();
        }
    }
    return total_weight;
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut V: i32 = 4;
    let mut E: i32 = 5;
    object!(graph, (Graph), |graph| {
        make_unique_1(&raw mut (*graph).edges, (E as usize));
        (&raw mut (*graph).V).write(V);
        (&raw mut (*graph).E).write(E);
    });
    (*((std_unique_ptr_Edgearrarr__std_default_delete_Edgearrarr__::operator_index(
        LvalueRef::bind(&raw const graph.edges),
        0_usize,
    ))
    .as_ptr() as *mut Edge)) = Edge {
        u: 0,
        v: 1,
        weight: 10_f64,
    };
    (*((std_unique_ptr_Edgearrarr__std_default_delete_Edgearrarr__::operator_index(
        LvalueRef::bind(&raw const graph.edges),
        1_usize,
    ))
    .as_ptr() as *mut Edge)) = Edge {
        u: 1,
        v: 3,
        weight: 15_f64,
    };
    (*((std_unique_ptr_Edgearrarr__std_default_delete_Edgearrarr__::operator_index(
        LvalueRef::bind(&raw const graph.edges),
        2_usize,
    ))
    .as_ptr() as *mut Edge)) = Edge {
        u: 2,
        v: 3,
        weight: 4_f64,
    };
    (*((std_unique_ptr_Edgearrarr__std_default_delete_Edgearrarr__::operator_index(
        LvalueRef::bind(&raw const graph.edges),
        3_usize,
    ))
    .as_ptr() as *mut Edge)) = Edge {
        u: 2,
        v: 0,
        weight: 6_f64,
    };
    (*((std_unique_ptr_Edgearrarr__std_default_delete_Edgearrarr__::operator_index(
        LvalueRef::bind(&raw const graph.edges),
        4_usize,
    ))
    .as_ptr() as *mut Edge)) = Edge {
        u: 0,
        v: 3,
        weight: 5_f64,
    };
    let mut total_weight: f64 = MSTKruskal_4(LvalueRef::bind(&mut graph));
    assert!(((total_weight) == (19_f64)));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
