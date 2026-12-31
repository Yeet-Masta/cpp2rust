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
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_default_delete_Complexarrarr_ {}
impl std_default_delete_Complexarrarr_ {
    pub fn operator_call_3_struct_Complex(this: LvalueRef<Const<Self>>, mut p: Ptr<Complex>) {
        let this = this.const_cast();
        const _: () = assert!((16usize > 0_usize), "sizeof(T) > 0");;
        p.delete();
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_default_delete_intarrarr_ {}
impl std_default_delete_intarrarr_ {
    pub fn operator_call_3_int(this: LvalueRef<Const<Self>>, mut p: Ptr<i32>) {
        let this = this.const_cast();
        const _: () = assert!((::std::mem::size_of::<i32>() > 0_usize), "sizeof(T) > 0");;
        p.delete();
    }
}
impl std___unique_ptr_data_Complex_ptr__std_default_delete_Complexarrarr___true_ {
    pub fn constructor_4_1(
        this: Ptr<Self>,
        mut p: Ptr<Complex>,
        _a1: LvalueRef<std___unique_ptr_data_Complex_ptr__std_default_delete_Complexarrarr___true_>,
        _a2: TrueType,
    ) {
        let _a1 = _a1.as_pointer();
        let _a2: Value<TrueType> = Rc::new(RefCell::new(_a2));
        field!(this, pointer_).write((p).clone());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___unique_ptr_data_Complex_ptr__std_default_delete_Complexarrarr___true_ {
    #[offset(0)]
    #[byte_size(8)]
    pub pointer_: Ptr<Complex>,
}
impl std___unique_ptr_data_Complex_ptr__std_default_delete_Complexarrarr___true_ {
    pub fn constructor_2(this: Ptr<Self>, mut p: Ptr<Complex>) {
        field!(this, pointer_).write((p).clone());
    }
    pub fn __destroy(this: LvalueRef<Self>, mut p: Ptr<Complex>) {
        let this = this.as_pointer();
        let deleter: Value<std_default_delete_Complexarrarr_> =
            Rc::new(RefCell::new(<std_default_delete_Complexarrarr_>::default()));
        std_default_delete_Complexarrarr_::operator_call_3_struct_Complex(
            LvalueRef::bind(deleter.as_pointer()),
            (p).clone(),
        );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___unique_ptr_data_int_ptr__std_default_delete_intarrarr___true_ {
    #[offset(0)]
    #[byte_size(8)]
    pub pointer_: Ptr<i32>,
}
impl std___unique_ptr_data_int_ptr__std_default_delete_intarrarr___true_ {
    pub fn constructor_2(this: Ptr<Self>, mut p: Ptr<i32>) {
        field!(this, pointer_).write((p).clone());
    }
    pub fn __destroy(this: LvalueRef<Self>, mut p: Ptr<i32>) {
        let this = this.as_pointer();
        let deleter: Value<std_default_delete_intarrarr_> =
            Rc::new(RefCell::new(<std_default_delete_intarrarr_>::default()));
        std_default_delete_intarrarr_::operator_call_3_int(
            LvalueRef::bind(deleter.as_pointer()),
            (p).clone(),
        );
    }
}
impl std_unique_ptr_Complexarrarr__std_default_delete_Complexarrarr__ {
    pub fn constructor_3_1(this: Ptr<Self>, mut p: Ptr<Complex>) {
        std___unique_ptr_data_Complex_ptr__std_default_delete_Complexarrarr___true_::constructor_2(
            field_ptr!(this, data_),
            (p).clone(),
        );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
#[byte_size(8)]
pub struct std_unique_ptr_Complexarrarr__std_default_delete_Complexarrarr__ {
    #[offset(0)]
    #[byte_size(8)]
    data_: std___unique_ptr_data_Complex_ptr__std_default_delete_Complexarrarr___true_,
}
impl std_unique_ptr_Complexarrarr__std_default_delete_Complexarrarr__ {
    pub fn constructor_6(
        this: Ptr<Self>,
        other: RvalueRef<std_unique_ptr_Complexarrarr__std_default_delete_Complexarrarr__>,
    ) {
        let other = other.as_pointer();
        std___unique_ptr_data_Complex_ptr__std_default_delete_Complexarrarr___true_::constructor_4_1(field_ptr!(this, data_), ( { std_unique_ptr_Complexarrarr__std_default_delete_Complexarrarr__::release ( LvalueRef::bind((other ).clone()) , ) } ) , LvalueRef::bind(field_ptr!(other , data_) ), TrueType ) ;
    }
    pub fn operator_index(this: LvalueRef<Const<Self>>, mut i: usize) -> LvalueRef<Complex> {
        let this = this.const_cast();
        return LvalueRef::bind(
            this.with(|__s| __s.data_.pointer_.clone())
                .offset((i) as isize),
        );
    }
    pub fn release(this: LvalueRef<Self>) -> Ptr<Complex> {
        let this = this.as_pointer();
        let mut p: Ptr<Complex> = this.with(|__s| __s.data_.pointer_.clone());
        field!(field!(this, data_), pointer_).write(Ptr::<Complex>::null());
        return p;
    }
}
impl Destructible for std_unique_ptr_Complexarrarr__std_default_delete_Complexarrarr__ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        if !((this.with(|__s| __s.data_.pointer_.clone())).is_null()) {
            ({
                std___unique_ptr_data_Complex_ptr__std_default_delete_Complexarrarr___true_::__destroy ( LvalueRef::bind(field_ptr!(this , data_) ) , this .with(|__s| __s . data_ . pointer_ .clone()) , )
            });
        }
        field!(field!(this, data_), pointer_).write(Ptr::<Complex>::null());
    }
}
impl std_unique_ptr_intarrarr__std_default_delete_intarrarr__ {
    pub fn constructor_3_1(this: Ptr<Self>, mut p: Ptr<i32>) {
        std___unique_ptr_data_int_ptr__std_default_delete_intarrarr___true_::constructor_2(
            field_ptr!(this, data_),
            (p).clone(),
        );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
#[byte_size(8)]
pub struct std_unique_ptr_intarrarr__std_default_delete_intarrarr__ {
    #[offset(0)]
    #[byte_size(8)]
    data_: std___unique_ptr_data_int_ptr__std_default_delete_intarrarr___true_,
}
impl std_unique_ptr_intarrarr__std_default_delete_intarrarr__ {
    pub fn operator_index(this: LvalueRef<Const<Self>>, mut i: usize) -> LvalueRef<i32> {
        let this = this.const_cast();
        return LvalueRef::bind(
            this.with(|__s| __s.data_.pointer_.clone())
                .offset((i) as isize),
        );
    }
}
impl Destructible for std_unique_ptr_intarrarr__std_default_delete_intarrarr__ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        if !((this.with(|__s| __s.data_.pointer_.clone())).is_null()) {
            ({
                std___unique_ptr_data_int_ptr__std_default_delete_intarrarr___true_::__destroy(
                    LvalueRef::bind(field_ptr!(this, data_)),
                    this.with(|__s| __s.data_.pointer_.clone()),
                )
            });
        }
        field!(field!(this, data_), pointer_).write(Ptr::<i32>::null());
    }
}
pub fn make_unique_0(
    __return: Ptr<std_unique_ptr_Complexarrarr__std_default_delete_Complexarrarr__>,
    mut size: usize,
) {
    std_unique_ptr_Complexarrarr__std_default_delete_Complexarrarr__::constructor_3_1(
        __return.clone(),
        Ptr::alloc_array(
            (0..size)
                .map(|_| <Complex>::default())
                .collect::<Box<[Complex]>>(),
        ),
    );
    return;
}
pub fn make_unique_1(
    __return: Ptr<std_unique_ptr_intarrarr__std_default_delete_intarrarr__>,
    mut size: usize,
) {
    std_unique_ptr_intarrarr__std_default_delete_intarrarr__::constructor_3_1(
        __return.clone(),
        Ptr::alloc_array((0..size).map(|_| 0_i32).collect::<Box<[i32]>>()),
    );
    return;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(16)]
pub struct Complex {
    #[offset(0)]
    pub re: f64,
    #[offset(8)]
    pub img: f64,
}
pub fn Product_2(mut z1: Complex, mut z2: Complex) -> Complex {
    let mut ac: f64 = (z1.re * z2.re);
    let mut bd: f64 = (z1.img * z2.img);
    let mut ad: f64 = (z1.re * z2.img);
    let mut bc: f64 = (z1.img * z2.re);
    return Complex {
        re: (ac - bd),
        img: (ad + bc),
    };
}
pub fn Sum_3(mut z1: Complex, mut z2: Complex) -> Complex {
    let mut ac: f64 = (z1.re + z2.re);
    let mut bd: f64 = (z1.img + z2.img);
    return Complex { re: ac, img: bd };
}
pub fn Neg_4(mut z1: Complex) -> Complex {
    return Complex {
        re: -z1.re,
        img: -z1.img,
    };
}
pub fn fft_5(
    __return: Ptr<std_unique_ptr_Complexarrarr__std_default_delete_Complexarrarr__>,
    a: LvalueRef<std_unique_ptr_Complexarrarr__std_default_delete_Complexarrarr__>,
    mut N: i32,
) {
    let a = a.as_pointer();
    object!(
        y,
        (std_unique_ptr_Complexarrarr__std_default_delete_Complexarrarr__),
        |y| ({ make_unique_0(y.clone(), (N as usize),) })
    );
    if (N == 1) {
        let __rhs = Complex {
            re: ({
                std_unique_ptr_Complexarrarr__std_default_delete_Complexarrarr__::operator_index(
                    LvalueRef::bind((a).clone()),
                    0_usize,
                )
            })
            .as_pointer()
            .with(|__s| __s.re),
            img: ({
                std_unique_ptr_Complexarrarr__std_default_delete_Complexarrarr__::operator_index(
                    LvalueRef::bind((a).clone()),
                    0_usize,
                )
            })
            .as_pointer()
            .with(|__s| __s.img),
        };
        ({
            std_unique_ptr_Complexarrarr__std_default_delete_Complexarrarr__::operator_index(
                LvalueRef::bind(y.as_pointer()),
                0_usize,
            )
        })
        .as_pointer()
        .write(__rhs);
        std_unique_ptr_Complexarrarr__std_default_delete_Complexarrarr__::constructor_6(
            __return.clone(),
            RvalueRef::bind(y.as_pointer()),
        );
        return;
    }
    object!(
        w,
        (std_unique_ptr_Complexarrarr__std_default_delete_Complexarrarr__),
        |w| ({ make_unique_0(w.clone(), (N as usize),) })
    );
    {
        let mut i: i32 = 0;
        'loop_: while (i < N) {
            'for_body: {
                let mut alpha: f64 =
                    ((((-2_i32 as f64) * 3.141592653589793_f64) * (i as f64)) / (N as f64));
                let __rhs = Complex {
                    re: (alpha).cos(),
                    img: (alpha).sin(),
                };
                (( { std_unique_ptr_Complexarrarr__std_default_delete_Complexarrarr__ :: operator_index ( LvalueRef::bind(w .as_pointer() ) , ( i as usize ) , ) } ) ).as_pointer() .write( __rhs ) ;
            }
            i.postfix_inc();
        }
    }
    object!(
        A0,
        (std_unique_ptr_Complexarrarr__std_default_delete_Complexarrarr__),
        |A0| ({ make_unique_0(A0.clone(), ((N / 2) as usize),) })
    );
    object!(
        A1,
        (std_unique_ptr_Complexarrarr__std_default_delete_Complexarrarr__),
        |A1| ({ make_unique_0(A1.clone(), ((N / 2) as usize),) })
    );
    {
        let mut i: i32 = 0;
        'loop_: while (i < (N / 2)) {
            'for_body: {
                let __rhs = Complex { re : (( { std_unique_ptr_Complexarrarr__std_default_delete_Complexarrarr__ :: operator_index ( LvalueRef::bind((a ).clone()) , ( ( ( i * 2 ) ) as usize ) , ) } ) ).as_pointer().with(|__s| __s . re ) , img : (( { std_unique_ptr_Complexarrarr__std_default_delete_Complexarrarr__ :: operator_index ( LvalueRef::bind((a ).clone()) , ( ( ( i * 2 ) ) as usize ) , ) } ) ).as_pointer().with(|__s| __s . img ) , } ;
                (( { std_unique_ptr_Complexarrarr__std_default_delete_Complexarrarr__ :: operator_index ( LvalueRef::bind(A0 .as_pointer() ) , ( i as usize ) , ) } ) ).as_pointer() .write( __rhs ) ;
                let __rhs = Complex { re : (( { std_unique_ptr_Complexarrarr__std_default_delete_Complexarrarr__ :: operator_index ( LvalueRef::bind((a ).clone()) , ( ( ( ( i * 2 ) + 1 ) ) as usize ) , ) } ) ).as_pointer().with(|__s| __s . re ) , img : (( { std_unique_ptr_Complexarrarr__std_default_delete_Complexarrarr__ :: operator_index ( LvalueRef::bind((a ).clone()) , ( ( ( ( i * 2 ) + 1 ) ) as usize ) , ) } ) ).as_pointer().with(|__s| __s . img ) , } ;
                (( { std_unique_ptr_Complexarrarr__std_default_delete_Complexarrarr__ :: operator_index ( LvalueRef::bind(A1 .as_pointer() ) , ( i as usize ) , ) } ) ).as_pointer() .write( __rhs ) ;
            }
            i.postfix_inc();
        }
    }
    object!(
        y0,
        (std_unique_ptr_Complexarrarr__std_default_delete_Complexarrarr__),
        |y0| ({ fft_5(y0.clone(), LvalueRef::bind(A0.as_pointer()), (N / 2),) })
    );
    object!(
        y1,
        (std_unique_ptr_Complexarrarr__std_default_delete_Complexarrarr__),
        |y1| ({ fft_5(y1.clone(), LvalueRef::bind(A1.as_pointer()), (N / 2),) })
    );
    {
        let mut k: i32 = 0;
        'loop_: while (k < (N / 2)) {
            'for_body: {
                let mut yk: Complex = ({
                    Sum_3(
                        {
                            (*(( { std_unique_ptr_Complexarrarr__std_default_delete_Complexarrarr__ :: operator_index ( LvalueRef::bind(y0 .as_pointer() ) , ( k as usize ) , ) } ) ).as_pointer().upgrade().deref())
                        },
                        ({
                            Product_2(
                                {
                                    (*(( { std_unique_ptr_Complexarrarr__std_default_delete_Complexarrarr__ :: operator_index ( LvalueRef::bind(w .as_pointer() ) , ( k as usize ) , ) } ) ).as_pointer().upgrade().deref())
                                },
                                {
                                    (*(( { std_unique_ptr_Complexarrarr__std_default_delete_Complexarrarr__ :: operator_index ( LvalueRef::bind(y1 .as_pointer() ) , ( k as usize ) , ) } ) ).as_pointer().upgrade().deref())
                                },
                            )
                        }),
                    )
                });
                (( { std_unique_ptr_Complexarrarr__std_default_delete_Complexarrarr__ :: operator_index ( LvalueRef::bind(y .as_pointer() ) , ( k as usize ) , ) } ) ).as_pointer() .write( Complex { re : yk . re , img : yk . img , } ) ;
                let mut yk_n2: Complex = ({
                    Sum_3(
                        {
                            (*(( { std_unique_ptr_Complexarrarr__std_default_delete_Complexarrarr__ :: operator_index ( LvalueRef::bind(y0 .as_pointer() ) , ( k as usize ) , ) } ) ).as_pointer().upgrade().deref())
                        },
                        ({
                            Neg_4(
                                ({
                                    Product_2(
                                        {
                                            (*(( { std_unique_ptr_Complexarrarr__std_default_delete_Complexarrarr__ :: operator_index ( LvalueRef::bind(w .as_pointer() ) , ( k as usize ) , ) } ) ).as_pointer().upgrade().deref())
                                        },
                                        {
                                            (*(( { std_unique_ptr_Complexarrarr__std_default_delete_Complexarrarr__ :: operator_index ( LvalueRef::bind(y1 .as_pointer() ) , ( k as usize ) , ) } ) ).as_pointer().upgrade().deref())
                                        },
                                    )
                                }),
                            )
                        }),
                    )
                });
                (( { std_unique_ptr_Complexarrarr__std_default_delete_Complexarrarr__ :: operator_index ( LvalueRef::bind(y .as_pointer() ) , ( ( ( k + ( N / 2 ) ) ) as usize ) , ) } ) ).as_pointer() .write( Complex { re : yk_n2 . re , img : yk_n2 . img , } ) ;
            }
            k.postfix_inc();
        }
    }
    std_unique_ptr_Complexarrarr__std_default_delete_Complexarrarr__::constructor_6(
        __return.clone(),
        RvalueRef::bind(y.as_pointer()),
    );
    return;
}
pub fn magnitude_6() -> i64 {
    return (-9_i64).abs();
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let mut N: i32 = 4;
    object!(
        a,
        (std_unique_ptr_Complexarrarr__std_default_delete_Complexarrarr__),
        |a| ({ make_unique_0(a.clone(), (N as usize),) })
    );
    {
        let mut i: i32 = 0;
        'loop_: while (i < N) {
            'for_body: {
                (( { std_unique_ptr_Complexarrarr__std_default_delete_Complexarrarr__ :: operator_index ( LvalueRef::bind(a .as_pointer() ) , ( i as usize ) , ) } ) ).as_pointer() .write( Complex { re : ( ( i as f64 ) + 1_f64 ) , img : 0_f64 , } ) ;
            }
            i.postfix_inc();
        }
    }
    object!(
        b,
        (std_unique_ptr_Complexarrarr__std_default_delete_Complexarrarr__),
        |b| ({ fft_5(b.clone(), LvalueRef::bind(a.as_pointer()), N,) })
    );
    object!(
        reals,
        (std_unique_ptr_intarrarr__std_default_delete_intarrarr__),
        |reals| ({ make_unique_1(reals.clone(), (N as usize),) })
    );
    object!(
        imgs,
        (std_unique_ptr_intarrarr__std_default_delete_intarrarr__),
        |imgs| ({ make_unique_1(imgs.clone(), (N as usize),) })
    );
    {
        let mut i: i32 = 0;
        'loop_: while (i < N) {
            'for_body: {
                let __rhs = ( ( ((( { std_unique_ptr_Complexarrarr__std_default_delete_Complexarrarr__ :: operator_index ( LvalueRef::bind(b .as_pointer() ) , ( i as usize ) , ) } ) ).as_pointer().with(|__s| __s . re ) ).round() ) as i32 ) ;
                ({
                    std_unique_ptr_intarrarr__std_default_delete_intarrarr__::operator_index(
                        LvalueRef::bind(reals.as_pointer()),
                        (i as usize),
                    )
                })
                .as_pointer()
                .write(__rhs);
                let __rhs = ( ( ((( { std_unique_ptr_Complexarrarr__std_default_delete_Complexarrarr__ :: operator_index ( LvalueRef::bind(b .as_pointer() ) , ( i as usize ) , ) } ) ).as_pointer().with(|__s| __s . img ) ).round() ) as i32 ) ;
                ({
                    std_unique_ptr_intarrarr__std_default_delete_intarrarr__::operator_index(
                        LvalueRef::bind(imgs.as_pointer()),
                        (i as usize),
                    )
                })
                .as_pointer()
                .write(__rhs);
            }
            i.prefix_inc();
        }
    }
    assert!(
        (((({
            std_unique_ptr_intarrarr__std_default_delete_intarrarr__::operator_index(
                LvalueRef::bind(reals.as_pointer()),
                0_usize,
            )
        })
        .as_pointer()
        .read())
            == 10)
            && ((({
                std_unique_ptr_intarrarr__std_default_delete_intarrarr__::operator_index(
                    LvalueRef::bind(imgs.as_pointer()),
                    0_usize,
                )
            })
            .as_pointer()
            .read())
                == 0)
            && ((({
                std_unique_ptr_intarrarr__std_default_delete_intarrarr__::operator_index(
                    LvalueRef::bind(reals.as_pointer()),
                    1_usize,
                )
            })
            .as_pointer()
            .read())
                == -2_i32)
            && ((({
                std_unique_ptr_intarrarr__std_default_delete_intarrarr__::operator_index(
                    LvalueRef::bind(imgs.as_pointer()),
                    1_usize,
                )
            })
            .as_pointer()
            .read())
                == 2)
            && ((({
                std_unique_ptr_intarrarr__std_default_delete_intarrarr__::operator_index(
                    LvalueRef::bind(reals.as_pointer()),
                    2_usize,
                )
            })
            .as_pointer()
            .read())
                == -2_i32)
            && ((({
                std_unique_ptr_intarrarr__std_default_delete_intarrarr__::operator_index(
                    LvalueRef::bind(imgs.as_pointer()),
                    2_usize,
                )
            })
            .as_pointer()
            .read())
                == 0)
            && ((({
                std_unique_ptr_intarrarr__std_default_delete_intarrarr__::operator_index(
                    LvalueRef::bind(reals.as_pointer()),
                    3_usize,
                )
            })
            .as_pointer()
            .read())
                == -2_i32)
            && ((({
                std_unique_ptr_intarrarr__std_default_delete_intarrarr__::operator_index(
                    LvalueRef::bind(imgs.as_pointer()),
                    3_usize,
                )
            })
            .as_pointer()
            .read())
                == -2_i32))
    );
    let mut l: i64 = -5000000000_i64;
    let mut ll: i64 = -6000000000_i64;
    assert!(((l).abs() == 5000000000_i64));
    assert!(((ll).abs() == 6000000000_i64));
    let mut small: i64 = (-7_i32 as i64);
    let mut small_ll: i64 = (-8_i32 as i64);
    let mut narrowed: i32 = (((small).abs()) as i32);
    let mut narrowed_ll: i32 = (((small_ll).abs()) as i32);
    assert!((narrowed == 7));
    assert!((narrowed_ll == 8));
    assert!((({ magnitude_6() }) == 9_i64));
    return 0;
}
libcc2rs::foreign_struct!(sigval);
libcc2rs::foreign_struct!(itimerspec);
impl MoveAssignable for std_unique_ptr_Complexarrarr__std_default_delete_Complexarrarr__ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_unique_ptr_Complexarrarr__std_default_delete_Complexarrarr__::move_assign is never defined"
        )
    }
}
impl MoveAssignable for std_unique_ptr_intarrarr__std_default_delete_intarrarr__ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_unique_ptr_intarrarr__std_default_delete_intarrarr__::move_assign is never defined"
        )
    }
}
pub fn __cpp2rust_init_globals() {}
