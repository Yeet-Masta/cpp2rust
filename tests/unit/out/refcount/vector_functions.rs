extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let a: Value<::libcc2rs::Vector<[i32; 4], ::libcc2rs::Align16>> =
        Rc::new(RefCell::new(<::libcc2rs::Vector<
            [i32; 4],
            ::libcc2rs::Align16,
        >>::new([4, -7_i32, 2, 9])));
    let b: Value<::libcc2rs::Vector<[i32; 4], ::libcc2rs::Align16>> =
        Rc::new(RefCell::new(<::libcc2rs::Vector<
            [i32; 4],
            ::libcc2rs::Align16,
        >>::new([1, 2, 3, -4_i32])));
    let f: Value<::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16>> =
        Rc::new(RefCell::new(<::libcc2rs::Vector<
            [f32; 4],
            ::libcc2rs::Align16,
        >>::new([
            1.5_f32, -2.25_f32, 9_f32, 0.5_f32,
        ])));
    let g: Value<::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16>> =
        Rc::new(RefCell::new(<::libcc2rs::Vector<
            [f32; 4],
            ::libcc2rs::Align16,
        >>::new([2_f32, 2_f32, 2_f32, 2_f32])));
    let u: Value<::libcc2rs::Vector<[u32; 4], ::libcc2rs::Align16>> =
        Rc::new(RefCell::new(<::libcc2rs::Vector<
            [u32; 4],
            ::libcc2rs::Align16,
        >>::new([
            1_u32,
            2_u32,
            2147483648_u32,
            4_u32,
        ])));
    printf!(
        b"%g %g %g %g\n",
        ((::libcc2rs::Vector::each(
            [(*a.borrow()).clone(), (*b.borrow()).clone()],
            |[x, y]: [i32; 2]| -> i32 { Ord::max(x, y) }
        ))
        .lanes[(0) as usize] as f64),
        ((::libcc2rs::Vector::each(
            [(*a.borrow()).clone(), (*b.borrow()).clone()],
            |[x, y]: [i32; 2]| -> i32 { Ord::max(x, y) }
        ))
        .lanes[(1) as usize] as f64),
        ((::libcc2rs::Vector::each(
            [(*a.borrow()).clone(), (*b.borrow()).clone()],
            |[x, y]: [i32; 2]| -> i32 { Ord::max(x, y) }
        ))
        .lanes[(2) as usize] as f64),
        ((::libcc2rs::Vector::each(
            [(*a.borrow()).clone(), (*b.borrow()).clone()],
            |[x, y]: [i32; 2]| -> i32 { Ord::max(x, y) }
        ))
        .lanes[(3) as usize] as f64)
    );
    printf!(
        b"%g %g %g %g\n",
        ((::libcc2rs::Vector::each(
            [(*a.borrow()).clone(), (*b.borrow()).clone()],
            |[x, y]: [i32; 2]| -> i32 { Ord::min(x, y) }
        ))
        .lanes[(0) as usize] as f64),
        ((::libcc2rs::Vector::each(
            [(*a.borrow()).clone(), (*b.borrow()).clone()],
            |[x, y]: [i32; 2]| -> i32 { Ord::min(x, y) }
        ))
        .lanes[(1) as usize] as f64),
        ((::libcc2rs::Vector::each(
            [(*a.borrow()).clone(), (*b.borrow()).clone()],
            |[x, y]: [i32; 2]| -> i32 { Ord::min(x, y) }
        ))
        .lanes[(2) as usize] as f64),
        ((::libcc2rs::Vector::each(
            [(*a.borrow()).clone(), (*b.borrow()).clone()],
            |[x, y]: [i32; 2]| -> i32 { Ord::min(x, y) }
        ))
        .lanes[(3) as usize] as f64)
    );
    printf!(
        b"%g %g %g %g\n",
        ((::libcc2rs::Vector::each([(*a.borrow()).clone()], |[x]: [i32; 1]| -> i32 {
            x.wrapping_abs()
        }))
        .lanes[(0) as usize] as f64),
        ((::libcc2rs::Vector::each([(*a.borrow()).clone()], |[x]: [i32; 1]| -> i32 {
            x.wrapping_abs()
        }))
        .lanes[(1) as usize] as f64),
        ((::libcc2rs::Vector::each([(*a.borrow()).clone()], |[x]: [i32; 1]| -> i32 {
            x.wrapping_abs()
        }))
        .lanes[(2) as usize] as f64),
        ((::libcc2rs::Vector::each([(*a.borrow()).clone()], |[x]: [i32; 1]| -> i32 {
            x.wrapping_abs()
        }))
        .lanes[(3) as usize] as f64)
    );
    printf!(
        b"%g %g %g %g\n",
        ((::libcc2rs::Vector::each([(*f.borrow()).clone()], |[x]: [f32; 1]| -> f32 { x.abs() }))
            .lanes[(0) as usize] as f64),
        ((::libcc2rs::Vector::each([(*f.borrow()).clone()], |[x]: [f32; 1]| -> f32 { x.abs() }))
            .lanes[(1) as usize] as f64),
        ((::libcc2rs::Vector::each([(*f.borrow()).clone()], |[x]: [f32; 1]| -> f32 { x.abs() }))
            .lanes[(2) as usize] as f64),
        ((::libcc2rs::Vector::each([(*f.borrow()).clone()], |[x]: [f32; 1]| -> f32 { x.abs() }))
            .lanes[(3) as usize] as f64)
    );
    printf!(
        b"%g %g %g %g\n",
        ((::libcc2rs::Vector::each([(*f.borrow()).clone()], |[x]: [f32; 1]| -> f32 { x.ceil() }))
            .lanes[(0) as usize] as f64),
        ((::libcc2rs::Vector::each([(*f.borrow()).clone()], |[x]: [f32; 1]| -> f32 { x.ceil() }))
            .lanes[(1) as usize] as f64),
        ((::libcc2rs::Vector::each([(*f.borrow()).clone()], |[x]: [f32; 1]| -> f32 { x.ceil() }))
            .lanes[(2) as usize] as f64),
        ((::libcc2rs::Vector::each([(*f.borrow()).clone()], |[x]: [f32; 1]| -> f32 { x.ceil() }))
            .lanes[(3) as usize] as f64)
    );
    printf!(
        b"%g %g %g %g\n",
        ((::libcc2rs::Vector::each([(*f.borrow()).clone()], |[x]: [f32; 1]| -> f32 {
            x.floor()
        }))
        .lanes[(0) as usize] as f64),
        ((::libcc2rs::Vector::each([(*f.borrow()).clone()], |[x]: [f32; 1]| -> f32 {
            x.floor()
        }))
        .lanes[(1) as usize] as f64),
        ((::libcc2rs::Vector::each([(*f.borrow()).clone()], |[x]: [f32; 1]| -> f32 {
            x.floor()
        }))
        .lanes[(2) as usize] as f64),
        ((::libcc2rs::Vector::each([(*f.borrow()).clone()], |[x]: [f32; 1]| -> f32 {
            x.floor()
        }))
        .lanes[(3) as usize] as f64)
    );
    printf!(
        b"%g %g %g %g\n",
        ((::libcc2rs::Vector::each(
            [::libcc2rs::Vector::each(
                [(*f.borrow()).clone()],
                |[x]: [f32; 1]| -> f32 { x.abs() }
            )],
            |[x]: [f32; 1]| -> f32 { x.sqrt() }
        ))
        .lanes[(0) as usize] as f64),
        ((::libcc2rs::Vector::each(
            [::libcc2rs::Vector::each(
                [(*f.borrow()).clone()],
                |[x]: [f32; 1]| -> f32 { x.abs() }
            )],
            |[x]: [f32; 1]| -> f32 { x.sqrt() }
        ))
        .lanes[(1) as usize] as f64),
        ((::libcc2rs::Vector::each(
            [::libcc2rs::Vector::each(
                [(*f.borrow()).clone()],
                |[x]: [f32; 1]| -> f32 { x.abs() }
            )],
            |[x]: [f32; 1]| -> f32 { x.sqrt() }
        ))
        .lanes[(2) as usize] as f64),
        ((::libcc2rs::Vector::each(
            [::libcc2rs::Vector::each(
                [(*f.borrow()).clone()],
                |[x]: [f32; 1]| -> f32 { x.abs() }
            )],
            |[x]: [f32; 1]| -> f32 { x.sqrt() }
        ))
        .lanes[(3) as usize] as f64)
    );
    printf!(
        b"%g %g %g %g\n",
        ((::libcc2rs::Vector::each([(*f.borrow()).clone()], |[x]: [f32; 1]| -> f32 {
            x.trunc()
        }))
        .lanes[(0) as usize] as f64),
        ((::libcc2rs::Vector::each([(*f.borrow()).clone()], |[x]: [f32; 1]| -> f32 {
            x.trunc()
        }))
        .lanes[(1) as usize] as f64),
        ((::libcc2rs::Vector::each([(*f.borrow()).clone()], |[x]: [f32; 1]| -> f32 {
            x.trunc()
        }))
        .lanes[(2) as usize] as f64),
        ((::libcc2rs::Vector::each([(*f.borrow()).clone()], |[x]: [f32; 1]| -> f32 {
            x.trunc()
        }))
        .lanes[(3) as usize] as f64)
    );
    printf!(
        b"%g %g %g %g\n",
        ((::libcc2rs::Vector::each([(*f.borrow()).clone()], |[x]: [f32; 1]| -> f32 {
            x.round()
        }))
        .lanes[(0) as usize] as f64),
        ((::libcc2rs::Vector::each([(*f.borrow()).clone()], |[x]: [f32; 1]| -> f32 {
            x.round()
        }))
        .lanes[(1) as usize] as f64),
        ((::libcc2rs::Vector::each([(*f.borrow()).clone()], |[x]: [f32; 1]| -> f32 {
            x.round()
        }))
        .lanes[(2) as usize] as f64),
        ((::libcc2rs::Vector::each([(*f.borrow()).clone()], |[x]: [f32; 1]| -> f32 {
            x.round()
        }))
        .lanes[(3) as usize] as f64)
    );
    printf!(
        b"%g %g %g %g\n",
        ((::libcc2rs::Vector::each([(*f.borrow()).clone()], |[x]: [f32; 1]| -> f32 {
            x.round_ties_even()
        }))
        .lanes[(0) as usize] as f64),
        ((::libcc2rs::Vector::each([(*f.borrow()).clone()], |[x]: [f32; 1]| -> f32 {
            x.round_ties_even()
        }))
        .lanes[(1) as usize] as f64),
        ((::libcc2rs::Vector::each([(*f.borrow()).clone()], |[x]: [f32; 1]| -> f32 {
            x.round_ties_even()
        }))
        .lanes[(2) as usize] as f64),
        ((::libcc2rs::Vector::each([(*f.borrow()).clone()], |[x]: [f32; 1]| -> f32 {
            x.round_ties_even()
        }))
        .lanes[(3) as usize] as f64)
    );
    printf!(
        b"%g %g %g %g\n",
        ((::libcc2rs::Vector::each([(*f.borrow()).clone()], |[x]: [f32; 1]| -> f32 {
            x.round_ties_even()
        }))
        .lanes[(0) as usize] as f64),
        ((::libcc2rs::Vector::each([(*f.borrow()).clone()], |[x]: [f32; 1]| -> f32 {
            x.round_ties_even()
        }))
        .lanes[(1) as usize] as f64),
        ((::libcc2rs::Vector::each([(*f.borrow()).clone()], |[x]: [f32; 1]| -> f32 {
            x.round_ties_even()
        }))
        .lanes[(2) as usize] as f64),
        ((::libcc2rs::Vector::each([(*f.borrow()).clone()], |[x]: [f32; 1]| -> f32 {
            x.round_ties_even()
        }))
        .lanes[(3) as usize] as f64)
    );
    printf!(
        b"%g %g %g %g\n",
        ((::libcc2rs::Vector::each([(*f.borrow()).clone()], |[x]: [f32; 1]| -> f32 { x.sin() }))
            .lanes[(0) as usize] as f64),
        ((::libcc2rs::Vector::each([(*f.borrow()).clone()], |[x]: [f32; 1]| -> f32 { x.sin() }))
            .lanes[(1) as usize] as f64),
        ((::libcc2rs::Vector::each([(*f.borrow()).clone()], |[x]: [f32; 1]| -> f32 { x.sin() }))
            .lanes[(2) as usize] as f64),
        ((::libcc2rs::Vector::each([(*f.borrow()).clone()], |[x]: [f32; 1]| -> f32 { x.sin() }))
            .lanes[(3) as usize] as f64)
    );
    printf!(
        b"%g %g %g %g\n",
        ((::libcc2rs::Vector::each([(*f.borrow()).clone()], |[x]: [f32; 1]| -> f32 { x.cos() }))
            .lanes[(0) as usize] as f64),
        ((::libcc2rs::Vector::each([(*f.borrow()).clone()], |[x]: [f32; 1]| -> f32 { x.cos() }))
            .lanes[(1) as usize] as f64),
        ((::libcc2rs::Vector::each([(*f.borrow()).clone()], |[x]: [f32; 1]| -> f32 { x.cos() }))
            .lanes[(2) as usize] as f64),
        ((::libcc2rs::Vector::each([(*f.borrow()).clone()], |[x]: [f32; 1]| -> f32 { x.cos() }))
            .lanes[(3) as usize] as f64)
    );
    printf!(
        b"%g %g %g %g\n",
        ((::libcc2rs::Vector::each([(*f.borrow()).clone()], |[x]: [f32; 1]| -> f32 { x.exp() }))
            .lanes[(0) as usize] as f64),
        ((::libcc2rs::Vector::each([(*f.borrow()).clone()], |[x]: [f32; 1]| -> f32 { x.exp() }))
            .lanes[(1) as usize] as f64),
        ((::libcc2rs::Vector::each([(*f.borrow()).clone()], |[x]: [f32; 1]| -> f32 { x.exp() }))
            .lanes[(2) as usize] as f64),
        ((::libcc2rs::Vector::each([(*f.borrow()).clone()], |[x]: [f32; 1]| -> f32 { x.exp() }))
            .lanes[(3) as usize] as f64)
    );
    printf!(
        b"%g %g %g %g\n",
        ((::libcc2rs::Vector::each([(*g.borrow()).clone()], |[x]: [f32; 1]| -> f32 { x.ln() }))
            .lanes[(0) as usize] as f64),
        ((::libcc2rs::Vector::each([(*g.borrow()).clone()], |[x]: [f32; 1]| -> f32 { x.ln() }))
            .lanes[(1) as usize] as f64),
        ((::libcc2rs::Vector::each([(*g.borrow()).clone()], |[x]: [f32; 1]| -> f32 { x.ln() }))
            .lanes[(2) as usize] as f64),
        ((::libcc2rs::Vector::each([(*g.borrow()).clone()], |[x]: [f32; 1]| -> f32 { x.ln() }))
            .lanes[(3) as usize] as f64)
    );
    printf!(
        b"%g %g %g %g\n",
        ((::libcc2rs::Vector::each(
            [(*g.borrow()).clone(), (*f.borrow()).clone()],
            |[x, y]: [f32; 2]| -> f32 { x.powf(y) }
        ))
        .lanes[(0) as usize] as f64),
        ((::libcc2rs::Vector::each(
            [(*g.borrow()).clone(), (*f.borrow()).clone()],
            |[x, y]: [f32; 2]| -> f32 { x.powf(y) }
        ))
        .lanes[(1) as usize] as f64),
        ((::libcc2rs::Vector::each(
            [(*g.borrow()).clone(), (*f.borrow()).clone()],
            |[x, y]: [f32; 2]| -> f32 { x.powf(y) }
        ))
        .lanes[(2) as usize] as f64),
        ((::libcc2rs::Vector::each(
            [(*g.borrow()).clone(), (*f.borrow()).clone()],
            |[x, y]: [f32; 2]| -> f32 { x.powf(y) }
        ))
        .lanes[(3) as usize] as f64)
    );
    printf!(
        b"%g %g %g %g\n",
        ((::libcc2rs::Vector::each(
            [(*g.borrow()).clone(), (*f.borrow()).clone()],
            |[x, y]: [f32; 2]| -> f32 { x.copysign(y) }
        ))
        .lanes[(0) as usize] as f64),
        ((::libcc2rs::Vector::each(
            [(*g.borrow()).clone(), (*f.borrow()).clone()],
            |[x, y]: [f32; 2]| -> f32 { x.copysign(y) }
        ))
        .lanes[(1) as usize] as f64),
        ((::libcc2rs::Vector::each(
            [(*g.borrow()).clone(), (*f.borrow()).clone()],
            |[x, y]: [f32; 2]| -> f32 { x.copysign(y) }
        ))
        .lanes[(2) as usize] as f64),
        ((::libcc2rs::Vector::each(
            [(*g.borrow()).clone(), (*f.borrow()).clone()],
            |[x, y]: [f32; 2]| -> f32 { x.copysign(y) }
        ))
        .lanes[(3) as usize] as f64)
    );
    printf!(
        b"%g %g %g %g\n",
        ((::libcc2rs::Vector::each(
            [
                (*f.borrow()).clone(),
                (*g.borrow()).clone(),
                (*f.borrow()).clone()
            ],
            |[x, y, z]: [f32; 3]| -> f32 { x.mul_add(y, z) }
        ))
        .lanes[(0) as usize] as f64),
        ((::libcc2rs::Vector::each(
            [
                (*f.borrow()).clone(),
                (*g.borrow()).clone(),
                (*f.borrow()).clone()
            ],
            |[x, y, z]: [f32; 3]| -> f32 { x.mul_add(y, z) }
        ))
        .lanes[(1) as usize] as f64),
        ((::libcc2rs::Vector::each(
            [
                (*f.borrow()).clone(),
                (*g.borrow()).clone(),
                (*f.borrow()).clone()
            ],
            |[x, y, z]: [f32; 3]| -> f32 { x.mul_add(y, z) }
        ))
        .lanes[(2) as usize] as f64),
        ((::libcc2rs::Vector::each(
            [
                (*f.borrow()).clone(),
                (*g.borrow()).clone(),
                (*f.borrow()).clone()
            ],
            |[x, y, z]: [f32; 3]| -> f32 { x.mul_add(y, z) }
        ))
        .lanes[(3) as usize] as f64)
    );
    printf!(
        b"%g %g %g %g\n",
        ((::libcc2rs::Vector::each(
            [(*f.borrow()).clone(), (*g.borrow()).clone()],
            |[x, y]: [f32; 2]| -> f32 { x.max(y) }
        ))
        .lanes[(0) as usize] as f64),
        ((::libcc2rs::Vector::each(
            [(*f.borrow()).clone(), (*g.borrow()).clone()],
            |[x, y]: [f32; 2]| -> f32 { x.max(y) }
        ))
        .lanes[(1) as usize] as f64),
        ((::libcc2rs::Vector::each(
            [(*f.borrow()).clone(), (*g.borrow()).clone()],
            |[x, y]: [f32; 2]| -> f32 { x.max(y) }
        ))
        .lanes[(2) as usize] as f64),
        ((::libcc2rs::Vector::each(
            [(*f.borrow()).clone(), (*g.borrow()).clone()],
            |[x, y]: [f32; 2]| -> f32 { x.max(y) }
        ))
        .lanes[(3) as usize] as f64)
    );
    printf!(
        b"%g %g %g %g\n",
        ((::libcc2rs::Vector::each(
            [
                (*a.borrow()).clone(),
                <::libcc2rs::Vector<[i32; 4], ::libcc2rs::Align16>>::new([2147483647, 1, 1, 1,])
            ],
            |[x, y]: [i32; 2]| -> i32 { x.saturating_add(y) }
        ))
        .lanes[(0) as usize] as f64),
        ((::libcc2rs::Vector::each(
            [
                (*a.borrow()).clone(),
                <::libcc2rs::Vector<[i32; 4], ::libcc2rs::Align16>>::new([2147483647, 1, 1, 1,])
            ],
            |[x, y]: [i32; 2]| -> i32 { x.saturating_add(y) }
        ))
        .lanes[(1) as usize] as f64),
        ((::libcc2rs::Vector::each(
            [
                (*a.borrow()).clone(),
                <::libcc2rs::Vector<[i32; 4], ::libcc2rs::Align16>>::new([2147483647, 1, 1, 1,])
            ],
            |[x, y]: [i32; 2]| -> i32 { x.saturating_add(y) }
        ))
        .lanes[(2) as usize] as f64),
        ((::libcc2rs::Vector::each(
            [
                (*a.borrow()).clone(),
                <::libcc2rs::Vector<[i32; 4], ::libcc2rs::Align16>>::new([2147483647, 1, 1, 1,])
            ],
            |[x, y]: [i32; 2]| -> i32 { x.saturating_add(y) }
        ))
        .lanes[(3) as usize] as f64)
    );
    printf!(
        b"%g %g %g %g\n",
        ((::libcc2rs::Vector::each(
            [
                (*u.borrow()).clone(),
                <::libcc2rs::Vector<[u32; 4], ::libcc2rs::Align16>>::new([
                    2_u32, 1_u32, 1_u32, 5_u32,
                ])
            ],
            |[x, y]: [u32; 2]| -> u32 { x.saturating_sub(y) }
        ))
        .lanes[(0) as usize] as f64),
        ((::libcc2rs::Vector::each(
            [
                (*u.borrow()).clone(),
                <::libcc2rs::Vector<[u32; 4], ::libcc2rs::Align16>>::new([
                    2_u32, 1_u32, 1_u32, 5_u32,
                ])
            ],
            |[x, y]: [u32; 2]| -> u32 { x.saturating_sub(y) }
        ))
        .lanes[(1) as usize] as f64),
        ((::libcc2rs::Vector::each(
            [
                (*u.borrow()).clone(),
                <::libcc2rs::Vector<[u32; 4], ::libcc2rs::Align16>>::new([
                    2_u32, 1_u32, 1_u32, 5_u32,
                ])
            ],
            |[x, y]: [u32; 2]| -> u32 { x.saturating_sub(y) }
        ))
        .lanes[(2) as usize] as f64),
        ((::libcc2rs::Vector::each(
            [
                (*u.borrow()).clone(),
                <::libcc2rs::Vector<[u32; 4], ::libcc2rs::Align16>>::new([
                    2_u32, 1_u32, 1_u32, 5_u32,
                ])
            ],
            |[x, y]: [u32; 2]| -> u32 { x.saturating_sub(y) }
        ))
        .lanes[(3) as usize] as f64)
    );
    printf!(
        b"%g %g %g %g\n",
        ((::libcc2rs::Vector::each([(*u.borrow()).clone()], |[x]: [u32; 1]| -> u32 {
            x.count_ones() as _
        }))
        .lanes[(0) as usize] as f64),
        ((::libcc2rs::Vector::each([(*u.borrow()).clone()], |[x]: [u32; 1]| -> u32 {
            x.count_ones() as _
        }))
        .lanes[(1) as usize] as f64),
        ((::libcc2rs::Vector::each([(*u.borrow()).clone()], |[x]: [u32; 1]| -> u32 {
            x.count_ones() as _
        }))
        .lanes[(2) as usize] as f64),
        ((::libcc2rs::Vector::each([(*u.borrow()).clone()], |[x]: [u32; 1]| -> u32 {
            x.count_ones() as _
        }))
        .lanes[(3) as usize] as f64)
    );
    printf!(
        b"%g %g %g %g\n",
        ((::libcc2rs::Vector::each([(*u.borrow()).clone()], |[x]: [u32; 1]| -> u32 {
            x.reverse_bits()
        }))
        .lanes[(0) as usize] as f64),
        ((::libcc2rs::Vector::each([(*u.borrow()).clone()], |[x]: [u32; 1]| -> u32 {
            x.reverse_bits()
        }))
        .lanes[(1) as usize] as f64),
        ((::libcc2rs::Vector::each([(*u.borrow()).clone()], |[x]: [u32; 1]| -> u32 {
            x.reverse_bits()
        }))
        .lanes[(2) as usize] as f64),
        ((::libcc2rs::Vector::each([(*u.borrow()).clone()], |[x]: [u32; 1]| -> u32 {
            x.reverse_bits()
        }))
        .lanes[(3) as usize] as f64)
    );
    printf!(
        b"%d %d %d %d\n",
        ((*a.borrow()).clone())
            .lanes
            .into_iter()
            .reduce(|x, y| x.wrapping_add(y))
            .unwrap(),
        ((*a.borrow()).clone())
            .lanes
            .into_iter()
            .reduce(|x, y| x.wrapping_mul(y))
            .unwrap(),
        ((*a.borrow()).clone())
            .lanes
            .into_iter()
            .reduce(|x, y| Ord::max(x, y))
            .unwrap(),
        ((*a.borrow()).clone())
            .lanes
            .into_iter()
            .reduce(|x, y| Ord::min(x, y))
            .unwrap()
    );
    printf!(
        b"%d %d %d\n",
        ((*a.borrow()).clone())
            .lanes
            .into_iter()
            .reduce(|x, y| x & y)
            .unwrap(),
        ((*a.borrow()).clone())
            .lanes
            .into_iter()
            .reduce(|x, y| x | y)
            .unwrap(),
        ((*a.borrow()).clone())
            .lanes
            .into_iter()
            .reduce(|x, y| x ^ y)
            .unwrap()
    );
    printf!(
        b"%g %g\n",
        (((*f.borrow()).clone())
            .lanes
            .into_iter()
            .reduce(|x, y| x.max(y))
            .unwrap() as f64),
        (((*f.borrow()).clone())
            .lanes
            .into_iter()
            .reduce(|x, y| x.min(y))
            .unwrap() as f64)
    );
    printf!(
        b"%g\n",
        (((*f.borrow()).clone())
            .lanes
            .into_iter()
            .fold(1_f32, |x, y| x + y) as f64)
    );
    printf!(
        b"%d %d %g\n",
        ::libcc2rs::apply([3, 5], |[x, y]: [i32; 2]| -> i32 { Ord::max(x, y) }),
        ::libcc2rs::apply([-3_i32], |[x]: [i32; 1]| -> i32 { x.wrapping_abs() }),
        ::libcc2rs::apply([2_f64], |[x]: [f64; 1]| -> f64 { x.sqrt() })
    );
    let c: Value<::libcc2rs::Vector<[i8; 8], ::libcc2rs::Align8>> =
        Rc::new(RefCell::new(<::libcc2rs::Vector<
            [i8; 8],
            ::libcc2rs::Align8,
        >>::new([
            1_i8, 2_i8, 3_i8, 4_i8, 5_i8, 6_i8, 7_i8, 100_i8,
        ])));
    printf!(
        b"%d\n",
        (((*c.borrow()).clone())
            .lanes
            .into_iter()
            .reduce(|x, y| x.wrapping_add(y))
            .unwrap() as i32)
    );
    0
}
pub fn __cpp2rust_init_globals() {}
