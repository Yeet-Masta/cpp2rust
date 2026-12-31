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
pub struct std_integer_sequence_unsigned_long__0__1_ {
    __empty: u8,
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
pub unsafe fn cmp_equal_0(mut t_: i32, mut u_: i32) -> bool {
    const _: () = assert!(true, "__is_standard_integer<_Tp>::value");;
    const _: () = assert!(true, "__is_standard_integer<_Up>::value");;
    {
        return ((t_) == (u_));
    }
    panic!("ub: non-void function does not return a value")
}
pub static mut dynamic_extent_1: libcc2rs::LazyStatic<usize> =
    libcc2rs::LazyStatic::new(|| unsafe { (-1_i32 as usize) });
impl std_extents_unsigned_long__18446744073709551615__18446744073709551615_ {
    pub unsafe fn constructor_2_1(this: *mut Self, mut sizes_0: i32, mut sizes_1: i32) {
        (&raw mut (*this).dynamic_).write([0; 2]);
        let mut all: [u64; 2] = [((sizes_0) as u64), ((sizes_1) as u64)];
        std_extents_unsigned_long__18446744073709551615__18446744073709551615_::__set_13_2_unsigned_longarr2arr ( LvalueRef::bind(this ) , & all , ) ;
    }
}
impl std_extents_unsigned_long__18446744073709551615__18446744073709551615_ {
    pub unsafe fn constructor_2_2(this: *mut Self, mut sizes_0: u64, mut sizes_1: u64) {
        (&raw mut (*this).dynamic_).write([0; 2]);
        let mut all: [u64; 2] = [((sizes_0) as u64), ((sizes_1) as u64)];
        std_extents_unsigned_long__18446744073709551615__18446744073709551615_::__set_13_2_unsigned_longarr2arr ( LvalueRef::bind(this ) , & all , ) ;
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_extents_unsigned_long__18446744073709551615__18446744073709551615_ {
    dynamic_: [u64; 2],
}
impl std_extents_unsigned_long__18446744073709551615__18446744073709551615_ {
    pub unsafe fn rank() -> usize {
        return 2;
    }
    pub unsafe fn rank_dynamic() -> usize {
        return ( ( ( ( ( ( ( 18446744073709551615_u64 as usize ) ) == ( (18446744073709551615 as usize ) ) ) ) as usize ) as usize ) ) . wrapping_add ( ( ( ( ( ( ( ( ( 18446744073709551615_u64 as usize ) ) == ( (18446744073709551615 as usize ) ) ) ) as usize ) as usize ) ) . wrapping_add ( 0_usize ) as usize ) ) ;
    }
    pub unsafe fn static_extent(mut r: usize) -> usize {
        let mut all: [usize; 3] = [
            (18446744073709551615_u64 as usize),
            (18446744073709551615_u64 as usize),
            0_usize,
        ];
        return all[(r)];
    }
    pub unsafe fn extent(this: LvalueRef<Const<Self>>, mut r: usize) -> u64 {
        let this = (this.as_ptr()
            as *const std_extents_unsigned_long__18446744073709551615__18446744073709551615_);
        let mut known: usize =
            std_extents_unsigned_long__18446744073709551615__18446744073709551615_::static_extent(
                r,
            );
        if ((known) != (18446744073709551615 as usize)) {
            return (known as u64);
        }
        return ( * this ) . dynamic_ [ ( std_extents_unsigned_long__18446744073709551615__18446744073709551615_::__dynamic_before ( r , ) ) ] ;
    }
    pub unsafe fn __before(this: LvalueRef<Const<Self>>, mut r: usize) -> usize {
        let this = (this.as_ptr()
            as *const std_extents_unsigned_long__18446744073709551615__18446744073709551615_);
        let mut product: usize = 1_usize;
        {
            let mut i: usize = 0_usize;
            'loop_: while ((i) < (r)) {
                'for_body: {
                    product = ( product ) . wrapping_mul ( ( std_extents_unsigned_long__18446744073709551615__18446744073709551615_::extent ( LvalueRef::bind(this ) , i , ) as usize ) ) ;
                }
                i.prefix_inc();
            }
        }
        return product;
    }
    pub unsafe fn __after(this: LvalueRef<Const<Self>>, mut r: usize) -> usize {
        let this = (this.as_ptr()
            as *const std_extents_unsigned_long__18446744073709551615__18446744073709551615_);
        let mut product: usize = 1_usize;
        {
            let mut i: usize = (r).wrapping_add(1_usize);
            'loop_: while ((i)
                < (std_extents_unsigned_long__18446744073709551615__18446744073709551615_::rank()))
            {
                'for_body: {
                    product = ( product ) . wrapping_mul ( ( std_extents_unsigned_long__18446744073709551615__18446744073709551615_::extent ( LvalueRef::bind(this ) , i , ) as usize ) ) ;
                }
                i.prefix_inc();
            }
        }
        return product;
    }
    unsafe fn __dynamic_before(mut r: usize) -> usize {
        let mut all: [usize; 3] = [
            (18446744073709551615_u64 as usize),
            (18446744073709551615_u64 as usize),
            0_usize,
        ];
        let mut count: usize = 0_usize;
        {
            let mut i: usize = 0_usize;
            'loop_: while ((i) < (r)) {
                'for_body: {
                    if ((all[(i)]) == (18446744073709551615 as usize)) {
                        count.prefix_inc();
                    }
                }
                i.prefix_inc();
            }
        }
        return count;
    }
    unsafe fn __set_13_2_unsigned_longarr2arr(this: LvalueRef<Self>, sizes: *const [u64; 2]) {
        let this = (this.as_ptr()
            as *mut std_extents_unsigned_long__18446744073709551615__18446744073709551615_);
        {
            let mut r: usize = 0_usize;
            'loop_: while ((r)
                < (std_extents_unsigned_long__18446744073709551615__18446744073709551615_::rank()))
            {
                'for_body: {
                    if ( ( std_extents_unsigned_long__18446744073709551615__18446744073709551615_::static_extent ( r , ) ) == ( (18446744073709551615 as usize ) ) ) { let mut position : usize = std_extents_unsigned_long__18446744073709551615__18446744073709551615_::__dynamic_before ( r , ) ;
;
;
( * this ) . dynamic_ [ ( position ) ] = ( ( * sizes ) [ ( if ( ( ( 2_u64 as usize ) ) == ( std_extents_unsigned_long__18446744073709551615__18446744073709551615_::rank ( ) ) ) { r } else { position } ) ] as u64 ) ;
}
                }
                r.prefix_inc();
            }
        }
    }
}
impl std_extents_int__3__18446744073709551615_ {
    pub unsafe fn constructor_2_1(this: *mut Self, mut sizes: i32) {
        (&raw mut (*this).dynamic_).write([0; 1]);
        let mut all: [i32; 1] = [((sizes) as i32)];
        std_extents_int__3__18446744073709551615_::__set_13_1_intarr1arr(
            LvalueRef::bind(this),
            &all,
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_extents_int__3__18446744073709551615_ {
    dynamic_: [i32; 1],
}
impl std_extents_int__3__18446744073709551615_ {
    pub unsafe fn rank() -> usize {
        return 2;
    }
    pub unsafe fn rank_dynamic() -> usize {
        return ((((3_u64 as usize) == (18446744073709551615 as usize)) as usize) as usize)
            .wrapping_add(
                (((((18446744073709551615_u64 as usize) == (18446744073709551615 as usize))
                    as usize) as usize)
                    .wrapping_add(0_usize) as usize),
            );
    }
    pub unsafe fn static_extent(mut r: usize) -> usize {
        let mut all: [usize; 3] = [
            (3_u64 as usize),
            (18446744073709551615_u64 as usize),
            0_usize,
        ];
        return all[(r)];
    }
    pub unsafe fn extent(this: LvalueRef<Const<Self>>, mut r: usize) -> i32 {
        let this = (this.as_ptr() as *const std_extents_int__3__18446744073709551615_);
        let mut known: usize = std_extents_int__3__18446744073709551615_::static_extent(r);
        if ((known) != (18446744073709551615 as usize)) {
            return (known as i32);
        }
        return (*this).dynamic_[(std_extents_int__3__18446744073709551615_::__dynamic_before(r))];
    }
    pub unsafe fn __before(this: LvalueRef<Const<Self>>, mut r: usize) -> usize {
        let this = (this.as_ptr() as *const std_extents_int__3__18446744073709551615_);
        let mut product: usize = 1_usize;
        {
            let mut i: usize = 0_usize;
            'loop_: while ((i) < (r)) {
                'for_body: {
                    product = (product).wrapping_mul(
                        (std_extents_int__3__18446744073709551615_::extent(LvalueRef::bind(this), i)
                            as usize),
                    );
                }
                i.prefix_inc();
            }
        }
        return product;
    }
    pub unsafe fn __after(this: LvalueRef<Const<Self>>, mut r: usize) -> usize {
        let this = (this.as_ptr() as *const std_extents_int__3__18446744073709551615_);
        let mut product: usize = 1_usize;
        {
            let mut i: usize = (r).wrapping_add(1_usize);
            'loop_: while ((i) < (std_extents_int__3__18446744073709551615_::rank())) {
                'for_body: {
                    product = (product).wrapping_mul(
                        (std_extents_int__3__18446744073709551615_::extent(LvalueRef::bind(this), i)
                            as usize),
                    );
                }
                i.prefix_inc();
            }
        }
        return product;
    }
    unsafe fn __dynamic_before(mut r: usize) -> usize {
        let mut all: [usize; 3] = [
            (3_u64 as usize),
            (18446744073709551615_u64 as usize),
            0_usize,
        ];
        let mut count: usize = 0_usize;
        {
            let mut i: usize = 0_usize;
            'loop_: while ((i) < (r)) {
                'for_body: {
                    if ((all[(i)]) == (18446744073709551615 as usize)) {
                        count.prefix_inc();
                    }
                }
                i.prefix_inc();
            }
        }
        return count;
    }
    unsafe fn __set_13_1_intarr1arr(this: LvalueRef<Self>, sizes: *const [i32; 1]) {
        let this = (this.as_ptr() as *mut std_extents_int__3__18446744073709551615_);
        {
            let mut r: usize = 0_usize;
            'loop_: while ((r) < (std_extents_int__3__18446744073709551615_::rank())) {
                'for_body: {
                    if ((std_extents_int__3__18446744073709551615_::static_extent(r))
                        == (18446744073709551615 as usize))
                    {
                        let mut position: usize =
                            std_extents_int__3__18446744073709551615_::__dynamic_before(r);
                        (*this).dynamic_[(position)] = ((*sizes)[(if ((1_u64 as usize)
                            == (std_extents_int__3__18446744073709551615_::rank()))
                        {
                            r
                        } else {
                            position
                        })] as i32);
                    }
                }
                r.prefix_inc();
            }
        }
    }
}
impl std_extents_int__18446744073709551615__18446744073709551615_ {
    pub unsafe fn constructor_2_1(this: *mut Self, mut sizes_0: i32, mut sizes_1: i32) {
        (&raw mut (*this).dynamic_).write([0; 2]);
        let mut all: [i32; 2] = [((sizes_0) as i32), ((sizes_1) as i32)];
        std_extents_int__18446744073709551615__18446744073709551615_::__set_13_2_intarr2arr(
            LvalueRef::bind(this),
            &all,
        );
    }
}
impl std_extents_int__18446744073709551615__18446744073709551615_ {
    pub unsafe fn constructor_5_2(
        this: *mut Self,
        other: LvalueRef<Const<std_extents_int__3__18446744073709551615_>>,
    ) {
        let other = (other.as_ptr() as *const std_extents_int__3__18446744073709551615_);
        (&raw mut (*this).dynamic_).write([0; 2]);
        {
            let mut r: usize = 0_usize;
            'loop_: while ((r)
                < (std_extents_int__18446744073709551615__18446744073709551615_::rank()))
            {
                'for_body: {
                    if ( ( std_extents_int__18446744073709551615__18446744073709551615_::static_extent ( r , ) ) == ( (18446744073709551615 as usize ) ) ) { ( * this ) . dynamic_ [ ( std_extents_int__18446744073709551615__18446744073709551615_::__dynamic_before ( r , ) ) ] = ( std_extents_int__3__18446744073709551615_::extent ( LvalueRef::bind(&raw const ( * other ) ) , r , ) as i32 ) ;
}
                }
                r.prefix_inc();
            }
        }
    }
}
pub unsafe fn operator_eq_2(
    a: LvalueRef<Const<std_extents_int__18446744073709551615__18446744073709551615_>>,
    b: LvalueRef<Const<std_extents_int__3__18446744073709551615_>>,
) -> bool {
    let a = (a.as_ptr() as *const std_extents_int__18446744073709551615__18446744073709551615_);
    let b = (b.as_ptr() as *const std_extents_int__3__18446744073709551615_);
    {
        {
            let mut r: usize = 0_usize;
            'loop_: while ((r)
                < (std_extents_int__18446744073709551615__18446744073709551615_::rank()))
            {
                'for_body: {
                    if !({
                        let _t_: i32 =
                            std_extents_int__18446744073709551615__18446744073709551615_::extent(
                                LvalueRef::bind(&raw const (*a)),
                                r,
                            );
                        let _u_: i32 = std_extents_int__3__18446744073709551615_::extent(
                            LvalueRef::bind(&raw const (*b)),
                            r,
                        );
                        cmp_equal_0(_t_, _u_)
                    }) {
                        return false;
                    }
                }
                r.prefix_inc();
            }
        }
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_extents_int__18446744073709551615__18446744073709551615_ {
    dynamic_: [i32; 2],
}
impl std_extents_int__18446744073709551615__18446744073709551615_ {
    pub unsafe fn rank() -> usize {
        return 2;
    }
    pub unsafe fn rank_dynamic() -> usize {
        return ( ( ( ( ( ( ( 18446744073709551615_u64 as usize ) ) == ( (18446744073709551615 as usize ) ) ) ) as usize ) as usize ) ) . wrapping_add ( ( ( ( ( ( ( ( ( 18446744073709551615_u64 as usize ) ) == ( (18446744073709551615 as usize ) ) ) ) as usize ) as usize ) ) . wrapping_add ( 0_usize ) as usize ) ) ;
    }
    pub unsafe fn static_extent(mut r: usize) -> usize {
        let mut all: [usize; 3] = [
            (18446744073709551615_u64 as usize),
            (18446744073709551615_u64 as usize),
            0_usize,
        ];
        return all[(r)];
    }
    pub unsafe fn extent(this: LvalueRef<Const<Self>>, mut r: usize) -> i32 {
        let this =
            (this.as_ptr() as *const std_extents_int__18446744073709551615__18446744073709551615_);
        let mut known: usize =
            std_extents_int__18446744073709551615__18446744073709551615_::static_extent(r);
        if ((known) != (18446744073709551615 as usize)) {
            return (known as i32);
        }
        return (*this).dynamic_
            [(std_extents_int__18446744073709551615__18446744073709551615_::__dynamic_before(r))];
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn __before(this: LvalueRef<Const<Self>>, mut r: usize) -> usize {
        let this =
            (this.as_ptr() as *const std_extents_int__18446744073709551615__18446744073709551615_);
        let mut product: usize = 1_usize;
        {
            let mut i: usize = 0_usize;
            'loop_: while ((i) < (r)) {
                'for_body: {
                    product = (product).wrapping_mul(
                        (std_extents_int__18446744073709551615__18446744073709551615_::extent(
                            LvalueRef::bind(this),
                            i,
                        ) as usize),
                    );
                }
                i.prefix_inc();
            }
        }
        return product;
    }
    unsafe fn __dynamic_before(mut r: usize) -> usize {
        let mut all: [usize; 3] = [
            (18446744073709551615_u64 as usize),
            (18446744073709551615_u64 as usize),
            0_usize,
        ];
        let mut count: usize = 0_usize;
        {
            let mut i: usize = 0_usize;
            'loop_: while ((i) < (r)) {
                'for_body: {
                    if ((all[(i)]) == (18446744073709551615 as usize)) {
                        count.prefix_inc();
                    }
                }
                i.prefix_inc();
            }
        }
        return count;
    }
    unsafe fn __set_13_2_intarr2arr(this: LvalueRef<Self>, sizes: *const [i32; 2]) {
        let this =
            (this.as_ptr() as *mut std_extents_int__18446744073709551615__18446744073709551615_);
        {
            let mut r: usize = 0_usize;
            'loop_: while ((r)
                < (std_extents_int__18446744073709551615__18446744073709551615_::rank()))
            {
                'for_body: {
                    if ( ( std_extents_int__18446744073709551615__18446744073709551615_::static_extent ( r , ) ) == ( (18446744073709551615 as usize ) ) ) { let mut position : usize = std_extents_int__18446744073709551615__18446744073709551615_::__dynamic_before ( r , ) ;
;
;
( * this ) . dynamic_ [ ( position ) ] = ( ( * sizes ) [ ( if ( ( ( 2_u64 as usize ) ) == ( std_extents_int__18446744073709551615__18446744073709551615_::rank ( ) ) ) { r } else { position } ) ] as i32 ) ;
}
                }
                r.prefix_inc();
            }
        }
    }
}
impl Default for std_extents_int__18446744073709551615__18446744073709551615_ {
    fn default() -> Self {
        unsafe { std_extents_int__18446744073709551615__18446744073709551615_ { dynamic_: [0; 2] } }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_extents_int__2__2_ {
    dynamic_: [i32; 1],
}
impl std_extents_int__2__2_ {
    pub unsafe fn rank() -> usize {
        return 2;
    }
    pub unsafe fn rank_dynamic() -> usize {
        return ((((2_u64 as usize) == (18446744073709551615 as usize)) as usize) as usize)
            .wrapping_add(
                (((((2_u64 as usize) == (18446744073709551615 as usize)) as usize) as usize)
                    .wrapping_add(0_usize) as usize),
            );
    }
    pub unsafe fn static_extent(mut r: usize) -> usize {
        let mut all: [usize; 3] = [(2_u64 as usize), (2_u64 as usize), 0_usize];
        return all[(r)];
    }
    pub unsafe fn extent(this: LvalueRef<Const<Self>>, mut r: usize) -> i32 {
        let this = (this.as_ptr() as *const std_extents_int__2__2_);
        let mut known: usize = std_extents_int__2__2_::static_extent(r);
        if ((known) != (18446744073709551615 as usize)) {
            return (known as i32);
        }
        return (*this).dynamic_[(std_extents_int__2__2_::__dynamic_before(r))];
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn __before(this: LvalueRef<Const<Self>>, mut r: usize) -> usize {
        let this = (this.as_ptr() as *const std_extents_int__2__2_);
        let mut product: usize = 1_usize;
        {
            let mut i: usize = 0_usize;
            'loop_: while ((i) < (r)) {
                'for_body: {
                    product = (product).wrapping_mul(
                        (std_extents_int__2__2_::extent(LvalueRef::bind(this), i) as usize),
                    );
                }
                i.prefix_inc();
            }
        }
        return product;
    }
    unsafe fn __dynamic_before(mut r: usize) -> usize {
        let mut all: [usize; 3] = [(2_u64 as usize), (2_u64 as usize), 0_usize];
        let mut count: usize = 0_usize;
        {
            let mut i: usize = 0_usize;
            'loop_: while ((i) < (r)) {
                'for_body: {
                    if ((all[(i)]) == (18446744073709551615 as usize)) {
                        count.prefix_inc();
                    }
                }
                i.prefix_inc();
            }
        }
        return count;
    }
}
impl Default for std_extents_int__2__2_ {
    fn default() -> Self {
        unsafe { std_extents_int__2__2_ { dynamic_: [0; 1] } }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_extents_unsigned_long__5_ {
    dynamic_: [u64; 1],
}
impl std_extents_unsigned_long__5_ {
    pub unsafe fn rank() -> usize {
        return 1;
    }
    pub unsafe fn rank_dynamic() -> usize {
        return ((((5_u64 as usize) == (18446744073709551615 as usize)) as usize) as usize)
            .wrapping_add(0_usize);
    }
    pub unsafe fn static_extent(mut r: usize) -> usize {
        let mut all: [usize; 2] = [(5_u64 as usize), 0_usize];
        return all[(r)];
    }
    pub unsafe fn extent(this: LvalueRef<Const<Self>>, mut r: usize) -> u64 {
        let this = (this.as_ptr() as *const std_extents_unsigned_long__5_);
        let mut known: usize = std_extents_unsigned_long__5_::static_extent(r);
        if ((known) != (18446744073709551615 as usize)) {
            return (known as u64);
        }
        return (*this).dynamic_[(std_extents_unsigned_long__5_::__dynamic_before(r))];
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    unsafe fn __dynamic_before(mut r: usize) -> usize {
        let mut all: [usize; 2] = [(5_u64 as usize), 0_usize];
        let mut count: usize = 0_usize;
        {
            let mut i: usize = 0_usize;
            'loop_: while ((i) < (r)) {
                'for_body: {
                    if ((all[(i)]) == (18446744073709551615 as usize)) {
                        count.prefix_inc();
                    }
                }
                i.prefix_inc();
            }
        }
        return count;
    }
}
impl Default for std_extents_unsigned_long__5_ {
    fn default() -> Self {
        unsafe { std_extents_unsigned_long__5_ { dynamic_: [0; 1] } }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_extents_int__2__3__4_ {
    dynamic_: [i32; 1],
}
impl std_extents_int__2__3__4_ {
    pub unsafe fn rank() -> usize {
        return 3;
    }
    pub unsafe fn rank_dynamic() -> usize {
        return ((((2_u64 as usize) == (18446744073709551615 as usize)) as usize) as usize)
            .wrapping_add(
                (((((3_u64 as usize) == (18446744073709551615 as usize)) as usize) as usize)
                    .wrapping_add(
                        (((((4_u64 as usize) == (18446744073709551615 as usize)) as usize) as usize)
                            .wrapping_add(0_usize) as usize),
                    ) as usize),
            );
    }
    pub unsafe fn static_extent(mut r: usize) -> usize {
        let mut all: [usize; 4] = [
            (2_u64 as usize),
            (3_u64 as usize),
            (4_u64 as usize),
            0_usize,
        ];
        return all[(r)];
    }
    pub unsafe fn extent(this: LvalueRef<Const<Self>>, mut r: usize) -> i32 {
        let this = (this.as_ptr() as *const std_extents_int__2__3__4_);
        let mut known: usize = std_extents_int__2__3__4_::static_extent(r);
        if ((known) != (18446744073709551615 as usize)) {
            return (known as i32);
        }
        return (*this).dynamic_[(std_extents_int__2__3__4_::__dynamic_before(r))];
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn __after(this: LvalueRef<Const<Self>>, mut r: usize) -> usize {
        let this = (this.as_ptr() as *const std_extents_int__2__3__4_);
        let mut product: usize = 1_usize;
        {
            let mut i: usize = (r).wrapping_add(1_usize);
            'loop_: while ((i) < (std_extents_int__2__3__4_::rank())) {
                'for_body: {
                    product = (product).wrapping_mul(
                        (std_extents_int__2__3__4_::extent(LvalueRef::bind(this), i) as usize),
                    );
                }
                i.prefix_inc();
            }
        }
        return product;
    }
    unsafe fn __dynamic_before(mut r: usize) -> usize {
        let mut all: [usize; 4] = [
            (2_u64 as usize),
            (3_u64 as usize),
            (4_u64 as usize),
            0_usize,
        ];
        let mut count: usize = 0_usize;
        {
            let mut i: usize = 0_usize;
            'loop_: while ((i) < (r)) {
                'for_body: {
                    if ((all[(i)]) == (18446744073709551615 as usize)) {
                        count.prefix_inc();
                    }
                }
                i.prefix_inc();
            }
        }
        return count;
    }
}
impl Default for std_extents_int__2__3__4_ {
    fn default() -> Self {
        unsafe { std_extents_int__2__3__4_ { dynamic_: [0; 1] } }
    }
}
impl std_extents_int__2__18446744073709551615_ {
    pub unsafe fn constructor_2_1(this: *mut Self, mut sizes: i32) {
        (&raw mut (*this).dynamic_).write([0; 1]);
        let mut all: [i32; 1] = [((sizes) as i32)];
        std_extents_int__2__18446744073709551615_::__set_13_1_intarr1arr(
            LvalueRef::bind(this),
            &all,
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_extents_int__2__18446744073709551615_ {
    dynamic_: [i32; 1],
}
impl std_extents_int__2__18446744073709551615_ {
    pub unsafe fn rank() -> usize {
        return 2;
    }
    pub unsafe fn rank_dynamic() -> usize {
        return ((((2_u64 as usize) == (18446744073709551615 as usize)) as usize) as usize)
            .wrapping_add(
                (((((18446744073709551615_u64 as usize) == (18446744073709551615 as usize))
                    as usize) as usize)
                    .wrapping_add(0_usize) as usize),
            );
    }
    pub unsafe fn static_extent(mut r: usize) -> usize {
        let mut all: [usize; 3] = [
            (2_u64 as usize),
            (18446744073709551615_u64 as usize),
            0_usize,
        ];
        return all[(r)];
    }
    pub unsafe fn extent(this: LvalueRef<Const<Self>>, mut r: usize) -> i32 {
        let this = (this.as_ptr() as *const std_extents_int__2__18446744073709551615_);
        let mut known: usize = std_extents_int__2__18446744073709551615_::static_extent(r);
        if ((known) != (18446744073709551615 as usize)) {
            return (known as i32);
        }
        return (*this).dynamic_[(std_extents_int__2__18446744073709551615_::__dynamic_before(r))];
    }
    unsafe fn __dynamic_before(mut r: usize) -> usize {
        let mut all: [usize; 3] = [
            (2_u64 as usize),
            (18446744073709551615_u64 as usize),
            0_usize,
        ];
        let mut count: usize = 0_usize;
        {
            let mut i: usize = 0_usize;
            'loop_: while ((i) < (r)) {
                'for_body: {
                    if ((all[(i)]) == (18446744073709551615 as usize)) {
                        count.prefix_inc();
                    }
                }
                i.prefix_inc();
            }
        }
        return count;
    }
    unsafe fn __set_13_1_intarr1arr(this: LvalueRef<Self>, sizes: *const [i32; 1]) {
        let this = (this.as_ptr() as *mut std_extents_int__2__18446744073709551615_);
        {
            let mut r: usize = 0_usize;
            'loop_: while ((r) < (std_extents_int__2__18446744073709551615_::rank())) {
                'for_body: {
                    if ((std_extents_int__2__18446744073709551615_::static_extent(r))
                        == (18446744073709551615 as usize))
                    {
                        let mut position: usize =
                            std_extents_int__2__18446744073709551615_::__dynamic_before(r);
                        (*this).dynamic_[(position)] = ((*sizes)[(if ((1_u64 as usize)
                            == (std_extents_int__2__18446744073709551615_::rank()))
                        {
                            r
                        } else {
                            position
                        })] as i32);
                    }
                }
                r.prefix_inc();
            }
        }
    }
}
pub unsafe fn operator_eq_3(
    a: LvalueRef<Const<std_extents_int__2__7_>>,
    b: LvalueRef<Const<std_extents_int__2__18446744073709551615_>>,
) -> bool {
    let a = (a.as_ptr() as *const std_extents_int__2__7_);
    let b = (b.as_ptr() as *const std_extents_int__2__18446744073709551615_);
    {
        {
            let mut r: usize = 0_usize;
            'loop_: while ((r) < (std_extents_int__2__7_::rank())) {
                'for_body: {
                    if !({
                        let _t_: i32 =
                            std_extents_int__2__7_::extent(LvalueRef::bind(&raw const (*a)), r);
                        let _u_: i32 = std_extents_int__2__18446744073709551615_::extent(
                            LvalueRef::bind(&raw const (*b)),
                            r,
                        );
                        cmp_equal_0(_t_, _u_)
                    }) {
                        return false;
                    }
                }
                r.prefix_inc();
            }
        }
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_extents_int__2__7_ {
    dynamic_: [i32; 1],
}
impl std_extents_int__2__7_ {
    pub unsafe fn rank() -> usize {
        return 2;
    }
    pub unsafe fn rank_dynamic() -> usize {
        return ((((2_u64 as usize) == (18446744073709551615 as usize)) as usize) as usize)
            .wrapping_add(
                (((((7_u64 as usize) == (18446744073709551615 as usize)) as usize) as usize)
                    .wrapping_add(0_usize) as usize),
            );
    }
    pub unsafe fn static_extent(mut r: usize) -> usize {
        let mut all: [usize; 3] = [(2_u64 as usize), (7_u64 as usize), 0_usize];
        return all[(r)];
    }
    pub unsafe fn extent(this: LvalueRef<Const<Self>>, mut r: usize) -> i32 {
        let this = (this.as_ptr() as *const std_extents_int__2__7_);
        let mut known: usize = std_extents_int__2__7_::static_extent(r);
        if ((known) != (18446744073709551615 as usize)) {
            return (known as i32);
        }
        return (*this).dynamic_[(std_extents_int__2__7_::__dynamic_before(r))];
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    unsafe fn __dynamic_before(mut r: usize) -> usize {
        let mut all: [usize; 3] = [(2_u64 as usize), (7_u64 as usize), 0_usize];
        let mut count: usize = 0_usize;
        {
            let mut i: usize = 0_usize;
            'loop_: while ((i) < (r)) {
                'for_body: {
                    if ((all[(i)]) == (18446744073709551615 as usize)) {
                        count.prefix_inc();
                    }
                }
                i.prefix_inc();
            }
        }
        return count;
    }
}
impl Default for std_extents_int__2__7_ {
    fn default() -> Self {
        unsafe { std_extents_int__2__7_ { dynamic_: [0; 1] } }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_extents_int_ {
    dynamic_: [i32; 1],
}
impl std_extents_int_ {
    pub unsafe fn rank() -> usize {
        return 0;
    }
    pub unsafe fn rank_dynamic() -> usize {
        return 0_usize;
    }
    pub unsafe fn static_extent(mut r: usize) -> usize {
        let mut all: [usize; 1] = [0_usize];
        return all[(r)];
    }
    pub unsafe fn extent(this: LvalueRef<Const<Self>>, mut r: usize) -> i32 {
        let this = (this.as_ptr() as *const std_extents_int_);
        let mut known: usize = std_extents_int_::static_extent(r);
        if ((known) != (18446744073709551615 as usize)) {
            return (known as i32);
        }
        return (*this).dynamic_[(std_extents_int_::__dynamic_before(r))];
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn __before(this: LvalueRef<Const<Self>>, mut r: usize) -> usize {
        let this = (this.as_ptr() as *const std_extents_int_);
        let mut product: usize = 1_usize;
        {
            let mut i: usize = 0_usize;
            'loop_: while ((i) < (r)) {
                'for_body: {
                    product = (product).wrapping_mul(
                        (std_extents_int_::extent(LvalueRef::bind(this), i) as usize),
                    );
                }
                i.prefix_inc();
            }
        }
        return product;
    }
    unsafe fn __dynamic_before(mut r: usize) -> usize {
        let mut all: [usize; 1] = [0_usize];
        let mut count: usize = 0_usize;
        {
            let mut i: usize = 0_usize;
            'loop_: while ((i) < (r)) {
                'for_body: {
                    if ((all[(i)]) == (18446744073709551615 as usize)) {
                        count.prefix_inc();
                    }
                }
                i.prefix_inc();
            }
        }
        return count;
    }
}
impl Default for std_extents_int_ {
    fn default() -> Self {
        unsafe { std_extents_int_ { dynamic_: [0; 1] } }
    }
}
pub static mut __cpp2rust_static_size_4: libcc2rs::LazyStatic<usize> =
    libcc2rs::LazyStatic::new(|| unsafe { (18446744073709551615 as usize) });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_layout_left_mapping_std_extents_int__18446744073709551615__18446744073709551615__ {
    extents_: std_extents_int__18446744073709551615__18446744073709551615_,
}
impl std_layout_left_mapping_std_extents_int__18446744073709551615__18446744073709551615__ {
    pub unsafe fn constructor_2(
        this: *mut Self,
        e: LvalueRef<Const<std_extents_int__18446744073709551615__18446744073709551615_>>,
    ) {
        let e = (e.as_ptr() as *const std_extents_int__18446744073709551615__18446744073709551615_);
        (&raw mut (*this).extents_).write((*e));
    }
    pub unsafe fn extents(
        this: LvalueRef<Const<Self>>,
    ) -> LvalueRef<Const<std_extents_int__18446744073709551615__18446744073709551615_>> {
        let this = (this.as_ptr() as *const std_layout_left_mapping_std_extents_int__18446744073709551615__18446744073709551615__ );
        return LvalueRef::bind(&(*this).extents_);
    }
    pub unsafe fn is_exhaustive() -> bool {
        return true;
    }
    pub unsafe fn stride(this: LvalueRef<Const<Self>>, mut r: usize) -> i32 {
        let this = (this.as_ptr() as *const std_layout_left_mapping_std_extents_int__18446744073709551615__18446744073709551615__ );
        return (std_extents_int__18446744073709551615__18446744073709551615_::__before(
            LvalueRef::bind(&raw const (*this).extents_),
            r,
        ) as i32);
    }
    pub unsafe fn operator_call_8_int_int(
        this: LvalueRef<Const<Self>>,
        mut indices_0: i32,
        mut indices_1: i32,
    ) -> i32 {
        let this = (this.as_ptr() as *const std_layout_left_mapping_std_extents_int__18446744073709551615__18446744073709551615__ );
        let mut all: [usize; 3] = [
            ((indices_0 as i32) as usize),
            ((indices_1 as i32) as usize),
            0_usize,
        ];
        let mut offset: usize = 0_usize;
        {
            let mut r: usize = std_extents_int__18446744073709551615__18446744073709551615_::rank();
            'loop_: while ((r) > (0_usize)) {
                'for_body: {
                    offset = ((offset).wrapping_mul(
                        (std_extents_int__18446744073709551615__18446744073709551615_::extent(
                            LvalueRef::bind(&raw const (*this).extents_),
                            (r).wrapping_sub(1_usize),
                        ) as usize),
                    ))
                    .wrapping_add(all[((r).wrapping_sub(1_usize))]);
                }
                r.prefix_dec();
            }
        }
        return (offset as i32);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_layout_left_mapping_std_extents_int__2__2__ {
    extents_: std_extents_int__2__2_,
}
impl std_layout_left_mapping_std_extents_int__2__2__ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn extents(
        this: LvalueRef<Const<Self>>,
    ) -> LvalueRef<Const<std_extents_int__2__2_>> {
        let this = (this.as_ptr() as *const std_layout_left_mapping_std_extents_int__2__2__);
        return LvalueRef::bind(&(*this).extents_);
    }
    pub unsafe fn is_exhaustive() -> bool {
        return true;
    }
    pub unsafe fn stride(this: LvalueRef<Const<Self>>, mut r: usize) -> i32 {
        let this = (this.as_ptr() as *const std_layout_left_mapping_std_extents_int__2__2__);
        return (std_extents_int__2__2_::__before(LvalueRef::bind(&raw const (*this).extents_), r)
            as i32);
    }
    pub unsafe fn operator_call_8_int_int(
        this: LvalueRef<Const<Self>>,
        mut indices_0: i32,
        mut indices_1: i32,
    ) -> i32 {
        let this = (this.as_ptr() as *const std_layout_left_mapping_std_extents_int__2__2__);
        let mut all: [usize; 3] = [
            ((indices_0 as i32) as usize),
            ((indices_1 as i32) as usize),
            0_usize,
        ];
        let mut offset: usize = 0_usize;
        {
            let mut r: usize = std_extents_int__2__2_::rank();
            'loop_: while ((r) > (0_usize)) {
                'for_body: {
                    offset = ((offset).wrapping_mul(
                        (std_extents_int__2__2_::extent(
                            LvalueRef::bind(&raw const (*this).extents_),
                            (r).wrapping_sub(1_usize),
                        ) as usize),
                    ))
                    .wrapping_add(all[((r).wrapping_sub(1_usize))]);
                }
                r.prefix_dec();
            }
        }
        return (offset as i32);
    }
}
impl Default for std_layout_left_mapping_std_extents_int__2__2__ {
    fn default() -> Self {
        unsafe {
            std_layout_left_mapping_std_extents_int__2__2__ {
                extents_: <std_extents_int__2__2_>::default(),
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_layout_left {
    __empty: u8,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_layout_right_mapping_std_extents_unsigned_long__18446744073709551615__18446744073709551615__
{
    extents_: std_extents_unsigned_long__18446744073709551615__18446744073709551615_,
}
impl
    std_layout_right_mapping_std_extents_unsigned_long__18446744073709551615__18446744073709551615__
{
    pub unsafe fn constructor_2(
        this: *mut Self,
        e: LvalueRef<Const<std_extents_unsigned_long__18446744073709551615__18446744073709551615_>>,
    ) {
        let e = (e.as_ptr()
            as *const std_extents_unsigned_long__18446744073709551615__18446744073709551615_);
        (&raw mut (*this).extents_).write((*e));
    }
    pub unsafe fn extents(
        this: LvalueRef<Const<Self>>,
    ) -> LvalueRef<Const<std_extents_unsigned_long__18446744073709551615__18446744073709551615_>>
    {
        let this = (this.as_ptr() as *const std_layout_right_mapping_std_extents_unsigned_long__18446744073709551615__18446744073709551615__ );
        return LvalueRef::bind(&(*this).extents_);
    }
    pub unsafe fn is_exhaustive() -> bool {
        return true;
    }
    pub unsafe fn stride(this: LvalueRef<Const<Self>>, mut r: usize) -> u64 {
        let this = (this.as_ptr() as *const std_layout_right_mapping_std_extents_unsigned_long__18446744073709551615__18446744073709551615__ );
        return (std_extents_unsigned_long__18446744073709551615__18446744073709551615_::__after(
            LvalueRef::bind(&raw const (*this).extents_),
            r,
        ) as u64);
    }
    pub unsafe fn operator_call_8_unsigned_long_unsigned_long(
        this: LvalueRef<Const<Self>>,
        mut indices_0: u64,
        mut indices_1: u64,
    ) -> u64 {
        let this = (this.as_ptr() as *const std_layout_right_mapping_std_extents_unsigned_long__18446744073709551615__18446744073709551615__ );
        let mut all: [usize; 3] = [
            ((indices_0 as u64) as usize),
            ((indices_1 as u64) as usize),
            0_usize,
        ];
        let mut offset: usize = 0_usize;
        {
            let mut r: usize = 0_usize;
            'loop_: while ((r)
                < (std_extents_unsigned_long__18446744073709551615__18446744073709551615_::rank()))
            {
                'for_body: {
                    offset = ( ( offset ) . wrapping_mul ( ( std_extents_unsigned_long__18446744073709551615__18446744073709551615_::extent ( LvalueRef::bind(&raw const ( * this ) . extents_ ) , r , ) as usize ) ) ) . wrapping_add ( all [ ( r ) ] ) ;
                }
                r.prefix_inc();
            }
        }
        return (offset as u64);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_layout_right_mapping_std_extents_int__3__18446744073709551615__ {
    extents_: std_extents_int__3__18446744073709551615_,
}
impl std_layout_right_mapping_std_extents_int__3__18446744073709551615__ {
    pub unsafe fn constructor_2(
        this: *mut Self,
        e: LvalueRef<Const<std_extents_int__3__18446744073709551615_>>,
    ) {
        let e = (e.as_ptr() as *const std_extents_int__3__18446744073709551615_);
        (&raw mut (*this).extents_).write((*e));
    }
    pub unsafe fn extents(
        this: LvalueRef<Const<Self>>,
    ) -> LvalueRef<Const<std_extents_int__3__18446744073709551615_>> {
        let this = (this.as_ptr()
            as *const std_layout_right_mapping_std_extents_int__3__18446744073709551615__);
        return LvalueRef::bind(&(*this).extents_);
    }
    pub unsafe fn is_exhaustive() -> bool {
        return true;
    }
    pub unsafe fn stride(this: LvalueRef<Const<Self>>, mut r: usize) -> i32 {
        let this = (this.as_ptr()
            as *const std_layout_right_mapping_std_extents_int__3__18446744073709551615__);
        return (std_extents_int__3__18446744073709551615_::__after(
            LvalueRef::bind(&raw const (*this).extents_),
            r,
        ) as i32);
    }
    pub unsafe fn operator_call_8_int_int(
        this: LvalueRef<Const<Self>>,
        mut indices_0: i32,
        mut indices_1: i32,
    ) -> i32 {
        let this = (this.as_ptr()
            as *const std_layout_right_mapping_std_extents_int__3__18446744073709551615__);
        let mut all: [usize; 3] = [
            ((indices_0 as i32) as usize),
            ((indices_1 as i32) as usize),
            0_usize,
        ];
        let mut offset: usize = 0_usize;
        {
            let mut r: usize = 0_usize;
            'loop_: while ((r) < (std_extents_int__3__18446744073709551615_::rank())) {
                'for_body: {
                    offset = ((offset).wrapping_mul(
                        (std_extents_int__3__18446744073709551615_::extent(
                            LvalueRef::bind(&raw const (*this).extents_),
                            r,
                        ) as usize),
                    ))
                    .wrapping_add(all[(r)]);
                }
                r.prefix_inc();
            }
        }
        return (offset as i32);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_layout_right_mapping_std_extents_unsigned_long__5__ {
    extents_: std_extents_unsigned_long__5_,
}
impl std_layout_right_mapping_std_extents_unsigned_long__5__ {
    pub unsafe fn constructor_2(
        this: *mut Self,
        e: LvalueRef<Const<std_extents_unsigned_long__5_>>,
    ) {
        let e = (e.as_ptr() as *const std_extents_unsigned_long__5_);
        (&raw mut (*this).extents_).write((*e));
    }
    pub unsafe fn extents(
        this: LvalueRef<Const<Self>>,
    ) -> LvalueRef<Const<std_extents_unsigned_long__5_>> {
        let this =
            (this.as_ptr() as *const std_layout_right_mapping_std_extents_unsigned_long__5__);
        return LvalueRef::bind(&(*this).extents_);
    }
    pub unsafe fn operator_call_8_unsigned_long(
        this: LvalueRef<Const<Self>>,
        mut indices: u64,
    ) -> u64 {
        let this =
            (this.as_ptr() as *const std_layout_right_mapping_std_extents_unsigned_long__5__);
        let mut all: [usize; 2] = [((indices as u64) as usize), 0_usize];
        let mut offset: usize = 0_usize;
        {
            let mut r: usize = 0_usize;
            'loop_: while ((r) < (std_extents_unsigned_long__5_::rank())) {
                'for_body: {
                    offset = ((offset).wrapping_mul(
                        (std_extents_unsigned_long__5_::extent(
                            LvalueRef::bind(&raw const (*this).extents_),
                            r,
                        ) as usize),
                    ))
                    .wrapping_add(all[(r)]);
                }
                r.prefix_inc();
            }
        }
        return (offset as u64);
    }
}
impl std_layout_right_mapping_std_extents_int__18446744073709551615__18446744073709551615__ {
    pub unsafe fn constructor_3_1(
        this: *mut Self,
        other: LvalueRef<
            Const<std_layout_right_mapping_std_extents_int__3__18446744073709551615__>,
        >,
    ) {
        let other = (other.as_ptr()
            as *const std_layout_right_mapping_std_extents_int__3__18446744073709551615__);
        std_extents_int__18446744073709551615__18446744073709551615_::constructor_5_2(
            &raw mut (*this).extents_,
            LvalueRef::bind(
                ((std_layout_right_mapping_std_extents_int__3__18446744073709551615__::extents(
                    LvalueRef::bind(&raw const (*other)),
                ))
                .as_ptr() as *const std_extents_int__3__18446744073709551615_),
            ),
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_layout_right_mapping_std_extents_int__18446744073709551615__18446744073709551615__ {
    extents_: std_extents_int__18446744073709551615__18446744073709551615_,
}
impl std_layout_right_mapping_std_extents_int__18446744073709551615__18446744073709551615__ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn extents(
        this: LvalueRef<Const<Self>>,
    ) -> LvalueRef<Const<std_extents_int__18446744073709551615__18446744073709551615_>> {
        let this = (this.as_ptr() as *const std_layout_right_mapping_std_extents_int__18446744073709551615__18446744073709551615__ );
        return LvalueRef::bind(&(*this).extents_);
    }
    pub unsafe fn operator_call_8_int_int(
        this: LvalueRef<Const<Self>>,
        mut indices_0: i32,
        mut indices_1: i32,
    ) -> i32 {
        let this = (this.as_ptr() as *const std_layout_right_mapping_std_extents_int__18446744073709551615__18446744073709551615__ );
        let mut all: [usize; 3] = [
            ((indices_0 as i32) as usize),
            ((indices_1 as i32) as usize),
            0_usize,
        ];
        let mut offset: usize = 0_usize;
        {
            let mut r: usize = 0_usize;
            'loop_: while ((r)
                < (std_extents_int__18446744073709551615__18446744073709551615_::rank()))
            {
                'for_body: {
                    offset = ((offset).wrapping_mul(
                        (std_extents_int__18446744073709551615__18446744073709551615_::extent(
                            LvalueRef::bind(&raw const (*this).extents_),
                            r,
                        ) as usize),
                    ))
                    .wrapping_add(all[(r)]);
                }
                r.prefix_inc();
            }
        }
        return (offset as i32);
    }
}
impl Default
    for std_layout_right_mapping_std_extents_int__18446744073709551615__18446744073709551615__
{
    fn default() -> Self {
        unsafe {
            std_layout_right_mapping_std_extents_int__18446744073709551615__18446744073709551615__ {
                extents_: <std_extents_int__18446744073709551615__18446744073709551615_>::default(),
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_layout_right_mapping_std_extents_int__2__3__4__ {
    extents_: std_extents_int__2__3__4_,
}
impl std_layout_right_mapping_std_extents_int__2__3__4__ {
    pub unsafe fn constructor_2(this: *mut Self, e: LvalueRef<Const<std_extents_int__2__3__4_>>) {
        let e = (e.as_ptr() as *const std_extents_int__2__3__4_);
        (&raw mut (*this).extents_).write((*e));
    }
    pub unsafe fn stride(this: LvalueRef<Const<Self>>, mut r: usize) -> i32 {
        let this = (this.as_ptr() as *const std_layout_right_mapping_std_extents_int__2__3__4__);
        return (std_extents_int__2__3__4_::__after(LvalueRef::bind(&raw const (*this).extents_), r)
            as i32);
    }
    pub unsafe fn operator_call_8_int_int_int(
        this: LvalueRef<Const<Self>>,
        mut indices_0: i32,
        mut indices_1: i32,
        mut indices_2: i32,
    ) -> i32 {
        let this = (this.as_ptr() as *const std_layout_right_mapping_std_extents_int__2__3__4__);
        let mut all: [usize; 4] = [
            ((indices_0 as i32) as usize),
            ((indices_1 as i32) as usize),
            ((indices_2 as i32) as usize),
            0_usize,
        ];
        let mut offset: usize = 0_usize;
        {
            let mut r: usize = 0_usize;
            'loop_: while ((r) < (std_extents_int__2__3__4_::rank())) {
                'for_body: {
                    offset = ((offset).wrapping_mul(
                        (std_extents_int__2__3__4_::extent(
                            LvalueRef::bind(&raw const (*this).extents_),
                            r,
                        ) as usize),
                    ))
                    .wrapping_add(all[(r)]);
                }
                r.prefix_inc();
            }
        }
        return (offset as i32);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_layout_right_mapping_std_extents_int__ {
    extents_: std_extents_int_,
}
impl std_layout_right_mapping_std_extents_int__ {
    pub unsafe fn constructor_2(this: *mut Self, e: LvalueRef<Const<std_extents_int_>>) {
        let e = (e.as_ptr() as *const std_extents_int_);
        (&raw mut (*this).extents_).write((*e));
    }
    pub unsafe fn extents(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<std_extents_int_>> {
        let this = (this.as_ptr() as *const std_layout_right_mapping_std_extents_int__);
        return LvalueRef::bind(&(*this).extents_);
    }
    pub unsafe fn operator_call_8(this: LvalueRef<Const<Self>>) -> i32 {
        let this = (this.as_ptr() as *const std_layout_right_mapping_std_extents_int__);
        let mut all: [usize; 1] = [0_usize];
        let mut offset: usize = 0_usize;
        {
            let mut r: usize = 0_usize;
            'loop_: while ((r) < (std_extents_int_::rank())) {
                'for_body: {
                    offset = ((offset).wrapping_mul(
                        (std_extents_int_::extent(LvalueRef::bind(&raw const (*this).extents_), r)
                            as usize),
                    ))
                    .wrapping_add(all[(r)]);
                }
                r.prefix_inc();
            }
        }
        return (offset as i32);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_layout_right {
    __empty: u8,
}
impl std_layout_stride_mapping_std_extents_unsigned_long__18446744073709551615__18446744073709551615__ { pub unsafe fn constructor_2_1(this: *mut Self, e: LvalueRef<Const<std_extents_unsigned_long__18446744073709551615__18446744073709551615_ >>, strides: LvalueRef<Const<[u64; 2] >>, ) { let e = (e.as_ptr() as *const std_extents_unsigned_long__18446744073709551615__18446744073709551615_ ); let strides = (strides.as_ptr() as *const [u64; 2] ); (&raw mut (*this).extents_).write(( * e ) ); (&raw mut (*this).strides_).write([0; 2] ); { let mut r : usize = 0_usize ;
;
;
'loop_: while ( ( r ) < ( std_extents_unsigned_long__18446744073709551615__18446744073709551615_::rank ( ) ) ) { 'for_body: { ( * this ) . strides_ [ ( r ) ] = ( ( & ( * strides ) ) [ ( r ) ] as u64 ) ;
} r .prefix_inc() ;
} } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_layout_stride_mapping_std_extents_unsigned_long__18446744073709551615__18446744073709551615__
{
    extents_: std_extents_unsigned_long__18446744073709551615__18446744073709551615_,
    strides_: [u64; 2],
}
impl std_layout_stride_mapping_std_extents_unsigned_long__18446744073709551615__18446744073709551615__ { pub unsafe fn extents ( this: LvalueRef<Const<Self>> , ) -> LvalueRef<Const<std_extents_unsigned_long__18446744073709551615__18446744073709551615_ >> { let this = (this.as_ptr() as *const std_layout_stride_mapping_std_extents_unsigned_long__18446744073709551615__18446744073709551615__ ); return LvalueRef ::bind ( & ( * this ) . extents_ ) ;
} pub unsafe fn required_span_size ( this: LvalueRef<Const<Self>> , ) -> u64 { let this = (this.as_ptr() as *const std_layout_stride_mapping_std_extents_unsigned_long__18446744073709551615__18446744073709551615__ ); let mut size : usize = 1_usize ;
;
;
{ let mut r : usize = 0_usize ;
;
;
'loop_: while ( ( r ) < ( std_extents_unsigned_long__18446744073709551615__18446744073709551615_::rank ( ) ) ) { 'for_body: { if ( ( std_extents_unsigned_long__18446744073709551615__18446744073709551615_::extent ( LvalueRef::bind(&raw const ( * this ) . extents_ ) , r , ) ) == ( 0_u64 ) ) { return 0_u64 ;
} size = ( size ) . wrapping_add ( ( ( ( ( std_extents_unsigned_long__18446744073709551615__18446744073709551615_::extent ( LvalueRef::bind(&raw const ( * this ) . extents_ ) , r , ) as usize ) ) . wrapping_sub ( 1_usize ) ) ) . wrapping_mul ( ( ( * this ) . strides_ [ ( r ) ] as usize ) ) ) ;
} r .prefix_inc() ;
} } return ( size as u64 ) ;
} pub unsafe fn is_always_unique ( ) -> bool { return true ;
} pub unsafe fn is_always_strided ( ) -> bool { return true ;
} pub unsafe fn is_exhaustive ( this: LvalueRef<Const<Self>> , ) -> bool { let this = (this.as_ptr() as *const std_layout_stride_mapping_std_extents_unsigned_long__18446744073709551615__18446744073709551615__ ); return ( ( ( std_layout_stride_mapping_std_extents_unsigned_long__18446744073709551615__18446744073709551615__::required_span_size ( LvalueRef::bind(this ) , ) as usize ) ) == ( std_extents_unsigned_long__18446744073709551615__18446744073709551615_::__before ( LvalueRef::bind(&raw const ( * this ) . extents_ ) , std_extents_unsigned_long__18446744073709551615__18446744073709551615_::rank ( ) , ) ) ) ;
} pub unsafe fn stride ( this: LvalueRef<Const<Self>> , mut r : usize , ) -> u64 { let this = (this.as_ptr() as *const std_layout_stride_mapping_std_extents_unsigned_long__18446744073709551615__18446744073709551615__ ); return ( * this ) . strides_ [ ( r ) ] ;
} pub unsafe fn operator_call_8_unsigned_long_unsigned_long ( this: LvalueRef<Const<Self>> , mut indices_0 : u64 , mut indices_1 : u64 , ) -> u64 { let this = (this.as_ptr() as *const std_layout_stride_mapping_std_extents_unsigned_long__18446744073709551615__18446744073709551615__ ); let mut all : [ usize ; 3] = [ ( ( indices_0 as u64 ) as usize ) , ( ( indices_1 as u64 ) as usize ) , 0_usize , ] ;
;
;
let mut offset : usize = 0_usize ;
;
;
{ let mut r : usize = 0_usize ;
;
;
'loop_: while ( ( r ) < ( std_extents_unsigned_long__18446744073709551615__18446744073709551615_::rank ( ) ) ) { 'for_body: { offset = ( offset ) . wrapping_add ( ( all [ ( r ) ] ) . wrapping_mul ( ( ( * this ) . strides_ [ ( r ) ] as usize ) ) ) ;
} r .prefix_inc() ;
} } return ( offset as u64 ) ;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_layout_stride {
    __empty: u8,
}
impl std_layout_right_mapping_std_extents_int__18446744073709551615__18446744073709551615__ {}
impl std_layout_stride_mapping_std_extents_unsigned_long__18446744073709551615__18446744073709551615__ { }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_default_accessor_int_ {
    __empty: u8,
}
impl std_default_accessor_int_ {
    pub unsafe fn access(
        this: LvalueRef<Const<Self>>,
        mut p: *mut i32,
        mut i: usize,
    ) -> LvalueRef<i32> {
        let this = (this.as_ptr() as *const std_default_accessor_int_);
        return LvalueRef::bind(&mut (*p.offset((i) as isize)));
    }
}
impl std_default_accessor_const_int_ {
    pub unsafe fn constructor_2_1(this: *mut Self, mut _a0: std_default_accessor_int_) {
        (&raw mut (*this).__empty).write(0);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_default_accessor_const_int_ {
    __empty: u8,
}
impl std_default_accessor_const_int_ {
    pub unsafe fn access(
        this: LvalueRef<Const<Self>>,
        mut p: *const i32,
        mut i: usize,
    ) -> LvalueRef<Const<i32>> {
        let this = (this.as_ptr() as *const std_default_accessor_const_int_);
        return LvalueRef::bind(&(*p.offset((i) as isize)));
    }
}
impl std_mdspan_int__std_extents_unsigned_long__18446744073709551615__18446744073709551615___std_layout_right__std_default_accessor_int__ { pub unsafe fn constructor_2_1(this: *mut Self, mut data: *mut i32 , mut sizes_1: i32 , mut sizes_2: i32 , ) { (&raw mut (*this).data_).write(data ); { temporary!(__tmp_0: std_extents_unsigned_long__18446744073709551615__18446744073709551615_ = ZeroInitialization::zero_init());std_layout_right_mapping_std_extents_unsigned_long__18446744073709551615__18446744073709551615__::constructor_2(&raw mut (*this).mapping_, LvalueRef::bind(temporary!(__tmp_0, std_extents_unsigned_long__18446744073709551615__18446744073709551615_::constructor_2_2(&raw mut __tmp_0, ( ( sizes_1 ) as u64 ) , ( ( sizes_2 ) as u64 ) ) ) )) } ;
(&raw mut (*this).accessor_).write(<std_default_accessor_int_ >::default() ); } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_mdspan_int__std_extents_unsigned_long__18446744073709551615__18446744073709551615___std_layout_right__std_default_accessor_int__ { data_ : *mut i32 , mapping_ : std_layout_right_mapping_std_extents_unsigned_long__18446744073709551615__18446744073709551615__ , accessor_ : std_default_accessor_int_ , }
impl std_mdspan_int__std_extents_unsigned_long__18446744073709551615__18446744073709551615___std_layout_right__std_default_accessor_int__ { pub unsafe fn rank ( ) -> usize { return std_extents_unsigned_long__18446744073709551615__18446744073709551615_::rank ( ) ;
} pub unsafe fn extent ( this: LvalueRef<Const<Self>> , mut r : usize , ) -> u64 { let this = (this.as_ptr() as *const std_mdspan_int__std_extents_unsigned_long__18446744073709551615__18446744073709551615___std_layout_right__std_default_accessor_int__ ); return std_extents_unsigned_long__18446744073709551615__18446744073709551615_::extent ( LvalueRef::bind(&raw const ( * ((std_mdspan_int__std_extents_unsigned_long__18446744073709551615__18446744073709551615___std_layout_right__std_default_accessor_int__::extents ( LvalueRef::bind(this ) , ) ).as_ptr() as *const std_extents_unsigned_long__18446744073709551615__18446744073709551615_ ) ) ) , r , ) ;
} pub unsafe fn size ( this: LvalueRef<Const<Self>> , ) -> u64 { let this = (this.as_ptr() as *const std_mdspan_int__std_extents_unsigned_long__18446744073709551615__18446744073709551615___std_layout_right__std_default_accessor_int__ ); return ( std_extents_unsigned_long__18446744073709551615__18446744073709551615_::__before ( LvalueRef::bind(&raw const ( * ((std_mdspan_int__std_extents_unsigned_long__18446744073709551615__18446744073709551615___std_layout_right__std_default_accessor_int__::extents ( LvalueRef::bind(this ) , ) ).as_ptr() as *const std_extents_unsigned_long__18446744073709551615__18446744073709551615_ ) ) ) , std_mdspan_int__std_extents_unsigned_long__18446744073709551615__18446744073709551615___std_layout_right__std_default_accessor_int__::rank ( ) , ) as u64 ) ;
} pub unsafe fn extents ( this: LvalueRef<Const<Self>> , ) -> LvalueRef<Const<std_extents_unsigned_long__18446744073709551615__18446744073709551615_ >> { let this = (this.as_ptr() as *const std_mdspan_int__std_extents_unsigned_long__18446744073709551615__18446744073709551615___std_layout_right__std_default_accessor_int__ ); return LvalueRef ::bind ( ((std_layout_right_mapping_std_extents_unsigned_long__18446744073709551615__18446744073709551615__::extents ( LvalueRef::bind(&raw const ( * this ) . mapping_ ) , ) ).as_ptr() as *const std_extents_unsigned_long__18446744073709551615__18446744073709551615_ ) ) ;
} pub unsafe fn is_exhaustive ( this: LvalueRef<Const<Self>> , ) -> bool { let this = (this.as_ptr() as *const std_mdspan_int__std_extents_unsigned_long__18446744073709551615__18446744073709551615___std_layout_right__std_default_accessor_int__ ); return std_layout_right_mapping_std_extents_unsigned_long__18446744073709551615__18446744073709551615__::is_exhaustive ( ) ;
} pub unsafe fn stride ( this: LvalueRef<Const<Self>> , mut r : usize , ) -> u64 { let this = (this.as_ptr() as *const std_mdspan_int__std_extents_unsigned_long__18446744073709551615__18446744073709551615___std_layout_right__std_default_accessor_int__ ); return std_layout_right_mapping_std_extents_unsigned_long__18446744073709551615__18446744073709551615__::stride ( LvalueRef::bind(&raw const ( * this ) . mapping_ ) , r , ) ;
} pub unsafe fn operator_index_13_int_int ( this: LvalueRef<Const<Self>> , mut indices_0 : i32 , mut indices_1 : i32 , ) -> LvalueRef<i32 > { let this = (this.as_ptr() as *const std_mdspan_int__std_extents_unsigned_long__18446744073709551615__18446744073709551615___std_layout_right__std_default_accessor_int__ ); return LvalueRef ::bind ( ((( { let _p: *mut i32  = ( * this ) . data_ ; let _i: usize  = ( std_layout_right_mapping_std_extents_unsigned_long__18446744073709551615__18446744073709551615__ :: operator_call_8_unsigned_long_unsigned_long ( LvalueRef::bind(&raw const ( * this ) . mapping_ ) , ( indices_0 as u64 ) , ( indices_1 as u64 ) , ) as usize ) ; std_default_accessor_int_::access ( LvalueRef::bind(&raw const ( * this ) . accessor_ ) , _p , _i , ) } ) ).as_ptr() as *mut i32 ) ) ;
} pub unsafe fn operator_index_13_unsigned_long_unsigned_long ( this: LvalueRef<Const<Self>> , mut indices_0 : u64 , mut indices_1 : u64 , ) -> LvalueRef<i32 > { let this = (this.as_ptr() as *const std_mdspan_int__std_extents_unsigned_long__18446744073709551615__18446744073709551615___std_layout_right__std_default_accessor_int__ ); return LvalueRef ::bind ( ((( { let _p: *mut i32  = ( * this ) . data_ ; let _i: usize  = ( std_layout_right_mapping_std_extents_unsigned_long__18446744073709551615__18446744073709551615__ :: operator_call_8_unsigned_long_unsigned_long ( LvalueRef::bind(&raw const ( * this ) . mapping_ ) , ( indices_0 as u64 ) , ( indices_1 as u64 ) , ) as usize ) ; std_default_accessor_int_::access ( LvalueRef::bind(&raw const ( * this ) . accessor_ ) , _p , _i , ) } ) ).as_ptr() as *mut i32 ) ) ;
} }
impl std_mdspan_int__std_extents_int__3__18446744073709551615___std_layout_right__std_default_accessor_int__ { pub unsafe fn constructor_2_1(this: *mut Self, mut data: *mut i32 , mut sizes: i32 , ) { (&raw mut (*this).data_).write(data ); { temporary!(__tmp_1: std_extents_int__3__18446744073709551615_ = ZeroInitialization::zero_init());std_layout_right_mapping_std_extents_int__3__18446744073709551615__::constructor_2(&raw mut (*this).mapping_, LvalueRef::bind(temporary!(__tmp_1, std_extents_int__3__18446744073709551615_::constructor_2_1(&raw mut __tmp_1, ( ( sizes ) as i32 ) ) ) )) } ;
(&raw mut (*this).accessor_).write(<std_default_accessor_int_ >::default() ); } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_mdspan_int__std_extents_int__3__18446744073709551615___std_layout_right__std_default_accessor_int__
{
    data_: *mut i32,
    mapping_: std_layout_right_mapping_std_extents_int__3__18446744073709551615__,
    accessor_: std_default_accessor_int_,
}
impl std_mdspan_int__std_extents_int__3__18446744073709551615___std_layout_right__std_default_accessor_int__ { pub unsafe fn rank ( ) -> usize { return std_extents_int__3__18446744073709551615_::rank ( ) ;
} pub unsafe fn rank_dynamic ( ) -> usize { return std_extents_int__3__18446744073709551615_::rank_dynamic ( ) ;
} pub unsafe fn static_extent ( mut r : usize , ) -> usize { return std_extents_int__3__18446744073709551615_::static_extent ( r , ) ;
} pub unsafe fn extent ( this: LvalueRef<Const<Self>> , mut r : usize , ) -> i32 { let this = (this.as_ptr() as *const std_mdspan_int__std_extents_int__3__18446744073709551615___std_layout_right__std_default_accessor_int__ ); return std_extents_int__3__18446744073709551615_::extent ( LvalueRef::bind(&raw const ( * ((std_mdspan_int__std_extents_int__3__18446744073709551615___std_layout_right__std_default_accessor_int__::extents ( LvalueRef::bind(this ) , ) ).as_ptr() as *const std_extents_int__3__18446744073709551615_ ) ) ) , r , ) ;
} pub unsafe fn size ( this: LvalueRef<Const<Self>> , ) -> u32 { let this = (this.as_ptr() as *const std_mdspan_int__std_extents_int__3__18446744073709551615___std_layout_right__std_default_accessor_int__ ); return ( std_extents_int__3__18446744073709551615_::__before ( LvalueRef::bind(&raw const ( * ((std_mdspan_int__std_extents_int__3__18446744073709551615___std_layout_right__std_default_accessor_int__::extents ( LvalueRef::bind(this ) , ) ).as_ptr() as *const std_extents_int__3__18446744073709551615_ ) ) ) , std_mdspan_int__std_extents_int__3__18446744073709551615___std_layout_right__std_default_accessor_int__::rank ( ) , ) as u32 ) ;
} pub unsafe fn extents ( this: LvalueRef<Const<Self>> , ) -> LvalueRef<Const<std_extents_int__3__18446744073709551615_ >> { let this = (this.as_ptr() as *const std_mdspan_int__std_extents_int__3__18446744073709551615___std_layout_right__std_default_accessor_int__ ); return LvalueRef ::bind ( ((std_layout_right_mapping_std_extents_int__3__18446744073709551615__::extents ( LvalueRef::bind(&raw const ( * this ) . mapping_ ) , ) ).as_ptr() as *const std_extents_int__3__18446744073709551615_ ) ) ;
} pub unsafe fn data_handle ( this: LvalueRef<Const<Self>> , ) -> LvalueRef<Const<*mut i32 >> { let this = (this.as_ptr() as *const std_mdspan_int__std_extents_int__3__18446744073709551615___std_layout_right__std_default_accessor_int__ ); return LvalueRef ::bind ( & ( * this ) . data_ ) ;
} pub unsafe fn mapping ( this: LvalueRef<Const<Self>> , ) -> LvalueRef<Const<std_layout_right_mapping_std_extents_int__3__18446744073709551615__ >> { let this = (this.as_ptr() as *const std_mdspan_int__std_extents_int__3__18446744073709551615___std_layout_right__std_default_accessor_int__ ); return LvalueRef ::bind ( & ( * this ) . mapping_ ) ;
} pub unsafe fn accessor ( this: LvalueRef<Const<Self>> , ) -> LvalueRef<Const<std_default_accessor_int_ >> { let this = (this.as_ptr() as *const std_mdspan_int__std_extents_int__3__18446744073709551615___std_layout_right__std_default_accessor_int__ ); return LvalueRef ::bind ( & ( * this ) . accessor_ ) ;
} pub unsafe fn is_exhaustive ( this: LvalueRef<Const<Self>> , ) -> bool { let this = (this.as_ptr() as *const std_mdspan_int__std_extents_int__3__18446744073709551615___std_layout_right__std_default_accessor_int__ ); return std_layout_right_mapping_std_extents_int__3__18446744073709551615__::is_exhaustive ( ) ;
} pub unsafe fn stride ( this: LvalueRef<Const<Self>> , mut r : usize , ) -> i32 { let this = (this.as_ptr() as *const std_mdspan_int__std_extents_int__3__18446744073709551615___std_layout_right__std_default_accessor_int__ ); return std_layout_right_mapping_std_extents_int__3__18446744073709551615__::stride ( LvalueRef::bind(&raw const ( * this ) . mapping_ ) , r , ) ;
} pub unsafe fn operator_index_13_unsigned_long_unsigned_long ( this: LvalueRef<Const<Self>> , mut indices_0 : u64 , mut indices_1 : u64 , ) -> LvalueRef<i32 > { let this = (this.as_ptr() as *const std_mdspan_int__std_extents_int__3__18446744073709551615___std_layout_right__std_default_accessor_int__ ); return LvalueRef ::bind ( ((( { let _p: *mut i32  = ( * this ) . data_ ; let _i: usize  = ( std_layout_right_mapping_std_extents_int__3__18446744073709551615__ :: operator_call_8_int_int ( LvalueRef::bind(&raw const ( * this ) . mapping_ ) , ( indices_0 as i32 ) , ( indices_1 as i32 ) , ) as usize ) ; std_default_accessor_int_::access ( LvalueRef::bind(&raw const ( * this ) . accessor_ ) , _p , _i , ) } ) ).as_ptr() as *mut i32 ) ) ;
} }
impl std_mdspan_int__std_extents_int__18446744073709551615__18446744073709551615___std_layout_left__std_default_accessor_int__ { pub unsafe fn constructor_2_1(this: *mut Self, mut data: *mut i32 , mut sizes_1: i32 , mut sizes_2: i32 , ) { (&raw mut (*this).data_).write(data ); { temporary!(__tmp_2: std_extents_int__18446744073709551615__18446744073709551615_ = ZeroInitialization::zero_init());std_layout_left_mapping_std_extents_int__18446744073709551615__18446744073709551615__::constructor_2(&raw mut (*this).mapping_, LvalueRef::bind(temporary!(__tmp_2, std_extents_int__18446744073709551615__18446744073709551615_::constructor_2_1(&raw mut __tmp_2, ( ( sizes_1 ) as i32 ) , ( ( sizes_2 ) as i32 ) ) ) )) } ;
(&raw mut (*this).accessor_).write(<std_default_accessor_int_ >::default() ); } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_mdspan_int__std_extents_int__18446744073709551615__18446744073709551615___std_layout_left__std_default_accessor_int__
{
    data_: *mut i32,
    mapping_: std_layout_left_mapping_std_extents_int__18446744073709551615__18446744073709551615__,
    accessor_: std_default_accessor_int_,
}
impl std_mdspan_int__std_extents_int__18446744073709551615__18446744073709551615___std_layout_left__std_default_accessor_int__ { pub unsafe fn rank ( ) -> usize { return std_extents_int__18446744073709551615__18446744073709551615_::rank ( ) ;
} pub unsafe fn extent ( this: LvalueRef<Const<Self>> , mut r : usize , ) -> i32 { let this = (this.as_ptr() as *const std_mdspan_int__std_extents_int__18446744073709551615__18446744073709551615___std_layout_left__std_default_accessor_int__ ); return std_extents_int__18446744073709551615__18446744073709551615_::extent ( LvalueRef::bind(&raw const ( * ((std_mdspan_int__std_extents_int__18446744073709551615__18446744073709551615___std_layout_left__std_default_accessor_int__::extents ( LvalueRef::bind(this ) , ) ).as_ptr() as *const std_extents_int__18446744073709551615__18446744073709551615_ ) ) ) , r , ) ;
} pub unsafe fn size ( this: LvalueRef<Const<Self>> , ) -> u32 { let this = (this.as_ptr() as *const std_mdspan_int__std_extents_int__18446744073709551615__18446744073709551615___std_layout_left__std_default_accessor_int__ ); return ( std_extents_int__18446744073709551615__18446744073709551615_::__before ( LvalueRef::bind(&raw const ( * ((std_mdspan_int__std_extents_int__18446744073709551615__18446744073709551615___std_layout_left__std_default_accessor_int__::extents ( LvalueRef::bind(this ) , ) ).as_ptr() as *const std_extents_int__18446744073709551615__18446744073709551615_ ) ) ) , std_mdspan_int__std_extents_int__18446744073709551615__18446744073709551615___std_layout_left__std_default_accessor_int__::rank ( ) , ) as u32 ) ;
} pub unsafe fn extents ( this: LvalueRef<Const<Self>> , ) -> LvalueRef<Const<std_extents_int__18446744073709551615__18446744073709551615_ >> { let this = (this.as_ptr() as *const std_mdspan_int__std_extents_int__18446744073709551615__18446744073709551615___std_layout_left__std_default_accessor_int__ ); return LvalueRef ::bind ( ((std_layout_left_mapping_std_extents_int__18446744073709551615__18446744073709551615__::extents ( LvalueRef::bind(&raw const ( * this ) . mapping_ ) , ) ).as_ptr() as *const std_extents_int__18446744073709551615__18446744073709551615_ ) ) ;
} pub unsafe fn is_exhaustive ( this: LvalueRef<Const<Self>> , ) -> bool { let this = (this.as_ptr() as *const std_mdspan_int__std_extents_int__18446744073709551615__18446744073709551615___std_layout_left__std_default_accessor_int__ ); return std_layout_left_mapping_std_extents_int__18446744073709551615__18446744073709551615__::is_exhaustive ( ) ;
} pub unsafe fn stride ( this: LvalueRef<Const<Self>> , mut r : usize , ) -> i32 { let this = (this.as_ptr() as *const std_mdspan_int__std_extents_int__18446744073709551615__18446744073709551615___std_layout_left__std_default_accessor_int__ ); return std_layout_left_mapping_std_extents_int__18446744073709551615__18446744073709551615__::stride ( LvalueRef::bind(&raw const ( * this ) . mapping_ ) , r , ) ;
} pub unsafe fn operator_index_13_unsigned_long_unsigned_long ( this: LvalueRef<Const<Self>> , mut indices_0 : u64 , mut indices_1 : u64 , ) -> LvalueRef<i32 > { let this = (this.as_ptr() as *const std_mdspan_int__std_extents_int__18446744073709551615__18446744073709551615___std_layout_left__std_default_accessor_int__ ); return LvalueRef ::bind ( ((( { let _p: *mut i32  = ( * this ) . data_ ; let _i: usize  = ( std_layout_left_mapping_std_extents_int__18446744073709551615__18446744073709551615__ :: operator_call_8_int_int ( LvalueRef::bind(&raw const ( * this ) . mapping_ ) , ( indices_0 as i32 ) , ( indices_1 as i32 ) , ) as usize ) ; std_default_accessor_int_::access ( LvalueRef::bind(&raw const ( * this ) . accessor_ ) , _p , _i , ) } ) ).as_ptr() as *mut i32 ) ) ;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_mdspan_int__std_extents_unsigned_long__18446744073709551615__18446744073709551615___std_layout_stride__std_default_accessor_int__ { data_ : *mut i32 , mapping_ : std_layout_stride_mapping_std_extents_unsigned_long__18446744073709551615__18446744073709551615__ , accessor_ : std_default_accessor_int_ , }
impl std_mdspan_int__std_extents_unsigned_long__18446744073709551615__18446744073709551615___std_layout_stride__std_default_accessor_int__ { pub unsafe fn rank ( ) -> usize { return std_extents_unsigned_long__18446744073709551615__18446744073709551615_::rank ( ) ;
} pub unsafe fn extent ( this: LvalueRef<Const<Self>> , mut r : usize , ) -> u64 { let this = (this.as_ptr() as *const std_mdspan_int__std_extents_unsigned_long__18446744073709551615__18446744073709551615___std_layout_stride__std_default_accessor_int__ ); return std_extents_unsigned_long__18446744073709551615__18446744073709551615_::extent ( LvalueRef::bind(&raw const ( * ((std_mdspan_int__std_extents_unsigned_long__18446744073709551615__18446744073709551615___std_layout_stride__std_default_accessor_int__::extents ( LvalueRef::bind(this ) , ) ).as_ptr() as *const std_extents_unsigned_long__18446744073709551615__18446744073709551615_ ) ) ) , r , ) ;
} pub unsafe fn constructor_6(this: *mut Self, mut data: *mut i32 , mapping: LvalueRef<Const<std_layout_stride_mapping_std_extents_unsigned_long__18446744073709551615__18446744073709551615__ >>, ) { let mapping = (mapping.as_ptr() as *const std_layout_stride_mapping_std_extents_unsigned_long__18446744073709551615__18446744073709551615__ ); (&raw mut (*this).data_).write(data ); (&raw mut (*this).mapping_).write(( * mapping ) ); (&raw mut (*this).accessor_).write(<std_default_accessor_int_ >::default() ); } pub unsafe fn size ( this: LvalueRef<Const<Self>> , ) -> u64 { let this = (this.as_ptr() as *const std_mdspan_int__std_extents_unsigned_long__18446744073709551615__18446744073709551615___std_layout_stride__std_default_accessor_int__ ); return ( std_extents_unsigned_long__18446744073709551615__18446744073709551615_::__before ( LvalueRef::bind(&raw const ( * ((std_mdspan_int__std_extents_unsigned_long__18446744073709551615__18446744073709551615___std_layout_stride__std_default_accessor_int__::extents ( LvalueRef::bind(this ) , ) ).as_ptr() as *const std_extents_unsigned_long__18446744073709551615__18446744073709551615_ ) ) ) , std_mdspan_int__std_extents_unsigned_long__18446744073709551615__18446744073709551615___std_layout_stride__std_default_accessor_int__::rank ( ) , ) as u64 ) ;
} pub unsafe fn extents ( this: LvalueRef<Const<Self>> , ) -> LvalueRef<Const<std_extents_unsigned_long__18446744073709551615__18446744073709551615_ >> { let this = (this.as_ptr() as *const std_mdspan_int__std_extents_unsigned_long__18446744073709551615__18446744073709551615___std_layout_stride__std_default_accessor_int__ ); return LvalueRef ::bind ( ((std_layout_stride_mapping_std_extents_unsigned_long__18446744073709551615__18446744073709551615__::extents ( LvalueRef::bind(&raw const ( * this ) . mapping_ ) , ) ).as_ptr() as *const std_extents_unsigned_long__18446744073709551615__18446744073709551615_ ) ) ;
} pub unsafe fn is_exhaustive ( this: LvalueRef<Const<Self>> , ) -> bool { let this = (this.as_ptr() as *const std_mdspan_int__std_extents_unsigned_long__18446744073709551615__18446744073709551615___std_layout_stride__std_default_accessor_int__ ); return std_layout_stride_mapping_std_extents_unsigned_long__18446744073709551615__18446744073709551615__::is_exhaustive ( LvalueRef::bind(&raw const ( * this ) . mapping_ ) , ) ;
} pub unsafe fn stride ( this: LvalueRef<Const<Self>> , mut r : usize , ) -> u64 { let this = (this.as_ptr() as *const std_mdspan_int__std_extents_unsigned_long__18446744073709551615__18446744073709551615___std_layout_stride__std_default_accessor_int__ ); return std_layout_stride_mapping_std_extents_unsigned_long__18446744073709551615__18446744073709551615__::stride ( LvalueRef::bind(&raw const ( * this ) . mapping_ ) , r , ) ;
} pub unsafe fn operator_index_13_unsigned_long_unsigned_long ( this: LvalueRef<Const<Self>> , mut indices_0 : u64 , mut indices_1 : u64 , ) -> LvalueRef<i32 > { let this = (this.as_ptr() as *const std_mdspan_int__std_extents_unsigned_long__18446744073709551615__18446744073709551615___std_layout_stride__std_default_accessor_int__ ); return LvalueRef ::bind ( ((( { let _p: *mut i32  = ( * this ) . data_ ; let _i: usize  = ( std_layout_stride_mapping_std_extents_unsigned_long__18446744073709551615__18446744073709551615__ :: operator_call_8_unsigned_long_unsigned_long ( LvalueRef::bind(&raw const ( * this ) . mapping_ ) , ( indices_0 as u64 ) , ( indices_1 as u64 ) , ) as usize ) ; std_default_accessor_int_::access ( LvalueRef::bind(&raw const ( * this ) . accessor_ ) , _p , _i , ) } ) ).as_ptr() as *mut i32 ) ) ;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_mdspan_const_int__std_extents_int__2__2___std_layout_left__Doubled_ {
    data_: *const i32,
    mapping_: std_layout_left_mapping_std_extents_int__2__2__,
    accessor_: Doubled,
}
impl std_mdspan_const_int__std_extents_int__2__2___std_layout_left__Doubled_ {
    pub unsafe fn rank() -> usize {
        return std_extents_int__2__2_::rank();
    }
    pub unsafe fn extent(this: LvalueRef<Const<Self>>, mut r: usize) -> i32 {
        let this = (this.as_ptr()
            as *const std_mdspan_const_int__std_extents_int__2__2___std_layout_left__Doubled_);
        return std_extents_int__2__2_::extent ( LvalueRef::bind(&raw const ( * ((std_mdspan_const_int__std_extents_int__2__2___std_layout_left__Doubled_::extents ( LvalueRef::bind(this ) , ) ).as_ptr() as *const std_extents_int__2__2_ ) ) ) , r , ) ;
    }
    pub unsafe fn constructor_7(
        this: *mut Self,
        mut data: *const i32,
        mapping: LvalueRef<Const<std_layout_left_mapping_std_extents_int__2__2__>>,
        accessor: LvalueRef<Const<Doubled>>,
    ) {
        let mapping = (mapping.as_ptr() as *const std_layout_left_mapping_std_extents_int__2__2__);
        let accessor = (accessor.as_ptr() as *const Doubled);
        (&raw mut (*this).data_).write(data);
        (&raw mut (*this).mapping_).write((*mapping));
        (&raw mut (*this).accessor_).write((*accessor));
    }
    pub unsafe fn size(this: LvalueRef<Const<Self>>) -> u32 {
        let this = (this.as_ptr()
            as *const std_mdspan_const_int__std_extents_int__2__2___std_layout_left__Doubled_);
        return ( std_extents_int__2__2_::__before ( LvalueRef::bind(&raw const ( * ((std_mdspan_const_int__std_extents_int__2__2___std_layout_left__Doubled_::extents ( LvalueRef::bind(this ) , ) ).as_ptr() as *const std_extents_int__2__2_ ) ) ) , std_mdspan_const_int__std_extents_int__2__2___std_layout_left__Doubled_::rank ( ) , ) as u32 ) ;
    }
    pub unsafe fn extents(
        this: LvalueRef<Const<Self>>,
    ) -> LvalueRef<Const<std_extents_int__2__2_>> {
        let this = (this.as_ptr()
            as *const std_mdspan_const_int__std_extents_int__2__2___std_layout_left__Doubled_);
        return LvalueRef::bind(
            ((std_layout_left_mapping_std_extents_int__2__2__::extents(LvalueRef::bind(
                &raw const (*this).mapping_,
            )))
            .as_ptr() as *const std_extents_int__2__2_),
        );
    }
    pub unsafe fn is_exhaustive(this: LvalueRef<Const<Self>>) -> bool {
        let this = (this.as_ptr()
            as *const std_mdspan_const_int__std_extents_int__2__2___std_layout_left__Doubled_);
        return std_layout_left_mapping_std_extents_int__2__2__::is_exhaustive();
    }
    pub unsafe fn stride(this: LvalueRef<Const<Self>>, mut r: usize) -> i32 {
        let this = (this.as_ptr()
            as *const std_mdspan_const_int__std_extents_int__2__2___std_layout_left__Doubled_);
        return std_layout_left_mapping_std_extents_int__2__2__::stride(
            LvalueRef::bind(&raw const (*this).mapping_),
            r,
        );
    }
    pub unsafe fn operator_index_13_unsigned_long_unsigned_long(
        this: LvalueRef<Const<Self>>,
        mut indices_0: u64,
        mut indices_1: u64,
    ) -> i32 {
        let this = (this.as_ptr()
            as *const std_mdspan_const_int__std_extents_int__2__2___std_layout_left__Doubled_);
        return ({
            let _p: *const i32 = (*this).data_;
            let _i: usize =
                (std_layout_left_mapping_std_extents_int__2__2__::operator_call_8_int_int(
                    LvalueRef::bind(&raw const (*this).mapping_),
                    (indices_0 as i32),
                    (indices_1 as i32),
                ) as usize);
            Doubled::access(LvalueRef::bind(&raw const (*this).accessor_), _p, _i)
        });
    }
}
impl std_mdspan_int__std_extents_unsigned_long__5___std_layout_right__std_default_accessor_int__ {
    pub unsafe fn constructor_2_1(this: *mut Self, mut data: *mut i32) {
        (&raw mut (*this).data_).write(data);
        {
            temporary!(__tmp_3: std_extents_unsigned_long__5_ = ZeroInitialization::zero_init());
            std_layout_right_mapping_std_extents_unsigned_long__5__::constructor_2(
                &raw mut (*this).mapping_,
                LvalueRef::bind(temporary!(
                    __tmp_3 = <std_extents_unsigned_long__5_>::default()
                )),
            )
        };
        (&raw mut (*this).accessor_).write(<std_default_accessor_int_>::default());
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_mdspan_int__std_extents_unsigned_long__5___std_layout_right__std_default_accessor_int__
{
    data_: *mut i32,
    mapping_: std_layout_right_mapping_std_extents_unsigned_long__5__,
    accessor_: std_default_accessor_int_,
}
impl std_mdspan_int__std_extents_unsigned_long__5___std_layout_right__std_default_accessor_int__ {
    pub unsafe fn static_extent(mut r: usize) -> usize {
        return std_extents_unsigned_long__5_::static_extent(r);
    }
    pub unsafe fn extent(this: LvalueRef<Const<Self>>, mut r: usize) -> u64 {
        let this = (this.as_ptr() as *const std_mdspan_int__std_extents_unsigned_long__5___std_layout_right__std_default_accessor_int__ );
        return std_extents_unsigned_long__5_::extent ( LvalueRef::bind(&raw const ( * ((std_mdspan_int__std_extents_unsigned_long__5___std_layout_right__std_default_accessor_int__::extents ( LvalueRef::bind(this ) , ) ).as_ptr() as *const std_extents_unsigned_long__5_ ) ) ) , r , ) ;
    }
    pub unsafe fn extents(
        this: LvalueRef<Const<Self>>,
    ) -> LvalueRef<Const<std_extents_unsigned_long__5_>> {
        let this = (this.as_ptr() as *const std_mdspan_int__std_extents_unsigned_long__5___std_layout_right__std_default_accessor_int__ );
        return LvalueRef::bind(
            ((std_layout_right_mapping_std_extents_unsigned_long__5__::extents(LvalueRef::bind(
                &raw const (*this).mapping_,
            )))
            .as_ptr() as *const std_extents_unsigned_long__5_),
        );
    }
    pub unsafe fn operator_index_13_int(
        this: LvalueRef<Const<Self>>,
        mut indices: i32,
    ) -> LvalueRef<i32> {
        let this = (this.as_ptr() as *const std_mdspan_int__std_extents_unsigned_long__5___std_layout_right__std_default_accessor_int__ );
        return LvalueRef ::bind ( ((( { let _p: *mut i32  = ( * this ) . data_ ; let _i: usize  = ( std_layout_right_mapping_std_extents_unsigned_long__5__ :: operator_call_8_unsigned_long ( LvalueRef::bind(&raw const ( * this ) . mapping_ ) , ( indices as u64 ) , ) as usize ) ; std_default_accessor_int_::access ( LvalueRef::bind(&raw const ( * this ) . accessor_ ) , _p , _i , ) } ) ).as_ptr() as *mut i32 ) ) ;
    }
}
impl std_mdspan_const_int__std_extents_int__18446744073709551615__18446744073709551615___std_layout_right__std_default_accessor_const_int__ { pub unsafe fn constructor_8_1(this: *mut Self, other: LvalueRef<Const<std_mdspan_int__std_extents_int__3__18446744073709551615___std_layout_right__std_default_accessor_int__ >>, ) { let other = (other.as_ptr() as *const std_mdspan_int__std_extents_int__3__18446744073709551615___std_layout_right__std_default_accessor_int__ ); (&raw mut (*this).data_).write(( ( * ((std_mdspan_int__std_extents_int__3__18446744073709551615___std_layout_right__std_default_accessor_int__::data_handle ( LvalueRef::bind(&raw const ( * other ) ) , ) ).as_ptr() as *const *mut i32 ) ) ) .cast_const() ); std_layout_right_mapping_std_extents_int__18446744073709551615__18446744073709551615__::constructor_3_1(&raw mut (*this).mapping_, LvalueRef::bind(((std_mdspan_int__std_extents_int__3__18446744073709551615___std_layout_right__std_default_accessor_int__::mapping ( LvalueRef::bind(&raw const ( * other ) ) , ) ).as_ptr() as *const std_layout_right_mapping_std_extents_int__3__18446744073709551615__ ) )) ;
std_default_accessor_const_int_::constructor_2_1(&raw mut (*this).accessor_, ( * ((std_mdspan_int__std_extents_int__3__18446744073709551615___std_layout_right__std_default_accessor_int__::accessor ( LvalueRef::bind(&raw const ( * other ) ) , ) ).as_ptr() as *const std_default_accessor_int_ ) ) ) ;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_mdspan_const_int__std_extents_int__18446744073709551615__18446744073709551615___std_layout_right__std_default_accessor_const_int__
{
    data_: *const i32,
    mapping_:
        std_layout_right_mapping_std_extents_int__18446744073709551615__18446744073709551615__,
    accessor_: std_default_accessor_const_int_,
}
impl std_mdspan_const_int__std_extents_int__18446744073709551615__18446744073709551615___std_layout_right__std_default_accessor_const_int__ { pub unsafe fn extents ( this: LvalueRef<Const<Self>> , ) -> LvalueRef<Const<std_extents_int__18446744073709551615__18446744073709551615_ >> { let this = (this.as_ptr() as *const std_mdspan_const_int__std_extents_int__18446744073709551615__18446744073709551615___std_layout_right__std_default_accessor_const_int__ ); return LvalueRef ::bind ( ((std_layout_right_mapping_std_extents_int__18446744073709551615__18446744073709551615__::extents ( LvalueRef::bind(&raw const ( * this ) . mapping_ ) , ) ).as_ptr() as *const std_extents_int__18446744073709551615__18446744073709551615_ ) ) ;
} pub unsafe fn operator_index_13_int_int ( this: LvalueRef<Const<Self>> , mut indices_0 : i32 , mut indices_1 : i32 , ) -> LvalueRef<Const<i32 >> { let this = (this.as_ptr() as *const std_mdspan_const_int__std_extents_int__18446744073709551615__18446744073709551615___std_layout_right__std_default_accessor_const_int__ ); return LvalueRef ::bind ( ((( { let _p: *const i32  = ( * this ) . data_ ; let _i: usize  = ( std_layout_right_mapping_std_extents_int__18446744073709551615__18446744073709551615__ :: operator_call_8_int_int ( LvalueRef::bind(&raw const ( * this ) . mapping_ ) , ( indices_0 as i32 ) , ( indices_1 as i32 ) , ) as usize ) ; std_default_accessor_const_int_::access ( LvalueRef::bind(&raw const ( * this ) . accessor_ ) , _p , _i , ) } ) ).as_ptr() as *const i32 ) ) ;
} pub unsafe fn operator_index_14_int ( this: LvalueRef<Const<Self>> , indices: LvalueRef<Const<[i32; 2] >>, ) -> LvalueRef<Const<i32 >> { let this = (this.as_ptr() as *const std_mdspan_const_int__std_extents_int__18446744073709551615__18446744073709551615___std_layout_right__std_default_accessor_const_int__ ); let indices = (indices.as_ptr() as *const [i32; 2] ); return LvalueRef ::bind ( ((std_mdspan_const_int__std_extents_int__18446744073709551615__18446744073709551615___std_layout_right__std_default_accessor_const_int__::__at_29_struct_std_array_int__2__0_1 ( LvalueRef::bind(this ) , LvalueRef ::bind ( indices ) , <std_integer_sequence_unsigned_long__0__1_ >::default() , ) ).as_ptr() as *const i32 ) ) ;
} unsafe fn __at_29_struct_std_array_int__2__0_1 ( this: LvalueRef<Const<Self>> , indices: LvalueRef<Const<[i32; 2] >>, mut _a1 : std_integer_sequence_unsigned_long__0__1_ , ) -> LvalueRef<Const<i32 >> { let this = (this.as_ptr() as *const std_mdspan_const_int__std_extents_int__18446744073709551615__18446744073709551615___std_layout_right__std_default_accessor_const_int__ ); let indices = (indices.as_ptr() as *const [i32; 2] ); return LvalueRef ::bind ( & ( * ((( { let _indices_0: i32  = ( ( & ( * indices ) ) [ ( 0_u64 ) as usize ] as i32 ) ; let _indices_1: i32  = ( ( & ( * indices ) ) [ ( 1_u64 ) as usize ] as i32 ) ; std_mdspan_const_int__std_extents_int__18446744073709551615__18446744073709551615___std_layout_right__std_default_accessor_const_int__ :: operator_index_13_int_int ( LvalueRef::bind(&raw const ( ( * this ) ) ) , _indices_0 , _indices_1 , ) } ) ).as_ptr() as *const i32 ) ) ) ;
} }
impl std_mdspan_int__std_extents_int__2__3__4___std_layout_right__std_default_accessor_int__ {
    pub unsafe fn constructor_2_1(this: *mut Self, mut data: *mut i32) {
        (&raw mut (*this).data_).write(data);
        {
            temporary!(__tmp_4: std_extents_int__2__3__4_ = ZeroInitialization::zero_init());
            std_layout_right_mapping_std_extents_int__2__3__4__::constructor_2(
                &raw mut (*this).mapping_,
                LvalueRef::bind(temporary!(__tmp_4 = <std_extents_int__2__3__4_>::default())),
            )
        };
        (&raw mut (*this).accessor_).write(<std_default_accessor_int_>::default());
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_mdspan_int__std_extents_int__2__3__4___std_layout_right__std_default_accessor_int__ {
    data_: *mut i32,
    mapping_: std_layout_right_mapping_std_extents_int__2__3__4__,
    accessor_: std_default_accessor_int_,
}
impl std_mdspan_int__std_extents_int__2__3__4___std_layout_right__std_default_accessor_int__ {
    pub unsafe fn stride(this: LvalueRef<Const<Self>>, mut r: usize) -> i32 {
        let this = (this.as_ptr() as *const std_mdspan_int__std_extents_int__2__3__4___std_layout_right__std_default_accessor_int__ );
        return std_layout_right_mapping_std_extents_int__2__3__4__::stride(
            LvalueRef::bind(&raw const (*this).mapping_),
            r,
        );
    }
    pub unsafe fn operator_index_13_int_int_int(
        this: LvalueRef<Const<Self>>,
        mut indices_0: i32,
        mut indices_1: i32,
        mut indices_2: i32,
    ) -> LvalueRef<i32> {
        let this = (this.as_ptr() as *const std_mdspan_int__std_extents_int__2__3__4___std_layout_right__std_default_accessor_int__ );
        return LvalueRef ::bind ( ((( { let _p: *mut i32  = ( * this ) . data_ ; let _i: usize  = ( std_layout_right_mapping_std_extents_int__2__3__4__ :: operator_call_8_int_int_int ( LvalueRef::bind(&raw const ( * this ) . mapping_ ) , ( indices_0 as i32 ) , ( indices_1 as i32 ) , ( indices_2 as i32 ) , ) as usize ) ; std_default_accessor_int_::access ( LvalueRef::bind(&raw const ( * this ) . accessor_ ) , _p , _i , ) } ) ).as_ptr() as *mut i32 ) ) ;
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_mdspan_int__std_extents_int__18446744073709551615__18446744073709551615___std_layout_right__std_default_accessor_int__
{
    data_: *mut i32,
    mapping_:
        std_layout_right_mapping_std_extents_int__18446744073709551615__18446744073709551615__,
    accessor_: std_default_accessor_int_,
}
impl std_mdspan_int__std_extents_int__18446744073709551615__18446744073709551615___std_layout_right__std_default_accessor_int__ { pub unsafe fn rank ( ) -> usize { return std_extents_int__18446744073709551615__18446744073709551615_::rank ( ) ;
} pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } pub unsafe fn size ( this: LvalueRef<Const<Self>> , ) -> u32 { let this = (this.as_ptr() as *const std_mdspan_int__std_extents_int__18446744073709551615__18446744073709551615___std_layout_right__std_default_accessor_int__ ); return ( std_extents_int__18446744073709551615__18446744073709551615_::__before ( LvalueRef::bind(&raw const ( * ((std_mdspan_int__std_extents_int__18446744073709551615__18446744073709551615___std_layout_right__std_default_accessor_int__::extents ( LvalueRef::bind(this ) , ) ).as_ptr() as *const std_extents_int__18446744073709551615__18446744073709551615_ ) ) ) , std_mdspan_int__std_extents_int__18446744073709551615__18446744073709551615___std_layout_right__std_default_accessor_int__::rank ( ) , ) as u32 ) ;
} pub unsafe fn empty ( this: LvalueRef<Const<Self>> , ) -> bool { let this = (this.as_ptr() as *const std_mdspan_int__std_extents_int__18446744073709551615__18446744073709551615___std_layout_right__std_default_accessor_int__ ); return ( ( std_mdspan_int__std_extents_int__18446744073709551615__18446744073709551615___std_layout_right__std_default_accessor_int__::size ( LvalueRef::bind(this ) , ) ) == ( 0_u32 ) ) ;
} pub unsafe fn extents ( this: LvalueRef<Const<Self>> , ) -> LvalueRef<Const<std_extents_int__18446744073709551615__18446744073709551615_ >> { let this = (this.as_ptr() as *const std_mdspan_int__std_extents_int__18446744073709551615__18446744073709551615___std_layout_right__std_default_accessor_int__ ); return LvalueRef ::bind ( ((std_layout_right_mapping_std_extents_int__18446744073709551615__18446744073709551615__::extents ( LvalueRef::bind(&raw const ( * this ) . mapping_ ) , ) ).as_ptr() as *const std_extents_int__18446744073709551615__18446744073709551615_ ) ) ;
} pub unsafe fn data_handle ( this: LvalueRef<Const<Self>> , ) -> LvalueRef<Const<*mut i32 >> { let this = (this.as_ptr() as *const std_mdspan_int__std_extents_int__18446744073709551615__18446744073709551615___std_layout_right__std_default_accessor_int__ ); return LvalueRef ::bind ( & ( * this ) . data_ ) ;
} }
impl Default for std_mdspan_int__std_extents_int__18446744073709551615__18446744073709551615___std_layout_right__std_default_accessor_int__ { fn default() -> Self { unsafe { std_mdspan_int__std_extents_int__18446744073709551615__18446744073709551615___std_layout_right__std_default_accessor_int__ { data_ : std::ptr::null_mut() , mapping_ : <std_layout_right_mapping_std_extents_int__18446744073709551615__18446744073709551615__ >::default() , accessor_ : <std_default_accessor_int_ >::default() , } } } }
impl std_mdspan_int__std_extents_int___std_layout_right__std_default_accessor_int__ {
    pub unsafe fn constructor_2_1(this: *mut Self, mut data: *mut i32) {
        (&raw mut (*this).data_).write(data);
        {
            temporary!(__tmp_5: std_extents_int_ = ZeroInitialization::zero_init());
            std_layout_right_mapping_std_extents_int__::constructor_2(
                &raw mut (*this).mapping_,
                LvalueRef::bind(temporary!(__tmp_5 = <std_extents_int_>::default())),
            )
        };
        (&raw mut (*this).accessor_).write(<std_default_accessor_int_>::default());
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_mdspan_int__std_extents_int___std_layout_right__std_default_accessor_int__ {
    data_: *mut i32,
    mapping_: std_layout_right_mapping_std_extents_int__,
    accessor_: std_default_accessor_int_,
}
impl std_mdspan_int__std_extents_int___std_layout_right__std_default_accessor_int__ {
    pub unsafe fn rank() -> usize {
        return std_extents_int_::rank();
    }
    pub unsafe fn size(this: LvalueRef<Const<Self>>) -> u32 {
        let this = (this.as_ptr() as *const std_mdspan_int__std_extents_int___std_layout_right__std_default_accessor_int__ );
        return ( std_extents_int_::__before ( LvalueRef::bind(&raw const ( * ((std_mdspan_int__std_extents_int___std_layout_right__std_default_accessor_int__::extents ( LvalueRef::bind(this ) , ) ).as_ptr() as *const std_extents_int_ ) ) ) , std_mdspan_int__std_extents_int___std_layout_right__std_default_accessor_int__::rank ( ) , ) as u32 ) ;
    }
    pub unsafe fn extents(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<std_extents_int_>> {
        let this = (this.as_ptr() as *const std_mdspan_int__std_extents_int___std_layout_right__std_default_accessor_int__ );
        return LvalueRef::bind(
            ((std_layout_right_mapping_std_extents_int__::extents(LvalueRef::bind(
                &raw const (*this).mapping_,
            )))
            .as_ptr() as *const std_extents_int_),
        );
    }
    pub unsafe fn operator_index_13(this: LvalueRef<Const<Self>>) -> LvalueRef<i32> {
        let this = (this.as_ptr() as *const std_mdspan_int__std_extents_int___std_layout_right__std_default_accessor_int__ );
        return LvalueRef::bind(
            (({
                let _p: *mut i32 = (*this).data_;
                let _i: usize = (std_layout_right_mapping_std_extents_int__::operator_call_8(
                    LvalueRef::bind(&raw const (*this).mapping_),
                ) as usize);
                std_default_accessor_int_::access(
                    LvalueRef::bind(&raw const (*this).accessor_),
                    _p,
                    _i,
                )
            })
            .as_ptr() as *mut i32),
        );
    }
}
pub unsafe fn show_5(
    mut name: *const libc::c_char,
    m: LvalueRef<Const<std_mdspan_int__std_extents_unsigned_long__18446744073709551615__18446744073709551615___std_layout_right__std_default_accessor_int__ >>,
) {
    let m = (m.as_ptr() as *const std_mdspan_int__std_extents_unsigned_long__18446744073709551615__18446744073709551615___std_layout_right__std_default_accessor_int__ );
    {
        match (({
            match (({
                match (({
                    match (({
                        match (({
                            match (({
                                {
                                    (*libcc2rs::cout_unsafe()).put_str(
                                        ::std::ffi::CStr::from_ptr((name) as *const libc::c_char)
                                            .to_bytes(),
                                    );
                                };
                                {
                                    (*libcc2rs::cout_unsafe()).put_str(
                                        ::std::ffi::CStr::from_ptr(
                                            (c": ".as_ptr()) as *const libc::c_char,
                                        )
                                        .to_bytes(),
                                    );
                                    &raw mut (*libcc2rs::cout_unsafe())
                                }
                            } as *mut Stream),)
                            {
                                (__tmp_11,) => {
                                    (( * __tmp_11 ) ).put((std_mdspan_int__std_extents_unsigned_long__18446744073709551615__18446744073709551615___std_layout_right__std_default_accessor_int__::extent ( LvalueRef::bind(&raw const ( * m ) ) , 0_usize , ) ));
                                }
                            };
                            {
                                (*libcc2rs::cout_unsafe()).put(('x' as libc::c_char));
                                &raw mut (*libcc2rs::cout_unsafe())
                            }
                        } as *mut Stream),)
                        {
                            (__tmp_10,) => {
                                (( * __tmp_10 ) ).put((std_mdspan_int__std_extents_unsigned_long__18446744073709551615__18446744073709551615___std_layout_right__std_default_accessor_int__::extent ( LvalueRef::bind(&raw const ( * m ) ) , 1_usize , ) ));
                            }
                        };
                        {
                            (*libcc2rs::cout_unsafe()).put_str(
                                ::std::ffi::CStr::from_ptr(
                                    (c" size ".as_ptr()) as *const libc::c_char,
                                )
                                .to_bytes(),
                            );
                            &raw mut (*libcc2rs::cout_unsafe())
                        }
                    } as *mut Stream),)
                    {
                        (__tmp_9,) => {
                            (( * __tmp_9 ) ).put((std_mdspan_int__std_extents_unsigned_long__18446744073709551615__18446744073709551615___std_layout_right__std_default_accessor_int__::size ( LvalueRef::bind(&raw const ( * m ) ) , ) ));
                        }
                    };
                    {
                        (*libcc2rs::cout_unsafe()).put_str(
                            ::std::ffi::CStr::from_ptr(
                                (c" strides ".as_ptr()) as *const libc::c_char,
                            )
                            .to_bytes(),
                        );
                        &raw mut (*libcc2rs::cout_unsafe())
                    }
                } as *mut Stream),)
                {
                    (__tmp_8,) => {
                        (( * __tmp_8 ) ).put((std_mdspan_int__std_extents_unsigned_long__18446744073709551615__18446744073709551615___std_layout_right__std_default_accessor_int__::stride ( LvalueRef::bind(&raw const ( * m ) ) , 0_usize , ) ));
                    }
                };
                {
                    (*libcc2rs::cout_unsafe()).put((',' as libc::c_char));
                    &raw mut (*libcc2rs::cout_unsafe())
                }
            } as *mut Stream),)
            {
                (__tmp_7,) => {
                    (( * __tmp_7 ) ).put((std_mdspan_int__std_extents_unsigned_long__18446744073709551615__18446744073709551615___std_layout_right__std_default_accessor_int__::stride ( LvalueRef::bind(&raw const ( * m ) ) , 1_usize , ) ));
                }
            };
            {
                (*libcc2rs::cout_unsafe()).put((' ' as libc::c_char));
                &raw mut (*libcc2rs::cout_unsafe())
            }
        } as *mut Stream),)
        {
            (__tmp_6,) => {
                (( * __tmp_6 ) ).put((std_mdspan_int__std_extents_unsigned_long__18446744073709551615__18446744073709551615___std_layout_right__std_default_accessor_int__::is_exhaustive ( LvalueRef::bind(&raw const ( * m ) ) , ) ));
            }
        };
        {
            (*libcc2rs::cout_unsafe()).put(('\n' as libc::c_char));
        }
    };
    {
        let mut i: usize = 0_usize;
        'loop_: while ( ( i ) < ( ( std_mdspan_int__std_extents_unsigned_long__18446744073709551615__18446744073709551615___std_layout_right__std_default_accessor_int__::extent ( LvalueRef::bind(&raw const ( * m ) ) , 0_usize , ) as usize ) ) ) { 'for_body: { { let mut j : usize = 0_usize ;
;
;
'loop_: while ( ( j ) < ( ( std_mdspan_int__std_extents_unsigned_long__18446744073709551615__18446744073709551615___std_layout_right__std_default_accessor_int__::extent ( LvalueRef::bind(&raw const ( * m ) ) , 1_usize , ) as usize ) ) ) { 'for_body: { { { let mut __tmp_12 = { ( * ((std_mdspan_int__std_extents_unsigned_long__18446744073709551615__18446744073709551615___std_layout_right__std_default_accessor_int__ :: operator_index_13_unsigned_long_unsigned_long ( LvalueRef::bind(&raw const ( * m ) ) , ( i as u64 ) , ( j as u64 ) , ) ).as_ptr() as *mut i32 ) )  }; ((*libcc2rs::cout_unsafe()) ).put((__tmp_12 )); } ;
 {((*libcc2rs::cout_unsafe()) ).put((( ' ' as libc::c_char ) ));} } ;
} j .prefix_inc() ;
} } {((*libcc2rs::cout_unsafe()) ).put((( '\n' as libc::c_char ) ));} ;
} i .prefix_inc() ;
}
    }
}
pub unsafe fn show_6(
    mut name: *const libc::c_char,
    m: LvalueRef<Const<std_mdspan_int__std_extents_int__3__18446744073709551615___std_layout_right__std_default_accessor_int__ >>,
) {
    let m = (m.as_ptr() as *const std_mdspan_int__std_extents_int__3__18446744073709551615___std_layout_right__std_default_accessor_int__ );
    {
        match (({
            match (({
                match (({
                    match (({
                        match (({
                            match (({
                                {
                                    (*libcc2rs::cout_unsafe()).put_str(
                                        ::std::ffi::CStr::from_ptr((name) as *const libc::c_char)
                                            .to_bytes(),
                                    );
                                };
                                {
                                    (*libcc2rs::cout_unsafe()).put_str(
                                        ::std::ffi::CStr::from_ptr(
                                            (c": ".as_ptr()) as *const libc::c_char,
                                        )
                                        .to_bytes(),
                                    );
                                    &raw mut (*libcc2rs::cout_unsafe())
                                }
                            } as *mut Stream),)
                            {
                                (__tmp_18,) => {
                                    (( * __tmp_18 ) ).put((std_mdspan_int__std_extents_int__3__18446744073709551615___std_layout_right__std_default_accessor_int__::extent ( LvalueRef::bind(&raw const ( * m ) ) , 0_usize , ) ));
                                }
                            };
                            {
                                (*libcc2rs::cout_unsafe()).put(('x' as libc::c_char));
                                &raw mut (*libcc2rs::cout_unsafe())
                            }
                        } as *mut Stream),)
                        {
                            (__tmp_17,) => {
                                (( * __tmp_17 ) ).put((std_mdspan_int__std_extents_int__3__18446744073709551615___std_layout_right__std_default_accessor_int__::extent ( LvalueRef::bind(&raw const ( * m ) ) , 1_usize , ) ));
                            }
                        };
                        {
                            (*libcc2rs::cout_unsafe()).put_str(
                                ::std::ffi::CStr::from_ptr(
                                    (c" size ".as_ptr()) as *const libc::c_char,
                                )
                                .to_bytes(),
                            );
                            &raw mut (*libcc2rs::cout_unsafe())
                        }
                    } as *mut Stream),)
                    {
                        (__tmp_16,) => {
                            (( * __tmp_16 ) ).put((std_mdspan_int__std_extents_int__3__18446744073709551615___std_layout_right__std_default_accessor_int__::size ( LvalueRef::bind(&raw const ( * m ) ) , ) ));
                        }
                    };
                    {
                        (*libcc2rs::cout_unsafe()).put_str(
                            ::std::ffi::CStr::from_ptr(
                                (c" strides ".as_ptr()) as *const libc::c_char,
                            )
                            .to_bytes(),
                        );
                        &raw mut (*libcc2rs::cout_unsafe())
                    }
                } as *mut Stream),)
                {
                    (__tmp_15,) => {
                        (( * __tmp_15 ) ).put((std_mdspan_int__std_extents_int__3__18446744073709551615___std_layout_right__std_default_accessor_int__::stride ( LvalueRef::bind(&raw const ( * m ) ) , 0_usize , ) ));
                    }
                };
                {
                    (*libcc2rs::cout_unsafe()).put((',' as libc::c_char));
                    &raw mut (*libcc2rs::cout_unsafe())
                }
            } as *mut Stream),)
            {
                (__tmp_14,) => {
                    (( * __tmp_14 ) ).put((std_mdspan_int__std_extents_int__3__18446744073709551615___std_layout_right__std_default_accessor_int__::stride ( LvalueRef::bind(&raw const ( * m ) ) , 1_usize , ) ));
                }
            };
            {
                (*libcc2rs::cout_unsafe()).put((' ' as libc::c_char));
                &raw mut (*libcc2rs::cout_unsafe())
            }
        } as *mut Stream),)
        {
            (__tmp_13,) => {
                (( * __tmp_13 ) ).put((std_mdspan_int__std_extents_int__3__18446744073709551615___std_layout_right__std_default_accessor_int__::is_exhaustive ( LvalueRef::bind(&raw const ( * m ) ) , ) ));
            }
        };
        {
            (*libcc2rs::cout_unsafe()).put(('\n' as libc::c_char));
        }
    };
    {
        let mut i: usize = 0_usize;
        'loop_: while ( ( i ) < ( ( std_mdspan_int__std_extents_int__3__18446744073709551615___std_layout_right__std_default_accessor_int__::extent ( LvalueRef::bind(&raw const ( * m ) ) , 0_usize , ) as usize ) ) ) { 'for_body: { { let mut j : usize = 0_usize ;
;
;
'loop_: while ( ( j ) < ( ( std_mdspan_int__std_extents_int__3__18446744073709551615___std_layout_right__std_default_accessor_int__::extent ( LvalueRef::bind(&raw const ( * m ) ) , 1_usize , ) as usize ) ) ) { 'for_body: { { { let mut __tmp_19 = { ( * ((std_mdspan_int__std_extents_int__3__18446744073709551615___std_layout_right__std_default_accessor_int__ :: operator_index_13_unsigned_long_unsigned_long ( LvalueRef::bind(&raw const ( * m ) ) , ( i as u64 ) , ( j as u64 ) , ) ).as_ptr() as *mut i32 ) )  }; ((*libcc2rs::cout_unsafe()) ).put((__tmp_19 )); } ;
 {((*libcc2rs::cout_unsafe()) ).put((( ' ' as libc::c_char ) ));} } ;
} j .prefix_inc() ;
} } {((*libcc2rs::cout_unsafe()) ).put((( '\n' as libc::c_char ) ));} ;
} i .prefix_inc() ;
}
    }
}
pub unsafe fn show_7(
    mut name: *const libc::c_char,
    m: LvalueRef<Const<std_mdspan_int__std_extents_int__18446744073709551615__18446744073709551615___std_layout_left__std_default_accessor_int__ >>,
) {
    let m = (m.as_ptr() as *const std_mdspan_int__std_extents_int__18446744073709551615__18446744073709551615___std_layout_left__std_default_accessor_int__ );
    {
        match (({
            match (({
                match (({
                    match (({
                        match (({
                            match (({
                                {
                                    (*libcc2rs::cout_unsafe()).put_str(
                                        ::std::ffi::CStr::from_ptr((name) as *const libc::c_char)
                                            .to_bytes(),
                                    );
                                };
                                {
                                    (*libcc2rs::cout_unsafe()).put_str(
                                        ::std::ffi::CStr::from_ptr(
                                            (c": ".as_ptr()) as *const libc::c_char,
                                        )
                                        .to_bytes(),
                                    );
                                    &raw mut (*libcc2rs::cout_unsafe())
                                }
                            } as *mut Stream),)
                            {
                                (__tmp_25,) => {
                                    (( * __tmp_25 ) ).put((std_mdspan_int__std_extents_int__18446744073709551615__18446744073709551615___std_layout_left__std_default_accessor_int__::extent ( LvalueRef::bind(&raw const ( * m ) ) , 0_usize , ) ));
                                }
                            };
                            {
                                (*libcc2rs::cout_unsafe()).put(('x' as libc::c_char));
                                &raw mut (*libcc2rs::cout_unsafe())
                            }
                        } as *mut Stream),)
                        {
                            (__tmp_24,) => {
                                (( * __tmp_24 ) ).put((std_mdspan_int__std_extents_int__18446744073709551615__18446744073709551615___std_layout_left__std_default_accessor_int__::extent ( LvalueRef::bind(&raw const ( * m ) ) , 1_usize , ) ));
                            }
                        };
                        {
                            (*libcc2rs::cout_unsafe()).put_str(
                                ::std::ffi::CStr::from_ptr(
                                    (c" size ".as_ptr()) as *const libc::c_char,
                                )
                                .to_bytes(),
                            );
                            &raw mut (*libcc2rs::cout_unsafe())
                        }
                    } as *mut Stream),)
                    {
                        (__tmp_23,) => {
                            (( * __tmp_23 ) ).put((std_mdspan_int__std_extents_int__18446744073709551615__18446744073709551615___std_layout_left__std_default_accessor_int__::size ( LvalueRef::bind(&raw const ( * m ) ) , ) ));
                        }
                    };
                    {
                        (*libcc2rs::cout_unsafe()).put_str(
                            ::std::ffi::CStr::from_ptr(
                                (c" strides ".as_ptr()) as *const libc::c_char,
                            )
                            .to_bytes(),
                        );
                        &raw mut (*libcc2rs::cout_unsafe())
                    }
                } as *mut Stream),)
                {
                    (__tmp_22,) => {
                        (( * __tmp_22 ) ).put((std_mdspan_int__std_extents_int__18446744073709551615__18446744073709551615___std_layout_left__std_default_accessor_int__::stride ( LvalueRef::bind(&raw const ( * m ) ) , 0_usize , ) ));
                    }
                };
                {
                    (*libcc2rs::cout_unsafe()).put((',' as libc::c_char));
                    &raw mut (*libcc2rs::cout_unsafe())
                }
            } as *mut Stream),)
            {
                (__tmp_21,) => {
                    (( * __tmp_21 ) ).put((std_mdspan_int__std_extents_int__18446744073709551615__18446744073709551615___std_layout_left__std_default_accessor_int__::stride ( LvalueRef::bind(&raw const ( * m ) ) , 1_usize , ) ));
                }
            };
            {
                (*libcc2rs::cout_unsafe()).put((' ' as libc::c_char));
                &raw mut (*libcc2rs::cout_unsafe())
            }
        } as *mut Stream),)
        {
            (__tmp_20,) => {
                (( * __tmp_20 ) ).put((std_mdspan_int__std_extents_int__18446744073709551615__18446744073709551615___std_layout_left__std_default_accessor_int__::is_exhaustive ( LvalueRef::bind(&raw const ( * m ) ) , ) ));
            }
        };
        {
            (*libcc2rs::cout_unsafe()).put(('\n' as libc::c_char));
        }
    };
    {
        let mut i: usize = 0_usize;
        'loop_: while ( ( i ) < ( ( std_mdspan_int__std_extents_int__18446744073709551615__18446744073709551615___std_layout_left__std_default_accessor_int__::extent ( LvalueRef::bind(&raw const ( * m ) ) , 0_usize , ) as usize ) ) ) { 'for_body: { { let mut j : usize = 0_usize ;
;
;
'loop_: while ( ( j ) < ( ( std_mdspan_int__std_extents_int__18446744073709551615__18446744073709551615___std_layout_left__std_default_accessor_int__::extent ( LvalueRef::bind(&raw const ( * m ) ) , 1_usize , ) as usize ) ) ) { 'for_body: { { { let mut __tmp_26 = { ( * ((std_mdspan_int__std_extents_int__18446744073709551615__18446744073709551615___std_layout_left__std_default_accessor_int__ :: operator_index_13_unsigned_long_unsigned_long ( LvalueRef::bind(&raw const ( * m ) ) , ( i as u64 ) , ( j as u64 ) , ) ).as_ptr() as *mut i32 ) )  }; ((*libcc2rs::cout_unsafe()) ).put((__tmp_26 )); } ;
 {((*libcc2rs::cout_unsafe()) ).put((( ' ' as libc::c_char ) ));} } ;
} j .prefix_inc() ;
} } {((*libcc2rs::cout_unsafe()) ).put((( '\n' as libc::c_char ) ));} ;
} i .prefix_inc() ;
}
    }
}
pub unsafe fn show_8(
    mut name: *const libc::c_char,
    m: LvalueRef<Const<std_mdspan_int__std_extents_unsigned_long__18446744073709551615__18446744073709551615___std_layout_stride__std_default_accessor_int__ >>,
) {
    let m = (m.as_ptr() as *const std_mdspan_int__std_extents_unsigned_long__18446744073709551615__18446744073709551615___std_layout_stride__std_default_accessor_int__ );
    {
        match (({
            match (({
                match (({
                    match (({
                        match (({
                            match (({
                                {
                                    (*libcc2rs::cout_unsafe()).put_str(
                                        ::std::ffi::CStr::from_ptr((name) as *const libc::c_char)
                                            .to_bytes(),
                                    );
                                };
                                {
                                    (*libcc2rs::cout_unsafe()).put_str(
                                        ::std::ffi::CStr::from_ptr(
                                            (c": ".as_ptr()) as *const libc::c_char,
                                        )
                                        .to_bytes(),
                                    );
                                    &raw mut (*libcc2rs::cout_unsafe())
                                }
                            } as *mut Stream),)
                            {
                                (__tmp_32,) => {
                                    (( * __tmp_32 ) ).put((std_mdspan_int__std_extents_unsigned_long__18446744073709551615__18446744073709551615___std_layout_stride__std_default_accessor_int__::extent ( LvalueRef::bind(&raw const ( * m ) ) , 0_usize , ) ));
                                }
                            };
                            {
                                (*libcc2rs::cout_unsafe()).put(('x' as libc::c_char));
                                &raw mut (*libcc2rs::cout_unsafe())
                            }
                        } as *mut Stream),)
                        {
                            (__tmp_31,) => {
                                (( * __tmp_31 ) ).put((std_mdspan_int__std_extents_unsigned_long__18446744073709551615__18446744073709551615___std_layout_stride__std_default_accessor_int__::extent ( LvalueRef::bind(&raw const ( * m ) ) , 1_usize , ) ));
                            }
                        };
                        {
                            (*libcc2rs::cout_unsafe()).put_str(
                                ::std::ffi::CStr::from_ptr(
                                    (c" size ".as_ptr()) as *const libc::c_char,
                                )
                                .to_bytes(),
                            );
                            &raw mut (*libcc2rs::cout_unsafe())
                        }
                    } as *mut Stream),)
                    {
                        (__tmp_30,) => {
                            (( * __tmp_30 ) ).put((std_mdspan_int__std_extents_unsigned_long__18446744073709551615__18446744073709551615___std_layout_stride__std_default_accessor_int__::size ( LvalueRef::bind(&raw const ( * m ) ) , ) ));
                        }
                    };
                    {
                        (*libcc2rs::cout_unsafe()).put_str(
                            ::std::ffi::CStr::from_ptr(
                                (c" strides ".as_ptr()) as *const libc::c_char,
                            )
                            .to_bytes(),
                        );
                        &raw mut (*libcc2rs::cout_unsafe())
                    }
                } as *mut Stream),)
                {
                    (__tmp_29,) => {
                        (( * __tmp_29 ) ).put((std_mdspan_int__std_extents_unsigned_long__18446744073709551615__18446744073709551615___std_layout_stride__std_default_accessor_int__::stride ( LvalueRef::bind(&raw const ( * m ) ) , 0_usize , ) ));
                    }
                };
                {
                    (*libcc2rs::cout_unsafe()).put((',' as libc::c_char));
                    &raw mut (*libcc2rs::cout_unsafe())
                }
            } as *mut Stream),)
            {
                (__tmp_28,) => {
                    (( * __tmp_28 ) ).put((std_mdspan_int__std_extents_unsigned_long__18446744073709551615__18446744073709551615___std_layout_stride__std_default_accessor_int__::stride ( LvalueRef::bind(&raw const ( * m ) ) , 1_usize , ) ));
                }
            };
            {
                (*libcc2rs::cout_unsafe()).put((' ' as libc::c_char));
                &raw mut (*libcc2rs::cout_unsafe())
            }
        } as *mut Stream),)
        {
            (__tmp_27,) => {
                (( * __tmp_27 ) ).put((std_mdspan_int__std_extents_unsigned_long__18446744073709551615__18446744073709551615___std_layout_stride__std_default_accessor_int__::is_exhaustive ( LvalueRef::bind(&raw const ( * m ) ) , ) ));
            }
        };
        {
            (*libcc2rs::cout_unsafe()).put(('\n' as libc::c_char));
        }
    };
    {
        let mut i: usize = 0_usize;
        'loop_: while ( ( i ) < ( ( std_mdspan_int__std_extents_unsigned_long__18446744073709551615__18446744073709551615___std_layout_stride__std_default_accessor_int__::extent ( LvalueRef::bind(&raw const ( * m ) ) , 0_usize , ) as usize ) ) ) { 'for_body: { { let mut j : usize = 0_usize ;
;
;
'loop_: while ( ( j ) < ( ( std_mdspan_int__std_extents_unsigned_long__18446744073709551615__18446744073709551615___std_layout_stride__std_default_accessor_int__::extent ( LvalueRef::bind(&raw const ( * m ) ) , 1_usize , ) as usize ) ) ) { 'for_body: { { { let mut __tmp_33 = { ( * ((std_mdspan_int__std_extents_unsigned_long__18446744073709551615__18446744073709551615___std_layout_stride__std_default_accessor_int__ :: operator_index_13_unsigned_long_unsigned_long ( LvalueRef::bind(&raw const ( * m ) ) , ( i as u64 ) , ( j as u64 ) , ) ).as_ptr() as *mut i32 ) )  }; ((*libcc2rs::cout_unsafe()) ).put((__tmp_33 )); } ;
 {((*libcc2rs::cout_unsafe()) ).put((( ' ' as libc::c_char ) ));} } ;
} j .prefix_inc() ;
} } {((*libcc2rs::cout_unsafe()) ).put((( '\n' as libc::c_char ) ));} ;
} i .prefix_inc() ;
}
    }
}
pub unsafe fn show_9(
    mut name: *const libc::c_char,
    m: LvalueRef<Const<std_mdspan_const_int__std_extents_int__2__2___std_layout_left__Doubled_>>,
) {
    let m = (m.as_ptr()
        as *const std_mdspan_const_int__std_extents_int__2__2___std_layout_left__Doubled_);
    {
        match (({
            match (({
                match (({
                    match (({
                        match (({
                            match (({
                                {
                                    (*libcc2rs::cout_unsafe()).put_str(
                                        ::std::ffi::CStr::from_ptr((name) as *const libc::c_char)
                                            .to_bytes(),
                                    );
                                };
                                {
                                    (*libcc2rs::cout_unsafe()).put_str(
                                        ::std::ffi::CStr::from_ptr(
                                            (c": ".as_ptr()) as *const libc::c_char,
                                        )
                                        .to_bytes(),
                                    );
                                    &raw mut (*libcc2rs::cout_unsafe())
                                }
                            } as *mut Stream),)
                            {
                                (__tmp_39,) => {
                                    (( * __tmp_39 ) ).put((std_mdspan_const_int__std_extents_int__2__2___std_layout_left__Doubled_::extent ( LvalueRef::bind(&raw const ( * m ) ) , 0_usize , ) ));
                                }
                            };
                            {
                                (*libcc2rs::cout_unsafe()).put(('x' as libc::c_char));
                                &raw mut (*libcc2rs::cout_unsafe())
                            }
                        } as *mut Stream),)
                        {
                            (__tmp_38,) => {
                                (( * __tmp_38 ) ).put((std_mdspan_const_int__std_extents_int__2__2___std_layout_left__Doubled_::extent ( LvalueRef::bind(&raw const ( * m ) ) , 1_usize , ) ));
                            }
                        };
                        {
                            (*libcc2rs::cout_unsafe()).put_str(
                                ::std::ffi::CStr::from_ptr(
                                    (c" size ".as_ptr()) as *const libc::c_char,
                                )
                                .to_bytes(),
                            );
                            &raw mut (*libcc2rs::cout_unsafe())
                        }
                    } as *mut Stream),)
                    {
                        (__tmp_37,) => {
                            (( * __tmp_37 ) ).put((std_mdspan_const_int__std_extents_int__2__2___std_layout_left__Doubled_::size ( LvalueRef::bind(&raw const ( * m ) ) , ) ));
                        }
                    };
                    {
                        (*libcc2rs::cout_unsafe()).put_str(
                            ::std::ffi::CStr::from_ptr(
                                (c" strides ".as_ptr()) as *const libc::c_char,
                            )
                            .to_bytes(),
                        );
                        &raw mut (*libcc2rs::cout_unsafe())
                    }
                } as *mut Stream),)
                {
                    (__tmp_36,) => {
                        (( * __tmp_36 ) ).put((std_mdspan_const_int__std_extents_int__2__2___std_layout_left__Doubled_::stride ( LvalueRef::bind(&raw const ( * m ) ) , 0_usize , ) ));
                    }
                };
                {
                    (*libcc2rs::cout_unsafe()).put((',' as libc::c_char));
                    &raw mut (*libcc2rs::cout_unsafe())
                }
            } as *mut Stream),)
            {
                (__tmp_35,) => {
                    (( * __tmp_35 ) ).put((std_mdspan_const_int__std_extents_int__2__2___std_layout_left__Doubled_::stride ( LvalueRef::bind(&raw const ( * m ) ) , 1_usize , ) ));
                }
            };
            {
                (*libcc2rs::cout_unsafe()).put((' ' as libc::c_char));
                &raw mut (*libcc2rs::cout_unsafe())
            }
        } as *mut Stream),)
        {
            (__tmp_34,) => {
                (( * __tmp_34 ) ).put((std_mdspan_const_int__std_extents_int__2__2___std_layout_left__Doubled_::is_exhaustive ( LvalueRef::bind(&raw const ( * m ) ) , ) ));
            }
        };
        {
            (*libcc2rs::cout_unsafe()).put(('\n' as libc::c_char));
        }
    };
    {
        let mut i: usize = 0_usize;
        'loop_: while ((i)
            < (std_mdspan_const_int__std_extents_int__2__2___std_layout_left__Doubled_::extent(
                LvalueRef::bind(&raw const (*m)),
                0_usize,
            ) as usize))
        {
            'for_body: {
                {
                    let mut j: usize = 0_usize;
                    'loop_: while ( ( j ) < ( ( std_mdspan_const_int__std_extents_int__2__2___std_layout_left__Doubled_::extent ( LvalueRef::bind(&raw const ( * m ) ) , 1_usize , ) as usize ) ) ) { 'for_body: { { { let mut __tmp_40 = { std_mdspan_const_int__std_extents_int__2__2___std_layout_left__Doubled_ :: operator_index_13_unsigned_long_unsigned_long ( LvalueRef::bind(&raw const ( * m ) ) , ( i as u64 ) , ( j as u64 ) , )  }; ((*libcc2rs::cout_unsafe()) ).put((__tmp_40 )); } ;
 {((*libcc2rs::cout_unsafe()) ).put((( ' ' as libc::c_char ) ));} } ;
} j .prefix_inc() ;
}
                }
                {
                    (*libcc2rs::cout_unsafe()).put(('\n' as libc::c_char));
                };
            }
            i.prefix_inc();
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Doubled {
    __empty: u8,
}
impl Doubled {
    pub unsafe fn access(this: LvalueRef<Const<Self>>, mut p: *const i32, mut i: usize) -> i32 {
        let this = (this.as_ptr() as *const Doubled);
        return ((*p.offset((i) as isize)) * (2));
    }
    pub unsafe fn offset(
        this: LvalueRef<Const<Self>>,
        mut p: *const i32,
        mut i: usize,
    ) -> *const i32 {
        let this = (this.as_ptr() as *const Doubled);
        return p.offset((i) as isize);
    }
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    object!(v, (CxxVector<i32>), |v| Constructor::construct(
        (v),
        ((24_usize),)
    ));
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (24)) {
            'for_body: {
                (*(v).element((i as usize))) = i;
            }
            i.prefix_inc();
        }
    }
    object!(a, std_mdspan_int__std_extents_unsigned_long__18446744073709551615__18446744073709551615___std_layout_right__std_default_accessor_int__::constructor_2_1((v ).data() , 4 , 6 ));
    show_5(c"right".as_ptr(), LvalueRef::bind(&a));
    ( * ((std_mdspan_int__std_extents_unsigned_long__18446744073709551615__18446744073709551615___std_layout_right__std_default_accessor_int__ :: operator_index_13_int_int ( LvalueRef::bind(&raw const a ) , 1 , 2 , ) ).as_ptr() as *mut i32 ) ) = 100 ;
    {
        {
            let mut __tmp_41 = { (*(v).element((8_usize))) };
            (*libcc2rs::cout_unsafe()).put((__tmp_41));
        };
        {
            (*libcc2rs::cout_unsafe()).put(('\n' as libc::c_char));
        }
    };
    object!(b, std_mdspan_int__std_extents_int__3__18446744073709551615___std_layout_right__std_default_accessor_int__::constructor_2_1((v ).data() , 8 ));
    show_6(c"mixed".as_ptr(), LvalueRef::bind(&b));
    {
        {
            match (({
                let mut __tmp_43 = {
                    ( std_mdspan_int__std_extents_int__3__18446744073709551615___std_layout_right__std_default_accessor_int__::rank_dynamic ( ) as u64 )
                };
                {
                    (*libcc2rs::cout_unsafe()).put((__tmp_43));
                    &raw mut (*libcc2rs::cout_unsafe())
                }
            } as *mut Stream),)
            {
                (__tmp_42,) => {
                    (( * __tmp_42 ) ).put((( std_mdspan_int__std_extents_int__3__18446744073709551615___std_layout_right__std_default_accessor_int__::static_extent ( 0_usize , ) as u64 ) ));
                }
            };
            {
                (*libcc2rs::cout_unsafe()).put((::std::mem::size_of::<i32>() as u64));
            }
        };
        {
            (*libcc2rs::cout_unsafe()).put(('\n' as libc::c_char));
        }
    };
    object!(c, std_mdspan_int__std_extents_int__18446744073709551615__18446744073709551615___std_layout_left__std_default_accessor_int__::constructor_2_1((v ).data() , 3 , 4 ));
    show_7(c"left".as_ptr(), LvalueRef::bind(&c));
    object!(map, (std_layout_stride_mapping_std_extents_unsigned_long__18446744073709551615__18446744073709551615__ ), |map| { temporary!(__tmp_44: std_extents_unsigned_long__18446744073709551615__18446744073709551615_ = ZeroInitialization::zero_init());temporary!(__tmp_45: [u64; 2] = ZeroInitialization::zero_init());std_layout_stride_mapping_std_extents_unsigned_long__18446744073709551615__18446744073709551615__::constructor_2_1(map, LvalueRef::bind(temporary!(__tmp_44, std_extents_unsigned_long__18446744073709551615__18446744073709551615_::constructor_2_1(&raw mut __tmp_44, 2 , 3 ) ) ), LvalueRef::bind(temporary!(__tmp_45 = ([ 12_u64 , 2_u64 , ] ) ) ))  });
    object!(d, std_mdspan_int__std_extents_unsigned_long__18446744073709551615__18446744073709551615___std_layout_stride__std_default_accessor_int__::constructor_6((v ).data() , LvalueRef::bind(& map )));
    show_8(c"stride".as_ptr(), LvalueRef::bind(&d));
    {
        {
            let mut __tmp_46 = {
                std_layout_stride_mapping_std_extents_unsigned_long__18446744073709551615__18446744073709551615__::required_span_size ( LvalueRef::bind(&raw const map ) , )
            };
            (*libcc2rs::cout_unsafe()).put((__tmp_46));
        };
        {
            (*libcc2rs::cout_unsafe()).put(('\n' as libc::c_char));
        }
    };
    object!(
        e,
        (std_mdspan_const_int__std_extents_int__2__2___std_layout_left__Doubled_),
        |e| {
            temporary!(__tmp_47: std_layout_left_mapping_std_extents_int__2__2__ = ZeroInitialization::zero_init());
            temporary!(__tmp_48: Doubled = ZeroInitialization::zero_init());
            std_mdspan_const_int__std_extents_int__2__2___std_layout_left__Doubled_::constructor_7(
                e,
                ((v).data()).cast_const(),
                LvalueRef::bind(temporary!(
                    __tmp_47 = <std_layout_left_mapping_std_extents_int__2__2__>::default()
                )),
                LvalueRef::bind(temporary!(__tmp_48 = <Doubled>::default())),
            )
        }
    );
    show_9(c"doubled".as_ptr(), LvalueRef::bind(&e));
    let mut raw_: [i32; 5] = [5, 4, 3, 2, 1];
    object!(f, std_mdspan_int__std_extents_unsigned_long__5___std_layout_right__std_default_accessor_int__::constructor_2_1(raw_ .as_mut_ptr() ));
    {
        match ((match (({
            let mut __tmp_51 = {
                std_mdspan_int__std_extents_unsigned_long__5___std_layout_right__std_default_accessor_int__::extent ( LvalueRef::bind(&raw const f ) , 0_usize , )
            };
            {
                (*libcc2rs::cout_unsafe()).put((__tmp_51));
                &raw mut (*libcc2rs::cout_unsafe())
            }
        } as *mut Stream),)
        {
            (__tmp_50,) => {
                (( * __tmp_50 ) ).put((( * ((std_mdspan_int__std_extents_unsigned_long__5___std_layout_right__std_default_accessor_int__ :: operator_index_13_int ( LvalueRef::bind(&raw const f ) , 1 , ) ).as_ptr() as *mut i32 ) ) ));
                &raw mut (*__tmp_50)
            }
        } as *mut Stream),)
        {
            (__tmp_49,) => {
                (( * __tmp_49 ) ).put((( std_mdspan_int__std_extents_unsigned_long__5___std_layout_right__std_default_accessor_int__::static_extent ( 0_usize , ) as u64 ) ));
            }
        };
        {
            (*libcc2rs::cout_unsafe()).put(('\n' as libc::c_char));
        }
    };
    object!(g, std_mdspan_const_int__std_extents_int__18446744073709551615__18446744073709551615___std_layout_right__std_default_accessor_const_int__::constructor_8_1(LvalueRef::bind(& b )));
    {
        temporary!(__tmp_54: [i32; 2] = ZeroInitialization::zero_init());
        {
            match (({
                let mut __tmp_53 = {
                    ( ( * ((( { temporary!(__tmp_54 = ([ 2 , 1 , ] ) ); std_mdspan_const_int__std_extents_int__18446744073709551615__18446744073709551615___std_layout_right__std_default_accessor_const_int__ :: operator_index_14_int ( LvalueRef::bind(&raw const g ) , LvalueRef ::bind ( & mut __tmp_54 ) , ) } ) ).as_ptr() as *const i32 ) ) )
                };
                {
                    (*libcc2rs::cout_unsafe()).put((__tmp_53));
                    &raw mut (*libcc2rs::cout_unsafe())
                }
            } as *mut Stream),)
            {
                (__tmp_52,) => {
                    (( * __tmp_52 ) ).put((( ( { let _a: *const std_extents_int__18446744073709551615__18446744073709551615_  = ((std_mdspan_const_int__std_extents_int__18446744073709551615__18446744073709551615___std_layout_right__std_default_accessor_const_int__::extents ( LvalueRef::bind(&raw const g ) , ) ).as_ptr() as *const std_extents_int__18446744073709551615__18446744073709551615_ ) ; operator_eq_2 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( ((std_mdspan_int__std_extents_int__3__18446744073709551615___std_layout_right__std_default_accessor_int__::extents ( LvalueRef::bind(&raw const b ) , ) ).as_ptr() as *const std_extents_int__3__18446744073709551615_ ) ) , ) } ) ) ));
                }
            };
            {
                (*libcc2rs::cout_unsafe()).put(('\n' as libc::c_char));
            }
        }
    };
    object!(h, std_mdspan_int__std_extents_int__2__3__4___std_layout_right__std_default_accessor_int__::constructor_2_1((v ).data() ));
    {
        match ((match ((match (({
            {
                let mut __tmp_58 = {
                    ( * ((std_mdspan_int__std_extents_int__2__3__4___std_layout_right__std_default_accessor_int__ :: operator_index_13_int_int_int ( LvalueRef::bind(&raw const h ) , 1 , 2 , 3 , ) ).as_ptr() as *mut i32 ) )
                };
                (*libcc2rs::cout_unsafe()).put((__tmp_58));
            };
            {
                (*libcc2rs::cout_unsafe()).put((' ' as libc::c_char));
                &raw mut (*libcc2rs::cout_unsafe())
            }
        } as *mut Stream),)
        {
            (__tmp_57,) => {
                (( * __tmp_57 ) ).put((std_mdspan_int__std_extents_int__2__3__4___std_layout_right__std_default_accessor_int__::stride ( LvalueRef::bind(&raw const h ) , 0_usize , ) ));
                &raw mut (*__tmp_57)
            }
        } as *mut Stream),)
        {
            (__tmp_56,) => {
                (( * __tmp_56 ) ).put((std_mdspan_int__std_extents_int__2__3__4___std_layout_right__std_default_accessor_int__::stride ( LvalueRef::bind(&raw const h ) , 1_usize , ) ));
                &raw mut (*__tmp_56)
            }
        } as *mut Stream),)
        {
            (__tmp_55,) => {
                (( * __tmp_55 ) ).put((std_mdspan_int__std_extents_int__2__3__4___std_layout_right__std_default_accessor_int__::stride ( LvalueRef::bind(&raw const h ) , 2_usize , ) ));
            }
        };
        {
            (*libcc2rs::cout_unsafe()).put(('\n' as libc::c_char));
        }
    };
    object!(
        x,
        std_extents_int__2__18446744073709551615_::constructor_2_1(7)
    );
    object!(
        y,
        std_extents_unsigned_long__18446744073709551615__18446744073709551615_::constructor_2_1(
            3, 4
        )
    );
    {
        temporary!(__tmp_62: std_extents_int__2__7_ = ZeroInitialization::zero_init());
        {
            match ((match (({
                let mut __tmp_61 = {
                    std_extents_int__2__18446744073709551615_::extent(
                        LvalueRef::bind(&raw const x),
                        1_usize,
                    )
                };
                {
                    (*libcc2rs::cout_unsafe()).put((__tmp_61));
                    &raw mut (*libcc2rs::cout_unsafe())
                }
            } as *mut Stream),)
            {
                (__tmp_60,) => {
                    (( * __tmp_60 ) ).put((( std_extents_unsigned_long__18446744073709551615__18446744073709551615_::rank ( ) as u64 ) ));
                    &raw mut (*__tmp_60)
                }
            } as *mut Stream),)
            {
                (__tmp_59,) => {
                    (*__tmp_59).put(
                        ({
                            temporary!(__tmp_62 = <std_extents_int__2__7_>::default());
                            operator_eq_3(LvalueRef::bind(&mut __tmp_62), LvalueRef::bind(&x))
                        }),
                    );
                }
            };
            {
                (*libcc2rs::cout_unsafe()).put(('\n' as libc::c_char));
            }
        }
    };
    let mut empty : std_mdspan_int__std_extents_int__18446744073709551615__18446744073709551615___std_layout_right__std_default_accessor_int__ = <std_mdspan_int__std_extents_int__18446744073709551615__18446744073709551615___std_layout_right__std_default_accessor_int__ >::default() ;
    {
        match (({
            let mut __tmp_64 = {
                std_mdspan_int__std_extents_int__18446744073709551615__18446744073709551615___std_layout_right__std_default_accessor_int__::empty ( LvalueRef::bind(&raw const empty ) , )
            };
            {
                (*libcc2rs::cout_unsafe()).put((__tmp_64));
                &raw mut (*libcc2rs::cout_unsafe())
            }
        } as *mut Stream),)
        {
            (__tmp_63,) => {
                (( * __tmp_63 ) ).put((( ( ( * ((std_mdspan_int__std_extents_int__18446744073709551615__18446744073709551615___std_layout_right__std_default_accessor_int__::data_handle ( LvalueRef::bind(&raw const empty ) , ) ).as_ptr() as *const *mut i32 ) ) ).is_null() ) ));
            }
        };
        {
            (*libcc2rs::cout_unsafe()).put(('\n' as libc::c_char));
        }
    };
    object!(zero, std_mdspan_int__std_extents_int___std_layout_right__std_default_accessor_int__::constructor_2_1((v ).data() ));
    {
        match (({
            let mut __tmp_66 = {
                ( * ((std_mdspan_int__std_extents_int___std_layout_right__std_default_accessor_int__ :: operator_index_13 ( LvalueRef::bind(&raw const zero ) , ) ).as_ptr() as *mut i32 ) )
            };
            {
                (*libcc2rs::cout_unsafe()).put((__tmp_66));
                &raw mut (*libcc2rs::cout_unsafe())
            }
        } as *mut Stream),)
        {
            (__tmp_65,) => {
                (( * __tmp_65 ) ).put((std_mdspan_int__std_extents_int___std_layout_right__std_default_accessor_int__::size ( LvalueRef::bind(&raw const zero ) , ) ));
            }
        };
        {
            (*libcc2rs::cout_unsafe()).put(('\n' as libc::c_char));
        }
    };
    0
}
pub unsafe fn __cpp2rust_init_globals() {
    libcc2rs::LazyStatic::get(&raw mut dynamic_extent_1);
    libcc2rs::LazyStatic::get(&raw mut __cpp2rust_static_size_4);
}
