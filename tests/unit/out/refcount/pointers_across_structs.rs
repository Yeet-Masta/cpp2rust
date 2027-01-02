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
#[byte_size(28)]
pub struct V {
    #[offset(0)]
    #[byte_size(12)]
    #[array_len(3)]
    pub p: Box<[f32]>,
    #[offset(12)]
    #[byte_size(12)]
    #[array_len(3)]
    pub n: Box<[f32]>,
    #[offset(24)]
    #[byte_size(4)]
    #[array_len(2)]
    pub uv: Box<[u16]>,
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(36)]
pub struct W {
    #[offset(0)]
    #[byte_size(28)]
    pub v: V,
    #[offset(28)]
    #[byte_size(8)]
    #[array_len(2)]
    pub k: Box<[i32]>,
}
pub fn sum_0(mut pos: Ptr<f32>, mut count: usize, mut stride: usize) -> f32 {
    let mut s: usize = (stride as u64).wrapping_div(::std::mem::size_of::<f32>() as u64) as usize;
    let mut t: f32 = 0_f32;
    {
        let mut i: usize = 0_usize;
        'loop_: while i < count {
            'for_body: {
                t += ((elem!(pos, (i).wrapping_mul(s)).read())
                    + ((elem!(pos, ((i).wrapping_mul(s)).wrapping_add(1_usize)).read()) * 2_f32))
                    + ((elem!(pos, ((i).wrapping_mul(s)).wrapping_add(2_usize)).read()) * 3_f32);
            }
            i.prefix_inc();
        }
    }
    return t;
}
pub fn scale_1(mut pos: Ptr<f32>, mut count: usize, mut stride: usize) {
    {
        let mut i: usize = 0_usize;
        'loop_: while i < count {
            'for_body: {
                let mut p: Ptr<f32> = pos.offset(
                    ((i as u64).wrapping_mul(
                        (stride as u64).wrapping_div(::std::mem::size_of::<f32>() as u64),
                    )) as isize,
                );
                {
                    elem!(p, 0).with_mut(|__v| *__v = *__v * 2_f32)
                };
                {
                    (p.offset((1) as isize)).with_mut(|__v| *__v = *__v + 1_f32)
                };
            }
            i.prefix_inc();
        }
    }
}
pub fn total_2(mut points: Ptr<Box<[f32]>>, mut count: i32) -> f32 {
    let mut t: f32 = 0_f32;
    {
        let mut i: i32 = 0;
        'loop_: while i < count {
            'for_body: {
                let mut p: Ptr<f32> = points.offset((i) as isize).decay();
                {
                    let mut axis: i32 = 0;
                    'loop_: while axis < 3 {
                        'for_body: {
                            t += elem!(p, axis).read();
                        }
                        axis.prefix_inc();
                    }
                }
            }
            i.prefix_inc();
        }
    }
    return t;
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let corners: Value<Box<[Box<[Box<[f32]>]>]>> = Rc::new(RefCell::new(Box::<[_]>::from([
        Box::<[_]>::from([
            Box::<[_]>::from([1_f32, 2_f32, 3_f32]),
            Box::<[_]>::from([4_f32, 5_f32, 6_f32]),
            Box::<[_]>::from([7_f32, 8_f32, 9_f32]),
        ]),
        Box::<[_]>::from([
            Box::<[_]>::from([1_f32, 1_f32, 1_f32]),
            Box::<[_]>::from([2_f32, 2_f32, 2_f32]),
            Box::<[_]>::from([3_f32, 3_f32, 3_f32]),
        ]),
    ])));
    printf!(
        b"%g %g\n",
        ({ total_2(corners.decay().offset(0).decay(), 6,) }) as f64,
        ({ total_2(corners.decay().offset(1).decay(), 3,) }) as f64
    );
    object!(mut v, CxxVector<V>, |v| CxxVector::construct(v, ()));
    {
        let mut i: i32 = 0;
        'loop_: while i < 5 {
            'for_body: {
                CxxVector::push_back(
                    &mut v,
                    V {
                        p: Box::<[_]>::from([
                            (i as f32) * 1_f32,
                            (i as f32) * 2_f32,
                            (i as f32) * 3_f32,
                        ]),
                        n: Box::<[_]>::from([0_f32, 0_f32, 1_f32]),
                        uv: Box::<[_]>::from([1_u16, 2_u16]),
                    },
                );
            }
            i.prefix_inc();
        }
    }
    printf!(
        b"%g\n",
        ({ sum_0(array_field_ptr!((v).element(0_usize), p), 5_usize, 28usize,) }) as f64
    );
    {
        scale_1(
            array_field_ptr!((v).element(0_usize), p).offset((0) as isize),
            5_usize,
            28usize,
        )
    };
    printf!(
        b"%g %g\n",
        ({ sum_0(array_field_ptr!((v).element(0_usize), p), 5_usize, 28usize,) }) as f64,
        (array_elem!((v).element(4_usize), p, 1).read()) as f64
    );
    let a: Value<Box<[V]>> = Rc::new(RefCell::new(Box::<[_]>::from([
        (*(v).element(1_usize).upgrade().deref()).clone(),
        (*(v).element(2_usize).upgrade().deref()).clone(),
        (*(v).element(3_usize).upgrade().deref()).clone(),
    ])));
    printf!(
        b"%g\n",
        ({ sum_0(array_field_ptr!(a.decay().offset(0), p), 3_usize, 28usize,) }) as f64
    );
    {
        scale_1(array_field_ptr!(a.decay().offset(0), p), 3_usize, 28usize)
    };
    printf!(
        b"%g\n",
        (array_elem!(a.decay().offset(2), p, 0).read()) as f64
    );
    let w: Value<Box<[W]>> = Rc::new(RefCell::new(Box::<[_]>::from([
        W {
            v: (*(v).element(1_usize).upgrade().deref()).clone(),
            k: Box::<[_]>::from([1, 2]),
        },
        W {
            v: (*(v).element(2_usize).upgrade().deref()).clone(),
            k: Box::<[_]>::from([3, 4]),
        },
    ])));
    printf!(
        b"%g\n",
        ({
            sum_0(
                array_field_ptr!(field_ptr!(w.decay().offset(0), v), p),
                2_usize,
                36usize,
            )
        }) as f64
    );
    {
        scale_1(
            array_field_ptr!(field_ptr!(w.decay().offset(0), v), p),
            2_usize,
            36usize,
        )
    };
    printf!(
        b"%g\n",
        (array_elem!(field_ptr!(w.decay().offset(1), v), p, 0).read()) as f64
    );
    let mut n: i32 = 3;
    let buf: Value<Box<[Box<[u32]>]>> = Rc::new(RefCell::new(Box::<[_]>::from([
        Box::<[_]>::from([1_u32, 2_u32, 3_u32]),
        Box::<[_]>::from([4_u32, 5_u32, 6_u32]),
        Box::<[_]>::from([7_u32, 8_u32, 9_u32]),
    ])));
    {
        let mut i: i32 = 2;
        'loop_: while i >= 1 {
            'for_body: {
                {
                    let mut __tmp_0 = { (buf.decay().offset(i).decay()).to_any() };
                    (__tmp_0).memcpy(
                        &((buf.decay().offset(i + 1).decay()).to_any()),
                        (((n - i) - 1) as usize)
                            .wrapping_mul(::std::mem::size_of::<[u32; 3]>() as usize),
                    );
                    (__tmp_0).clone()
                };
                n.prefix_dec();
            }
            i.prefix_dec();
        }
    }
    let mut end: Ptr<u32> = buf.decay().offset(3).decay().offset(0);
    printf!(
        b"%u %d\n",
        (*buf.borrow())[(1) as usize][(0) as usize],
        ({ (end).clone() } == { buf.decay().offset(2).decay().offset((3) as isize) }) as i32
    );
    0
}
pub fn allocator_allocate_3(
    self_: LvalueRef<CxxAllocator<V>>,
    mut n: usize,
    mut _a2: AnyPtr,
) -> Ptr<V> {
    let self_ = self_.as_pointer();
    return <CxxAllocator<V> as Cpp17Allocator>::allocate(((self_).clone()).bind_lvalue(), n);
}
pub fn allocator_max_size_4(_a0: LvalueRef<Const<CxxAllocator<V>>>) -> usize {
    let _a0 = _a0.const_cast();
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64).wrapping_div(28usize as u64)
        as usize;
}
pub fn allocator_construct_5(
    _a0: LvalueRef<CxxAllocator<V>>,
    mut object: Ptr<V>,
    args: RvalueRef<V>,
) {
    let _a0 = _a0.as_pointer();
    let args = args.as_pointer();
    {
        let __p = ((object).to_any()).reinterpret_cast::<V>();
        (__p.clone()).write((*args.upgrade().deref()).clone());
        __p
    };
}
pub fn allocator_destroy_6(_a0: LvalueRef<CxxAllocator<V>>, mut object: Ptr<V>) {
    let _a0 = _a0.as_pointer();
}
impl Constructor<(RvalueRef<Self>,)> for V {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
pub fn __cpp2rust_init_globals() {}
