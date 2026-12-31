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
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_integer_sequence_unsigned_long__0__1_ {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(32)]
pub struct itimerspec {
    #[offset(0)]
    #[byte_size(16)]
    pub it_interval: libcc2rs::Timespec,
    #[offset(16)]
    #[byte_size(16)]
    pub it_value: libcc2rs::Timespec,
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(VaArg, FnPtrArg, Trivial, ByteRepr, Clone, ZeroInitialization)]
#[byte_size(8)]
pub struct sigval {
    #[offset(0)]
    #[byte_size(8)]
    #[array_len(8)]
    __bytes: Box<[u8]>,
}
impl sigval {
    pub fn sival_int(this: Ptr<Self>) -> Ptr<i32> {
        this.reinterpret_cast()
    }
    pub fn sival_ptr(this: Ptr<Self>) -> Ptr<AnyPtr> {
        this.reinterpret_cast()
    }
}
pub fn cmp_equal_0(mut t_: i32, mut u_: i32) -> bool {
    const _: () = assert!(true, "__is_standard_integer<_Tp>::value");;
    const _: () = assert!(true, "__is_standard_integer<_Up>::value");;
    {
        return (t_ == u_);
    }
    panic!("ub: non-void function does not return a value")
}
libcc2rs::shared_static!(
    pub static dynamic_extent_1: Value<usize> = Rc::new(RefCell::new((-1_i32 as usize)));
);
impl std_extents_unsigned_long__18446744073709551615__18446744073709551615_ {
    pub fn constructor_2_1(this: Ptr<Self>, mut sizes_0: i32, mut sizes_1: i32) {
        field!(this, dynamic_).write(Box::<[_]>::from([0; 2]));
        let all: Value<Box<[u64]>> = Rc::new(RefCell::new(Box::<[_]>::from([
            ((sizes_0) as u64),
            ((sizes_1) as u64),
        ])));
        ({
            std_extents_unsigned_long__18446744073709551615__18446744073709551615_::__set_13_2_unsigned_longarr2arr ( LvalueRef::bind(this.clone()) , all .decay() , )
        });
    }
}
impl std_extents_unsigned_long__18446744073709551615__18446744073709551615_ {
    pub fn constructor_2_2(this: Ptr<Self>, mut sizes_0: u64, mut sizes_1: u64) {
        field!(this, dynamic_).write(Box::<[_]>::from([0; 2]));
        let all: Value<Box<[u64]>> = Rc::new(RefCell::new(Box::<[_]>::from([
            ((sizes_0) as u64),
            ((sizes_1) as u64),
        ])));
        ({
            std_extents_unsigned_long__18446744073709551615__18446744073709551615_::__set_13_2_unsigned_longarr2arr ( LvalueRef::bind(this.clone()) , all .decay() , )
        });
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct std_extents_unsigned_long__18446744073709551615__18446744073709551615_ {
    #[offset(0)]
    #[byte_size(16)]
    #[array_len(2)]
    dynamic_: Box<[u64]>,
}
impl std_extents_unsigned_long__18446744073709551615__18446744073709551615_ {
    pub fn rank() -> usize {
        return 2;
    }
    pub fn rank_dynamic() -> usize {
        return ( ( ( ( ( ( 18446744073709551615_u64 as usize ) == (18446744073709551615 as usize ) ) ) as usize ) as usize ) ) . wrapping_add ( ( ( ( ( ( ( ( 18446744073709551615_u64 as usize ) == (18446744073709551615 as usize ) ) ) as usize ) as usize ) ) . wrapping_add ( 0_usize ) as usize ) ) ;
    }
    pub fn static_extent(mut r: usize) -> usize {
        let mut all: [usize; 3] = [
            (18446744073709551615_u64 as usize),
            (18446744073709551615_u64 as usize),
            0_usize,
        ];
        return all[(r) as usize];
    }
    pub fn extent(this: LvalueRef<Const<Self>>, mut r: usize) -> u64 {
        let this = this.const_cast();
        let mut known: usize = ({
            std_extents_unsigned_long__18446744073709551615__18446744073709551615_::static_extent(r)
        });
        if (known != (18446744073709551615 as usize)) {
            return (known as u64);
        }
        return ( array_elem!(this , dynamic_, ( { std_extents_unsigned_long__18446744073709551615__18446744073709551615_::__dynamic_before ( r , ) } ) ) .read() ) ;
    }
    pub fn __before(this: LvalueRef<Const<Self>>, mut r: usize) -> usize {
        let this = this.const_cast();
        let mut product: usize = 1_usize;
        {
            let mut i: usize = 0_usize;
            'loop_: while (i < r) {
                'for_body: {
                    product = {
                        ( product ) . wrapping_mul ( ( ( { std_extents_unsigned_long__18446744073709551615__18446744073709551615_::extent ( LvalueRef::bind(this.clone()) , i , ) } ) as usize ) )
                    };
                }
                i.prefix_inc();
            }
        }
        return product;
    }
    pub fn __after(this: LvalueRef<Const<Self>>, mut r: usize) -> usize {
        let this = this.const_cast();
        let mut product: usize = 1_usize;
        {
            let mut i: usize = (r).wrapping_add(1_usize);
            'loop_: while (i
                < ({
                    std_extents_unsigned_long__18446744073709551615__18446744073709551615_::rank()
                }))
            {
                'for_body: {
                    product = {
                        ( product ) . wrapping_mul ( ( ( { std_extents_unsigned_long__18446744073709551615__18446744073709551615_::extent ( LvalueRef::bind(this.clone()) , i , ) } ) as usize ) )
                    };
                }
                i.prefix_inc();
            }
        }
        return product;
    }
    fn __dynamic_before(mut r: usize) -> usize {
        let mut all: [usize; 3] = [
            (18446744073709551615_u64 as usize),
            (18446744073709551615_u64 as usize),
            0_usize,
        ];
        let mut count: usize = 0_usize;
        {
            let mut i: usize = 0_usize;
            'loop_: while (i < r) {
                'for_body: {
                    if (all[(i) as usize] == (18446744073709551615 as usize)) {
                        count.prefix_inc();
                    }
                }
                i.prefix_inc();
            }
        }
        return count;
    }
    fn __set_13_2_unsigned_longarr2arr(this: LvalueRef<Self>, sizes: Ptr<u64>) {
        let this = this.as_pointer();
        {
            let mut r: usize = 0_usize;
            'loop_: while (r
                < ({
                    std_extents_unsigned_long__18446744073709551615__18446744073709551615_::rank()
                }))
            {
                'for_body: {
                    if (({
                        std_extents_unsigned_long__18446744073709551615__18446744073709551615_::static_extent ( r , )
                    }) == (18446744073709551615 as usize))
                    {
                        let mut position: usize = ({
                            std_extents_unsigned_long__18446744073709551615__18446744073709551615_::__dynamic_before ( r , )
                        });
                        let __rhs = ( ( elem!(sizes , if ( ( 2_u64 as usize ) == ( { std_extents_unsigned_long__18446744073709551615__18446744073709551615_::rank ( ) } ) ) { r } else { position } ) .read() ) as u64 ) ;
                        array_elem!(this, dynamic_, position).write(__rhs);
                    }
                }
                r.prefix_inc();
            }
        }
    }
}
impl std_extents_int__3__18446744073709551615_ {
    pub fn constructor_2_1(this: Ptr<Self>, mut sizes: i32) {
        field!(this, dynamic_).write(Box::<[_]>::from([0; 1]));
        let all: Value<Box<[i32]>> = Rc::new(RefCell::new(Box::<[_]>::from([((sizes) as i32)])));
        ({
            std_extents_int__3__18446744073709551615_::__set_13_1_intarr1arr(
                LvalueRef::bind(this.clone()),
                all.decay(),
            )
        });
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(4)]
pub struct std_extents_int__3__18446744073709551615_ {
    #[offset(0)]
    #[byte_size(4)]
    #[array_len(1)]
    dynamic_: Box<[i32]>,
}
impl std_extents_int__3__18446744073709551615_ {
    pub fn rank() -> usize {
        return 2;
    }
    pub fn rank_dynamic() -> usize {
        return ((((3_u64 as usize) == (18446744073709551615 as usize)) as usize) as usize)
            .wrapping_add(
                (((((18446744073709551615_u64 as usize) == (18446744073709551615 as usize))
                    as usize) as usize)
                    .wrapping_add(0_usize) as usize),
            );
    }
    pub fn static_extent(mut r: usize) -> usize {
        let mut all: [usize; 3] = [
            (3_u64 as usize),
            (18446744073709551615_u64 as usize),
            0_usize,
        ];
        return all[(r) as usize];
    }
    pub fn extent(this: LvalueRef<Const<Self>>, mut r: usize) -> i32 {
        let this = this.const_cast();
        let mut known: usize = ({ std_extents_int__3__18446744073709551615_::static_extent(r) });
        if (known != (18446744073709551615 as usize)) {
            return (known as i32);
        }
        return (array_elem!(
            this,
            dynamic_,
            ({ std_extents_int__3__18446744073709551615_::__dynamic_before(r,) })
        )
        .read());
    }
    pub fn __before(this: LvalueRef<Const<Self>>, mut r: usize) -> usize {
        let this = this.const_cast();
        let mut product: usize = 1_usize;
        {
            let mut i: usize = 0_usize;
            'loop_: while (i < r) {
                'for_body: {
                    product = {
                        (product).wrapping_mul(
                            (({
                                std_extents_int__3__18446744073709551615_::extent(
                                    LvalueRef::bind(this.clone()),
                                    i,
                                )
                            }) as usize),
                        )
                    };
                }
                i.prefix_inc();
            }
        }
        return product;
    }
    pub fn __after(this: LvalueRef<Const<Self>>, mut r: usize) -> usize {
        let this = this.const_cast();
        let mut product: usize = 1_usize;
        {
            let mut i: usize = (r).wrapping_add(1_usize);
            'loop_: while (i < ({ std_extents_int__3__18446744073709551615_::rank() })) {
                'for_body: {
                    product = {
                        (product).wrapping_mul(
                            (({
                                std_extents_int__3__18446744073709551615_::extent(
                                    LvalueRef::bind(this.clone()),
                                    i,
                                )
                            }) as usize),
                        )
                    };
                }
                i.prefix_inc();
            }
        }
        return product;
    }
    fn __dynamic_before(mut r: usize) -> usize {
        let mut all: [usize; 3] = [
            (3_u64 as usize),
            (18446744073709551615_u64 as usize),
            0_usize,
        ];
        let mut count: usize = 0_usize;
        {
            let mut i: usize = 0_usize;
            'loop_: while (i < r) {
                'for_body: {
                    if (all[(i) as usize] == (18446744073709551615 as usize)) {
                        count.prefix_inc();
                    }
                }
                i.prefix_inc();
            }
        }
        return count;
    }
    fn __set_13_1_intarr1arr(this: LvalueRef<Self>, sizes: Ptr<i32>) {
        let this = this.as_pointer();
        {
            let mut r: usize = 0_usize;
            'loop_: while (r < ({ std_extents_int__3__18446744073709551615_::rank() })) {
                'for_body: {
                    if (({ std_extents_int__3__18446744073709551615_::static_extent(r) })
                        == (18446744073709551615 as usize))
                    {
                        let mut position: usize =
                            ({ std_extents_int__3__18446744073709551615_::__dynamic_before(r) });
                        let __rhs = ((elem!(
                            sizes,
                            if ((1_u64 as usize)
                                == ({ std_extents_int__3__18446744073709551615_::rank() }))
                            {
                                r
                            } else {
                                position
                            }
                        )
                        .read()) as i32);
                        array_elem!(this, dynamic_, position).write(__rhs);
                    }
                }
                r.prefix_inc();
            }
        }
    }
}
impl std_extents_int__18446744073709551615__18446744073709551615_ {
    pub fn constructor_2_1(this: Ptr<Self>, mut sizes_0: i32, mut sizes_1: i32) {
        field!(this, dynamic_).write(Box::<[_]>::from([0; 2]));
        let all: Value<Box<[i32]>> = Rc::new(RefCell::new(Box::<[_]>::from([
            ((sizes_0) as i32),
            ((sizes_1) as i32),
        ])));
        ({
            std_extents_int__18446744073709551615__18446744073709551615_::__set_13_2_intarr2arr(
                LvalueRef::bind(this.clone()),
                all.decay(),
            )
        });
    }
}
impl std_extents_int__18446744073709551615__18446744073709551615_ {
    pub fn constructor_5_2(
        this: Ptr<Self>,
        other: LvalueRef<Const<std_extents_int__3__18446744073709551615_>>,
    ) {
        let other = other.const_cast();
        field!(this, dynamic_).write(Box::<[_]>::from([0; 2]));
        {
            let mut r: usize = 0_usize;
            'loop_: while (r
                < ({ std_extents_int__18446744073709551615__18446744073709551615_::rank() }))
            {
                'for_body: {
                    if (({
                        std_extents_int__18446744073709551615__18446744073709551615_::static_extent(
                            r,
                        )
                    }) == (18446744073709551615 as usize))
                    {
                        let __rhs = (({
                            std_extents_int__3__18446744073709551615_::extent(
                                LvalueRef::bind((other).clone()),
                                r,
                            )
                        }) as i32);
                        array_elem!(this , dynamic_, ( { std_extents_int__18446744073709551615__18446744073709551615_::__dynamic_before ( r , ) } ) ) .write( __rhs ) ;
                    }
                }
                r.prefix_inc();
            }
        }
    }
}
pub fn operator_eq_2(
    a: LvalueRef<Const<std_extents_int__18446744073709551615__18446744073709551615_>>,
    b: LvalueRef<Const<std_extents_int__3__18446744073709551615_>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        {
            let mut r: usize = 0_usize;
            'loop_: while (r
                < ({ std_extents_int__18446744073709551615__18446744073709551615_::rank() }))
            {
                'for_body: {
                    if !({
                        cmp_equal_0(
                            ({
                                std_extents_int__18446744073709551615__18446744073709551615_::extent(
                                    LvalueRef::bind((a).clone()),
                                    r,
                                )
                            }),
                            ({
                                std_extents_int__3__18446744073709551615_::extent(
                                    LvalueRef::bind((b).clone()),
                                    r,
                                )
                            }),
                        )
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
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_extents_int__18446744073709551615__18446744073709551615_ {
    #[offset(0)]
    #[byte_size(8)]
    #[array_len(2)]
    dynamic_: Box<[i32]>,
}
impl std_extents_int__18446744073709551615__18446744073709551615_ {
    pub fn rank() -> usize {
        return 2;
    }
    pub fn rank_dynamic() -> usize {
        return ( ( ( ( ( ( 18446744073709551615_u64 as usize ) == (18446744073709551615 as usize ) ) ) as usize ) as usize ) ) . wrapping_add ( ( ( ( ( ( ( ( 18446744073709551615_u64 as usize ) == (18446744073709551615 as usize ) ) ) as usize ) as usize ) ) . wrapping_add ( 0_usize ) as usize ) ) ;
    }
    pub fn static_extent(mut r: usize) -> usize {
        let mut all: [usize; 3] = [
            (18446744073709551615_u64 as usize),
            (18446744073709551615_u64 as usize),
            0_usize,
        ];
        return all[(r) as usize];
    }
    pub fn extent(this: LvalueRef<Const<Self>>, mut r: usize) -> i32 {
        let this = this.const_cast();
        let mut known: usize =
            ({ std_extents_int__18446744073709551615__18446744073709551615_::static_extent(r) });
        if (known != (18446744073709551615 as usize)) {
            return (known as i32);
        }
        return (array_elem!(
            this,
            dynamic_,
            ({
                std_extents_int__18446744073709551615__18446744073709551615_::__dynamic_before(r)
            })
        )
        .read());
    }
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn __before(this: LvalueRef<Const<Self>>, mut r: usize) -> usize {
        let this = this.const_cast();
        let mut product: usize = 1_usize;
        {
            let mut i: usize = 0_usize;
            'loop_: while (i < r) {
                'for_body: {
                    product = {
                        ( product ) . wrapping_mul ( ( ( { std_extents_int__18446744073709551615__18446744073709551615_::extent ( LvalueRef::bind(this.clone()) , i , ) } ) as usize ) )
                    };
                }
                i.prefix_inc();
            }
        }
        return product;
    }
    fn __dynamic_before(mut r: usize) -> usize {
        let mut all: [usize; 3] = [
            (18446744073709551615_u64 as usize),
            (18446744073709551615_u64 as usize),
            0_usize,
        ];
        let mut count: usize = 0_usize;
        {
            let mut i: usize = 0_usize;
            'loop_: while (i < r) {
                'for_body: {
                    if (all[(i) as usize] == (18446744073709551615 as usize)) {
                        count.prefix_inc();
                    }
                }
                i.prefix_inc();
            }
        }
        return count;
    }
    fn __set_13_2_intarr2arr(this: LvalueRef<Self>, sizes: Ptr<i32>) {
        let this = this.as_pointer();
        {
            let mut r: usize = 0_usize;
            'loop_: while (r
                < ({ std_extents_int__18446744073709551615__18446744073709551615_::rank() }))
            {
                'for_body: {
                    if (({
                        std_extents_int__18446744073709551615__18446744073709551615_::static_extent(
                            r,
                        )
                    }) == (18446744073709551615 as usize))
                    {
                        let mut position: usize = ({
                            std_extents_int__18446744073709551615__18446744073709551615_::__dynamic_before ( r , )
                        });
                        let __rhs = ( ( elem!(sizes , if ( ( 2_u64 as usize ) == ( { std_extents_int__18446744073709551615__18446744073709551615_::rank ( ) } ) ) { r } else { position } ) .read() ) as i32 ) ;
                        array_elem!(this, dynamic_, position).write(__rhs);
                    }
                }
                r.prefix_inc();
            }
        }
    }
}
impl Default for std_extents_int__18446744073709551615__18446744073709551615_ {
    fn default() -> Self {
        {
            std_extents_int__18446744073709551615__18446744073709551615_ {
                dynamic_: Box::<[_]>::from([0; 2]),
            }
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(4)]
pub struct std_extents_int__2__2_ {
    #[offset(0)]
    #[byte_size(4)]
    #[array_len(1)]
    dynamic_: Box<[i32]>,
}
impl std_extents_int__2__2_ {
    pub fn rank() -> usize {
        return 2;
    }
    pub fn rank_dynamic() -> usize {
        return ((((2_u64 as usize) == (18446744073709551615 as usize)) as usize) as usize)
            .wrapping_add(
                (((((2_u64 as usize) == (18446744073709551615 as usize)) as usize) as usize)
                    .wrapping_add(0_usize) as usize),
            );
    }
    pub fn static_extent(mut r: usize) -> usize {
        let mut all: [usize; 3] = [(2_u64 as usize), (2_u64 as usize), 0_usize];
        return all[(r) as usize];
    }
    pub fn extent(this: LvalueRef<Const<Self>>, mut r: usize) -> i32 {
        let this = this.const_cast();
        let mut known: usize = ({ std_extents_int__2__2_::static_extent(r) });
        if (known != (18446744073709551615 as usize)) {
            return (known as i32);
        }
        return (array_elem!(
            this,
            dynamic_,
            ({ std_extents_int__2__2_::__dynamic_before(r,) })
        )
        .read());
    }
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn __before(this: LvalueRef<Const<Self>>, mut r: usize) -> usize {
        let this = this.const_cast();
        let mut product: usize = 1_usize;
        {
            let mut i: usize = 0_usize;
            'loop_: while (i < r) {
                'for_body: {
                    product = {
                        (product).wrapping_mul(
                            (({ std_extents_int__2__2_::extent(LvalueRef::bind(this.clone()), i) })
                                as usize),
                        )
                    };
                }
                i.prefix_inc();
            }
        }
        return product;
    }
    fn __dynamic_before(mut r: usize) -> usize {
        let mut all: [usize; 3] = [(2_u64 as usize), (2_u64 as usize), 0_usize];
        let mut count: usize = 0_usize;
        {
            let mut i: usize = 0_usize;
            'loop_: while (i < r) {
                'for_body: {
                    if (all[(i) as usize] == (18446744073709551615 as usize)) {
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
        {
            std_extents_int__2__2_ {
                dynamic_: Box::<[_]>::from([0; 1]),
            }
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_extents_unsigned_long__5_ {
    #[offset(0)]
    #[byte_size(8)]
    #[array_len(1)]
    dynamic_: Box<[u64]>,
}
impl std_extents_unsigned_long__5_ {
    pub fn rank() -> usize {
        return 1;
    }
    pub fn rank_dynamic() -> usize {
        return ((((5_u64 as usize) == (18446744073709551615 as usize)) as usize) as usize)
            .wrapping_add(0_usize);
    }
    pub fn static_extent(mut r: usize) -> usize {
        let mut all: [usize; 2] = [(5_u64 as usize), 0_usize];
        return all[(r) as usize];
    }
    pub fn extent(this: LvalueRef<Const<Self>>, mut r: usize) -> u64 {
        let this = this.const_cast();
        let mut known: usize = ({ std_extents_unsigned_long__5_::static_extent(r) });
        if (known != (18446744073709551615 as usize)) {
            return (known as u64);
        }
        return (array_elem!(
            this,
            dynamic_,
            ({ std_extents_unsigned_long__5_::__dynamic_before(r,) })
        )
        .read());
    }
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    fn __dynamic_before(mut r: usize) -> usize {
        let mut all: [usize; 2] = [(5_u64 as usize), 0_usize];
        let mut count: usize = 0_usize;
        {
            let mut i: usize = 0_usize;
            'loop_: while (i < r) {
                'for_body: {
                    if (all[(i) as usize] == (18446744073709551615 as usize)) {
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
        {
            std_extents_unsigned_long__5_ {
                dynamic_: Box::<[_]>::from([0; 1]),
            }
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(4)]
pub struct std_extents_int__2__3__4_ {
    #[offset(0)]
    #[byte_size(4)]
    #[array_len(1)]
    dynamic_: Box<[i32]>,
}
impl std_extents_int__2__3__4_ {
    pub fn rank() -> usize {
        return 3;
    }
    pub fn rank_dynamic() -> usize {
        return ((((2_u64 as usize) == (18446744073709551615 as usize)) as usize) as usize)
            .wrapping_add(
                (((((3_u64 as usize) == (18446744073709551615 as usize)) as usize) as usize)
                    .wrapping_add(
                        (((((4_u64 as usize) == (18446744073709551615 as usize)) as usize) as usize)
                            .wrapping_add(0_usize) as usize),
                    ) as usize),
            );
    }
    pub fn static_extent(mut r: usize) -> usize {
        let mut all: [usize; 4] = [
            (2_u64 as usize),
            (3_u64 as usize),
            (4_u64 as usize),
            0_usize,
        ];
        return all[(r) as usize];
    }
    pub fn extent(this: LvalueRef<Const<Self>>, mut r: usize) -> i32 {
        let this = this.const_cast();
        let mut known: usize = ({ std_extents_int__2__3__4_::static_extent(r) });
        if (known != (18446744073709551615 as usize)) {
            return (known as i32);
        }
        return (array_elem!(
            this,
            dynamic_,
            ({ std_extents_int__2__3__4_::__dynamic_before(r,) })
        )
        .read());
    }
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn __after(this: LvalueRef<Const<Self>>, mut r: usize) -> usize {
        let this = this.const_cast();
        let mut product: usize = 1_usize;
        {
            let mut i: usize = (r).wrapping_add(1_usize);
            'loop_: while (i < ({ std_extents_int__2__3__4_::rank() })) {
                'for_body: {
                    product = {
                        (product).wrapping_mul(
                            (({
                                std_extents_int__2__3__4_::extent(LvalueRef::bind(this.clone()), i)
                            }) as usize),
                        )
                    };
                }
                i.prefix_inc();
            }
        }
        return product;
    }
    fn __dynamic_before(mut r: usize) -> usize {
        let mut all: [usize; 4] = [
            (2_u64 as usize),
            (3_u64 as usize),
            (4_u64 as usize),
            0_usize,
        ];
        let mut count: usize = 0_usize;
        {
            let mut i: usize = 0_usize;
            'loop_: while (i < r) {
                'for_body: {
                    if (all[(i) as usize] == (18446744073709551615 as usize)) {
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
        {
            std_extents_int__2__3__4_ {
                dynamic_: Box::<[_]>::from([0; 1]),
            }
        }
    }
}
impl std_extents_int__2__18446744073709551615_ {
    pub fn constructor_2_1(this: Ptr<Self>, mut sizes: i32) {
        field!(this, dynamic_).write(Box::<[_]>::from([0; 1]));
        let all: Value<Box<[i32]>> = Rc::new(RefCell::new(Box::<[_]>::from([((sizes) as i32)])));
        ({
            std_extents_int__2__18446744073709551615_::__set_13_1_intarr1arr(
                LvalueRef::bind(this.clone()),
                all.decay(),
            )
        });
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(4)]
pub struct std_extents_int__2__18446744073709551615_ {
    #[offset(0)]
    #[byte_size(4)]
    #[array_len(1)]
    dynamic_: Box<[i32]>,
}
impl std_extents_int__2__18446744073709551615_ {
    pub fn rank() -> usize {
        return 2;
    }
    pub fn rank_dynamic() -> usize {
        return ((((2_u64 as usize) == (18446744073709551615 as usize)) as usize) as usize)
            .wrapping_add(
                (((((18446744073709551615_u64 as usize) == (18446744073709551615 as usize))
                    as usize) as usize)
                    .wrapping_add(0_usize) as usize),
            );
    }
    pub fn static_extent(mut r: usize) -> usize {
        let mut all: [usize; 3] = [
            (2_u64 as usize),
            (18446744073709551615_u64 as usize),
            0_usize,
        ];
        return all[(r) as usize];
    }
    pub fn extent(this: LvalueRef<Const<Self>>, mut r: usize) -> i32 {
        let this = this.const_cast();
        let mut known: usize = ({ std_extents_int__2__18446744073709551615_::static_extent(r) });
        if (known != (18446744073709551615 as usize)) {
            return (known as i32);
        }
        return (array_elem!(
            this,
            dynamic_,
            ({ std_extents_int__2__18446744073709551615_::__dynamic_before(r,) })
        )
        .read());
    }
    fn __dynamic_before(mut r: usize) -> usize {
        let mut all: [usize; 3] = [
            (2_u64 as usize),
            (18446744073709551615_u64 as usize),
            0_usize,
        ];
        let mut count: usize = 0_usize;
        {
            let mut i: usize = 0_usize;
            'loop_: while (i < r) {
                'for_body: {
                    if (all[(i) as usize] == (18446744073709551615 as usize)) {
                        count.prefix_inc();
                    }
                }
                i.prefix_inc();
            }
        }
        return count;
    }
    fn __set_13_1_intarr1arr(this: LvalueRef<Self>, sizes: Ptr<i32>) {
        let this = this.as_pointer();
        {
            let mut r: usize = 0_usize;
            'loop_: while (r < ({ std_extents_int__2__18446744073709551615_::rank() })) {
                'for_body: {
                    if (({ std_extents_int__2__18446744073709551615_::static_extent(r) })
                        == (18446744073709551615 as usize))
                    {
                        let mut position: usize =
                            ({ std_extents_int__2__18446744073709551615_::__dynamic_before(r) });
                        let __rhs = ((elem!(
                            sizes,
                            if ((1_u64 as usize)
                                == ({ std_extents_int__2__18446744073709551615_::rank() }))
                            {
                                r
                            } else {
                                position
                            }
                        )
                        .read()) as i32);
                        array_elem!(this, dynamic_, position).write(__rhs);
                    }
                }
                r.prefix_inc();
            }
        }
    }
}
pub fn operator_eq_3(
    a: LvalueRef<Const<std_extents_int__2__7_>>,
    b: LvalueRef<Const<std_extents_int__2__18446744073709551615_>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        {
            let mut r: usize = 0_usize;
            'loop_: while (r < ({ std_extents_int__2__7_::rank() })) {
                'for_body: {
                    if !({
                        cmp_equal_0(
                            ({ std_extents_int__2__7_::extent(LvalueRef::bind((a).clone()), r) }),
                            ({
                                std_extents_int__2__18446744073709551615_::extent(
                                    LvalueRef::bind((b).clone()),
                                    r,
                                )
                            }),
                        )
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
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(4)]
pub struct std_extents_int__2__7_ {
    #[offset(0)]
    #[byte_size(4)]
    #[array_len(1)]
    dynamic_: Box<[i32]>,
}
impl std_extents_int__2__7_ {
    pub fn rank() -> usize {
        return 2;
    }
    pub fn rank_dynamic() -> usize {
        return ((((2_u64 as usize) == (18446744073709551615 as usize)) as usize) as usize)
            .wrapping_add(
                (((((7_u64 as usize) == (18446744073709551615 as usize)) as usize) as usize)
                    .wrapping_add(0_usize) as usize),
            );
    }
    pub fn static_extent(mut r: usize) -> usize {
        let mut all: [usize; 3] = [(2_u64 as usize), (7_u64 as usize), 0_usize];
        return all[(r) as usize];
    }
    pub fn extent(this: LvalueRef<Const<Self>>, mut r: usize) -> i32 {
        let this = this.const_cast();
        let mut known: usize = ({ std_extents_int__2__7_::static_extent(r) });
        if (known != (18446744073709551615 as usize)) {
            return (known as i32);
        }
        return (array_elem!(
            this,
            dynamic_,
            ({ std_extents_int__2__7_::__dynamic_before(r,) })
        )
        .read());
    }
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    fn __dynamic_before(mut r: usize) -> usize {
        let mut all: [usize; 3] = [(2_u64 as usize), (7_u64 as usize), 0_usize];
        let mut count: usize = 0_usize;
        {
            let mut i: usize = 0_usize;
            'loop_: while (i < r) {
                'for_body: {
                    if (all[(i) as usize] == (18446744073709551615 as usize)) {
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
        {
            std_extents_int__2__7_ {
                dynamic_: Box::<[_]>::from([0; 1]),
            }
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(4)]
pub struct std_extents_int_ {
    #[offset(0)]
    #[byte_size(4)]
    #[array_len(1)]
    dynamic_: Box<[i32]>,
}
impl std_extents_int_ {
    pub fn rank() -> usize {
        return 0;
    }
    pub fn rank_dynamic() -> usize {
        return 0_usize;
    }
    pub fn static_extent(mut r: usize) -> usize {
        let mut all: [usize; 1] = [0_usize];
        return all[(r) as usize];
    }
    pub fn extent(this: LvalueRef<Const<Self>>, mut r: usize) -> i32 {
        let this = this.const_cast();
        let mut known: usize = ({ std_extents_int_::static_extent(r) });
        if (known != (18446744073709551615 as usize)) {
            return (known as i32);
        }
        return (array_elem!(this, dynamic_, ({ std_extents_int_::__dynamic_before(r,) })).read());
    }
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn __before(this: LvalueRef<Const<Self>>, mut r: usize) -> usize {
        let this = this.const_cast();
        let mut product: usize = 1_usize;
        {
            let mut i: usize = 0_usize;
            'loop_: while (i < r) {
                'for_body: {
                    product = {
                        (product).wrapping_mul(
                            (({ std_extents_int_::extent(LvalueRef::bind(this.clone()), i) })
                                as usize),
                        )
                    };
                }
                i.prefix_inc();
            }
        }
        return product;
    }
    fn __dynamic_before(mut r: usize) -> usize {
        let mut all: [usize; 1] = [0_usize];
        let mut count: usize = 0_usize;
        {
            let mut i: usize = 0_usize;
            'loop_: while (i < r) {
                'for_body: {
                    if (all[(i) as usize] == (18446744073709551615 as usize)) {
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
        {
            std_extents_int_ {
                dynamic_: Box::<[_]>::from([0; 1]),
            }
        }
    }
}
libcc2rs::shared_static!(
    pub static __cpp2rust_static_size_4: Value<usize> =
        Rc::new(RefCell::new((18446744073709551615 as usize)));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_layout_left_mapping_std_extents_int__18446744073709551615__18446744073709551615__ {
    #[offset(0)]
    #[byte_size(8)]
    extents_: std_extents_int__18446744073709551615__18446744073709551615_,
}
impl std_layout_left_mapping_std_extents_int__18446744073709551615__18446744073709551615__ {
    pub fn constructor_2(
        this: Ptr<Self>,
        e: LvalueRef<Const<std_extents_int__18446744073709551615__18446744073709551615_>>,
    ) {
        let e = e.const_cast();
        field!(this, extents_).write(e.read());
    }
    pub fn extents(
        this: LvalueRef<Const<Self>>,
    ) -> LvalueRef<Const<std_extents_int__18446744073709551615__18446744073709551615_>> {
        let this = this.const_cast();
        return LvalueRef::bind(field_ptr!(this, extents_));
    }
    pub fn is_exhaustive() -> bool {
        return true;
    }
    pub fn stride(this: LvalueRef<Const<Self>>, mut r: usize) -> i32 {
        let this = this.const_cast();
        return (({
            std_extents_int__18446744073709551615__18446744073709551615_::__before(
                LvalueRef::bind(field_ptr!(this, extents_)),
                r,
            )
        }) as i32);
    }
    pub fn operator_call_8_int_int(
        this: LvalueRef<Const<Self>>,
        mut indices_0: i32,
        mut indices_1: i32,
    ) -> i32 {
        let this = this.const_cast();
        let mut all: [usize; 3] = [
            ((indices_0 as i32) as usize),
            ((indices_1 as i32) as usize),
            0_usize,
        ];
        let mut offset: usize = 0_usize;
        {
            let mut r: usize =
                ({ std_extents_int__18446744073709551615__18446744073709551615_::rank() });
            'loop_: while (r > 0_usize) {
                'for_body: {
                    offset = ((offset).wrapping_mul(
                        (({
                            std_extents_int__18446744073709551615__18446744073709551615_::extent(
                                LvalueRef::bind(field_ptr!(this, extents_)),
                                (r).wrapping_sub(1_usize),
                            )
                        }) as usize),
                    ))
                    .wrapping_add(all[((r).wrapping_sub(1_usize)) as usize]);
                }
                r.prefix_dec();
            }
        }
        return (offset as i32);
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(4)]
pub struct std_layout_left_mapping_std_extents_int__2__2__ {
    #[offset(0)]
    #[byte_size(4)]
    extents_: std_extents_int__2__2_,
}
impl std_layout_left_mapping_std_extents_int__2__2__ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn extents(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<std_extents_int__2__2_>> {
        let this = this.const_cast();
        return LvalueRef::bind(field_ptr!(this, extents_));
    }
    pub fn is_exhaustive() -> bool {
        return true;
    }
    pub fn stride(this: LvalueRef<Const<Self>>, mut r: usize) -> i32 {
        let this = this.const_cast();
        return (({
            std_extents_int__2__2_::__before(LvalueRef::bind(field_ptr!(this, extents_)), r)
        }) as i32);
    }
    pub fn operator_call_8_int_int(
        this: LvalueRef<Const<Self>>,
        mut indices_0: i32,
        mut indices_1: i32,
    ) -> i32 {
        let this = this.const_cast();
        let mut all: [usize; 3] = [
            ((indices_0 as i32) as usize),
            ((indices_1 as i32) as usize),
            0_usize,
        ];
        let mut offset: usize = 0_usize;
        {
            let mut r: usize = ({ std_extents_int__2__2_::rank() });
            'loop_: while (r > 0_usize) {
                'for_body: {
                    offset = ((offset).wrapping_mul(
                        (({
                            std_extents_int__2__2_::extent(
                                LvalueRef::bind(field_ptr!(this, extents_)),
                                (r).wrapping_sub(1_usize),
                            )
                        }) as usize),
                    ))
                    .wrapping_add(all[((r).wrapping_sub(1_usize)) as usize]);
                }
                r.prefix_dec();
            }
        }
        return (offset as i32);
    }
}
impl Default for std_layout_left_mapping_std_extents_int__2__2__ {
    fn default() -> Self {
        {
            std_layout_left_mapping_std_extents_int__2__2__ {
                extents_: <std_extents_int__2__2_>::default(),
            }
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_layout_left {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct std_layout_right_mapping_std_extents_unsigned_long__18446744073709551615__18446744073709551615__
{
    #[offset(0)]
    #[byte_size(16)]
    extents_: std_extents_unsigned_long__18446744073709551615__18446744073709551615_,
}
impl
    std_layout_right_mapping_std_extents_unsigned_long__18446744073709551615__18446744073709551615__
{
    pub fn constructor_2(
        this: Ptr<Self>,
        e: LvalueRef<Const<std_extents_unsigned_long__18446744073709551615__18446744073709551615_>>,
    ) {
        let e = e.const_cast();
        field!(this, extents_).write(e.read());
    }
    pub fn extents(
        this: LvalueRef<Const<Self>>,
    ) -> LvalueRef<Const<std_extents_unsigned_long__18446744073709551615__18446744073709551615_>>
    {
        let this = this.const_cast();
        return LvalueRef::bind(field_ptr!(this, extents_));
    }
    pub fn is_exhaustive() -> bool {
        return true;
    }
    pub fn stride(this: LvalueRef<Const<Self>>, mut r: usize) -> u64 {
        let this = this.const_cast();
        return (({
            std_extents_unsigned_long__18446744073709551615__18446744073709551615_::__after(
                LvalueRef::bind(field_ptr!(this, extents_)),
                r,
            )
        }) as u64);
    }
    pub fn operator_call_8_unsigned_long_unsigned_long(
        this: LvalueRef<Const<Self>>,
        mut indices_0: u64,
        mut indices_1: u64,
    ) -> u64 {
        let this = this.const_cast();
        let mut all: [usize; 3] = [
            ((indices_0 as u64) as usize),
            ((indices_1 as u64) as usize),
            0_usize,
        ];
        let mut offset: usize = 0_usize;
        {
            let mut r: usize = 0_usize;
            'loop_: while (r
                < ({
                    std_extents_unsigned_long__18446744073709551615__18446744073709551615_::rank()
                }))
            {
                'for_body: {
                    offset = ( ( offset ) . wrapping_mul ( ( ( { std_extents_unsigned_long__18446744073709551615__18446744073709551615_::extent ( LvalueRef::bind(field_ptr!(this , extents_) ) , r , ) } ) as usize ) ) ) . wrapping_add ( all [(r ) as usize] ) ;
                }
                r.prefix_inc();
            }
        }
        return (offset as u64);
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(4)]
pub struct std_layout_right_mapping_std_extents_int__3__18446744073709551615__ {
    #[offset(0)]
    #[byte_size(4)]
    extents_: std_extents_int__3__18446744073709551615_,
}
impl std_layout_right_mapping_std_extents_int__3__18446744073709551615__ {
    pub fn constructor_2(
        this: Ptr<Self>,
        e: LvalueRef<Const<std_extents_int__3__18446744073709551615_>>,
    ) {
        let e = e.const_cast();
        field!(this, extents_).write(e.read());
    }
    pub fn extents(
        this: LvalueRef<Const<Self>>,
    ) -> LvalueRef<Const<std_extents_int__3__18446744073709551615_>> {
        let this = this.const_cast();
        return LvalueRef::bind(field_ptr!(this, extents_));
    }
    pub fn is_exhaustive() -> bool {
        return true;
    }
    pub fn stride(this: LvalueRef<Const<Self>>, mut r: usize) -> i32 {
        let this = this.const_cast();
        return (({
            std_extents_int__3__18446744073709551615_::__after(
                LvalueRef::bind(field_ptr!(this, extents_)),
                r,
            )
        }) as i32);
    }
    pub fn operator_call_8_int_int(
        this: LvalueRef<Const<Self>>,
        mut indices_0: i32,
        mut indices_1: i32,
    ) -> i32 {
        let this = this.const_cast();
        let mut all: [usize; 3] = [
            ((indices_0 as i32) as usize),
            ((indices_1 as i32) as usize),
            0_usize,
        ];
        let mut offset: usize = 0_usize;
        {
            let mut r: usize = 0_usize;
            'loop_: while (r < ({ std_extents_int__3__18446744073709551615_::rank() })) {
                'for_body: {
                    offset = ((offset).wrapping_mul(
                        (({
                            std_extents_int__3__18446744073709551615_::extent(
                                LvalueRef::bind(field_ptr!(this, extents_)),
                                r,
                            )
                        }) as usize),
                    ))
                    .wrapping_add(all[(r) as usize]);
                }
                r.prefix_inc();
            }
        }
        return (offset as i32);
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_layout_right_mapping_std_extents_unsigned_long__5__ {
    #[offset(0)]
    #[byte_size(8)]
    extents_: std_extents_unsigned_long__5_,
}
impl std_layout_right_mapping_std_extents_unsigned_long__5__ {
    pub fn constructor_2(this: Ptr<Self>, e: LvalueRef<Const<std_extents_unsigned_long__5_>>) {
        let e = e.const_cast();
        field!(this, extents_).write(e.read());
    }
    pub fn extents(
        this: LvalueRef<Const<Self>>,
    ) -> LvalueRef<Const<std_extents_unsigned_long__5_>> {
        let this = this.const_cast();
        return LvalueRef::bind(field_ptr!(this, extents_));
    }
    pub fn operator_call_8_unsigned_long(this: LvalueRef<Const<Self>>, mut indices: u64) -> u64 {
        let this = this.const_cast();
        let mut all: [usize; 2] = [((indices as u64) as usize), 0_usize];
        let mut offset: usize = 0_usize;
        {
            let mut r: usize = 0_usize;
            'loop_: while (r < ({ std_extents_unsigned_long__5_::rank() })) {
                'for_body: {
                    offset = ((offset).wrapping_mul(
                        (({
                            std_extents_unsigned_long__5_::extent(
                                LvalueRef::bind(field_ptr!(this, extents_)),
                                r,
                            )
                        }) as usize),
                    ))
                    .wrapping_add(all[(r) as usize]);
                }
                r.prefix_inc();
            }
        }
        return (offset as u64);
    }
}
impl std_layout_right_mapping_std_extents_int__18446744073709551615__18446744073709551615__ {
    pub fn constructor_3_1(
        this: Ptr<Self>,
        other: LvalueRef<
            Const<std_layout_right_mapping_std_extents_int__3__18446744073709551615__>,
        >,
    ) {
        let other = other.const_cast();
        std_extents_int__18446744073709551615__18446744073709551615_::constructor_5_2(
            field_ptr!(this, extents_),
            LvalueRef::bind(
                ({
                    std_layout_right_mapping_std_extents_int__3__18446744073709551615__::extents(
                        LvalueRef::bind((other).clone()),
                    )
                })
                .const_cast(),
            ),
        );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_layout_right_mapping_std_extents_int__18446744073709551615__18446744073709551615__ {
    #[offset(0)]
    #[byte_size(8)]
    extents_: std_extents_int__18446744073709551615__18446744073709551615_,
}
impl std_layout_right_mapping_std_extents_int__18446744073709551615__18446744073709551615__ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn extents(
        this: LvalueRef<Const<Self>>,
    ) -> LvalueRef<Const<std_extents_int__18446744073709551615__18446744073709551615_>> {
        let this = this.const_cast();
        return LvalueRef::bind(field_ptr!(this, extents_));
    }
    pub fn operator_call_8_int_int(
        this: LvalueRef<Const<Self>>,
        mut indices_0: i32,
        mut indices_1: i32,
    ) -> i32 {
        let this = this.const_cast();
        let mut all: [usize; 3] = [
            ((indices_0 as i32) as usize),
            ((indices_1 as i32) as usize),
            0_usize,
        ];
        let mut offset: usize = 0_usize;
        {
            let mut r: usize = 0_usize;
            'loop_: while (r
                < ({ std_extents_int__18446744073709551615__18446744073709551615_::rank() }))
            {
                'for_body: {
                    offset = ((offset).wrapping_mul(
                        (({
                            std_extents_int__18446744073709551615__18446744073709551615_::extent(
                                LvalueRef::bind(field_ptr!(this, extents_)),
                                r,
                            )
                        }) as usize),
                    ))
                    .wrapping_add(all[(r) as usize]);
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
        {
            std_layout_right_mapping_std_extents_int__18446744073709551615__18446744073709551615__ {
                extents_: <std_extents_int__18446744073709551615__18446744073709551615_>::default(),
            }
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(4)]
pub struct std_layout_right_mapping_std_extents_int__2__3__4__ {
    #[offset(0)]
    #[byte_size(4)]
    extents_: std_extents_int__2__3__4_,
}
impl std_layout_right_mapping_std_extents_int__2__3__4__ {
    pub fn constructor_2(this: Ptr<Self>, e: LvalueRef<Const<std_extents_int__2__3__4_>>) {
        let e = e.const_cast();
        field!(this, extents_).write(e.read());
    }
    pub fn stride(this: LvalueRef<Const<Self>>, mut r: usize) -> i32 {
        let this = this.const_cast();
        return (({
            std_extents_int__2__3__4_::__after(LvalueRef::bind(field_ptr!(this, extents_)), r)
        }) as i32);
    }
    pub fn operator_call_8_int_int_int(
        this: LvalueRef<Const<Self>>,
        mut indices_0: i32,
        mut indices_1: i32,
        mut indices_2: i32,
    ) -> i32 {
        let this = this.const_cast();
        let mut all: [usize; 4] = [
            ((indices_0 as i32) as usize),
            ((indices_1 as i32) as usize),
            ((indices_2 as i32) as usize),
            0_usize,
        ];
        let mut offset: usize = 0_usize;
        {
            let mut r: usize = 0_usize;
            'loop_: while (r < ({ std_extents_int__2__3__4_::rank() })) {
                'for_body: {
                    offset = ((offset).wrapping_mul(
                        (({
                            std_extents_int__2__3__4_::extent(
                                LvalueRef::bind(field_ptr!(this, extents_)),
                                r,
                            )
                        }) as usize),
                    ))
                    .wrapping_add(all[(r) as usize]);
                }
                r.prefix_inc();
            }
        }
        return (offset as i32);
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(4)]
pub struct std_layout_right_mapping_std_extents_int__ {
    #[offset(0)]
    #[byte_size(4)]
    extents_: std_extents_int_,
}
impl std_layout_right_mapping_std_extents_int__ {
    pub fn constructor_2(this: Ptr<Self>, e: LvalueRef<Const<std_extents_int_>>) {
        let e = e.const_cast();
        field!(this, extents_).write(e.read());
    }
    pub fn extents(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<std_extents_int_>> {
        let this = this.const_cast();
        return LvalueRef::bind(field_ptr!(this, extents_));
    }
    pub fn operator_call_8(this: LvalueRef<Const<Self>>) -> i32 {
        let this = this.const_cast();
        let mut all: [usize; 1] = [0_usize];
        let mut offset: usize = 0_usize;
        {
            let mut r: usize = 0_usize;
            'loop_: while (r < ({ std_extents_int_::rank() })) {
                'for_body: {
                    offset = ((offset).wrapping_mul(
                        (({
                            std_extents_int_::extent(LvalueRef::bind(field_ptr!(this, extents_)), r)
                        }) as usize),
                    ))
                    .wrapping_add(all[(r) as usize]);
                }
                r.prefix_inc();
            }
        }
        return (offset as i32);
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_layout_right {}
impl std_layout_stride_mapping_std_extents_unsigned_long__18446744073709551615__18446744073709551615__ { pub  fn constructor_2_1(this: Ptr<Self>, e: LvalueRef<Const<std_extents_unsigned_long__18446744073709551615__18446744073709551615_ >>, strides: LvalueRef<Const<Box<[u64]> >>, ) { let e = e.const_cast(); let strides = strides.const_cast(); field!(this, extents_).write(e.read() ); field!(this, strides_).write(Box::<[_]>::from( [0; 2] ) ); { let mut r : usize = 0_usize ;
;
;
'loop_: while ( r < ( { std_extents_unsigned_long__18446744073709551615__18446744073709551615_::rank ( ) } ) ) { 'for_body: { array_elem!(this , strides_, r ) .write( ( ( elem!(strides .decay(), r ) .read() ) as u64 ) ) ;
} r . prefix_inc () ;
} } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(32)]
pub struct std_layout_stride_mapping_std_extents_unsigned_long__18446744073709551615__18446744073709551615__
{
    #[offset(0)]
    #[byte_size(16)]
    extents_: std_extents_unsigned_long__18446744073709551615__18446744073709551615_,
    #[offset(16)]
    #[byte_size(16)]
    #[array_len(2)]
    strides_: Box<[u64]>,
}
impl std_layout_stride_mapping_std_extents_unsigned_long__18446744073709551615__18446744073709551615__ { pub fn extents ( this: LvalueRef<Const<Self>> , ) -> LvalueRef<Const<std_extents_unsigned_long__18446744073709551615__18446744073709551615_ >> { let this = this.const_cast(); return LvalueRef ::bind ( field_ptr!(this , extents_) ) ;
} pub fn required_span_size ( this: LvalueRef<Const<Self>> , ) -> u64 { let this = this.const_cast(); let mut size : usize = 1_usize ;
;
;
{ let mut r : usize = 0_usize ;
;
;
'loop_: while ( r < ( { std_extents_unsigned_long__18446744073709551615__18446744073709551615_::rank ( ) } ) ) { 'for_body: { if ( ( { std_extents_unsigned_long__18446744073709551615__18446744073709551615_::extent ( LvalueRef::bind(field_ptr!(this , extents_) ) , r , ) } ) == 0_u64 ) { return 0_u64 ;
} size = { ( size ) . wrapping_add ( ( ( ( ( ( { std_extents_unsigned_long__18446744073709551615__18446744073709551615_::extent ( LvalueRef::bind(field_ptr!(this , extents_) ) , r , ) } ) as usize ) ) . wrapping_sub ( 1_usize ) ) ) . wrapping_mul ( ( ( array_elem!(this , strides_, r ) .read() ) as usize ) ) )  } ;
} r . prefix_inc () ;
} } return ( size as u64 ) ;
} pub fn is_always_unique ( ) -> bool { return true ;
} pub fn is_always_strided ( ) -> bool { return true ;
} pub fn is_exhaustive ( this: LvalueRef<Const<Self>> , ) -> bool { let this = this.const_cast(); return ( ( ( { std_layout_stride_mapping_std_extents_unsigned_long__18446744073709551615__18446744073709551615__::required_span_size ( LvalueRef::bind(this.clone()) , ) } ) as usize ) == ( { std_extents_unsigned_long__18446744073709551615__18446744073709551615_::__before ( LvalueRef::bind(field_ptr!(this , extents_) ) , ( { std_extents_unsigned_long__18446744073709551615__18446744073709551615_::rank ( ) } ) , ) } ) ) ;
} pub fn stride ( this: LvalueRef<Const<Self>> , mut r : usize , ) -> u64 { let this = this.const_cast(); return ( array_elem!(this , strides_, r ) .read() ) ;
} pub fn operator_call_8_unsigned_long_unsigned_long ( this: LvalueRef<Const<Self>> , mut indices_0 : u64 , mut indices_1 : u64 , ) -> u64 { let this = this.const_cast(); let mut all : [ usize ; 3] = [ ( ( indices_0 as u64 ) as usize ) , ( ( indices_1 as u64 ) as usize ) , 0_usize , ] ;
;
;
let mut offset : usize = 0_usize ;
;
;
{ let mut r : usize = 0_usize ;
;
;
'loop_: while ( r < ( { std_extents_unsigned_long__18446744073709551615__18446744073709551615_::rank ( ) } ) ) { 'for_body: { offset = { ( offset ) . wrapping_add ( ( all [(r ) as usize] ) . wrapping_mul ( ( ( array_elem!(this , strides_, r ) .read() ) as usize ) ) )  } ;
} r . prefix_inc () ;
} } return ( offset as u64 ) ;
} }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_layout_stride {}
impl std_layout_right_mapping_std_extents_int__18446744073709551615__18446744073709551615__ {}
impl std_layout_stride_mapping_std_extents_unsigned_long__18446744073709551615__18446744073709551615__ { }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_default_accessor_int_ {}
impl std_default_accessor_int_ {
    pub fn access(this: LvalueRef<Const<Self>>, mut p: Ptr<i32>, mut i: usize) -> LvalueRef<i32> {
        let this = this.const_cast();
        return LvalueRef::bind(p.offset((i) as isize));
    }
}
impl std_default_accessor_const_int_ {
    pub fn constructor_2_1(this: Ptr<Self>, mut _a0: std_default_accessor_int_) {}
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_default_accessor_const_int_ {}
impl std_default_accessor_const_int_ {
    pub fn access(
        this: LvalueRef<Const<Self>>,
        mut p: Ptr<i32>,
        mut i: usize,
    ) -> LvalueRef<Const<i32>> {
        let this = this.const_cast();
        return LvalueRef::bind(p.offset((i) as isize));
    }
}
impl std_mdspan_int__std_extents_unsigned_long__18446744073709551615__18446744073709551615___std_layout_right__std_default_accessor_int__ { pub  fn constructor_2_1(this: Ptr<Self>, mut data: Ptr< i32 > , mut sizes_1: i32 , mut sizes_2: i32 , ) { field!(this, data_).write((data ).clone() ); { temporary!(__tmp_0: Value<std_extents_unsigned_long__18446744073709551615__18446744073709551615_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));std_layout_right_mapping_std_extents_unsigned_long__18446744073709551615__18446744073709551615__::constructor_2(field_ptr!(this, mapping_), LvalueRef::bind(temporary!(__tmp_0, std_extents_unsigned_long__18446744073709551615__18446744073709551615_::constructor_2_2(__tmp_0.as_pointer(), ( ( sizes_1 ) as u64 ) , ( ( sizes_2 ) as u64 ) ) ) )) } ;
field!(this, accessor_).write(<std_default_accessor_int_ >::default() ); } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(32)]
pub struct std_mdspan_int__std_extents_unsigned_long__18446744073709551615__18446744073709551615___std_layout_right__std_default_accessor_int__ { #[offset(0)] #[byte_size(8)] data_ : Ptr< i32 > , #[offset(8)] #[byte_size(16)] mapping_ : std_layout_right_mapping_std_extents_unsigned_long__18446744073709551615__18446744073709551615__ , #[offset(24)] #[byte_size(1)] accessor_ : std_default_accessor_int_ , }
impl std_mdspan_int__std_extents_unsigned_long__18446744073709551615__18446744073709551615___std_layout_right__std_default_accessor_int__ { pub fn rank ( ) -> usize { return ( { std_extents_unsigned_long__18446744073709551615__18446744073709551615_::rank ( ) } ) ;
} pub fn extent ( this: LvalueRef<Const<Self>> , mut r : usize , ) -> u64 { let this = this.const_cast(); return ( { std_extents_unsigned_long__18446744073709551615__18446744073709551615_::extent ( LvalueRef::bind((( { std_mdspan_int__std_extents_unsigned_long__18446744073709551615__18446744073709551615___std_layout_right__std_default_accessor_int__::extents ( LvalueRef::bind(this.clone()) , ) } ) ).const_cast() ) , r , ) } ) ;
} pub fn size ( this: LvalueRef<Const<Self>> , ) -> u64 { let this = this.const_cast(); return ( ( { std_extents_unsigned_long__18446744073709551615__18446744073709551615_::__before ( LvalueRef::bind((( { std_mdspan_int__std_extents_unsigned_long__18446744073709551615__18446744073709551615___std_layout_right__std_default_accessor_int__::extents ( LvalueRef::bind(this.clone()) , ) } ) ).const_cast() ) , ( { std_mdspan_int__std_extents_unsigned_long__18446744073709551615__18446744073709551615___std_layout_right__std_default_accessor_int__::rank ( ) } ) , ) } ) as u64 ) ;
} pub fn extents ( this: LvalueRef<Const<Self>> , ) -> LvalueRef<Const<std_extents_unsigned_long__18446744073709551615__18446744073709551615_ >> { let this = this.const_cast(); return LvalueRef ::bind ( (( { std_layout_right_mapping_std_extents_unsigned_long__18446744073709551615__18446744073709551615__::extents ( LvalueRef::bind(field_ptr!(this , mapping_) ) , ) } ) ).const_cast() ) ;
} pub fn is_exhaustive ( this: LvalueRef<Const<Self>> , ) -> bool { let this = this.const_cast(); return ( { std_layout_right_mapping_std_extents_unsigned_long__18446744073709551615__18446744073709551615__::is_exhaustive ( ) } ) ;
} pub fn stride ( this: LvalueRef<Const<Self>> , mut r : usize , ) -> u64 { let this = this.const_cast(); return ( { std_layout_right_mapping_std_extents_unsigned_long__18446744073709551615__18446744073709551615__::stride ( LvalueRef::bind(field_ptr!(this , mapping_) ) , r , ) } ) ;
} pub fn operator_index_13_int_int ( this: LvalueRef<Const<Self>> , mut indices_0 : i32 , mut indices_1 : i32 , ) -> LvalueRef<i32 > { let this = this.const_cast(); return LvalueRef ::bind ( (( { std_default_accessor_int_::access ( LvalueRef::bind(field_ptr!(this , accessor_) ) , this .with(|__s| __s . data_ .clone()) , ( ( { std_layout_right_mapping_std_extents_unsigned_long__18446744073709551615__18446744073709551615__ :: operator_call_8_unsigned_long_unsigned_long ( LvalueRef::bind(field_ptr!(this , mapping_) ) , ( indices_0 as u64 ) , ( indices_1 as u64 ) , ) } ) as usize ) , ) } ) ).as_pointer() ) ;
} pub fn operator_index_13_unsigned_long_unsigned_long ( this: LvalueRef<Const<Self>> , mut indices_0 : u64 , mut indices_1 : u64 , ) -> LvalueRef<i32 > { let this = this.const_cast(); return LvalueRef ::bind ( (( { std_default_accessor_int_::access ( LvalueRef::bind(field_ptr!(this , accessor_) ) , this .with(|__s| __s . data_ .clone()) , ( ( { std_layout_right_mapping_std_extents_unsigned_long__18446744073709551615__18446744073709551615__ :: operator_call_8_unsigned_long_unsigned_long ( LvalueRef::bind(field_ptr!(this , mapping_) ) , ( indices_0 as u64 ) , ( indices_1 as u64 ) , ) } ) as usize ) , ) } ) ).as_pointer() ) ;
} }
impl std_mdspan_int__std_extents_int__3__18446744073709551615___std_layout_right__std_default_accessor_int__ { pub  fn constructor_2_1(this: Ptr<Self>, mut data: Ptr< i32 > , mut sizes: i32 , ) { field!(this, data_).write((data ).clone() ); { temporary!(__tmp_1: Value<std_extents_int__3__18446744073709551615_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));std_layout_right_mapping_std_extents_int__3__18446744073709551615__::constructor_2(field_ptr!(this, mapping_), LvalueRef::bind(temporary!(__tmp_1, std_extents_int__3__18446744073709551615_::constructor_2_1(__tmp_1.as_pointer(), ( ( sizes ) as i32 ) ) ) )) } ;
field!(this, accessor_).write(<std_default_accessor_int_ >::default() ); } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct std_mdspan_int__std_extents_int__3__18446744073709551615___std_layout_right__std_default_accessor_int__
{
    #[offset(0)]
    #[byte_size(8)]
    data_: Ptr<i32>,
    #[offset(8)]
    #[byte_size(4)]
    mapping_: std_layout_right_mapping_std_extents_int__3__18446744073709551615__,
    #[offset(12)]
    #[byte_size(1)]
    accessor_: std_default_accessor_int_,
}
impl std_mdspan_int__std_extents_int__3__18446744073709551615___std_layout_right__std_default_accessor_int__ { pub fn rank ( ) -> usize { return ( { std_extents_int__3__18446744073709551615_::rank ( ) } ) ;
} pub fn rank_dynamic ( ) -> usize { return ( { std_extents_int__3__18446744073709551615_::rank_dynamic ( ) } ) ;
} pub fn static_extent ( mut r : usize , ) -> usize { return ( { std_extents_int__3__18446744073709551615_::static_extent ( r , ) } ) ;
} pub fn extent ( this: LvalueRef<Const<Self>> , mut r : usize , ) -> i32 { let this = this.const_cast(); return ( { std_extents_int__3__18446744073709551615_::extent ( LvalueRef::bind((( { std_mdspan_int__std_extents_int__3__18446744073709551615___std_layout_right__std_default_accessor_int__::extents ( LvalueRef::bind(this.clone()) , ) } ) ).const_cast() ) , r , ) } ) ;
} pub fn size ( this: LvalueRef<Const<Self>> , ) -> u32 { let this = this.const_cast(); return ( ( { std_extents_int__3__18446744073709551615_::__before ( LvalueRef::bind((( { std_mdspan_int__std_extents_int__3__18446744073709551615___std_layout_right__std_default_accessor_int__::extents ( LvalueRef::bind(this.clone()) , ) } ) ).const_cast() ) , ( { std_mdspan_int__std_extents_int__3__18446744073709551615___std_layout_right__std_default_accessor_int__::rank ( ) } ) , ) } ) as u32 ) ;
} pub fn extents ( this: LvalueRef<Const<Self>> , ) -> LvalueRef<Const<std_extents_int__3__18446744073709551615_ >> { let this = this.const_cast(); return LvalueRef ::bind ( (( { std_layout_right_mapping_std_extents_int__3__18446744073709551615__::extents ( LvalueRef::bind(field_ptr!(this , mapping_) ) , ) } ) ).const_cast() ) ;
} pub fn data_handle ( this: LvalueRef<Const<Self>> , ) -> LvalueRef<Const<Ptr< i32 > >> { let this = this.const_cast(); return LvalueRef ::bind ( field_ptr!(this , data_) ) ;
} pub fn mapping ( this: LvalueRef<Const<Self>> , ) -> LvalueRef<Const<std_layout_right_mapping_std_extents_int__3__18446744073709551615__ >> { let this = this.const_cast(); return LvalueRef ::bind ( field_ptr!(this , mapping_) ) ;
} pub fn accessor ( this: LvalueRef<Const<Self>> , ) -> LvalueRef<Const<std_default_accessor_int_ >> { let this = this.const_cast(); return LvalueRef ::bind ( field_ptr!(this , accessor_) ) ;
} pub fn is_exhaustive ( this: LvalueRef<Const<Self>> , ) -> bool { let this = this.const_cast(); return ( { std_layout_right_mapping_std_extents_int__3__18446744073709551615__::is_exhaustive ( ) } ) ;
} pub fn stride ( this: LvalueRef<Const<Self>> , mut r : usize , ) -> i32 { let this = this.const_cast(); return ( { std_layout_right_mapping_std_extents_int__3__18446744073709551615__::stride ( LvalueRef::bind(field_ptr!(this , mapping_) ) , r , ) } ) ;
} pub fn operator_index_13_unsigned_long_unsigned_long ( this: LvalueRef<Const<Self>> , mut indices_0 : u64 , mut indices_1 : u64 , ) -> LvalueRef<i32 > { let this = this.const_cast(); return LvalueRef ::bind ( (( { std_default_accessor_int_::access ( LvalueRef::bind(field_ptr!(this , accessor_) ) , this .with(|__s| __s . data_ .clone()) , ( ( { std_layout_right_mapping_std_extents_int__3__18446744073709551615__ :: operator_call_8_int_int ( LvalueRef::bind(field_ptr!(this , mapping_) ) , ( indices_0 as i32 ) , ( indices_1 as i32 ) , ) } ) as usize ) , ) } ) ).as_pointer() ) ;
} }
impl std_mdspan_int__std_extents_int__18446744073709551615__18446744073709551615___std_layout_left__std_default_accessor_int__ { pub  fn constructor_2_1(this: Ptr<Self>, mut data: Ptr< i32 > , mut sizes_1: i32 , mut sizes_2: i32 , ) { field!(this, data_).write((data ).clone() ); { temporary!(__tmp_2: Value<std_extents_int__18446744073709551615__18446744073709551615_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));std_layout_left_mapping_std_extents_int__18446744073709551615__18446744073709551615__::constructor_2(field_ptr!(this, mapping_), LvalueRef::bind(temporary!(__tmp_2, std_extents_int__18446744073709551615__18446744073709551615_::constructor_2_1(__tmp_2.as_pointer(), ( ( sizes_1 ) as i32 ) , ( ( sizes_2 ) as i32 ) ) ) )) } ;
field!(this, accessor_).write(<std_default_accessor_int_ >::default() ); } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(24)]
pub struct std_mdspan_int__std_extents_int__18446744073709551615__18446744073709551615___std_layout_left__std_default_accessor_int__
{
    #[offset(0)]
    #[byte_size(8)]
    data_: Ptr<i32>,
    #[offset(8)]
    #[byte_size(8)]
    mapping_: std_layout_left_mapping_std_extents_int__18446744073709551615__18446744073709551615__,
    #[offset(16)]
    #[byte_size(1)]
    accessor_: std_default_accessor_int_,
}
impl std_mdspan_int__std_extents_int__18446744073709551615__18446744073709551615___std_layout_left__std_default_accessor_int__ { pub fn rank ( ) -> usize { return ( { std_extents_int__18446744073709551615__18446744073709551615_::rank ( ) } ) ;
} pub fn extent ( this: LvalueRef<Const<Self>> , mut r : usize , ) -> i32 { let this = this.const_cast(); return ( { std_extents_int__18446744073709551615__18446744073709551615_::extent ( LvalueRef::bind((( { std_mdspan_int__std_extents_int__18446744073709551615__18446744073709551615___std_layout_left__std_default_accessor_int__::extents ( LvalueRef::bind(this.clone()) , ) } ) ).const_cast() ) , r , ) } ) ;
} pub fn size ( this: LvalueRef<Const<Self>> , ) -> u32 { let this = this.const_cast(); return ( ( { std_extents_int__18446744073709551615__18446744073709551615_::__before ( LvalueRef::bind((( { std_mdspan_int__std_extents_int__18446744073709551615__18446744073709551615___std_layout_left__std_default_accessor_int__::extents ( LvalueRef::bind(this.clone()) , ) } ) ).const_cast() ) , ( { std_mdspan_int__std_extents_int__18446744073709551615__18446744073709551615___std_layout_left__std_default_accessor_int__::rank ( ) } ) , ) } ) as u32 ) ;
} pub fn extents ( this: LvalueRef<Const<Self>> , ) -> LvalueRef<Const<std_extents_int__18446744073709551615__18446744073709551615_ >> { let this = this.const_cast(); return LvalueRef ::bind ( (( { std_layout_left_mapping_std_extents_int__18446744073709551615__18446744073709551615__::extents ( LvalueRef::bind(field_ptr!(this , mapping_) ) , ) } ) ).const_cast() ) ;
} pub fn is_exhaustive ( this: LvalueRef<Const<Self>> , ) -> bool { let this = this.const_cast(); return ( { std_layout_left_mapping_std_extents_int__18446744073709551615__18446744073709551615__::is_exhaustive ( ) } ) ;
} pub fn stride ( this: LvalueRef<Const<Self>> , mut r : usize , ) -> i32 { let this = this.const_cast(); return ( { std_layout_left_mapping_std_extents_int__18446744073709551615__18446744073709551615__::stride ( LvalueRef::bind(field_ptr!(this , mapping_) ) , r , ) } ) ;
} pub fn operator_index_13_unsigned_long_unsigned_long ( this: LvalueRef<Const<Self>> , mut indices_0 : u64 , mut indices_1 : u64 , ) -> LvalueRef<i32 > { let this = this.const_cast(); return LvalueRef ::bind ( (( { std_default_accessor_int_::access ( LvalueRef::bind(field_ptr!(this , accessor_) ) , this .with(|__s| __s . data_ .clone()) , ( ( { std_layout_left_mapping_std_extents_int__18446744073709551615__18446744073709551615__ :: operator_call_8_int_int ( LvalueRef::bind(field_ptr!(this , mapping_) ) , ( indices_0 as i32 ) , ( indices_1 as i32 ) , ) } ) as usize ) , ) } ) ).as_pointer() ) ;
} }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(48)]
pub struct std_mdspan_int__std_extents_unsigned_long__18446744073709551615__18446744073709551615___std_layout_stride__std_default_accessor_int__ { #[offset(0)] #[byte_size(8)] data_ : Ptr< i32 > , #[offset(8)] #[byte_size(32)] mapping_ : std_layout_stride_mapping_std_extents_unsigned_long__18446744073709551615__18446744073709551615__ , #[offset(40)] #[byte_size(1)] accessor_ : std_default_accessor_int_ , }
impl std_mdspan_int__std_extents_unsigned_long__18446744073709551615__18446744073709551615___std_layout_stride__std_default_accessor_int__ { pub fn rank ( ) -> usize { return ( { std_extents_unsigned_long__18446744073709551615__18446744073709551615_::rank ( ) } ) ;
} pub fn extent ( this: LvalueRef<Const<Self>> , mut r : usize , ) -> u64 { let this = this.const_cast(); return ( { std_extents_unsigned_long__18446744073709551615__18446744073709551615_::extent ( LvalueRef::bind((( { std_mdspan_int__std_extents_unsigned_long__18446744073709551615__18446744073709551615___std_layout_stride__std_default_accessor_int__::extents ( LvalueRef::bind(this.clone()) , ) } ) ).const_cast() ) , r , ) } ) ;
} pub  fn constructor_6(this: Ptr<Self>, mut data: Ptr< i32 > , mapping: LvalueRef<Const<std_layout_stride_mapping_std_extents_unsigned_long__18446744073709551615__18446744073709551615__ >>, ) { let mapping = mapping.const_cast(); field!(this, data_).write((data ).clone() ); field!(this, mapping_).write(mapping.read() ); field!(this, accessor_).write(<std_default_accessor_int_ >::default() ); } pub fn size ( this: LvalueRef<Const<Self>> , ) -> u64 { let this = this.const_cast(); return ( ( { std_extents_unsigned_long__18446744073709551615__18446744073709551615_::__before ( LvalueRef::bind((( { std_mdspan_int__std_extents_unsigned_long__18446744073709551615__18446744073709551615___std_layout_stride__std_default_accessor_int__::extents ( LvalueRef::bind(this.clone()) , ) } ) ).const_cast() ) , ( { std_mdspan_int__std_extents_unsigned_long__18446744073709551615__18446744073709551615___std_layout_stride__std_default_accessor_int__::rank ( ) } ) , ) } ) as u64 ) ;
} pub fn extents ( this: LvalueRef<Const<Self>> , ) -> LvalueRef<Const<std_extents_unsigned_long__18446744073709551615__18446744073709551615_ >> { let this = this.const_cast(); return LvalueRef ::bind ( (( { std_layout_stride_mapping_std_extents_unsigned_long__18446744073709551615__18446744073709551615__::extents ( LvalueRef::bind(field_ptr!(this , mapping_) ) , ) } ) ).const_cast() ) ;
} pub fn is_exhaustive ( this: LvalueRef<Const<Self>> , ) -> bool { let this = this.const_cast(); return ( { std_layout_stride_mapping_std_extents_unsigned_long__18446744073709551615__18446744073709551615__::is_exhaustive ( LvalueRef::bind(field_ptr!(this , mapping_) ) , ) } ) ;
} pub fn stride ( this: LvalueRef<Const<Self>> , mut r : usize , ) -> u64 { let this = this.const_cast(); return ( { std_layout_stride_mapping_std_extents_unsigned_long__18446744073709551615__18446744073709551615__::stride ( LvalueRef::bind(field_ptr!(this , mapping_) ) , r , ) } ) ;
} pub fn operator_index_13_unsigned_long_unsigned_long ( this: LvalueRef<Const<Self>> , mut indices_0 : u64 , mut indices_1 : u64 , ) -> LvalueRef<i32 > { let this = this.const_cast(); return LvalueRef ::bind ( (( { std_default_accessor_int_::access ( LvalueRef::bind(field_ptr!(this , accessor_) ) , this .with(|__s| __s . data_ .clone()) , ( ( { std_layout_stride_mapping_std_extents_unsigned_long__18446744073709551615__18446744073709551615__ :: operator_call_8_unsigned_long_unsigned_long ( LvalueRef::bind(field_ptr!(this , mapping_) ) , ( indices_0 as u64 ) , ( indices_1 as u64 ) , ) } ) as usize ) , ) } ) ).as_pointer() ) ;
} }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct std_mdspan_const_int__std_extents_int__2__2___std_layout_left__Doubled_ {
    #[offset(0)]
    #[byte_size(8)]
    data_: Ptr<i32>,
    #[offset(8)]
    #[byte_size(4)]
    mapping_: std_layout_left_mapping_std_extents_int__2__2__,
    #[offset(12)]
    #[byte_size(1)]
    accessor_: Doubled,
}
impl std_mdspan_const_int__std_extents_int__2__2___std_layout_left__Doubled_ {
    pub fn rank() -> usize {
        return ({ std_extents_int__2__2_::rank() });
    }
    pub fn extent(this: LvalueRef<Const<Self>>, mut r: usize) -> i32 {
        let this = this.const_cast();
        return ({
            std_extents_int__2__2_::extent ( LvalueRef::bind((( { std_mdspan_const_int__std_extents_int__2__2___std_layout_left__Doubled_::extents ( LvalueRef::bind(this.clone()) , ) } ) ).const_cast() ) , r , )
        });
    }
    pub fn constructor_7(
        this: Ptr<Self>,
        mut data: Ptr<i32>,
        mapping: LvalueRef<Const<std_layout_left_mapping_std_extents_int__2__2__>>,
        accessor: LvalueRef<Const<Doubled>>,
    ) {
        let mapping = mapping.const_cast();
        let accessor = accessor.const_cast();
        field!(this, data_).write((data).clone());
        field!(this, mapping_).write(mapping.read());
        field!(this, accessor_).write(accessor.read());
    }
    pub fn size(this: LvalueRef<Const<Self>>) -> u32 {
        let this = this.const_cast();
        return (({
            std_extents_int__2__2_::__before ( LvalueRef::bind((( { std_mdspan_const_int__std_extents_int__2__2___std_layout_left__Doubled_::extents ( LvalueRef::bind(this.clone()) , ) } ) ).const_cast() ) , ( { std_mdspan_const_int__std_extents_int__2__2___std_layout_left__Doubled_::rank ( ) } ) , )
        }) as u32);
    }
    pub fn extents(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<std_extents_int__2__2_>> {
        let this = this.const_cast();
        return LvalueRef::bind(
            ({
                std_layout_left_mapping_std_extents_int__2__2__::extents(LvalueRef::bind(
                    field_ptr!(this, mapping_),
                ))
            })
            .const_cast(),
        );
    }
    pub fn is_exhaustive(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return ({ std_layout_left_mapping_std_extents_int__2__2__::is_exhaustive() });
    }
    pub fn stride(this: LvalueRef<Const<Self>>, mut r: usize) -> i32 {
        let this = this.const_cast();
        return ({
            std_layout_left_mapping_std_extents_int__2__2__::stride(
                LvalueRef::bind(field_ptr!(this, mapping_)),
                r,
            )
        });
    }
    pub fn operator_index_13_unsigned_long_unsigned_long(
        this: LvalueRef<Const<Self>>,
        mut indices_0: u64,
        mut indices_1: u64,
    ) -> i32 {
        let this = this.const_cast();
        return ({
            Doubled::access(
                LvalueRef::bind(field_ptr!(this, accessor_)),
                this.with(|__s| __s.data_.clone()),
                (({
                    std_layout_left_mapping_std_extents_int__2__2__::operator_call_8_int_int(
                        LvalueRef::bind(field_ptr!(this, mapping_)),
                        (indices_0 as i32),
                        (indices_1 as i32),
                    )
                }) as usize),
            )
        });
    }
}
impl std_mdspan_int__std_extents_unsigned_long__5___std_layout_right__std_default_accessor_int__ {
    pub fn constructor_2_1(this: Ptr<Self>, mut data: Ptr<i32>) {
        field!(this, data_).write((data).clone());
        {
            temporary!(__tmp_3: Value<std_extents_unsigned_long__5_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            std_layout_right_mapping_std_extents_unsigned_long__5__::constructor_2(
                field_ptr!(this, mapping_),
                LvalueRef::bind(temporary!(
                    __tmp_3 = Rc::new(RefCell::new(<std_extents_unsigned_long__5_>::default()))
                )),
            )
        };
        field!(this, accessor_).write(<std_default_accessor_int_>::default());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(24)]
pub struct std_mdspan_int__std_extents_unsigned_long__5___std_layout_right__std_default_accessor_int__
{
    #[offset(0)]
    #[byte_size(8)]
    data_: Ptr<i32>,
    #[offset(8)]
    #[byte_size(8)]
    mapping_: std_layout_right_mapping_std_extents_unsigned_long__5__,
    #[offset(16)]
    #[byte_size(1)]
    accessor_: std_default_accessor_int_,
}
impl std_mdspan_int__std_extents_unsigned_long__5___std_layout_right__std_default_accessor_int__ {
    pub fn static_extent(mut r: usize) -> usize {
        return ({ std_extents_unsigned_long__5_::static_extent(r) });
    }
    pub fn extent(this: LvalueRef<Const<Self>>, mut r: usize) -> u64 {
        let this = this.const_cast();
        return ({
            std_extents_unsigned_long__5_::extent ( LvalueRef::bind((( { std_mdspan_int__std_extents_unsigned_long__5___std_layout_right__std_default_accessor_int__::extents ( LvalueRef::bind(this.clone()) , ) } ) ).const_cast() ) , r , )
        });
    }
    pub fn extents(
        this: LvalueRef<Const<Self>>,
    ) -> LvalueRef<Const<std_extents_unsigned_long__5_>> {
        let this = this.const_cast();
        return LvalueRef::bind(
            ({
                std_layout_right_mapping_std_extents_unsigned_long__5__::extents(LvalueRef::bind(
                    field_ptr!(this, mapping_),
                ))
            })
            .const_cast(),
        );
    }
    pub fn operator_index_13_int(this: LvalueRef<Const<Self>>, mut indices: i32) -> LvalueRef<i32> {
        let this = this.const_cast();
        return LvalueRef ::bind ( (( { std_default_accessor_int_::access ( LvalueRef::bind(field_ptr!(this , accessor_) ) , this .with(|__s| __s . data_ .clone()) , ( ( { std_layout_right_mapping_std_extents_unsigned_long__5__ :: operator_call_8_unsigned_long ( LvalueRef::bind(field_ptr!(this , mapping_) ) , ( indices as u64 ) , ) } ) as usize ) , ) } ) ).as_pointer() ) ;
    }
}
impl std_mdspan_const_int__std_extents_int__18446744073709551615__18446744073709551615___std_layout_right__std_default_accessor_const_int__ { pub  fn constructor_8_1(this: Ptr<Self>, other: LvalueRef<Const<std_mdspan_int__std_extents_int__3__18446744073709551615___std_layout_right__std_default_accessor_int__ >>, ) { let other = other.const_cast(); field!(this, data_).write(((( { std_mdspan_int__std_extents_int__3__18446744073709551615___std_layout_right__std_default_accessor_int__::data_handle ( LvalueRef::bind((other ).clone()) , ) } ) ).const_cast().read()) ); std_layout_right_mapping_std_extents_int__18446744073709551615__18446744073709551615__::constructor_3_1(field_ptr!(this, mapping_), LvalueRef::bind((( { std_mdspan_int__std_extents_int__3__18446744073709551615___std_layout_right__std_default_accessor_int__::mapping ( LvalueRef::bind((other ).clone()) , ) } ) ).const_cast() )) ;
std_default_accessor_const_int_::constructor_2_1(field_ptr!(this, accessor_), { (*(( { std_mdspan_int__std_extents_int__3__18446744073709551615___std_layout_right__std_default_accessor_int__::accessor ( LvalueRef::bind((other ).clone()) , ) } ) ).const_cast().upgrade().deref())  }) ;
} }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(24)]
pub struct std_mdspan_const_int__std_extents_int__18446744073709551615__18446744073709551615___std_layout_right__std_default_accessor_const_int__
{
    #[offset(0)]
    #[byte_size(8)]
    data_: Ptr<i32>,
    #[offset(8)]
    #[byte_size(8)]
    mapping_:
        std_layout_right_mapping_std_extents_int__18446744073709551615__18446744073709551615__,
    #[offset(16)]
    #[byte_size(1)]
    accessor_: std_default_accessor_const_int_,
}
impl std_mdspan_const_int__std_extents_int__18446744073709551615__18446744073709551615___std_layout_right__std_default_accessor_const_int__ { pub fn extents ( this: LvalueRef<Const<Self>> , ) -> LvalueRef<Const<std_extents_int__18446744073709551615__18446744073709551615_ >> { let this = this.const_cast(); return LvalueRef ::bind ( (( { std_layout_right_mapping_std_extents_int__18446744073709551615__18446744073709551615__::extents ( LvalueRef::bind(field_ptr!(this , mapping_) ) , ) } ) ).const_cast() ) ;
} pub fn operator_index_13_int_int ( this: LvalueRef<Const<Self>> , mut indices_0 : i32 , mut indices_1 : i32 , ) -> LvalueRef<Const<i32 >> { let this = this.const_cast(); return LvalueRef ::bind ( (( { std_default_accessor_const_int_::access ( LvalueRef::bind(field_ptr!(this , accessor_) ) , this .with(|__s| __s . data_ .clone()) , ( ( { std_layout_right_mapping_std_extents_int__18446744073709551615__18446744073709551615__ :: operator_call_8_int_int ( LvalueRef::bind(field_ptr!(this , mapping_) ) , ( indices_0 as i32 ) , ( indices_1 as i32 ) , ) } ) as usize ) , ) } ) ).const_cast() ) ;
} pub fn operator_index_14_int ( this: LvalueRef<Const<Self>> , indices: LvalueRef<Const<Box<[i32]> >>, ) -> LvalueRef<Const<i32 >> { let this = this.const_cast(); let indices = indices.const_cast(); return LvalueRef ::bind ( (( { std_mdspan_const_int__std_extents_int__18446744073709551615__18446744073709551615___std_layout_right__std_default_accessor_const_int__::__at_29_struct_std_array_int__2__0_1 ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (indices ).clone() ) , <std_integer_sequence_unsigned_long__0__1_ >::default() , ) } ) ).const_cast() ) ;
} fn __at_29_struct_std_array_int__2__0_1 ( this: LvalueRef<Const<Self>> , indices: LvalueRef<Const<Box<[i32]> >>, mut _a1 : std_integer_sequence_unsigned_long__0__1_ , ) -> LvalueRef<Const<i32 >> { let this = this.const_cast(); let indices = indices.const_cast(); return LvalueRef ::bind ( (( { std_mdspan_const_int__std_extents_int__18446744073709551615__18446744073709551615___std_layout_right__std_default_accessor_const_int__ :: operator_index_13_int_int ( LvalueRef::bind((( this ) ).clone()) , ( ( elem!(indices .decay(), 0_u64 ) .read() ) as i32 ) , ( ( elem!(indices .decay(), 1_u64 ) .read() ) as i32 ) , ) } ) ).const_cast() ) ;
} }
impl std_mdspan_int__std_extents_int__2__3__4___std_layout_right__std_default_accessor_int__ {
    pub fn constructor_2_1(this: Ptr<Self>, mut data: Ptr<i32>) {
        field!(this, data_).write((data).clone());
        {
            temporary!(__tmp_4: Value<std_extents_int__2__3__4_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            std_layout_right_mapping_std_extents_int__2__3__4__::constructor_2(
                field_ptr!(this, mapping_),
                LvalueRef::bind(temporary!(
                    __tmp_4 = Rc::new(RefCell::new(<std_extents_int__2__3__4_>::default()))
                )),
            )
        };
        field!(this, accessor_).write(<std_default_accessor_int_>::default());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct std_mdspan_int__std_extents_int__2__3__4___std_layout_right__std_default_accessor_int__ {
    #[offset(0)]
    #[byte_size(8)]
    data_: Ptr<i32>,
    #[offset(8)]
    #[byte_size(4)]
    mapping_: std_layout_right_mapping_std_extents_int__2__3__4__,
    #[offset(12)]
    #[byte_size(1)]
    accessor_: std_default_accessor_int_,
}
impl std_mdspan_int__std_extents_int__2__3__4___std_layout_right__std_default_accessor_int__ {
    pub fn stride(this: LvalueRef<Const<Self>>, mut r: usize) -> i32 {
        let this = this.const_cast();
        return ({
            std_layout_right_mapping_std_extents_int__2__3__4__::stride(
                LvalueRef::bind(field_ptr!(this, mapping_)),
                r,
            )
        });
    }
    pub fn operator_index_13_int_int_int(
        this: LvalueRef<Const<Self>>,
        mut indices_0: i32,
        mut indices_1: i32,
        mut indices_2: i32,
    ) -> LvalueRef<i32> {
        let this = this.const_cast();
        return LvalueRef ::bind ( (( { std_default_accessor_int_::access ( LvalueRef::bind(field_ptr!(this , accessor_) ) , this .with(|__s| __s . data_ .clone()) , ( ( { std_layout_right_mapping_std_extents_int__2__3__4__ :: operator_call_8_int_int_int ( LvalueRef::bind(field_ptr!(this , mapping_) ) , ( indices_0 as i32 ) , ( indices_1 as i32 ) , ( indices_2 as i32 ) , ) } ) as usize ) , ) } ) ).as_pointer() ) ;
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(24)]
pub struct std_mdspan_int__std_extents_int__18446744073709551615__18446744073709551615___std_layout_right__std_default_accessor_int__
{
    #[offset(0)]
    #[byte_size(8)]
    data_: Ptr<i32>,
    #[offset(8)]
    #[byte_size(8)]
    mapping_:
        std_layout_right_mapping_std_extents_int__18446744073709551615__18446744073709551615__,
    #[offset(16)]
    #[byte_size(1)]
    accessor_: std_default_accessor_int_,
}
impl std_mdspan_int__std_extents_int__18446744073709551615__18446744073709551615___std_layout_right__std_default_accessor_int__ { pub fn rank ( ) -> usize { return ( { std_extents_int__18446744073709551615__18446744073709551615_::rank ( ) } ) ;
} pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } pub fn size ( this: LvalueRef<Const<Self>> , ) -> u32 { let this = this.const_cast(); return ( ( { std_extents_int__18446744073709551615__18446744073709551615_::__before ( LvalueRef::bind((( { std_mdspan_int__std_extents_int__18446744073709551615__18446744073709551615___std_layout_right__std_default_accessor_int__::extents ( LvalueRef::bind(this.clone()) , ) } ) ).const_cast() ) , ( { std_mdspan_int__std_extents_int__18446744073709551615__18446744073709551615___std_layout_right__std_default_accessor_int__::rank ( ) } ) , ) } ) as u32 ) ;
} pub fn empty ( this: LvalueRef<Const<Self>> , ) -> bool { let this = this.const_cast(); return ( ( { std_mdspan_int__std_extents_int__18446744073709551615__18446744073709551615___std_layout_right__std_default_accessor_int__::size ( LvalueRef::bind(this.clone()) , ) } ) == 0_u32 ) ;
} pub fn extents ( this: LvalueRef<Const<Self>> , ) -> LvalueRef<Const<std_extents_int__18446744073709551615__18446744073709551615_ >> { let this = this.const_cast(); return LvalueRef ::bind ( (( { std_layout_right_mapping_std_extents_int__18446744073709551615__18446744073709551615__::extents ( LvalueRef::bind(field_ptr!(this , mapping_) ) , ) } ) ).const_cast() ) ;
} pub fn data_handle ( this: LvalueRef<Const<Self>> , ) -> LvalueRef<Const<Ptr< i32 > >> { let this = this.const_cast(); return LvalueRef ::bind ( field_ptr!(this , data_) ) ;
} }
impl Default for std_mdspan_int__std_extents_int__18446744073709551615__18446744073709551615___std_layout_right__std_default_accessor_int__ { fn default() -> Self { { std_mdspan_int__std_extents_int__18446744073709551615__18446744073709551615___std_layout_right__std_default_accessor_int__ { data_ : Ptr::<i32>::null() , mapping_ : <std_layout_right_mapping_std_extents_int__18446744073709551615__18446744073709551615__ >::default() , accessor_ : <std_default_accessor_int_ >::default() , } } } }
impl std_mdspan_int__std_extents_int___std_layout_right__std_default_accessor_int__ {
    pub fn constructor_2_1(this: Ptr<Self>, mut data: Ptr<i32>) {
        field!(this, data_).write((data).clone());
        {
            temporary!(__tmp_5: Value<std_extents_int_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            std_layout_right_mapping_std_extents_int__::constructor_2(
                field_ptr!(this, mapping_),
                LvalueRef::bind(temporary!(
                    __tmp_5 = Rc::new(RefCell::new(<std_extents_int_>::default()))
                )),
            )
        };
        field!(this, accessor_).write(<std_default_accessor_int_>::default());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct std_mdspan_int__std_extents_int___std_layout_right__std_default_accessor_int__ {
    #[offset(0)]
    #[byte_size(8)]
    data_: Ptr<i32>,
    #[offset(8)]
    #[byte_size(4)]
    mapping_: std_layout_right_mapping_std_extents_int__,
    #[offset(12)]
    #[byte_size(1)]
    accessor_: std_default_accessor_int_,
}
impl std_mdspan_int__std_extents_int___std_layout_right__std_default_accessor_int__ {
    pub fn rank() -> usize {
        return ({ std_extents_int_::rank() });
    }
    pub fn size(this: LvalueRef<Const<Self>>) -> u32 {
        let this = this.const_cast();
        return (({
            std_extents_int_::__before ( LvalueRef::bind((( { std_mdspan_int__std_extents_int___std_layout_right__std_default_accessor_int__::extents ( LvalueRef::bind(this.clone()) , ) } ) ).const_cast() ) , ( { std_mdspan_int__std_extents_int___std_layout_right__std_default_accessor_int__::rank ( ) } ) , )
        }) as u32);
    }
    pub fn extents(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<std_extents_int_>> {
        let this = this.const_cast();
        return LvalueRef::bind(
            ({
                std_layout_right_mapping_std_extents_int__::extents(LvalueRef::bind(field_ptr!(
                    this, mapping_
                )))
            })
            .const_cast(),
        );
    }
    pub fn operator_index_13(this: LvalueRef<Const<Self>>) -> LvalueRef<i32> {
        let this = this.const_cast();
        return LvalueRef::bind(
            ({
                std_default_accessor_int_::access(
                    LvalueRef::bind(field_ptr!(this, accessor_)),
                    this.with(|__s| __s.data_.clone()),
                    (({
                        std_layout_right_mapping_std_extents_int__::operator_call_8(
                            LvalueRef::bind(field_ptr!(this, mapping_)),
                        )
                    }) as usize),
                )
            })
            .as_pointer(),
        );
    }
}
pub fn show_5(
    mut name: Ptr<i8>,
    m: LvalueRef<Const<std_mdspan_int__std_extents_unsigned_long__18446744073709551615__18446744073709551615___std_layout_right__std_default_accessor_int__ >>,
) {
    let m = m.const_cast();
    {
        match ({
            match ({
                match (
                    {
                        match (
                            {
                                match (
                                    {
                                        match (
                                            {
                                                {
                                                    let __bytes = (name).to_c_u8_bytes();
                                                    libcc2rs::cout().with_mut(
                                                        |__v: &mut Stream| __v.put_str(&__bytes),
                                                    );
                                                };
                                                {
                                                    let __bytes =
                                                        (Ptr::<i8>::from_string_literal(b": "))
                                                            .to_c_u8_bytes();
                                                    libcc2rs::cout().with_mut(
                                                        |__v: &mut Stream| __v.put_str(&__bytes),
                                                    );
                                                    libcc2rs::cout()
                                                }
                                            },
                                            {
                                                ({
                                                    std_mdspan_int__std_extents_unsigned_long__18446744073709551615__18446744073709551615___std_layout_right__std_default_accessor_int__::extent ( LvalueRef::bind((m ).clone()) , 0_usize , )
                                                })
                                            },
                                        ) {
                                            (__tmp_11, mut __tmp_12) => {
                                                __tmp_11.with_mut(|__v: &mut Stream| {
                                                    __v.put((__tmp_12))
                                                });
                                            }
                                        };
                                        {
                                            libcc2rs::cout()
                                                .with_mut(|__v: &mut Stream| __v.put(('x' as i8)));
                                            libcc2rs::cout()
                                        }
                                    },
                                    {
                                        ({
                                            std_mdspan_int__std_extents_unsigned_long__18446744073709551615__18446744073709551615___std_layout_right__std_default_accessor_int__::extent ( LvalueRef::bind((m ).clone()) , 1_usize , )
                                        })
                                    },
                                ) {
                                    (__tmp_10, mut __tmp_13) => {
                                        __tmp_10.with_mut(|__v: &mut Stream| __v.put((__tmp_13)));
                                    }
                                };
                                {
                                    let __bytes =
                                        (Ptr::<i8>::from_string_literal(b" size ")).to_c_u8_bytes();
                                    libcc2rs::cout()
                                        .with_mut(|__v: &mut Stream| __v.put_str(&__bytes));
                                    libcc2rs::cout()
                                }
                            },
                            {
                                ({
                                    std_mdspan_int__std_extents_unsigned_long__18446744073709551615__18446744073709551615___std_layout_right__std_default_accessor_int__::size ( LvalueRef::bind((m ).clone()) , )
                                })
                            },
                        ) {
                            (__tmp_9, mut __tmp_14) => {
                                __tmp_9.with_mut(|__v: &mut Stream| __v.put((__tmp_14)));
                            }
                        };
                        {
                            let __bytes =
                                (Ptr::<i8>::from_string_literal(b" strides ")).to_c_u8_bytes();
                            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_str(&__bytes));
                            libcc2rs::cout()
                        }
                    },
                    {
                        ({
                            std_mdspan_int__std_extents_unsigned_long__18446744073709551615__18446744073709551615___std_layout_right__std_default_accessor_int__::stride ( LvalueRef::bind((m ).clone()) , 0_usize , )
                        })
                    },
                ) {
                    (__tmp_8, mut __tmp_15) => {
                        __tmp_8.with_mut(|__v: &mut Stream| __v.put((__tmp_15)));
                    }
                };
                {
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((',' as i8)));
                    libcc2rs::cout()
                }
            },)
            {
                (__tmp_7,) => {
                    __tmp_7.with_mut(|__v: &mut Stream| __v.put((( { std_mdspan_int__std_extents_unsigned_long__18446744073709551615__18446744073709551615___std_layout_right__std_default_accessor_int__::stride ( LvalueRef::bind((m ).clone()) , 1_usize , ) } ) )));
                }
            };
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((' ' as i8)));
                libcc2rs::cout()
            }
        },)
        {
            (__tmp_6,) => {
                __tmp_6.with_mut(|__v: &mut Stream| __v.put((( { std_mdspan_int__std_extents_unsigned_long__18446744073709551615__18446744073709551615___std_layout_right__std_default_accessor_int__::is_exhaustive ( LvalueRef::bind((m ).clone()) , ) } ) )));
            }
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(('\n' as i8)));
        }
    };
    {
        let mut i: usize = 0_usize;
        'loop_: while ({ i }
            < {
                (({
                    std_mdspan_int__std_extents_unsigned_long__18446744073709551615__18446744073709551615___std_layout_right__std_default_accessor_int__::extent ( LvalueRef::bind((m ).clone()) , 0_usize , )
                }) as usize)
            })
        {
            'for_body: {
                {
                    let mut j: usize = 0_usize;
                    'loop_: while ({ j }
                        < {
                            (({
                                std_mdspan_int__std_extents_unsigned_long__18446744073709551615__18446744073709551615___std_layout_right__std_default_accessor_int__::extent ( LvalueRef::bind((m ).clone()) , 1_usize , )
                            }) as usize)
                        })
                    {
                        'for_body: {
                            {
                                {
                                    let mut __tmp_16 = {
                                        ((( { std_mdspan_int__std_extents_unsigned_long__18446744073709551615__18446744073709551615___std_layout_right__std_default_accessor_int__ :: operator_index_13_unsigned_long_unsigned_long ( LvalueRef::bind((m ).clone()) , ( i as u64 ) , ( j as u64 ) , ) } ) ).as_pointer().read())
                                    };
                                    libcc2rs::cout()
                                        .with_mut(|__v: &mut Stream| __v.put((__tmp_16)));
                                };
                                {
                                    libcc2rs::cout()
                                        .with_mut(|__v: &mut Stream| __v.put((' ' as i8)));
                                }
                            };
                        }
                        j.prefix_inc();
                    }
                }
                {
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(('\n' as i8)));
                };
            }
            i.prefix_inc();
        }
    }
}
pub fn show_6(
    mut name: Ptr<i8>,
    m: LvalueRef<Const<std_mdspan_int__std_extents_int__3__18446744073709551615___std_layout_right__std_default_accessor_int__ >>,
) {
    let m = m.const_cast();
    {
        match ({
            match ({
                match (
                    {
                        match (
                            {
                                match (
                                    {
                                        match ({
                                            {
                                                let __bytes = (name).to_c_u8_bytes();
                                                libcc2rs::cout().with_mut(|__v: &mut Stream| {
                                                    __v.put_str(&__bytes)
                                                });
                                            };
                                            {
                                                let __bytes =
                                                    (Ptr::<i8>::from_string_literal(b": "))
                                                        .to_c_u8_bytes();
                                                libcc2rs::cout().with_mut(|__v: &mut Stream| {
                                                    __v.put_str(&__bytes)
                                                });
                                                libcc2rs::cout()
                                            }
                                        },)
                                        {
                                            (__tmp_22,) => {
                                                __tmp_22.with_mut(|__v: &mut Stream| __v.put((( { std_mdspan_int__std_extents_int__3__18446744073709551615___std_layout_right__std_default_accessor_int__::extent ( LvalueRef::bind((m ).clone()) , 0_usize , ) } ) )));
                                            }
                                        };
                                        {
                                            libcc2rs::cout()
                                                .with_mut(|__v: &mut Stream| __v.put(('x' as i8)));
                                            libcc2rs::cout()
                                        }
                                    },
                                    {
                                        ({
                                            std_mdspan_int__std_extents_int__3__18446744073709551615___std_layout_right__std_default_accessor_int__::extent ( LvalueRef::bind((m ).clone()) , 1_usize , )
                                        })
                                    },
                                ) {
                                    (__tmp_21, mut __tmp_23) => {
                                        __tmp_21.with_mut(|__v: &mut Stream| __v.put((__tmp_23)));
                                    }
                                };
                                {
                                    let __bytes =
                                        (Ptr::<i8>::from_string_literal(b" size ")).to_c_u8_bytes();
                                    libcc2rs::cout()
                                        .with_mut(|__v: &mut Stream| __v.put_str(&__bytes));
                                    libcc2rs::cout()
                                }
                            },
                            {
                                ({
                                    std_mdspan_int__std_extents_int__3__18446744073709551615___std_layout_right__std_default_accessor_int__::size ( LvalueRef::bind((m ).clone()) , )
                                })
                            },
                        ) {
                            (__tmp_20, mut __tmp_24) => {
                                __tmp_20.with_mut(|__v: &mut Stream| __v.put((__tmp_24)));
                            }
                        };
                        {
                            let __bytes =
                                (Ptr::<i8>::from_string_literal(b" strides ")).to_c_u8_bytes();
                            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_str(&__bytes));
                            libcc2rs::cout()
                        }
                    },
                    {
                        ({
                            std_mdspan_int__std_extents_int__3__18446744073709551615___std_layout_right__std_default_accessor_int__::stride ( LvalueRef::bind((m ).clone()) , 0_usize , )
                        })
                    },
                ) {
                    (__tmp_19, mut __tmp_25) => {
                        __tmp_19.with_mut(|__v: &mut Stream| __v.put((__tmp_25)));
                    }
                };
                {
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((',' as i8)));
                    libcc2rs::cout()
                }
            },)
            {
                (__tmp_18,) => {
                    __tmp_18.with_mut(|__v: &mut Stream| __v.put((( { std_mdspan_int__std_extents_int__3__18446744073709551615___std_layout_right__std_default_accessor_int__::stride ( LvalueRef::bind((m ).clone()) , 1_usize , ) } ) )));
                }
            };
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((' ' as i8)));
                libcc2rs::cout()
            }
        },)
        {
            (__tmp_17,) => {
                __tmp_17.with_mut(|__v: &mut Stream| __v.put((( { std_mdspan_int__std_extents_int__3__18446744073709551615___std_layout_right__std_default_accessor_int__::is_exhaustive ( LvalueRef::bind((m ).clone()) , ) } ) )));
            }
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(('\n' as i8)));
        }
    };
    {
        let mut i: usize = 0_usize;
        'loop_: while ({ i }
            < {
                (({
                    std_mdspan_int__std_extents_int__3__18446744073709551615___std_layout_right__std_default_accessor_int__::extent ( LvalueRef::bind((m ).clone()) , 0_usize , )
                }) as usize)
            })
        {
            'for_body: {
                {
                    let mut j: usize = 0_usize;
                    'loop_: while ({ j }
                        < {
                            (({
                                std_mdspan_int__std_extents_int__3__18446744073709551615___std_layout_right__std_default_accessor_int__::extent ( LvalueRef::bind((m ).clone()) , 1_usize , )
                            }) as usize)
                        })
                    {
                        'for_body: {
                            {
                                {
                                    let mut __tmp_26 = {
                                        ((( { std_mdspan_int__std_extents_int__3__18446744073709551615___std_layout_right__std_default_accessor_int__ :: operator_index_13_unsigned_long_unsigned_long ( LvalueRef::bind((m ).clone()) , ( i as u64 ) , ( j as u64 ) , ) } ) ).as_pointer().read())
                                    };
                                    libcc2rs::cout()
                                        .with_mut(|__v: &mut Stream| __v.put((__tmp_26)));
                                };
                                {
                                    libcc2rs::cout()
                                        .with_mut(|__v: &mut Stream| __v.put((' ' as i8)));
                                }
                            };
                        }
                        j.prefix_inc();
                    }
                }
                {
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(('\n' as i8)));
                };
            }
            i.prefix_inc();
        }
    }
}
pub fn show_7(
    mut name: Ptr<i8>,
    m: LvalueRef<Const<std_mdspan_int__std_extents_int__18446744073709551615__18446744073709551615___std_layout_left__std_default_accessor_int__ >>,
) {
    let m = m.const_cast();
    {
        match ({
            match (
                {
                    match ({
                        match (
                            {
                                match (
                                    {
                                        match (
                                            {
                                                {
                                                    let __bytes = (name).to_c_u8_bytes();
                                                    libcc2rs::cout().with_mut(
                                                        |__v: &mut Stream| __v.put_str(&__bytes),
                                                    );
                                                };
                                                {
                                                    let __bytes =
                                                        (Ptr::<i8>::from_string_literal(b": "))
                                                            .to_c_u8_bytes();
                                                    libcc2rs::cout().with_mut(
                                                        |__v: &mut Stream| __v.put_str(&__bytes),
                                                    );
                                                    libcc2rs::cout()
                                                }
                                            },
                                            {
                                                ({
                                                    std_mdspan_int__std_extents_int__18446744073709551615__18446744073709551615___std_layout_left__std_default_accessor_int__::extent ( LvalueRef::bind((m ).clone()) , 0_usize , )
                                                })
                                            },
                                        ) {
                                            (__tmp_32, mut __tmp_33) => {
                                                __tmp_32.with_mut(|__v: &mut Stream| {
                                                    __v.put((__tmp_33))
                                                });
                                            }
                                        };
                                        {
                                            libcc2rs::cout()
                                                .with_mut(|__v: &mut Stream| __v.put(('x' as i8)));
                                            libcc2rs::cout()
                                        }
                                    },
                                    {
                                        ({
                                            std_mdspan_int__std_extents_int__18446744073709551615__18446744073709551615___std_layout_left__std_default_accessor_int__::extent ( LvalueRef::bind((m ).clone()) , 1_usize , )
                                        })
                                    },
                                ) {
                                    (__tmp_31, mut __tmp_34) => {
                                        __tmp_31.with_mut(|__v: &mut Stream| __v.put((__tmp_34)));
                                    }
                                };
                                {
                                    let __bytes =
                                        (Ptr::<i8>::from_string_literal(b" size ")).to_c_u8_bytes();
                                    libcc2rs::cout()
                                        .with_mut(|__v: &mut Stream| __v.put_str(&__bytes));
                                    libcc2rs::cout()
                                }
                            },
                            {
                                ({
                                    std_mdspan_int__std_extents_int__18446744073709551615__18446744073709551615___std_layout_left__std_default_accessor_int__::size ( LvalueRef::bind((m ).clone()) , )
                                })
                            },
                        ) {
                            (__tmp_30, mut __tmp_35) => {
                                __tmp_30.with_mut(|__v: &mut Stream| __v.put((__tmp_35)));
                            }
                        };
                        {
                            let __bytes =
                                (Ptr::<i8>::from_string_literal(b" strides ")).to_c_u8_bytes();
                            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_str(&__bytes));
                            libcc2rs::cout()
                        }
                    },)
                    {
                        (__tmp_29,) => {
                            __tmp_29.with_mut(|__v: &mut Stream| __v.put((( { std_mdspan_int__std_extents_int__18446744073709551615__18446744073709551615___std_layout_left__std_default_accessor_int__::stride ( LvalueRef::bind((m ).clone()) , 0_usize , ) } ) )));
                        }
                    };
                    {
                        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((',' as i8)));
                        libcc2rs::cout()
                    }
                },
                {
                    ({
                        std_mdspan_int__std_extents_int__18446744073709551615__18446744073709551615___std_layout_left__std_default_accessor_int__::stride ( LvalueRef::bind((m ).clone()) , 1_usize , )
                    })
                },
            ) {
                (__tmp_28, mut __tmp_36) => {
                    __tmp_28.with_mut(|__v: &mut Stream| __v.put((__tmp_36)));
                }
            };
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((' ' as i8)));
                libcc2rs::cout()
            }
        },)
        {
            (__tmp_27,) => {
                __tmp_27.with_mut(|__v: &mut Stream| __v.put((( { std_mdspan_int__std_extents_int__18446744073709551615__18446744073709551615___std_layout_left__std_default_accessor_int__::is_exhaustive ( LvalueRef::bind((m ).clone()) , ) } ) )));
            }
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(('\n' as i8)));
        }
    };
    {
        let mut i: usize = 0_usize;
        'loop_: while ({ i }
            < {
                (({
                    std_mdspan_int__std_extents_int__18446744073709551615__18446744073709551615___std_layout_left__std_default_accessor_int__::extent ( LvalueRef::bind((m ).clone()) , 0_usize , )
                }) as usize)
            })
        {
            'for_body: {
                {
                    let mut j: usize = 0_usize;
                    'loop_: while ({ j }
                        < {
                            (({
                                std_mdspan_int__std_extents_int__18446744073709551615__18446744073709551615___std_layout_left__std_default_accessor_int__::extent ( LvalueRef::bind((m ).clone()) , 1_usize , )
                            }) as usize)
                        })
                    {
                        'for_body: {
                            {
                                {
                                    let mut __tmp_37 = {
                                        ((( { std_mdspan_int__std_extents_int__18446744073709551615__18446744073709551615___std_layout_left__std_default_accessor_int__ :: operator_index_13_unsigned_long_unsigned_long ( LvalueRef::bind((m ).clone()) , ( i as u64 ) , ( j as u64 ) , ) } ) ).as_pointer().read())
                                    };
                                    libcc2rs::cout()
                                        .with_mut(|__v: &mut Stream| __v.put((__tmp_37)));
                                };
                                {
                                    libcc2rs::cout()
                                        .with_mut(|__v: &mut Stream| __v.put((' ' as i8)));
                                }
                            };
                        }
                        j.prefix_inc();
                    }
                }
                {
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(('\n' as i8)));
                };
            }
            i.prefix_inc();
        }
    }
}
pub fn show_8(
    mut name: Ptr<i8>,
    m: LvalueRef<Const<std_mdspan_int__std_extents_unsigned_long__18446744073709551615__18446744073709551615___std_layout_stride__std_default_accessor_int__ >>,
) {
    let m = m.const_cast();
    {
        match (
            {
                match (
                    {
                        match (
                            {
                                match (
                                    {
                                        match (
                                            {
                                                match (
                                                    {
                                                        {
                                                            let __bytes = (name).to_c_u8_bytes();
                                                            libcc2rs::cout().with_mut(
                                                                |__v: &mut Stream| {
                                                                    __v.put_str(&__bytes)
                                                                },
                                                            );
                                                        };
                                                        {
                                                            let __bytes =
                                                                (Ptr::<i8>::from_string_literal(
                                                                    b": ",
                                                                ))
                                                                .to_c_u8_bytes();
                                                            libcc2rs::cout().with_mut(
                                                                |__v: &mut Stream| {
                                                                    __v.put_str(&__bytes)
                                                                },
                                                            );
                                                            libcc2rs::cout()
                                                        }
                                                    },
                                                    {
                                                        ({
                                                            std_mdspan_int__std_extents_unsigned_long__18446744073709551615__18446744073709551615___std_layout_stride__std_default_accessor_int__::extent ( LvalueRef::bind((m ).clone()) , 0_usize , )
                                                        })
                                                    },
                                                ) {
                                                    (__tmp_43, mut __tmp_44) => {
                                                        __tmp_43.with_mut(|__v: &mut Stream| {
                                                            __v.put((__tmp_44))
                                                        });
                                                    }
                                                };
                                                {
                                                    libcc2rs::cout().with_mut(
                                                        |__v: &mut Stream| __v.put(('x' as i8)),
                                                    );
                                                    libcc2rs::cout()
                                                }
                                            },
                                            {
                                                ({
                                                    std_mdspan_int__std_extents_unsigned_long__18446744073709551615__18446744073709551615___std_layout_stride__std_default_accessor_int__::extent ( LvalueRef::bind((m ).clone()) , 1_usize , )
                                                })
                                            },
                                        ) {
                                            (__tmp_42, mut __tmp_45) => {
                                                __tmp_42.with_mut(|__v: &mut Stream| {
                                                    __v.put((__tmp_45))
                                                });
                                            }
                                        };
                                        {
                                            let __bytes =
                                                (Ptr::<i8>::from_string_literal(b" size "))
                                                    .to_c_u8_bytes();
                                            libcc2rs::cout()
                                                .with_mut(|__v: &mut Stream| __v.put_str(&__bytes));
                                            libcc2rs::cout()
                                        }
                                    },
                                    {
                                        ({
                                            std_mdspan_int__std_extents_unsigned_long__18446744073709551615__18446744073709551615___std_layout_stride__std_default_accessor_int__::size ( LvalueRef::bind((m ).clone()) , )
                                        })
                                    },
                                ) {
                                    (__tmp_41, mut __tmp_46) => {
                                        __tmp_41.with_mut(|__v: &mut Stream| __v.put((__tmp_46)));
                                    }
                                };
                                {
                                    let __bytes = (Ptr::<i8>::from_string_literal(b" strides "))
                                        .to_c_u8_bytes();
                                    libcc2rs::cout()
                                        .with_mut(|__v: &mut Stream| __v.put_str(&__bytes));
                                    libcc2rs::cout()
                                }
                            },
                            {
                                ({
                                    std_mdspan_int__std_extents_unsigned_long__18446744073709551615__18446744073709551615___std_layout_stride__std_default_accessor_int__::stride ( LvalueRef::bind((m ).clone()) , 0_usize , )
                                })
                            },
                        ) {
                            (__tmp_40, mut __tmp_47) => {
                                __tmp_40.with_mut(|__v: &mut Stream| __v.put((__tmp_47)));
                            }
                        };
                        {
                            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((',' as i8)));
                            libcc2rs::cout()
                        }
                    },
                    {
                        ({
                            std_mdspan_int__std_extents_unsigned_long__18446744073709551615__18446744073709551615___std_layout_stride__std_default_accessor_int__::stride ( LvalueRef::bind((m ).clone()) , 1_usize , )
                        })
                    },
                ) {
                    (__tmp_39, mut __tmp_48) => {
                        __tmp_39.with_mut(|__v: &mut Stream| __v.put((__tmp_48)));
                    }
                };
                {
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((' ' as i8)));
                    libcc2rs::cout()
                }
            },
            {
                ({
                    std_mdspan_int__std_extents_unsigned_long__18446744073709551615__18446744073709551615___std_layout_stride__std_default_accessor_int__::is_exhaustive ( LvalueRef::bind((m ).clone()) , )
                })
            },
        ) {
            (__tmp_38, mut __tmp_49) => {
                __tmp_38.with_mut(|__v: &mut Stream| __v.put((__tmp_49)));
            }
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(('\n' as i8)));
        }
    };
    {
        let mut i: usize = 0_usize;
        'loop_: while ({ i }
            < {
                (({
                    std_mdspan_int__std_extents_unsigned_long__18446744073709551615__18446744073709551615___std_layout_stride__std_default_accessor_int__::extent ( LvalueRef::bind((m ).clone()) , 0_usize , )
                }) as usize)
            })
        {
            'for_body: {
                {
                    let mut j: usize = 0_usize;
                    'loop_: while ({ j }
                        < {
                            (({
                                std_mdspan_int__std_extents_unsigned_long__18446744073709551615__18446744073709551615___std_layout_stride__std_default_accessor_int__::extent ( LvalueRef::bind((m ).clone()) , 1_usize , )
                            }) as usize)
                        })
                    {
                        'for_body: {
                            {
                                {
                                    let mut __tmp_50 = {
                                        ((( { std_mdspan_int__std_extents_unsigned_long__18446744073709551615__18446744073709551615___std_layout_stride__std_default_accessor_int__ :: operator_index_13_unsigned_long_unsigned_long ( LvalueRef::bind((m ).clone()) , ( i as u64 ) , ( j as u64 ) , ) } ) ).as_pointer().read())
                                    };
                                    libcc2rs::cout()
                                        .with_mut(|__v: &mut Stream| __v.put((__tmp_50)));
                                };
                                {
                                    libcc2rs::cout()
                                        .with_mut(|__v: &mut Stream| __v.put((' ' as i8)));
                                }
                            };
                        }
                        j.prefix_inc();
                    }
                }
                {
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(('\n' as i8)));
                };
            }
            i.prefix_inc();
        }
    }
}
pub fn show_9(
    mut name: Ptr<i8>,
    m: LvalueRef<Const<std_mdspan_const_int__std_extents_int__2__2___std_layout_left__Doubled_>>,
) {
    let m = m.const_cast();
    {
        match ({
            match ({
                match ({
                    match ({
                        match ({
                            match ({
                                {
                                    let __bytes = (name).to_c_u8_bytes();
                                    libcc2rs::cout()
                                        .with_mut(|__v: &mut Stream| __v.put_str(&__bytes));
                                };
                                {
                                    let __bytes =
                                        (Ptr::<i8>::from_string_literal(b": ")).to_c_u8_bytes();
                                    libcc2rs::cout()
                                        .with_mut(|__v: &mut Stream| __v.put_str(&__bytes));
                                    libcc2rs::cout()
                                }
                            },)
                            {
                                (__tmp_56,) => {
                                    __tmp_56.with_mut(|__v: &mut Stream| __v.put((( { std_mdspan_const_int__std_extents_int__2__2___std_layout_left__Doubled_::extent ( LvalueRef::bind((m ).clone()) , 0_usize , ) } ) )));
                                }
                            };
                            {
                                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(('x' as i8)));
                                libcc2rs::cout()
                            }
                        },)
                        {
                            (__tmp_55,) => {
                                __tmp_55.with_mut(|__v: &mut Stream| __v.put((( { std_mdspan_const_int__std_extents_int__2__2___std_layout_left__Doubled_::extent ( LvalueRef::bind((m ).clone()) , 1_usize , ) } ) )));
                            }
                        };
                        {
                            let __bytes =
                                (Ptr::<i8>::from_string_literal(b" size ")).to_c_u8_bytes();
                            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_str(&__bytes));
                            libcc2rs::cout()
                        }
                    },)
                    {
                        (__tmp_54,) => {
                            __tmp_54.with_mut(|__v: &mut Stream| __v.put((( { std_mdspan_const_int__std_extents_int__2__2___std_layout_left__Doubled_::size ( LvalueRef::bind((m ).clone()) , ) } ) )));
                        }
                    };
                    {
                        let __bytes =
                            (Ptr::<i8>::from_string_literal(b" strides ")).to_c_u8_bytes();
                        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_str(&__bytes));
                        libcc2rs::cout()
                    }
                },)
                {
                    (__tmp_53,) => {
                        __tmp_53.with_mut(|__v: &mut Stream| __v.put((( { std_mdspan_const_int__std_extents_int__2__2___std_layout_left__Doubled_::stride ( LvalueRef::bind((m ).clone()) , 0_usize , ) } ) )));
                    }
                };
                {
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((',' as i8)));
                    libcc2rs::cout()
                }
            },)
            {
                (__tmp_52,) => {
                    __tmp_52.with_mut(|__v: &mut Stream| __v.put((( { std_mdspan_const_int__std_extents_int__2__2___std_layout_left__Doubled_::stride ( LvalueRef::bind((m ).clone()) , 1_usize , ) } ) )));
                }
            };
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((' ' as i8)));
                libcc2rs::cout()
            }
        },)
        {
            (__tmp_51,) => {
                __tmp_51.with_mut(|__v: &mut Stream| __v.put((( { std_mdspan_const_int__std_extents_int__2__2___std_layout_left__Doubled_::is_exhaustive ( LvalueRef::bind((m ).clone()) , ) } ) )));
            }
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(('\n' as i8)));
        }
    };
    {
        let mut i: usize = 0_usize;
        'loop_: while ({ i } < {
            (({
                std_mdspan_const_int__std_extents_int__2__2___std_layout_left__Doubled_::extent(
                    LvalueRef::bind((m).clone()),
                    0_usize,
                )
            }) as usize)
        }) {
            'for_body: {
                {
                    let mut j: usize = 0_usize;
                    'loop_: while ({ j }
                        < {
                            (({
                                std_mdspan_const_int__std_extents_int__2__2___std_layout_left__Doubled_::extent ( LvalueRef::bind((m ).clone()) , 1_usize , )
                            }) as usize)
                        })
                    {
                        'for_body: {
                            {
                                {
                                    let mut __tmp_57 = {
                                        ({
                                            std_mdspan_const_int__std_extents_int__2__2___std_layout_left__Doubled_ :: operator_index_13_unsigned_long_unsigned_long ( LvalueRef::bind((m ).clone()) , ( i as u64 ) , ( j as u64 ) , )
                                        })
                                    };
                                    libcc2rs::cout()
                                        .with_mut(|__v: &mut Stream| __v.put((__tmp_57)));
                                };
                                {
                                    libcc2rs::cout()
                                        .with_mut(|__v: &mut Stream| __v.put((' ' as i8)));
                                }
                            };
                        }
                        j.prefix_inc();
                    }
                }
                {
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(('\n' as i8)));
                };
            }
            i.prefix_inc();
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct Doubled {}
impl Doubled {
    pub fn access(this: LvalueRef<Const<Self>>, mut p: Ptr<i32>, mut i: usize) -> i32 {
        let this = this.const_cast();
        return ((elem!(p, i).read()) * 2);
    }
    pub fn offset(this: LvalueRef<Const<Self>>, mut p: Ptr<i32>, mut i: usize) -> Ptr<i32> {
        let this = this.const_cast();
        return p.offset((i) as isize);
    }
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    object!(mut v, (CxxVector<i32>), |v| CxxVector::construct(
        (v),
        ((24_usize),)
    ));
    {
        let mut i: i32 = 0;
        'loop_: while (i < 24) {
            'for_body: {
                (v).element((i as usize)).write(i);
            }
            i.prefix_inc();
        }
    }
    object!(a, std_mdspan_int__std_extents_unsigned_long__18446744073709551615__18446744073709551615___std_layout_right__std_default_accessor_int__::constructor_2_1((v ).data() , 4 , 6 ));
    ({
        show_5(
            Ptr::<i8>::from_string_literal(b"right"),
            LvalueRef::bind(a.as_pointer()),
        )
    });
    (( { std_mdspan_int__std_extents_unsigned_long__18446744073709551615__18446744073709551615___std_layout_right__std_default_accessor_int__ :: operator_index_13_int_int ( LvalueRef::bind(a .as_pointer() ) , 1 , 2 , ) } ) ).as_pointer() .write( 100 ) ;
    {
        {
            let mut __tmp_58 = { ((v).element((8_usize)).read()) };
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_58)));
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(('\n' as i8)));
        }
    };
    object!(b, std_mdspan_int__std_extents_int__3__18446744073709551615___std_layout_right__std_default_accessor_int__::constructor_2_1((v ).data() , 8 ));
    ({
        show_6(
            Ptr::<i8>::from_string_literal(b"mixed"),
            LvalueRef::bind(b.as_pointer()),
        )
    });
    {
        {
            match ({
                let mut __tmp_60 = {
                    (({
                        std_mdspan_int__std_extents_int__3__18446744073709551615___std_layout_right__std_default_accessor_int__::rank_dynamic ( )
                    }) as u64)
                };
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_60)));
                libcc2rs::cout()
            },)
            {
                (__tmp_59,) => {
                    __tmp_59.with_mut(|__v: &mut Stream| __v.put((( ( { std_mdspan_int__std_extents_int__3__18446744073709551615___std_layout_right__std_default_accessor_int__::static_extent ( 0_usize , ) } ) as u64 ) )));
                }
            };
            {
                libcc2rs::cout()
                    .with_mut(|__v: &mut Stream| __v.put((::std::mem::size_of::<i32>() as u64)));
            }
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(('\n' as i8)));
        }
    };
    object!(c, std_mdspan_int__std_extents_int__18446744073709551615__18446744073709551615___std_layout_left__std_default_accessor_int__::constructor_2_1((v ).data() , 3 , 4 ));
    ({
        show_7(
            Ptr::<i8>::from_string_literal(b"left"),
            LvalueRef::bind(c.as_pointer()),
        )
    });
    object!(map, (std_layout_stride_mapping_std_extents_unsigned_long__18446744073709551615__18446744073709551615__ ), |map| { temporary!(__tmp_61: Value<std_extents_unsigned_long__18446744073709551615__18446744073709551615_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_62: Value<Box<[u64]> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));std_layout_stride_mapping_std_extents_unsigned_long__18446744073709551615__18446744073709551615__::constructor_2_1(map.clone(), LvalueRef::bind(temporary!(__tmp_61, std_extents_unsigned_long__18446744073709551615__18446744073709551615_::constructor_2_1(__tmp_61.as_pointer(), 2 , 3 ) ) ), LvalueRef::bind(temporary!(__tmp_62 = Rc::new(RefCell::new(Box::<[u64 ]>::from(([ 12_u64 , 2_u64 , ] )) ))) ))  });
    object!(d, std_mdspan_int__std_extents_unsigned_long__18446744073709551615__18446744073709551615___std_layout_stride__std_default_accessor_int__::constructor_6((v ).data() , LvalueRef::bind(map .as_pointer() )));
    ({
        show_8(
            Ptr::<i8>::from_string_literal(b"stride"),
            LvalueRef::bind(d.as_pointer()),
        )
    });
    {
        {
            let mut __tmp_63 = {
                ({
                    std_layout_stride_mapping_std_extents_unsigned_long__18446744073709551615__18446744073709551615__::required_span_size ( LvalueRef::bind(map .as_pointer() ) , )
                })
            };
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_63)));
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(('\n' as i8)));
        }
    };
    object!(
        e,
        (std_mdspan_const_int__std_extents_int__2__2___std_layout_left__Doubled_),
        |e| {
            temporary!(__tmp_64: Value<std_layout_left_mapping_std_extents_int__2__2__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_65: Value<Doubled > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            std_mdspan_const_int__std_extents_int__2__2___std_layout_left__Doubled_::constructor_7(
                e.clone(),
                (v).data().reinterpret_cast::<i32>(),
                LvalueRef::bind(temporary!(
                    __tmp_64 = Rc::new(RefCell::new(
                        <std_layout_left_mapping_std_extents_int__2__2__>::default()
                    ))
                )),
                LvalueRef::bind(temporary!(
                    __tmp_65 = Rc::new(RefCell::new(<Doubled>::default()))
                )),
            )
        }
    );
    ({
        show_9(
            Ptr::<i8>::from_string_literal(b"doubled"),
            LvalueRef::bind(e.as_pointer()),
        )
    });
    let raw_: Value<Box<[i32]>> = Rc::new(RefCell::new(Box::<[_]>::from([5, 4, 3, 2, 1])));
    object!(f, std_mdspan_int__std_extents_unsigned_long__5___std_layout_right__std_default_accessor_int__::constructor_2_1(raw_ .decay() ));
    {
        match (
            match (
                {
                    let mut __tmp_68 = {
                        ({
                            std_mdspan_int__std_extents_unsigned_long__5___std_layout_right__std_default_accessor_int__::extent ( LvalueRef::bind(f .as_pointer() ) , 0_usize , )
                        })
                    };
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_68)));
                    libcc2rs::cout()
                },
                {
                    ((( { std_mdspan_int__std_extents_unsigned_long__5___std_layout_right__std_default_accessor_int__ :: operator_index_13_int ( LvalueRef::bind(f .as_pointer() ) , 1 , ) } ) ).as_pointer().read())
                },
            ) {
                (__tmp_67, mut __tmp_69) => {
                    __tmp_67.with_mut(|__v: &mut Stream| __v.put((__tmp_69)));
                    (__tmp_67).clone()
                }
            },
        ) {
            (__tmp_66,) => {
                __tmp_66.with_mut(|__v: &mut Stream| __v.put((( ( { std_mdspan_int__std_extents_unsigned_long__5___std_layout_right__std_default_accessor_int__::static_extent ( 0_usize , ) } ) as u64 ) )));
            }
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(('\n' as i8)));
        }
    };
    object!(g, std_mdspan_const_int__std_extents_int__18446744073709551615__18446744073709551615___std_layout_right__std_default_accessor_const_int__::constructor_8_1(LvalueRef::bind(b .as_pointer() )));
    {
        temporary!(__tmp_72: Value<Box<[i32]> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            match (
                {
                    let mut __tmp_71 = {
                        ( ((( { temporary!(__tmp_72 = Rc::new(RefCell::new(Box::<[i32 ]>::from(([ 2 , 1 , ] )) ))); std_mdspan_const_int__std_extents_int__18446744073709551615__18446744073709551615___std_layout_right__std_default_accessor_const_int__ :: operator_index_14_int ( LvalueRef::bind(g .as_pointer() ) , LvalueRef ::bind ( __tmp_72.as_pointer() ) , ) } ) ).const_cast().read()) )
                    };
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_71)));
                    libcc2rs::cout()
                },
                {
                    ({
                        operator_eq_2 ( LvalueRef ::bind ( (( { std_mdspan_const_int__std_extents_int__18446744073709551615__18446744073709551615___std_layout_right__std_default_accessor_const_int__::extents ( LvalueRef::bind(g .as_pointer() ) , ) } ) ).const_cast() ) , LvalueRef ::bind ( (( { std_mdspan_int__std_extents_int__3__18446744073709551615___std_layout_right__std_default_accessor_int__::extents ( LvalueRef::bind(b .as_pointer() ) , ) } ) ).const_cast() ) , )
                    })
                },
            ) {
                (__tmp_70, mut __tmp_73) => {
                    __tmp_70.with_mut(|__v: &mut Stream| __v.put((__tmp_73)));
                }
            };
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(('\n' as i8)));
            }
        }
    };
    object!(h, std_mdspan_int__std_extents_int__2__3__4___std_layout_right__std_default_accessor_int__::constructor_2_1((v ).data() ));
    {
        match (
            match (
                match ({
                    {
                        let mut __tmp_77 = {
                            ((( { std_mdspan_int__std_extents_int__2__3__4___std_layout_right__std_default_accessor_int__ :: operator_index_13_int_int_int ( LvalueRef::bind(h .as_pointer() ) , 1 , 2 , 3 , ) } ) ).as_pointer().read())
                        };
                        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_77)));
                    };
                    {
                        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((' ' as i8)));
                        libcc2rs::cout()
                    }
                },)
                {
                    (__tmp_76,) => {
                        __tmp_76.with_mut(|__v: &mut Stream| __v.put((( { std_mdspan_int__std_extents_int__2__3__4___std_layout_right__std_default_accessor_int__::stride ( LvalueRef::bind(h .as_pointer() ) , 0_usize , ) } ) )));
                        (__tmp_76).clone()
                    }
                },
            ) {
                (__tmp_75,) => {
                    __tmp_75.with_mut(|__v: &mut Stream| __v.put((( { std_mdspan_int__std_extents_int__2__3__4___std_layout_right__std_default_accessor_int__::stride ( LvalueRef::bind(h .as_pointer() ) , 1_usize , ) } ) )));
                    (__tmp_75).clone()
                }
            },
        ) {
            (__tmp_74,) => {
                __tmp_74.with_mut(|__v: &mut Stream| __v.put((( { std_mdspan_int__std_extents_int__2__3__4___std_layout_right__std_default_accessor_int__::stride ( LvalueRef::bind(h .as_pointer() ) , 2_usize , ) } ) )));
            }
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(('\n' as i8)));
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
        temporary!(__tmp_82: Value<std_extents_int__2__7_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            match (
                match ({
                    let mut __tmp_80 = {
                        ({
                            std_extents_int__2__18446744073709551615_::extent(
                                LvalueRef::bind(x.as_pointer()),
                                1_usize,
                            )
                        })
                    };
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_80)));
                    libcc2rs::cout()
                },)
                {
                    (__tmp_79,) => {
                        __tmp_79.with_mut(|__v: &mut Stream| __v.put((( ( { std_extents_unsigned_long__18446744073709551615__18446744073709551615_::rank ( ) } ) as u64 ) )));
                        (__tmp_79).clone()
                    }
                },
                {
                    ({
                        temporary!(
                            __tmp_82 = Rc::new(RefCell::new(<std_extents_int__2__7_>::default()))
                        );
                        operator_eq_3(
                            LvalueRef::bind(__tmp_82.as_pointer()),
                            LvalueRef::bind(x.as_pointer()),
                        )
                    })
                },
            ) {
                (__tmp_78, mut __tmp_81) => {
                    __tmp_78.with_mut(|__v: &mut Stream| __v.put((__tmp_81)));
                }
            };
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(('\n' as i8)));
            }
        }
    };
    let empty : Value<std_mdspan_int__std_extents_int__18446744073709551615__18446744073709551615___std_layout_right__std_default_accessor_int__ > = Rc::new(RefCell::new(<std_mdspan_int__std_extents_int__18446744073709551615__18446744073709551615___std_layout_right__std_default_accessor_int__ >::default() )) ;
    {
        match (
            {
                let mut __tmp_84 = {
                    ({
                        std_mdspan_int__std_extents_int__18446744073709551615__18446744073709551615___std_layout_right__std_default_accessor_int__::empty ( LvalueRef::bind(empty .as_pointer() ) , )
                    })
                };
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_84)));
                libcc2rs::cout()
            },
            {
                ( ( ((( { std_mdspan_int__std_extents_int__18446744073709551615__18446744073709551615___std_layout_right__std_default_accessor_int__::data_handle ( LvalueRef::bind(empty .as_pointer() ) , ) } ) ).const_cast().read()) ).is_null() )
            },
        ) {
            (__tmp_83, mut __tmp_85) => {
                __tmp_83.with_mut(|__v: &mut Stream| __v.put((__tmp_85)));
            }
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(('\n' as i8)));
        }
    };
    object!(zero, std_mdspan_int__std_extents_int___std_layout_right__std_default_accessor_int__::constructor_2_1((v ).data() ));
    {
        match ({
            let mut __tmp_87 = {
                ((( { std_mdspan_int__std_extents_int___std_layout_right__std_default_accessor_int__ :: operator_index_13 ( LvalueRef::bind(zero .as_pointer() ) , ) } ) ).as_pointer().read())
            };
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_87)));
            libcc2rs::cout()
        },)
        {
            (__tmp_86,) => {
                __tmp_86.with_mut(|__v: &mut Stream| __v.put((( { std_mdspan_int__std_extents_int___std_layout_right__std_default_accessor_int__::size ( LvalueRef::bind(zero .as_pointer() ) , ) } ) )));
            }
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(('\n' as i8)));
        }
    };
    0
}
libcc2rs::foreign_struct!(sigval);
libcc2rs::foreign_struct!(itimerspec);
pub fn __cpp2rust_init_globals() {
    let _ = dynamic_extent_1.with(|_| ());
    let _ = __cpp2rust_static_size_4.with(|_| ());
}
