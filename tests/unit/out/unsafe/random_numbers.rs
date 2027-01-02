#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub unsafe fn __random_below_0(
    g: LvalueRef<std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_ >,
    mut range: u64,
) -> u64 {
    let g =  g.as_ptr() as *mut std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_  ;
    let mut product : u128 = (   ( std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_ :: operator_call ( LvalueRef::bind(&raw mut ( * g ) ) , ) as u64 ) as u128   ) . wrapping_mul (   range as u128   ) ;
    let mut low: u64 = product as u64;
    if (low) < (range) {
        let threshold: u64 = ((range).wrapping_neg() as u64).wrapping_rem(range);
        'loop_: while (low) < (threshold) {
            product = (   ( std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_ :: operator_call ( LvalueRef::bind(&raw mut ( * g ) ) , ) as u64 ) as u128   ) . wrapping_mul (   range as u128   ) ;
            low = product as u64;
        }
    }
    return ((product) >> (64 as i32)) as u64;
}
pub unsafe fn __random_below_1(
    g: LvalueRef<std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_ >,
    mut range: u32,
) -> u32 {
    let g =  g.as_ptr() as *mut std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_  ;
    let mut product : u64 = (   ( std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_ :: operator_call ( LvalueRef::bind(&raw mut ( * g ) ) , ) as u32 ) as u64   ) . wrapping_mul (   range as u64   ) ;
    let mut low: u32 = product as u32;
    if (low) < (range) {
        let threshold: u32 = ((range).wrapping_neg() as u32).wrapping_rem(range);
        'loop_: while (low) < (threshold) {
            product = (   ( std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_ :: operator_call ( LvalueRef::bind(&raw mut ( * g ) ) , ) as u32 ) as u64   ) . wrapping_mul (   range as u64   ) ;
            low = product as u32;
        }
    }
    return ((product) >> (32 as i32)) as u32;
}
pub unsafe fn __random_below_2(
    g: LvalueRef<std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_ >,
    mut range: u64,
) -> u64 {
    let g =  g.as_ptr() as *mut std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_  ;
    let mut product : u128 = (   ( std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_ :: operator_call ( LvalueRef::bind(&raw mut ( * g ) ) , ) as u64 ) as u128   ) . wrapping_mul (   range as u128   ) ;
    let mut low: u64 = product as u64;
    if (low) < (range) {
        let threshold: u64 = ((range).wrapping_neg() as u64).wrapping_rem(range);
        'loop_: while (low) < (threshold) {
            product = (   ( std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_ :: operator_call ( LvalueRef::bind(&raw mut ( * g ) ) , ) as u64 ) as u128   ) . wrapping_mul (   range as u128   ) ;
            low = product as u64;
        }
    }
    return ((product) >> (64 as i32)) as u64;
}
pub unsafe fn __random_below_3(
    g: LvalueRef<std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_ >,
    mut range: u32,
) -> u32 {
    let g =  g.as_ptr() as *mut std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_  ;
    let mut product : u64 = (   ( std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_ :: operator_call ( LvalueRef::bind(&raw mut ( * g ) ) , ) as u32 ) as u64   ) . wrapping_mul (   range as u64   ) ;
    let mut low: u32 = product as u32;
    if (low) < (range) {
        let threshold: u32 = ((range).wrapping_neg() as u32).wrapping_rem(range);
        'loop_: while (low) < (threshold) {
            product = (   ( std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_ :: operator_call ( LvalueRef::bind(&raw mut ( * g ) ) , ) as u32 ) as u64   ) . wrapping_mul (   range as u64   ) ;
            low = product as u32;
        }
    }
    return ((product) >> (32 as i32)) as u32;
}
pub unsafe fn __random_below_4(
    g: LvalueRef<std_linear_congruential_engine_unsigned_long__48271__0__2147483647_>,
    mut range: u64,
) -> u64 {
    let g = g.as_ptr() as *mut std_linear_congruential_engine_unsigned_long__48271__0__2147483647_;
    let mut product: u128 =
        ((std_linear_congruential_engine_unsigned_long__48271__0__2147483647_::operator_call(
            LvalueRef::bind(&raw mut (*g)),
        ) as u64) as u128)
            .wrapping_mul(range as u128);
    let mut low: u64 = product as u64;
    if (low) < (range) {
        let threshold: u64 = ((range).wrapping_neg() as u64).wrapping_rem(range);
        'loop_: while (low) < (threshold) {
            product = (   ( std_linear_congruential_engine_unsigned_long__48271__0__2147483647_ :: operator_call ( LvalueRef::bind(&raw mut ( * g ) ) , ) as u64 ) as u128   ) . wrapping_mul (   range as u128   ) ;
            low = product as u64;
        }
    }
    return ((product) >> (64 as i32)) as u64;
}
pub unsafe fn __random_below_5(
    g: LvalueRef<std_linear_congruential_engine_unsigned_long__48271__0__2147483647_>,
    mut range: u32,
) -> u32 {
    let g = g.as_ptr() as *mut std_linear_congruential_engine_unsigned_long__48271__0__2147483647_;
    let mut product: u64 =
        ((std_linear_congruential_engine_unsigned_long__48271__0__2147483647_::operator_call(
            LvalueRef::bind(&raw mut (*g)),
        ) as u32) as u64)
            .wrapping_mul(range as u64);
    let mut low: u32 = product as u32;
    if (low) < (range) {
        let threshold: u32 = ((range).wrapping_neg() as u32).wrapping_rem(range);
        'loop_: while (low) < (threshold) {
            product = (   ( std_linear_congruential_engine_unsigned_long__48271__0__2147483647_ :: operator_call ( LvalueRef::bind(&raw mut ( * g ) ) , ) as u32 ) as u64   ) . wrapping_mul (   range as u64   ) ;
            low = product as u32;
        }
    }
    return ((product) >> (32 as i32)) as u32;
}
pub unsafe fn __random_up_to_6(
    g: LvalueRef<std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_ >,
    mut range: u64,
) -> u64 {
    let g =  g.as_ptr() as *mut std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_  ;
    let generated : u64 = (   ( std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_::max ( ) as u64 ) as u64   ) . wrapping_sub (   ( std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_::min ( ) as u64 ) as u64   ) ;
    if (generated) > (range) {
        let n: u64 = (range).wrapping_add(1_u64);
        {}
        {
            return __random_below_1(LvalueRef::bind(g), n as u32) as u64;
        }
        let scale: u64 = (generated).wrapping_div(n);
        let end: u64 = (n).wrapping_mul(scale);
        let mut result : u64 = (   std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_ :: operator_call ( LvalueRef::bind(&raw mut ( * g ) ) , ) as u64   ) . wrapping_sub (   ( std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_::min ( ) as u64 ) as u64   ) ;
        'loop_: while (result) >= (end) {
            result = (   std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_ :: operator_call ( LvalueRef::bind(&raw mut ( * g ) ) , ) as u64   ) . wrapping_sub (   ( std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_::min ( ) as u64 ) as u64   ) ;
        }
        return (result).wrapping_div(scale);
    }
    if (generated) < (range) {
        let n: u64 = (generated).wrapping_add(1_u64);
        'loop_: while true {
            let high: u64 = (n).wrapping_mul(__random_up_to_6(
                LvalueRef::bind(g),
                (range).wrapping_div(n),
            ));
            let result : u64 = ( high ) . wrapping_add (   (   std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_ :: operator_call ( LvalueRef::bind(&raw mut ( * g ) ) , ) as u64   ) . wrapping_sub (   ( std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_::min ( ) as u64 ) as u64   )   ) ;
            if ((result) <= (range)) && ((result) >= (high)) {
                return result;
            }
        }
    }
    return (   std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_ :: operator_call ( LvalueRef::bind(&raw mut ( * g ) ) , ) as u64   ) . wrapping_sub (   ( std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_::min ( ) as u64 ) as u64   ) ;
}
pub unsafe fn __random_up_to_7(
    g: LvalueRef<std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_ >,
    mut range: u64,
) -> u64 {
    let g =  g.as_ptr() as *mut std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_  ;
    let generated : u64 = (   std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_::max ( ) as u64   ) . wrapping_sub (   std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_::min ( ) as u64   ) ;
    if (generated) > (range) {
        let n: u64 = (range).wrapping_add(1_u64);
        {}
        {
            return __random_below_1(LvalueRef::bind(g), n as u32) as u64;
        }
        let scale: u64 = (generated).wrapping_div(n);
        let end: u64 = (n).wrapping_mul(scale);
        let mut result : u64 = ( std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_ :: operator_call ( LvalueRef::bind(&raw mut ( * g ) ) , ) ) . wrapping_sub (   std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_::min ( ) as u64   ) ;
        'loop_: while (result) >= (end) {
            result = ( std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_ :: operator_call ( LvalueRef::bind(&raw mut ( * g ) ) , ) ) . wrapping_sub (   std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_::min ( ) as u64   ) ;
        }
        return (result).wrapping_div(scale);
    }
    if (generated) < (range) {
        let n: u64 = (generated).wrapping_add(1_u64);
        'loop_: while true {
            let high: u64 = (n).wrapping_mul(__random_up_to_7(
                LvalueRef::bind(g),
                (range).wrapping_div(n),
            ));
            let result : u64 = ( high ) . wrapping_add (   ( std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_ :: operator_call ( LvalueRef::bind(&raw mut ( * g ) ) , ) ) . wrapping_sub (   std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_::min ( ) as u64   )   ) ;
            if ((result) <= (range)) && ((result) >= (high)) {
                return result;
            }
        }
    }
    return ( std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_ :: operator_call ( LvalueRef::bind(&raw mut ( * g ) ) , ) ) . wrapping_sub (   std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_::min ( ) as u64   ) ;
}
pub unsafe fn __random_up_to_8(
    g: LvalueRef<std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_ >,
    mut range: u64,
) -> u64 {
    let g =  g.as_ptr() as *mut std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_  ;
    let generated : u64 = (   ( std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_::max ( ) as u64 ) as u64   ) . wrapping_sub (   ( std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_::min ( ) as u64 ) as u64   ) ;
    if (generated) > (range) {
        let n: u64 = (range).wrapping_add(1_u64);
        {
            return __random_below_2(LvalueRef::bind(g), n as u64) as u64;
        }
        {}
        let scale: u64 = (generated).wrapping_div(n);
        let end: u64 = (n).wrapping_mul(scale);
        let mut result : u64 = (   std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_ :: operator_call ( LvalueRef::bind(&raw mut ( * g ) ) , ) as u64   ) . wrapping_sub (   ( std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_::min ( ) as u64 ) as u64   ) ;
        'loop_: while (result) >= (end) {
            result = (   std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_ :: operator_call ( LvalueRef::bind(&raw mut ( * g ) ) , ) as u64   ) . wrapping_sub (   ( std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_::min ( ) as u64 ) as u64   ) ;
        }
        return (result).wrapping_div(scale);
    }
    if (generated) < (range) {
        let n: u64 = (generated).wrapping_add(1_u64);
        'loop_: while true {
            let high: u64 = (n).wrapping_mul(__random_up_to_8(
                LvalueRef::bind(g),
                (range).wrapping_div(::std::hint::black_box(n)),
            ));
            let result : u64 = ( high ) . wrapping_add (   (   std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_ :: operator_call ( LvalueRef::bind(&raw mut ( * g ) ) , ) as u64   ) . wrapping_sub (   ( std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_::min ( ) as u64 ) as u64   )   ) ;
            if ((result) <= (range)) && ((result) >= (high)) {
                return result;
            }
        }
    }
    return (   std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_ :: operator_call ( LvalueRef::bind(&raw mut ( * g ) ) , ) as u64   ) . wrapping_sub (   ( std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_::min ( ) as u64 ) as u64   ) ;
}
pub unsafe fn __random_up_to_9(
    g: LvalueRef<std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_ >,
    mut range: u64,
) -> u64 {
    let g =  g.as_ptr() as *mut std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_  ;
    let generated : u64 = (   std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_::max ( ) as u64   ) . wrapping_sub (   std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_::min ( ) as u64   ) ;
    if (generated) > (range) {
        let n: u64 = (range).wrapping_add(1_u64);
        {
            return __random_below_2(LvalueRef::bind(g), n);
        }
        {}
        let scale: u64 = (generated).wrapping_div(n);
        let end: u64 = (n).wrapping_mul(scale);
        let mut result : u64 = ( std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_ :: operator_call ( LvalueRef::bind(&raw mut ( * g ) ) , ) ) . wrapping_sub (   std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_::min ( ) as u64   ) ;
        'loop_: while (result) >= (end) {
            result = ( std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_ :: operator_call ( LvalueRef::bind(&raw mut ( * g ) ) , ) ) . wrapping_sub (   std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_::min ( ) as u64   ) ;
        }
        return (result).wrapping_div(scale);
    }
    if (generated) < (range) {
        let n: u64 = (generated).wrapping_add(1_u64);
        'loop_: while true {
            let high: u64 = (n).wrapping_mul(__random_up_to_9(
                LvalueRef::bind(g),
                (range).wrapping_div(::std::hint::black_box(n)),
            ));
            let result : u64 = ( high ) . wrapping_add (   ( std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_ :: operator_call ( LvalueRef::bind(&raw mut ( * g ) ) , ) ) . wrapping_sub (   std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_::min ( ) as u64   )   ) ;
            if ((result) <= (range)) && ((result) >= (high)) {
                return result;
            }
        }
    }
    return ( std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_ :: operator_call ( LvalueRef::bind(&raw mut ( * g ) ) , ) ) . wrapping_sub (   std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_::min ( ) as u64   ) ;
}
pub unsafe fn __random_up_to_10(
    g: LvalueRef<std_linear_congruential_engine_unsigned_long__48271__0__2147483647_>,
    mut range: u64,
) -> u64 {
    let g = g.as_ptr() as *mut std_linear_congruential_engine_unsigned_long__48271__0__2147483647_;
    let generated: u64 =
        ((std_linear_congruential_engine_unsigned_long__48271__0__2147483647_::max() as u64)
            as u64)
            .wrapping_sub(
                (std_linear_congruential_engine_unsigned_long__48271__0__2147483647_::min() as u64)
                    as u64,
            );
    if (generated) > (range) {
        let n: u64 = (range).wrapping_add(1_u64);
        {}
        {}
        let scale: u64 = (generated).wrapping_div(n);
        let end: u64 = (n).wrapping_mul(scale);
        let mut result: u64 =
            (std_linear_congruential_engine_unsigned_long__48271__0__2147483647_::operator_call(
                LvalueRef::bind(&raw mut (*g)),
            ) as u64)
                .wrapping_sub(
                    (std_linear_congruential_engine_unsigned_long__48271__0__2147483647_::min()
                        as u64) as u64,
                );
        'loop_: while (result) >= (end) {
            result = (   std_linear_congruential_engine_unsigned_long__48271__0__2147483647_ :: operator_call ( LvalueRef::bind(&raw mut ( * g ) ) , ) as u64   ) . wrapping_sub (   ( std_linear_congruential_engine_unsigned_long__48271__0__2147483647_::min ( ) as u64 ) as u64   ) ;
        }
        return (result).wrapping_div(scale);
    }
    if (generated) < (range) {
        let n: u64 = (generated).wrapping_add(1_u64);
        'loop_: while true {
            let high: u64 = (n).wrapping_mul(__random_up_to_10(
                LvalueRef::bind(g),
                (range).wrapping_div(n),
            ));
            let result : u64 = ( high ) . wrapping_add (   (   std_linear_congruential_engine_unsigned_long__48271__0__2147483647_ :: operator_call ( LvalueRef::bind(&raw mut ( * g ) ) , ) as u64   ) . wrapping_sub (   ( std_linear_congruential_engine_unsigned_long__48271__0__2147483647_::min ( ) as u64 ) as u64   )   ) ;
            if ((result) <= (range)) && ((result) >= (high)) {
                return result;
            }
        }
    }
    return (std_linear_congruential_engine_unsigned_long__48271__0__2147483647_::operator_call(
        LvalueRef::bind(&raw mut (*g)),
    ) as u64)
        .wrapping_sub(
            (std_linear_congruential_engine_unsigned_long__48271__0__2147483647_::min() as u64)
                as u64,
        );
}
pub unsafe fn __random_up_to_11(
    g: LvalueRef<std_linear_congruential_engine_unsigned_long__48271__0__2147483647_>,
    mut range: u64,
) -> u64 {
    let g = g.as_ptr() as *mut std_linear_congruential_engine_unsigned_long__48271__0__2147483647_;
    let generated: u64 =
        (std_linear_congruential_engine_unsigned_long__48271__0__2147483647_::max() as u64)
            .wrapping_sub(
                std_linear_congruential_engine_unsigned_long__48271__0__2147483647_::min() as u64,
            );
    if (generated) > (range) {
        let n: u64 = (range).wrapping_add(1_u64);
        {}
        {}
        let scale: u64 = (generated).wrapping_div(n);
        let end: u64 = (n).wrapping_mul(scale);
        let mut result: u64 =
            (std_linear_congruential_engine_unsigned_long__48271__0__2147483647_::operator_call(
                LvalueRef::bind(&raw mut (*g)),
            ))
            .wrapping_sub(
                std_linear_congruential_engine_unsigned_long__48271__0__2147483647_::min() as u64,
            );
        'loop_: while (result) >= (end) {
            result = ( std_linear_congruential_engine_unsigned_long__48271__0__2147483647_ :: operator_call ( LvalueRef::bind(&raw mut ( * g ) ) , ) ) . wrapping_sub (   std_linear_congruential_engine_unsigned_long__48271__0__2147483647_::min ( ) as u64   ) ;
        }
        return (result).wrapping_div(scale);
    }
    if (generated) < (range) {
        let n: u64 = (generated).wrapping_add(1_u64);
        'loop_: while true {
            let high: u64 = (n).wrapping_mul(__random_up_to_11(
                LvalueRef::bind(g),
                (range).wrapping_div(n),
            ));
            let result : u64 = ( high ) . wrapping_add (   ( std_linear_congruential_engine_unsigned_long__48271__0__2147483647_ :: operator_call ( LvalueRef::bind(&raw mut ( * g ) ) , ) ) . wrapping_sub (   std_linear_congruential_engine_unsigned_long__48271__0__2147483647_::min ( ) as u64   )   ) ;
            if ((result) <= (range)) && ((result) >= (high)) {
                return result;
            }
        }
    }
    return (std_linear_congruential_engine_unsigned_long__48271__0__2147483647_::operator_call(
        LvalueRef::bind(&raw mut (*g)),
    ))
    .wrapping_sub(
        std_linear_congruential_engine_unsigned_long__48271__0__2147483647_::min() as u64,
    );
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_uniform_int_distribution___param_type {
    a_: i32,
    b_: i32,
}
impl std_uniform_int_distribution___param_type {
    pub unsafe fn constructor_2(this: *mut Self, mut a: i32, mut b: i32) {
        (&raw mut (*this).a_).write(a);
        (&raw mut (*this).b_).write(b);
    }
    pub unsafe fn a(this: LvalueRef<Const<Self>>) -> i32 {
        let this = this.as_ptr() as *const std_uniform_int_distribution___param_type;
        return (*this).a_;
    }
    pub unsafe fn b(this: LvalueRef<Const<Self>>) -> i32 {
        let this = this.as_ptr() as *const std_uniform_int_distribution___param_type;
        return (*this).b_;
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_uniform_int_distribution_int_ {
    param_: std_uniform_int_distribution___param_type,
}
impl std_uniform_int_distribution_int_ {
    pub unsafe fn constructor_2(this: *mut Self, mut a: i32, mut b: i32) {
        std_uniform_int_distribution___param_type::constructor_2(&raw mut (*this).param_, a, b);
    }
    pub unsafe fn operator_call_11_class_std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_(
        this: LvalueRef<Self>,
        g: LvalueRef<std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_ >,
    ) -> i32 {
        let this = this.as_ptr() as *mut std_uniform_int_distribution_int_;
        let g =  g.as_ptr() as *mut std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_  ;
        return {
            let _param: *const std_uniform_int_distribution___param_type = &(*this).param_;
            std_uniform_int_distribution_int_ :: operator_call_12_class_std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_ ( LvalueRef::bind(&raw mut (   * this   ) ) , LvalueRef ::bind ( g ) , LvalueRef ::bind ( _param ) , )
        };
    }
    pub unsafe fn operator_call_11_class_std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_(
        this: LvalueRef<Self>,
        g: LvalueRef<std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_ >,
    ) -> i32 {
        let this = this.as_ptr() as *mut std_uniform_int_distribution_int_;
        let g =  g.as_ptr() as *mut std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_  ;
        return {
            let _param: *const std_uniform_int_distribution___param_type = &(*this).param_;
            std_uniform_int_distribution_int_ :: operator_call_12_class_std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_ ( LvalueRef::bind(&raw mut (   * this   ) ) , LvalueRef ::bind ( g ) , LvalueRef ::bind ( _param ) , )
        };
    }
    pub unsafe fn operator_call_11_class_std_linear_congruential_engine_unsigned_long__48271__0__2147483647_(
        this: LvalueRef<Self>,
        g: LvalueRef<std_linear_congruential_engine_unsigned_long__48271__0__2147483647_>,
    ) -> i32 {
        let this = this.as_ptr() as *mut std_uniform_int_distribution_int_;
        let g =
            g.as_ptr() as *mut std_linear_congruential_engine_unsigned_long__48271__0__2147483647_;
        return {
            let _param: *const std_uniform_int_distribution___param_type = &(*this).param_;
            std_uniform_int_distribution_int_ :: operator_call_12_class_std_linear_congruential_engine_unsigned_long__48271__0__2147483647_ ( LvalueRef::bind(&raw mut (   * this   ) ) , LvalueRef ::bind ( g ) , LvalueRef ::bind ( _param ) , )
        };
    }
    pub unsafe fn operator_call_12_class_std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_(
        this: LvalueRef<Self>,
        g: LvalueRef<std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_ >,
        param: LvalueRef<Const<std_uniform_int_distribution___param_type>>,
    ) -> i32 {
        let this = this.as_ptr() as *mut std_uniform_int_distribution_int_;
        let g =  g.as_ptr() as *mut std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_  ;
        let param = param.as_ptr() as *const std_uniform_int_distribution___param_type;
        let range: u64 =
            (std_uniform_int_distribution___param_type::b(LvalueRef::bind(&raw const (*param)))
                as u64)
                .wrapping_sub(
                    std_uniform_int_distribution___param_type::a(LvalueRef::bind(
                        &raw const (*param),
                    )) as u64,
                );
        return ((__random_up_to_8(LvalueRef::bind(g), range)).wrapping_add(
            std_uniform_int_distribution___param_type::a(LvalueRef::bind(&raw const (*param)))
                as u64,
        )) as i32;
    }
    pub unsafe fn operator_call_12_class_std_linear_congruential_engine_unsigned_long__48271__0__2147483647_(
        this: LvalueRef<Self>,
        g: LvalueRef<std_linear_congruential_engine_unsigned_long__48271__0__2147483647_>,
        param: LvalueRef<Const<std_uniform_int_distribution___param_type>>,
    ) -> i32 {
        let this = this.as_ptr() as *mut std_uniform_int_distribution_int_;
        let g =
            g.as_ptr() as *mut std_linear_congruential_engine_unsigned_long__48271__0__2147483647_;
        let param = param.as_ptr() as *const std_uniform_int_distribution___param_type;
        let range: u64 =
            (std_uniform_int_distribution___param_type::b(LvalueRef::bind(&raw const (*param)))
                as u64)
                .wrapping_sub(
                    std_uniform_int_distribution___param_type::a(LvalueRef::bind(
                        &raw const (*param),
                    )) as u64,
                );
        return ((__random_up_to_10(LvalueRef::bind(g), range)).wrapping_add(
            std_uniform_int_distribution___param_type::a(LvalueRef::bind(&raw const (*param)))
                as u64,
        )) as i32;
    }
    pub unsafe fn operator_call_12_class_std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_(
        this: LvalueRef<Self>,
        g: LvalueRef<std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_ >,
        param: LvalueRef<Const<std_uniform_int_distribution___param_type>>,
    ) -> i32 {
        let this = this.as_ptr() as *mut std_uniform_int_distribution_int_;
        let g =  g.as_ptr() as *mut std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_  ;
        let param = param.as_ptr() as *const std_uniform_int_distribution___param_type;
        let range: u64 =
            (std_uniform_int_distribution___param_type::b(LvalueRef::bind(&raw const (*param)))
                as u64)
                .wrapping_sub(
                    std_uniform_int_distribution___param_type::a(LvalueRef::bind(
                        &raw const (*param),
                    )) as u64,
                );
        return ((__random_up_to_6(LvalueRef::bind(g), range)).wrapping_add(
            std_uniform_int_distribution___param_type::a(LvalueRef::bind(&raw const (*param)))
                as u64,
        )) as i32;
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_uniform_int_distribution_unsigned_short__param_type {
    a_: u16,
    b_: u16,
}
impl std_uniform_int_distribution_unsigned_short__param_type {
    pub unsafe fn constructor_2(this: *mut Self, mut a: u16, mut b: u16) {
        (&raw mut (*this).a_).write(a);
        (&raw mut (*this).b_).write(b);
    }
    pub unsafe fn a(this: LvalueRef<Const<Self>>) -> u16 {
        let this = this.as_ptr() as *const std_uniform_int_distribution_unsigned_short__param_type;
        return (*this).a_;
    }
    pub unsafe fn b(this: LvalueRef<Const<Self>>) -> u16 {
        let this = this.as_ptr() as *const std_uniform_int_distribution_unsigned_short__param_type;
        return (*this).b_;
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_uniform_int_distribution_unsigned_short_ {
    param_: std_uniform_int_distribution_unsigned_short__param_type,
}
impl std_uniform_int_distribution_unsigned_short_ {
    pub unsafe fn constructor_2(this: *mut Self, mut a: u16, mut b: u16) {
        std_uniform_int_distribution_unsigned_short__param_type::constructor_2(
            &raw mut (*this).param_,
            a,
            b,
        );
    }
    pub unsafe fn operator_call_11_class_std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_(
        this: LvalueRef<Self>,
        g: LvalueRef<std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_ >,
    ) -> u16 {
        let this = this.as_ptr() as *mut std_uniform_int_distribution_unsigned_short_;
        let g =  g.as_ptr() as *mut std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_  ;
        return {
            let _param: *const std_uniform_int_distribution_unsigned_short__param_type =
                &(*this).param_;
            std_uniform_int_distribution_unsigned_short_ :: operator_call_12_class_std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_ ( LvalueRef::bind(&raw mut (   * this   ) ) , LvalueRef ::bind ( g ) , LvalueRef ::bind ( _param ) , )
        };
    }
    pub unsafe fn operator_call_11_class_std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_(
        this: LvalueRef<Self>,
        g: LvalueRef<std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_ >,
    ) -> u16 {
        let this = this.as_ptr() as *mut std_uniform_int_distribution_unsigned_short_;
        let g =  g.as_ptr() as *mut std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_  ;
        return {
            let _param: *const std_uniform_int_distribution_unsigned_short__param_type =
                &(*this).param_;
            std_uniform_int_distribution_unsigned_short_ :: operator_call_12_class_std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_ ( LvalueRef::bind(&raw mut (   * this   ) ) , LvalueRef ::bind ( g ) , LvalueRef ::bind ( _param ) , )
        };
    }
    pub unsafe fn operator_call_11_class_std_linear_congruential_engine_unsigned_long__48271__0__2147483647_(
        this: LvalueRef<Self>,
        g: LvalueRef<std_linear_congruential_engine_unsigned_long__48271__0__2147483647_>,
    ) -> u16 {
        let this = this.as_ptr() as *mut std_uniform_int_distribution_unsigned_short_;
        let g =
            g.as_ptr() as *mut std_linear_congruential_engine_unsigned_long__48271__0__2147483647_;
        return {
            let _param: *const std_uniform_int_distribution_unsigned_short__param_type =
                &(*this).param_;
            std_uniform_int_distribution_unsigned_short_ :: operator_call_12_class_std_linear_congruential_engine_unsigned_long__48271__0__2147483647_ ( LvalueRef::bind(&raw mut (   * this   ) ) , LvalueRef ::bind ( g ) , LvalueRef ::bind ( _param ) , )
        };
    }
    pub unsafe fn operator_call_12_class_std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_(
        this: LvalueRef<Self>,
        g: LvalueRef<std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_ >,
        param: LvalueRef<Const<std_uniform_int_distribution_unsigned_short__param_type>>,
    ) -> u16 {
        let this = this.as_ptr() as *mut std_uniform_int_distribution_unsigned_short_;
        let g =  g.as_ptr() as *mut std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_  ;
        let param =
            param.as_ptr() as *const std_uniform_int_distribution_unsigned_short__param_type;
        let range: u64 = (std_uniform_int_distribution_unsigned_short__param_type::b(
            LvalueRef::bind(&raw const (*param)),
        ) as u64)
            .wrapping_sub(std_uniform_int_distribution_unsigned_short__param_type::a(
                LvalueRef::bind(&raw const (*param)),
            ) as u64);
        return ((__random_up_to_6(LvalueRef::bind(g), range)).wrapping_add(
            std_uniform_int_distribution_unsigned_short__param_type::a(LvalueRef::bind(
                &raw const (*param),
            )) as u64,
        )) as u16;
    }
    pub unsafe fn operator_call_12_class_std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_(
        this: LvalueRef<Self>,
        g: LvalueRef<std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_ >,
        param: LvalueRef<Const<std_uniform_int_distribution_unsigned_short__param_type>>,
    ) -> u16 {
        let this = this.as_ptr() as *mut std_uniform_int_distribution_unsigned_short_;
        let g =  g.as_ptr() as *mut std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_  ;
        let param =
            param.as_ptr() as *const std_uniform_int_distribution_unsigned_short__param_type;
        let range: u64 = (std_uniform_int_distribution_unsigned_short__param_type::b(
            LvalueRef::bind(&raw const (*param)),
        ) as u64)
            .wrapping_sub(std_uniform_int_distribution_unsigned_short__param_type::a(
                LvalueRef::bind(&raw const (*param)),
            ) as u64);
        return ((__random_up_to_8(LvalueRef::bind(g), range)).wrapping_add(
            std_uniform_int_distribution_unsigned_short__param_type::a(LvalueRef::bind(
                &raw const (*param),
            )) as u64,
        )) as u16;
    }
    pub unsafe fn operator_call_12_class_std_linear_congruential_engine_unsigned_long__48271__0__2147483647_(
        this: LvalueRef<Self>,
        g: LvalueRef<std_linear_congruential_engine_unsigned_long__48271__0__2147483647_>,
        param: LvalueRef<Const<std_uniform_int_distribution_unsigned_short__param_type>>,
    ) -> u16 {
        let this = this.as_ptr() as *mut std_uniform_int_distribution_unsigned_short_;
        let g =
            g.as_ptr() as *mut std_linear_congruential_engine_unsigned_long__48271__0__2147483647_;
        let param =
            param.as_ptr() as *const std_uniform_int_distribution_unsigned_short__param_type;
        let range: u64 = (std_uniform_int_distribution_unsigned_short__param_type::b(
            LvalueRef::bind(&raw const (*param)),
        ) as u64)
            .wrapping_sub(std_uniform_int_distribution_unsigned_short__param_type::a(
                LvalueRef::bind(&raw const (*param)),
            ) as u64);
        return ((__random_up_to_10(LvalueRef::bind(g), range)).wrapping_add(
            std_uniform_int_distribution_unsigned_short__param_type::a(LvalueRef::bind(
                &raw const (*param),
            )) as u64,
        )) as u16;
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_uniform_int_distribution_long_long__param_type {
    a_: i64,
    b_: i64,
}
impl std_uniform_int_distribution_long_long__param_type {
    pub unsafe fn constructor_2(this: *mut Self, mut a: i64, mut b: i64) {
        (&raw mut (*this).a_).write(a);
        (&raw mut (*this).b_).write(b);
    }
    pub unsafe fn a(this: LvalueRef<Const<Self>>) -> i64 {
        let this = this.as_ptr() as *const std_uniform_int_distribution_long_long__param_type;
        return (*this).a_;
    }
    pub unsafe fn b(this: LvalueRef<Const<Self>>) -> i64 {
        let this = this.as_ptr() as *const std_uniform_int_distribution_long_long__param_type;
        return (*this).b_;
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_uniform_int_distribution_long_long_ {
    param_: std_uniform_int_distribution_long_long__param_type,
}
impl std_uniform_int_distribution_long_long_ {
    pub unsafe fn constructor_2(this: *mut Self, mut a: i64, mut b: i64) {
        std_uniform_int_distribution_long_long__param_type::constructor_2(
            &raw mut (*this).param_,
            a,
            b,
        );
    }
    pub unsafe fn operator_call_11_class_std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_(
        this: LvalueRef<Self>,
        g: LvalueRef<std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_ >,
    ) -> i64 {
        let this = this.as_ptr() as *mut std_uniform_int_distribution_long_long_;
        let g =  g.as_ptr() as *mut std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_  ;
        return {
            let _param: *const std_uniform_int_distribution_long_long__param_type = &(*this).param_;
            std_uniform_int_distribution_long_long_ :: operator_call_12_class_std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_ ( LvalueRef::bind(&raw mut (   * this   ) ) , LvalueRef ::bind ( g ) , LvalueRef ::bind ( _param ) , )
        };
    }
    pub unsafe fn operator_call_11_class_std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_(
        this: LvalueRef<Self>,
        g: LvalueRef<std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_ >,
    ) -> i64 {
        let this = this.as_ptr() as *mut std_uniform_int_distribution_long_long_;
        let g =  g.as_ptr() as *mut std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_  ;
        return {
            let _param: *const std_uniform_int_distribution_long_long__param_type = &(*this).param_;
            std_uniform_int_distribution_long_long_ :: operator_call_12_class_std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_ ( LvalueRef::bind(&raw mut (   * this   ) ) , LvalueRef ::bind ( g ) , LvalueRef ::bind ( _param ) , )
        };
    }
    pub unsafe fn operator_call_11_class_std_linear_congruential_engine_unsigned_long__48271__0__2147483647_(
        this: LvalueRef<Self>,
        g: LvalueRef<std_linear_congruential_engine_unsigned_long__48271__0__2147483647_>,
    ) -> i64 {
        let this = this.as_ptr() as *mut std_uniform_int_distribution_long_long_;
        let g =
            g.as_ptr() as *mut std_linear_congruential_engine_unsigned_long__48271__0__2147483647_;
        return {
            let _param: *const std_uniform_int_distribution_long_long__param_type = &(*this).param_;
            std_uniform_int_distribution_long_long_ :: operator_call_12_class_std_linear_congruential_engine_unsigned_long__48271__0__2147483647_ ( LvalueRef::bind(&raw mut (   * this   ) ) , LvalueRef ::bind ( g ) , LvalueRef ::bind ( _param ) , )
        };
    }
    pub unsafe fn operator_call_12_class_std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_(
        this: LvalueRef<Self>,
        g: LvalueRef<std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_ >,
        param: LvalueRef<Const<std_uniform_int_distribution_long_long__param_type>>,
    ) -> i64 {
        let this = this.as_ptr() as *mut std_uniform_int_distribution_long_long_;
        let g =  g.as_ptr() as *mut std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_  ;
        let param = param.as_ptr() as *const std_uniform_int_distribution_long_long__param_type;
        let range: u64 =
            (std_uniform_int_distribution_long_long__param_type::b(LvalueRef::bind(
                &raw const (*param),
            )) as u64)
                .wrapping_sub(std_uniform_int_distribution_long_long__param_type::a(
                    LvalueRef::bind(&raw const (*param)),
                ) as u64);
        return ((__random_up_to_7(LvalueRef::bind(g), range)).wrapping_add(
            std_uniform_int_distribution_long_long__param_type::a(LvalueRef::bind(
                &raw const (*param),
            )) as u64,
        )) as i64;
    }
    pub unsafe fn operator_call_12_class_std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_(
        this: LvalueRef<Self>,
        g: LvalueRef<std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_ >,
        param: LvalueRef<Const<std_uniform_int_distribution_long_long__param_type>>,
    ) -> i64 {
        let this = this.as_ptr() as *mut std_uniform_int_distribution_long_long_;
        let g =  g.as_ptr() as *mut std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_  ;
        let param = param.as_ptr() as *const std_uniform_int_distribution_long_long__param_type;
        let range: u64 =
            (std_uniform_int_distribution_long_long__param_type::b(LvalueRef::bind(
                &raw const (*param),
            )) as u64)
                .wrapping_sub(std_uniform_int_distribution_long_long__param_type::a(
                    LvalueRef::bind(&raw const (*param)),
                ) as u64);
        return ((__random_up_to_9(LvalueRef::bind(g), range)).wrapping_add(
            std_uniform_int_distribution_long_long__param_type::a(LvalueRef::bind(
                &raw const (*param),
            )) as u64,
        )) as i64;
    }
    pub unsafe fn operator_call_12_class_std_linear_congruential_engine_unsigned_long__48271__0__2147483647_(
        this: LvalueRef<Self>,
        g: LvalueRef<std_linear_congruential_engine_unsigned_long__48271__0__2147483647_>,
        param: LvalueRef<Const<std_uniform_int_distribution_long_long__param_type>>,
    ) -> i64 {
        let this = this.as_ptr() as *mut std_uniform_int_distribution_long_long_;
        let g =
            g.as_ptr() as *mut std_linear_congruential_engine_unsigned_long__48271__0__2147483647_;
        let param = param.as_ptr() as *const std_uniform_int_distribution_long_long__param_type;
        let range: u64 =
            (std_uniform_int_distribution_long_long__param_type::b(LvalueRef::bind(
                &raw const (*param),
            )) as u64)
                .wrapping_sub(std_uniform_int_distribution_long_long__param_type::a(
                    LvalueRef::bind(&raw const (*param)),
                ) as u64);
        return ((__random_up_to_11(LvalueRef::bind(g), range)).wrapping_add(
            std_uniform_int_distribution_long_long__param_type::a(LvalueRef::bind(
                &raw const (*param),
            )) as u64,
        )) as i64;
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_uniform_int_distribution_unsigned_long__param_type {
    a_: u64,
    b_: u64,
}
impl std_uniform_int_distribution_unsigned_long__param_type {
    pub unsafe fn constructor_2(this: *mut Self, mut a: u64, mut b: u64) {
        (&raw mut (*this).a_).write(a);
        (&raw mut (*this).b_).write(b);
    }
    pub unsafe fn a(this: LvalueRef<Const<Self>>) -> u64 {
        let this = this.as_ptr() as *const std_uniform_int_distribution_unsigned_long__param_type;
        return (*this).a_;
    }
    pub unsafe fn b(this: LvalueRef<Const<Self>>) -> u64 {
        let this = this.as_ptr() as *const std_uniform_int_distribution_unsigned_long__param_type;
        return (*this).b_;
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_uniform_int_distribution_unsigned_long_ {
    param_: std_uniform_int_distribution_unsigned_long__param_type,
}
impl std_uniform_int_distribution_unsigned_long_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        std_uniform_int_distribution_unsigned_long_::constructor_2(this, 0_u64, <u64>::MAX);
    }
    pub unsafe fn constructor_2(this: *mut Self, mut a: u64, mut b: u64) {
        std_uniform_int_distribution_unsigned_long__param_type::constructor_2(
            &raw mut (*this).param_,
            a,
            b,
        );
    }
    pub unsafe fn operator_call_11_class_std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_(
        this: LvalueRef<Self>,
        g: LvalueRef<std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_ >,
    ) -> u64 {
        let this = this.as_ptr() as *mut std_uniform_int_distribution_unsigned_long_;
        let g =  g.as_ptr() as *mut std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_  ;
        return {
            let _param: *const std_uniform_int_distribution_unsigned_long__param_type =
                &(*this).param_;
            std_uniform_int_distribution_unsigned_long_ :: operator_call_12_class_std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_ ( LvalueRef::bind(&raw mut (   * this   ) ) , LvalueRef ::bind ( g ) , LvalueRef ::bind ( _param ) , )
        };
    }
    pub unsafe fn operator_call_11_class_std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_(
        this: LvalueRef<Self>,
        g: LvalueRef<std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_ >,
    ) -> u64 {
        let this = this.as_ptr() as *mut std_uniform_int_distribution_unsigned_long_;
        let g =  g.as_ptr() as *mut std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_  ;
        return {
            let _param: *const std_uniform_int_distribution_unsigned_long__param_type =
                &(*this).param_;
            std_uniform_int_distribution_unsigned_long_ :: operator_call_12_class_std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_ ( LvalueRef::bind(&raw mut (   * this   ) ) , LvalueRef ::bind ( g ) , LvalueRef ::bind ( _param ) , )
        };
    }
    pub unsafe fn operator_call_11_class_std_linear_congruential_engine_unsigned_long__48271__0__2147483647_(
        this: LvalueRef<Self>,
        g: LvalueRef<std_linear_congruential_engine_unsigned_long__48271__0__2147483647_>,
    ) -> u64 {
        let this = this.as_ptr() as *mut std_uniform_int_distribution_unsigned_long_;
        let g =
            g.as_ptr() as *mut std_linear_congruential_engine_unsigned_long__48271__0__2147483647_;
        return {
            let _param: *const std_uniform_int_distribution_unsigned_long__param_type =
                &(*this).param_;
            std_uniform_int_distribution_unsigned_long_ :: operator_call_12_class_std_linear_congruential_engine_unsigned_long__48271__0__2147483647_ ( LvalueRef::bind(&raw mut (   * this   ) ) , LvalueRef ::bind ( g ) , LvalueRef ::bind ( _param ) , )
        };
    }
    pub unsafe fn operator_call_12_class_std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_(
        this: LvalueRef<Self>,
        g: LvalueRef<std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_ >,
        param: LvalueRef<Const<std_uniform_int_distribution_unsigned_long__param_type>>,
    ) -> u64 {
        let this = this.as_ptr() as *mut std_uniform_int_distribution_unsigned_long_;
        let g =  g.as_ptr() as *mut std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_  ;
        let param = param.as_ptr() as *const std_uniform_int_distribution_unsigned_long__param_type;
        let range: u64 = (std_uniform_int_distribution_unsigned_long__param_type::b(
            LvalueRef::bind(&raw const (*param)),
        ) as u64)
            .wrapping_sub(std_uniform_int_distribution_unsigned_long__param_type::a(
                LvalueRef::bind(&raw const (*param)),
            ) as u64);
        return (__random_up_to_6(LvalueRef::bind(g), range)).wrapping_add(
            std_uniform_int_distribution_unsigned_long__param_type::a(LvalueRef::bind(
                &raw const (*param),
            )) as u64,
        ) as u64;
    }
    pub unsafe fn operator_call_12_class_std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_(
        this: LvalueRef<Self>,
        g: LvalueRef<std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_ >,
        param: LvalueRef<Const<std_uniform_int_distribution_unsigned_long__param_type>>,
    ) -> u64 {
        let this = this.as_ptr() as *mut std_uniform_int_distribution_unsigned_long_;
        let g =  g.as_ptr() as *mut std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_  ;
        let param = param.as_ptr() as *const std_uniform_int_distribution_unsigned_long__param_type;
        let range: u64 = (std_uniform_int_distribution_unsigned_long__param_type::b(
            LvalueRef::bind(&raw const (*param)),
        ) as u64)
            .wrapping_sub(std_uniform_int_distribution_unsigned_long__param_type::a(
                LvalueRef::bind(&raw const (*param)),
            ) as u64);
        return (__random_up_to_8(LvalueRef::bind(g), range)).wrapping_add(
            std_uniform_int_distribution_unsigned_long__param_type::a(LvalueRef::bind(
                &raw const (*param),
            )) as u64,
        ) as u64;
    }
    pub unsafe fn operator_call_12_class_std_linear_congruential_engine_unsigned_long__48271__0__2147483647_(
        this: LvalueRef<Self>,
        g: LvalueRef<std_linear_congruential_engine_unsigned_long__48271__0__2147483647_>,
        param: LvalueRef<Const<std_uniform_int_distribution_unsigned_long__param_type>>,
    ) -> u64 {
        let this = this.as_ptr() as *mut std_uniform_int_distribution_unsigned_long_;
        let g =
            g.as_ptr() as *mut std_linear_congruential_engine_unsigned_long__48271__0__2147483647_;
        let param = param.as_ptr() as *const std_uniform_int_distribution_unsigned_long__param_type;
        let range: u64 = (std_uniform_int_distribution_unsigned_long__param_type::b(
            LvalueRef::bind(&raw const (*param)),
        ) as u64)
            .wrapping_sub(std_uniform_int_distribution_unsigned_long__param_type::a(
                LvalueRef::bind(&raw const (*param)),
            ) as u64);
        return (__random_up_to_10(LvalueRef::bind(g), range)).wrapping_add(
            std_uniform_int_distribution_unsigned_long__param_type::a(LvalueRef::bind(
                &raw const (*param),
            )) as u64,
        ) as u64;
    }
}
pub unsafe fn __invoke_12(
    f: LvalueRef<std_uniform_int_distribution_int_>,
    args: LvalueRef<std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_ >,
) -> i32 {
    let f = f.as_ptr() as *mut std_uniform_int_distribution_int_;
    let args =  args.as_ptr() as *mut std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_  ;
    {
        return std_uniform_int_distribution_int_ :: operator_call_11_class_std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_ ( LvalueRef::bind(&raw mut ( * f ) ) , LvalueRef ::bind ( args ) , ) ;
    }
    panic!("ub: non-void function does not return a value")
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_allocator_arg_t {
    __empty: EmptyObject,
}
impl std___cpp2rust_tuple_elements_0__std_reference_wrapper_std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253___ { pub unsafe fn constructor_2_1(this: *mut Self, mut _a0: std___cpp2rust_elements_tag , first: RvalueRef<*mut std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_ >, ) { let first =  first.as_ptr() as *mut *mut std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_  ; _ = <std___cpp2rust_tuple_elements_1_ >::default() ; (&raw mut (*this).element).write(  * first   ); } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tuple_elements_0__std_reference_wrapper_std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253___ { pub __base : EmptyBase< std___cpp2rust_tuple_elements_1_ > , pub element : *mut std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_ , }
impl std___cpp2rust_tuple_elements_0__std_reference_wrapper_std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253___ { pub unsafe fn constructor_7(this: *mut Self, _a0: RvalueRef<std___cpp2rust_tuple_elements_0__std_reference_wrapper_std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253___ >, ) { let _a0 =  _a0.as_ptr() as *mut std___cpp2rust_tuple_elements_0__std_reference_wrapper_std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253___  ; (&raw mut (*this).element).write(( * _a0 ) . element ); } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tuple_elements_1_ {
    __empty: EmptyObject,
}
impl std___cpp2rust_tuple_elements_1_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        _ = <Self as Default>::default();
    }
}
impl Default for std___cpp2rust_tuple_elements_1_ {
    fn default() -> Self {
        unsafe {
            std___cpp2rust_tuple_elements_1_ {
                __empty: EmptyObject::new(),
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_elements_tag {
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_indices_0_ {
    __empty: EmptyObject,
}pub unsafe fn __cpp2rust_element_13 ( elements: LvalueRef<std___cpp2rust_tuple_elements_0__std_reference_wrapper_std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253___ >, ) -> LvalueRef<*mut std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_ >{
    let elements =  elements.as_ptr() as *mut std___cpp2rust_tuple_elements_0__std_reference_wrapper_std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253___  ;
    return LvalueRef::bind(&mut (*elements).element);
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_convert_tag {
    __empty: EmptyObject,
}
impl std_tuple_std_reference_wrapper_std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253___ { pub unsafe fn constructor_3_1(this: *mut Self, values: RvalueRef<*mut std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_ >, ) { let values =  values.as_ptr() as *mut *mut std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_  ; std___cpp2rust_tuple_elements_0__std_reference_wrapper_std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253___::constructor_2_1(&raw mut (*this).__elements, <std___cpp2rust_elements_tag >::default() , RvalueRef::bind(values )) ;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_tuple_std_reference_wrapper_std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253____unusable
{
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Destructible, TriviallyDestructible)]
pub struct std_tuple_std_reference_wrapper_std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253___ { pub __elements : std___cpp2rust_tuple_elements_0__std_reference_wrapper_std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253___ , }
impl std_tuple_std_reference_wrapper_std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253___ { pub unsafe fn constructor_5(this: *mut Self, _a0: RvalueRef<std_tuple_std_reference_wrapper_std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253___ >, ) { let _a0 =  _a0.as_ptr() as *mut std_tuple_std_reference_wrapper_std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253___  ; std___cpp2rust_tuple_elements_0__std_reference_wrapper_std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253___::constructor_7(&raw mut (*this).__elements, RvalueRef::bind(& mut ( * _a0 ) . __elements )) ;
} }pub unsafe fn get_14 ( t: LvalueRef<std_tuple_std_reference_wrapper_std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253___ >, ) -> LvalueRef<*mut std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_ >{
    let t =  t.as_ptr() as *mut std_tuple_std_reference_wrapper_std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253___  ;
    return LvalueRef ::bind (  (__cpp2rust_element_13 ( LvalueRef ::bind ( & mut ( * t ) . __elements ) , ) ).as_ptr() as *mut *mut std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_   ) ;
}
impl std___cpp2rust_bind_std___cpp2rust_deduced__std_uniform_int_distribution_int___std_reference_wrapper_std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253___ { pub unsafe fn constructor_1_1(this: *mut Self, mut _a0: std___cpp2rust_elements_tag , f: RvalueRef<std_uniform_int_distribution_int_ >, bound: RvalueRef<*mut std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_ >, ) { let f =  f.as_ptr() as *mut std_uniform_int_distribution_int_  ; let bound =  bound.as_ptr() as *mut *mut std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_  ; (&raw mut (*this).f_).write(  * f   ); std_tuple_std_reference_wrapper_std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253___::constructor_3_1(&raw mut (*this).bound_, RvalueRef::bind(bound )) ;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(
    Copy,
    Clone,
    VaArg,
    CppRecord,
    Destructible,
    TriviallyDestructible,
    CopyAssignable,
    MoveAssignable,
)]
pub struct std___cpp2rust_bind_std___cpp2rust_deduced__std_uniform_int_distribution_int___std_reference_wrapper_std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253___ { pub __base : EmptyBase< std___cpp2rust_bind_result_std___cpp2rust_deduced__std_uniform_int_distribution_int___void_ > , f_ : std_uniform_int_distribution_int_ , bound_ : std_tuple_std_reference_wrapper_std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253___ , }
impl std___cpp2rust_bind_std___cpp2rust_deduced__std_uniform_int_distribution_int___std_reference_wrapper_std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253___ { pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<std___cpp2rust_bind_std___cpp2rust_deduced__std_uniform_int_distribution_int___std_reference_wrapper_std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253___ >, ) { let _a0 =  _a0.as_ptr() as *mut std___cpp2rust_bind_std___cpp2rust_deduced__std_uniform_int_distribution_int___std_reference_wrapper_std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253___  ; (&raw mut (*this).f_).write(( * _a0 ) . f_ ); std_tuple_std_reference_wrapper_std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253___::constructor_5(&raw mut (*this).bound_, RvalueRef::bind(& mut ( * _a0 ) . bound_ )) ;
} pub unsafe fn operator_call_2 ( this: LvalueRef<Self> , ) -> i32 { let this =  this.as_ptr() as *mut std___cpp2rust_bind_std___cpp2rust_deduced__std_uniform_int_distribution_int___std_reference_wrapper_std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253___  ; return std___cpp2rust_bind_std___cpp2rust_deduced__std_uniform_int_distribution_int___std_reference_wrapper_std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253___::__call_6_class_std___cpp2rust_bind_struct_std___cpp2rust_deduced__class_std_uniform_int_distribution____class_std_reference_wrapper_class_std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253______0 ( LvalueRef ::bind ( & mut ( * this ) ) , <std___cpp2rust_indices_0_ >::default() , ) ;
} unsafe fn __call_6_class_std___cpp2rust_bind_struct_std___cpp2rust_deduced__class_std_uniform_int_distribution____class_std_reference_wrapper_class_std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253______0 ( self_: LvalueRef<std___cpp2rust_bind_std___cpp2rust_deduced__std_uniform_int_distribution_int___std_reference_wrapper_std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253___ >, mut _a1 : std___cpp2rust_indices_0_ , ) -> i32 { let self_ =  self_.as_ptr() as *mut std___cpp2rust_bind_std___cpp2rust_deduced__std_uniform_int_distribution_int___std_reference_wrapper_std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253___  ; let bound : *mut std_tuple_std_reference_wrapper_std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253___ = & mut ( * self_ ) . bound_ ;
;
;
{ return __invoke_12 ( LvalueRef ::bind ( & mut ( * self_ ) . f_ ) , LvalueRef ::bind (  (std___cpp2rust_bound_std_reference_wrapper_std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253____void_::get_1_class_std_reference_wrapper_class_std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253___ ( LvalueRef ::bind (  (get_14 ( LvalueRef ::bind ( bound ) , ) ).as_ptr() as *mut *mut std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_   ) , ) ).as_ptr() as *mut std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_   ) , ) ;
} panic!("ub: non-void function does not return a value") } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_bound_std_reference_wrapper_std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253____result_std_reference_wrapper_std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253___
{
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_bound_std_reference_wrapper_std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253____result_const_std_reference_wrapper_std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253___
{
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_bound_std_reference_wrapper_std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253____result_volatile_std_reference_wrapper_std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253___
{
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_bound_std_reference_wrapper_std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253____result_const_volatile_std_reference_wrapper_std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253___
{
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_bound_std_reference_wrapper_std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253____void_
{
    __empty: EmptyObject,
}
impl std___cpp2rust_bound_std_reference_wrapper_std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253____void_ { pub unsafe fn get_1_class_std_reference_wrapper_class_std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253___ ( bound: LvalueRef<*mut std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_ >, ) -> LvalueRef<std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_ > { let bound =  bound.as_ptr() as *mut *mut std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_  ; return LvalueRef ::bind (    * bound     ) ;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_deduced {
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_bind_result_std___cpp2rust_deduced__std_uniform_int_distribution_int___void_
{
    __empty: EmptyObject,
}
impl std___cpp2rust_bind_std___cpp2rust_deduced__std_uniform_int_distribution_int___std_reference_wrapper_std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253___ { }pub unsafe fn bind_15 ( f: RvalueRef<std_uniform_int_distribution_int_ >, args: RvalueRef<*mut std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_ >, ) -> std___cpp2rust_bind_std___cpp2rust_deduced__std_uniform_int_distribution_int___std_reference_wrapper_std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253___{
    let f = f.as_ptr() as *mut std_uniform_int_distribution_int_;
    let args =  args.as_ptr() as *mut *mut std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_  ;
    return {
        let mut __v: std___cpp2rust_bind_std___cpp2rust_deduced__std_uniform_int_distribution_int___std_reference_wrapper_std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253___  = ZeroInitialization::zero_init();
        std___cpp2rust_bind_std___cpp2rust_deduced__std_uniform_int_distribution_int___std_reference_wrapper_std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253___::constructor_1_1(&raw mut __v, <std___cpp2rust_elements_tag >::default() , RvalueRef::bind(f ), RvalueRef::bind(args )) ;
        __v
    };
}
impl std_seed_seq {
    pub unsafe fn constructor_2_1(
        this: *mut Self,
        values: ParameterObject<CxxInitializerList<i32>>,
    ) {
        let values = values.as_ptr() as *mut CxxInitializerList<i32>;
        std_seed_seq::constructor_3_2(this, (*values).begin(), (*values).end());
    }
}
impl std_seed_seq {
    pub unsafe fn constructor_3_2(this: *mut Self, mut first: *const i32, mut last: *const i32) {
        Constructor::construct(&raw mut (*this).values_, ());
        'loop_: while (first) != (last) {
            'for_body: {
                CxxVector::push_back((&mut (*this).values_).bind_lvalue(), (*first) as u32);
            }
            first.prefix_inc();
        }
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord, Destructible)]
pub struct std_seed_seq {
    values_: CxxVector<u32>,
}
impl std_seed_seq {
    pub unsafe fn constructor_1(this: *mut Self) {
        Constructor::construct(&raw mut (*this).values_, ());
    }
    pub unsafe fn size(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.as_ptr() as *const std_seed_seq;
        return ((*this).values_).size();
    }
    pub unsafe fn generate_8_class___gnu_cxx___normal_iterator_unsigned_int_ptr__class_std_vector_unsigned_int___(
        this: LvalueRef<Self>,
        first: ParameterObject<RandomAccessIterator<u32>>,
        last: ParameterObject<RandomAccessIterator<u32>>,
    ) {
        let first = first.as_ptr() as *mut RandomAccessIterator<u32>;
        let last = last.as_ptr() as *mut RandomAccessIterator<u32>;
        let this = this.as_ptr() as *mut std_seed_seq;
        if Cpp17EqualityComparable::is_equal(
            (first).bind_lvalue_const(),
            (last).bind_lvalue_const(),
        ) {
            return;
        }
        let n: usize = ({
            let mut __r: isize = 0;
            Subtraction::subtraction(
                &raw mut __r,
                (last).bind_lvalue_const(),
                (first).bind_lvalue_const(),
            );
            __r
        }) as usize;
        let s: usize = ((*this).values_).size();
        object!(x, CxxVector<u32>, |x| Constructor::construct(
            x,
            (n, (&mut (2341178251_u32)).bind_lvalue_const())
        ));
        let t: usize = if (n) >= (623_usize) {
            11_usize
        } else {
            if (n) >= (68_usize) {
                7_usize
            } else {
                if (n) >= (39_usize) {
                    5_usize
                } else {
                    if (n) >= (7_usize) {
                        3_usize
                    } else {
                        ((n).wrapping_sub(1_usize)).wrapping_div(2_usize)
                    }
                }
            }
        };
        let p: usize = ((n).wrapping_sub(t)).wrapping_div(2_usize);
        let q: usize = (p).wrapping_add(t);
        let m: usize = if ((s).wrapping_add(1_usize)) > (n) {
            (s).wrapping_add(1_usize)
        } else {
            n
        };
        {
            let mut k: usize = 0_usize;
            'loop_: while (k) < (m) {
                'for_body: {
                    let old: u32 = ((*(x).element((k).wrapping_rem(n)))
                        ^ (*(x).element(((k).wrapping_add(p)).wrapping_rem(n))))
                        ^ (*(x).element(
                            (((k).wrapping_add(n)).wrapping_sub(1_usize)).wrapping_rem(n),
                        ));
                    let r1: u32 = (1664525_u32 as u32).wrapping_mul((old) ^ ((old) >> (27)));
                    let mut r2: u32 = (r1).wrapping_add(((k).wrapping_rem(n)) as u32);
                    if (k) == (0_usize) {
                        r2 = (r1).wrapping_add(s as u32);
                    } else if (k) <= (s) {
                        r2 = (r2)
                            .wrapping_add(*((*this).values_).element((k).wrapping_sub(1_usize)));
                    }
                    match (
                        { r1 },
                        &mut (*(x).element(((k).wrapping_add(p)).wrapping_rem(n))),
                    ) {
                        (__tmp_0, __tmp_1) => {
                            (*__tmp_1) = (*__tmp_1).wrapping_add(__tmp_0);
                        }
                    };
                    match (
                        { r2 },
                        &mut (*(x).element(((k).wrapping_add(q)).wrapping_rem(n))),
                    ) {
                        (__tmp_2, __tmp_3) => {
                            (*__tmp_3) = (*__tmp_3).wrapping_add(__tmp_2);
                        }
                    };
                    (*(x).element((k).wrapping_rem(n))) = r2;
                }
                k.prefix_inc();
            }
        }
        {
            let mut k: usize = m;
            'loop_: while (k) < ((m).wrapping_add(n)) {
                'for_body: {
                    let old: u32 = ((*(x).element((k).wrapping_rem(n)))
                        .wrapping_add(*(x).element(((k).wrapping_add(p)).wrapping_rem(n))))
                    .wrapping_add(
                        *(x).element((((k).wrapping_add(n)).wrapping_sub(1_usize)).wrapping_rem(n)),
                    );
                    let r3: u32 = (1566083941_u32 as u32).wrapping_mul((old) ^ ((old) >> (27)));
                    let r4: u32 = (r3).wrapping_sub(((k).wrapping_rem(n)) as u32);
                    (*(x).element(((k).wrapping_add(p)).wrapping_rem(n))) ^= r3;
                    (*(x).element(((k).wrapping_add(q)).wrapping_rem(n))) ^= r4;
                    (*(x).element((k).wrapping_rem(n))) = r4;
                }
                k.prefix_inc();
            }
        }
        {
            let mut k: usize = 0_usize;
            'loop_: while (k) < (n) {
                'for_body: {
                    (*((Indirection::indirection((first).bind_lvalue_const())).as_ptr()
                        as *mut u32)) = *(x).element(k);
                    PrefixIncrement::prefix_increment((first).bind_lvalue()).as_ptr();
                }
                k.prefix_inc();
            }
        }
    }
}
pub static mut default_seed_19: std::cell::LazyCell<u64> =
    std::cell::LazyCell::new(|| unsafe { 1_u64 });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_linear_congruential_engine_unsigned_long__16807__0__2147483647_ {
    x_: u64,
}
impl std_linear_congruential_engine_unsigned_long__16807__0__2147483647_ {
    pub unsafe fn min() -> u64 {
        return if (0_u64) == (0_u64) { 1 } else { 0 } as u64;
    }
    pub unsafe fn max() -> u64 {
        return (2147483647_u64 as u64).wrapping_sub(1_u64);
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).x_).write(0_u64);
        std_linear_congruential_engine_unsigned_long__16807__0__2147483647_::seed(
            LvalueRef::bind(this),
            1 as u64,
        );
    }
    pub unsafe fn constructor_2(this: *mut Self, mut value: u64) {
        (&raw mut (*this).x_).write(0_u64);
        std_linear_congruential_engine_unsigned_long__16807__0__2147483647_::seed(
            LvalueRef::bind(this),
            value,
        );
    }
    pub unsafe fn seed(this: LvalueRef<Self>, mut value: u64) {
        let this = this.as_ptr()
            as *mut std_linear_congruential_engine_unsigned_long__16807__0__2147483647_;
        (*this).x_ =
            if ((std_linear_congruential_engine_unsigned_long__16807__0__2147483647_::__mod(0_u64))
                == (0_u64))
                && ((std_linear_congruential_engine_unsigned_long__16807__0__2147483647_::__mod(
                    value,
                )) == (0_u64))
            {
                1_u64
            } else {
                std_linear_congruential_engine_unsigned_long__16807__0__2147483647_::__mod(value)
            };
    }
    pub unsafe fn discard(this: LvalueRef<Self>, mut n: u64) {
        let this = this.as_ptr()
            as *mut std_linear_congruential_engine_unsigned_long__16807__0__2147483647_;
        'loop_: while (n) != (0_u64) {
            'for_body: {
                std_linear_congruential_engine_unsigned_long__16807__0__2147483647_::operator_call(
                    LvalueRef::bind(&raw mut (*this)),
                );
            }
            n.prefix_dec();
        }
    }
    pub unsafe fn operator_call(this: LvalueRef<Self>) -> u64 {
        let this = this.as_ptr()
            as *mut std_linear_congruential_engine_unsigned_long__16807__0__2147483647_;
        {
            (*this).x_ = (((((16807_u64 as u128) as u128).wrapping_mul((*this).x_ as u128))
                .wrapping_add(0_u64 as u128))
            .wrapping_rem(
                (if (2147483647_u64) == (0_u64) {
                    1_u64
                } else {
                    2147483647_u64
                }) as u128,
            )) as u64;
        }
        return (*this).x_;
    }
    unsafe fn __mod(mut value: u64) -> u64 {
        return if (2147483647_u64) == (0_u64) {
            value
        } else {
            (value).wrapping_rem(
                (if (2147483647_u64) == (0_u64) {
                    1_u64
                } else {
                    2147483647_u64
                }) as u64,
            )
        };
    }
}
pub static mut default_seed_23: std::cell::LazyCell<u64> =
    std::cell::LazyCell::new(|| unsafe { 1_u64 });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_linear_congruential_engine_unsigned_long__48271__0__2147483647_ {
    x_: u64,
}
impl std_linear_congruential_engine_unsigned_long__48271__0__2147483647_ {
    pub unsafe fn min() -> u64 {
        return if (0_u64) == (0_u64) { 1 } else { 0 } as u64;
    }
    pub unsafe fn max() -> u64 {
        return (2147483647_u64 as u64).wrapping_sub(1_u64);
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).x_).write(0_u64);
        std_linear_congruential_engine_unsigned_long__48271__0__2147483647_::seed(
            LvalueRef::bind(this),
            1 as u64,
        );
    }
    pub unsafe fn constructor_2(this: *mut Self, mut value: u64) {
        (&raw mut (*this).x_).write(0_u64);
        std_linear_congruential_engine_unsigned_long__48271__0__2147483647_::seed(
            LvalueRef::bind(this),
            value,
        );
    }
    pub unsafe fn seed(this: LvalueRef<Self>, mut value: u64) {
        let this = this.as_ptr()
            as *mut std_linear_congruential_engine_unsigned_long__48271__0__2147483647_;
        (*this).x_ =
            if ((std_linear_congruential_engine_unsigned_long__48271__0__2147483647_::__mod(0_u64))
                == (0_u64))
                && ((std_linear_congruential_engine_unsigned_long__48271__0__2147483647_::__mod(
                    value,
                )) == (0_u64))
            {
                1_u64
            } else {
                std_linear_congruential_engine_unsigned_long__48271__0__2147483647_::__mod(value)
            };
    }
    pub unsafe fn discard(this: LvalueRef<Self>, mut n: u64) {
        let this = this.as_ptr()
            as *mut std_linear_congruential_engine_unsigned_long__48271__0__2147483647_;
        'loop_: while (n) != (0_u64) {
            'for_body: {
                std_linear_congruential_engine_unsigned_long__48271__0__2147483647_::operator_call(
                    LvalueRef::bind(&raw mut (*this)),
                );
            }
            n.prefix_dec();
        }
    }
    pub unsafe fn operator_call(this: LvalueRef<Self>) -> u64 {
        let this = this.as_ptr()
            as *mut std_linear_congruential_engine_unsigned_long__48271__0__2147483647_;
        {
            (*this).x_ = (((((48271_u64 as u128) as u128).wrapping_mul((*this).x_ as u128))
                .wrapping_add(0_u64 as u128))
            .wrapping_rem(
                (if (2147483647_u64) == (0_u64) {
                    1_u64
                } else {
                    2147483647_u64
                }) as u128,
            )) as u64;
        }
        return (*this).x_;
    }
    unsafe fn __mod(mut value: u64) -> u64 {
        return if (2147483647_u64) == (0_u64) {
            value
        } else {
            (value).wrapping_rem(
                (if (2147483647_u64) == (0_u64) {
                    1_u64
                } else {
                    2147483647_u64
                }) as u64,
            )
        };
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_linear_congruential_engine_unsigned_int__40014__0__2147483563_ {
    x_: u32,
}
impl std_linear_congruential_engine_unsigned_int__40014__0__2147483563_ {
    pub unsafe fn constructor_2(this: *mut Self, mut value: u32) {
        (&raw mut (*this).x_).write(0_u32);
        std_linear_congruential_engine_unsigned_int__40014__0__2147483563_::seed(
            LvalueRef::bind(this),
            value,
        );
    }
    pub unsafe fn seed(this: LvalueRef<Self>, mut value: u32) {
        let this = this.as_ptr()
            as *mut std_linear_congruential_engine_unsigned_int__40014__0__2147483563_;
        (*this).x_ =
            if ((std_linear_congruential_engine_unsigned_int__40014__0__2147483563_::__mod(0_u32))
                == (0_u32))
                && ((std_linear_congruential_engine_unsigned_int__40014__0__2147483563_::__mod(
                    value,
                )) == (0_u32))
            {
                1_u32
            } else {
                std_linear_congruential_engine_unsigned_int__40014__0__2147483563_::__mod(value)
            };
    }
    pub unsafe fn operator_call(this: LvalueRef<Self>) -> u32 {
        let this = this.as_ptr()
            as *mut std_linear_congruential_engine_unsigned_int__40014__0__2147483563_;
        {
            (*this).x_ = (((((40014_u32 as u128) as u128).wrapping_mul((*this).x_ as u128))
                .wrapping_add(0_u32 as u128))
            .wrapping_rem(
                (if (2147483563_u32) == (0_u32) {
                    1_u32
                } else {
                    2147483563_u32
                }) as u128,
            )) as u32;
        }
        return (*this).x_;
    }
    unsafe fn __mod(mut value: u32) -> u32 {
        return if (2147483563_u32) == (0_u32) {
            value
        } else {
            (value).wrapping_rem(
                (if (2147483563_u32) == (0_u32) {
                    1_u32
                } else {
                    2147483563_u32
                }) as u32,
            )
        };
    }
}
impl std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_ { pub unsafe fn constructor_3_1(this: *mut Self, seq: LvalueRef<std_seed_seq >, ) { let seq =  seq.as_ptr() as *mut std_seed_seq  ; (&raw mut (*this).x_).write([0_u64; 624] ); (&raw mut (*this).next_).write(0_usize ); std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_::seed_7_class_std_seed_seq_void ( LvalueRef::bind(this ) , LvalueRef ::bind ( seq ) , ) ;
} }
pub static mut default_seed_41: std::cell::LazyCell<u64> =
    std::cell::LazyCell::new(|| unsafe { 5489_u64 });
pub unsafe fn operator_eq_42(
    a: LvalueRef<Const<std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_ >>,
    b: LvalueRef<Const<std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_ >>,
) -> bool {
    let a =  a.as_ptr() as *const std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_  ;
    let b =  b.as_ptr() as *const std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_  ;
    {
        let mut i: usize = 0_usize;
        'loop_: while (i) < (624_u64 as usize) {
            'for_body: {
                if ((*a).x_[i]) != ((*b).x_[i]) {
                    return false;
                }
            }
            i.prefix_inc();
        }
    }
    return ((*a).next_) == ((*b).next_);
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_
{
    x_: [u64; 624],
    next_: usize,
}
impl std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_ { pub unsafe fn min ( ) -> u64 { return 0_u64 ;
} pub unsafe fn max ( ) -> u64 { return   ( ! 0_u64 ) >> (   (   (64 as i32 ) as u64   ) . wrapping_sub (   32_u64 as u64   )   )   ;
} pub unsafe fn constructor_1(this: *mut Self, ) { (&raw mut (*this).x_).write([0_u64; 624] ); (&raw mut (*this).next_).write(0_usize ); std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_::seed ( LvalueRef::bind(this ) ,  5489 as u64   , ) ;
} pub unsafe fn constructor_2(this: *mut Self, mut value: u64 , ) { (&raw mut (*this).x_).write([0_u64; 624] ); (&raw mut (*this).next_).write(0_usize ); std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_::seed ( LvalueRef::bind(this ) , value , ) ;
} pub unsafe fn seed ( this: LvalueRef<Self> , mut value : u64 , ) { let this =  this.as_ptr() as *mut std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_  ; ( * this ) . x_ [ ( 0 ) as usize ] =   ( value ) & ( std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_::max ( ) )   ;
{ let mut i : usize = 1_usize ;
;
;
'loop_: while   ( i ) < (   624_u64 as usize   )   { 'for_body: { let x : u64 = ( * this ) . x_ [   ( i ) . wrapping_sub ( 1_usize )   ] ;
;
;
( * this ) . x_ [   i   ] =   (   ( (   1812433253_u64 as u64   ) . wrapping_mul (     ( x ) ^ (     ( x ) >> (   (   32_u64 as u64   ) . wrapping_sub ( 2_u64 )   )     )     ) ) . wrapping_add (   i as u64   )   ) & ( std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_::max ( ) )   ;
} i .prefix_inc() ;
} } ( * this ) . next_ =   624_u64 as usize   ;
} pub unsafe fn discard ( this: LvalueRef<Self> , mut n : u64 , ) { let this =  this.as_ptr() as *mut std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_  ; 'loop_: while   ( n ) != ( 0_u64 )   { 'for_body: { std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_ :: operator_call ( LvalueRef::bind(&raw mut (   * this   ) ) , ) ;
} n .prefix_dec() ;
} } pub unsafe fn operator_call ( this: LvalueRef<Self> , ) -> u64 { let this =  this.as_ptr() as *mut std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_  ; if   ( ( * this ) . next_ ) >= (   624_u64 as usize   )   { std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_::__generate ( LvalueRef::bind(this ) , ) ;
} let mut z : u64 = ( * this ) . x_ [   ( * this ) . next_   ] ;
;
;
( * this ) . next_ .prefix_inc() ;
z ^=   (     ( z ) >> ( 11_u64 )     ) & ( 4294967295_u64 )   ;
z ^=   (     ( z ) << ( 7_u64 )     ) & ( 2636928640_u64 )   ;
z ^=   (     ( z ) << ( 15_u64 )     ) & ( 4022730752_u64 )   ;
z ^=   ( z ) >> ( 18_u64 )   ;
return z ;
} unsafe fn __generate ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_  ; let lower : u64 = (   (   ( 1_u64 ) << ( 31_u64 )   ) as u64   ) . wrapping_sub ( 1_u64 ) ;
;
;
{ let mut i : usize = 0_usize ;
;
;
'loop_: while   ( i ) < (   624_u64 as usize   )   { 'for_body: { let y : u64 =   (     ( ( * this ) . x_ [   i   ] ) & ( ! lower )     ) | (     ( ( * this ) . x_ [ ( (   ( ( i ) . wrapping_add ( 1_usize ) ) as u64   ) . wrapping_rem (   624_u64 as u64   ) ) as usize ] ) & ( lower )     )   ;
;
;
( * this ) . x_ [   i   ] =   (   ( ( * this ) . x_ [ ( (   (   i as u64   ) . wrapping_add (   397_u64 as u64   )   ) . wrapping_rem (   624_u64 as u64   ) ) as usize ] ) ^ (     ( y ) >> ( 1 )     )   ) ^ (   if   (     ( y ) & ( 1_u64 )     ) != ( 0_u64 )   { 2567483615_u64 } else { 0_u64 }   )   ;
} i .prefix_inc() ;
} } ( * this ) . next_ = 0_usize ;
} pub unsafe fn seed_7_class_std_seed_seq_void ( this: LvalueRef<Self> , seq: LvalueRef<std_seed_seq >, ) { let this =  this.as_ptr() as *mut std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_  ; let seq =  seq.as_ptr() as *mut std_seed_seq  ; let words : usize =   (   ( (   32_u64 as u64   ) . wrapping_add ( 31_u64 ) ) as u64   ) . wrapping_div ( 32_u64 ) as usize   ;
;
;
object!(values,  CxxVector<u32>  , |values| Constructor::construct( values , (   (   624_u64 as u64   ) . wrapping_mul (   words as u64   ) as usize    ,)) ); ;
;
{ temporary!(__tmp_4: RandomAccessIterator<u32> = ZeroInitialization::zero_init());temporary!(__tmp_5: RandomAccessIterator<u32> = ZeroInitialization::zero_init());  { let __object = &raw mut ( * seq ) ; temporary!(__tmp_4 = (values ).begin() ); temporary!(__tmp_5 = (values ).end() ); std_seed_seq::generate_8_class___gnu_cxx___normal_iterator_unsigned_int_ptr__class_std_vector_unsigned_int___ ( LvalueRef::bind(__object) , ParameterObject::bind(& mut __tmp_4) , ParameterObject::bind(& mut __tmp_5) , ) }   } ;
let mut zero : bool = true ;
;
;
{ let mut i : usize = 0_usize ;
;
;
'loop_: while   ( i ) < (   624_u64 as usize   )   { 'for_body: { let mut sum : u64 = 0_u64 ;
;
;
{ let mut j : usize = words ;
;
;
'loop_: while   ( j .postfix_dec() ) > ( 0_usize )   { sum = (   (   ( sum ) << ( 16 )   ) << ( 16 )   ) . wrapping_add (   (  *(values ).element( ( ( i ) . wrapping_mul ( words ) ) . wrapping_add ( j )  )  ) as u64   ) ;
;
} } ( * this ) . x_ [   i   ] =   ( sum ) & ( std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_::max ( ) )   ;
if if   ( i ) == ( 0_usize )   {   (     ( ( * this ) . x_ [ ( 0 ) as usize ] ) >> ( 31_u64 )     ) != ( 0_u64 )   } else {   ( ( * this ) . x_ [   i   ] ) != ( 0_u64 )   } { zero = false ;
} } i .prefix_inc() ;
} } if zero { ( * this ) . x_ [ ( 0 ) as usize ] =   ( 1_u64 ) << (   (   32_u64 as u64   ) . wrapping_sub ( 1_u64 )   )   ;
} ( * this ) . next_ =   624_u64 as usize   ;
} }
pub static mut default_seed_56: std::cell::LazyCell<u64> =
    std::cell::LazyCell::new(|| unsafe { 5489_u64 });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_
{
    x_: [u64; 312],
    next_: usize,
}
impl std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_ { pub unsafe fn min ( ) -> u64 { return 0_u64 ;
} pub unsafe fn max ( ) -> u64 { return   ( ! 0_u64 ) >> (   (   (64 as i32 ) as u64   ) . wrapping_sub (   64_u64 as u64   )   )   ;
} pub unsafe fn constructor_1(this: *mut Self, ) { (&raw mut (*this).x_).write([0_u64; 312] ); (&raw mut (*this).next_).write(0_usize ); std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_::seed ( LvalueRef::bind(this ) ,  5489 as u64   , ) ;
} pub unsafe fn constructor_2(this: *mut Self, mut value: u64 , ) { (&raw mut (*this).x_).write([0_u64; 312] ); (&raw mut (*this).next_).write(0_usize ); std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_::seed ( LvalueRef::bind(this ) , value , ) ;
} pub unsafe fn seed ( this: LvalueRef<Self> , mut value : u64 , ) { let this =  this.as_ptr() as *mut std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_  ; ( * this ) . x_ [ ( 0 ) as usize ] =   ( value ) & ( std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_::max ( ) )   ;
{ let mut i : usize = 1_usize ;
;
;
'loop_: while   ( i ) < (   312_u64 as usize   )   { 'for_body: { let x : u64 = ( * this ) . x_ [   ( i ) . wrapping_sub ( 1_usize )   ] ;
;
;
( * this ) . x_ [   i   ] =   (   ( (   6364136223846793005_u64 as u64   ) . wrapping_mul (     ( x ) ^ (     ( x ) >> (   (   64_u64 as u64   ) . wrapping_sub ( 2_u64 )   )     )     ) ) . wrapping_add (   i as u64   )   ) & ( std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_::max ( ) )   ;
} i .prefix_inc() ;
} } ( * this ) . next_ =   312_u64 as usize   ;
} pub unsafe fn discard ( this: LvalueRef<Self> , mut n : u64 , ) { let this =  this.as_ptr() as *mut std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_  ; 'loop_: while   ( n ) != ( 0_u64 )   { 'for_body: { std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_ :: operator_call ( LvalueRef::bind(&raw mut (   * this   ) ) , ) ;
} n .prefix_dec() ;
} } pub unsafe fn operator_call ( this: LvalueRef<Self> , ) -> u64 { let this =  this.as_ptr() as *mut std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_  ; if   ( ( * this ) . next_ ) >= (   312_u64 as usize   )   { std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_::__generate ( LvalueRef::bind(this ) , ) ;
} let mut z : u64 = ( * this ) . x_ [   ( * this ) . next_   ] ;
;
;
( * this ) . next_ .prefix_inc() ;
z ^=   (     ( z ) >> ( 29_u64 )     ) & ( 6148914691236517205_u64 )   ;
z ^=   (     ( z ) << ( 17_u64 )     ) & ( 8202884508482404352_u64 )   ;
z ^=   (     ( z ) << ( 37_u64 )     ) & ( 18444473444759240704_u64 )   ;
z ^=   ( z ) >> ( 43_u64 )   ;
return z ;
} unsafe fn __generate ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_  ; let lower : u64 = (   (   ( 1_u64 ) << ( 31_u64 )   ) as u64   ) . wrapping_sub ( 1_u64 ) ;
;
;
{ let mut i : usize = 0_usize ;
;
;
'loop_: while   ( i ) < (   312_u64 as usize   )   { 'for_body: { let y : u64 =   (     ( ( * this ) . x_ [   i   ] ) & ( ! lower )     ) | (     ( ( * this ) . x_ [ ( (   ( ( i ) . wrapping_add ( 1_usize ) ) as u64   ) . wrapping_rem (   312_u64 as u64   ) ) as usize ] ) & ( lower )     )   ;
;
;
( * this ) . x_ [   i   ] =   (   ( ( * this ) . x_ [ ( (   (   i as u64   ) . wrapping_add (   156_u64 as u64   )   ) . wrapping_rem (   312_u64 as u64   ) ) as usize ] ) ^ (     ( y ) >> ( 1 )     )   ) ^ (   if   (     ( y ) & ( 1_u64 )     ) != ( 0_u64 )   { 13043109905998158313_u64 } else { 0_u64 }   )   ;
} i .prefix_inc() ;
} } ( * this ) . next_ = 0_usize ;
} }
pub static mut default_seed_60: std::cell::LazyCell<u32> =
    std::cell::LazyCell::new(|| unsafe { 19780503_u32 });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_subtract_with_carry_engine_unsigned_long__24__10__24_ {
    x_: [u64; 24],
    carry_: u64,
    next_: usize,
}
impl std_subtract_with_carry_engine_unsigned_long__24__10__24_ {
    pub unsafe fn min() -> u64 {
        return 0_u64;
    }
    pub unsafe fn max() -> u64 {
        return (((1_u64) << (24_u64)) as u64).wrapping_sub(1_u64);
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).x_).write([0_u64; 24]);
        (&raw mut (*this).carry_).write(0_u64);
        (&raw mut (*this).next_).write(0_usize);
        std_subtract_with_carry_engine_unsigned_long__24__10__24_::seed(
            LvalueRef::bind(this),
            0_u64,
        );
    }
    pub unsafe fn constructor_2(this: *mut Self, mut value: u64) {
        (&raw mut (*this).x_).write([0_u64; 24]);
        (&raw mut (*this).carry_).write(0_u64);
        (&raw mut (*this).next_).write(0_usize);
        std_subtract_with_carry_engine_unsigned_long__24__10__24_::seed(
            LvalueRef::bind(this),
            value,
        );
    }
    pub unsafe fn seed(this: LvalueRef<Self>, mut value: u64) {
        let this = this.as_ptr() as *mut std_subtract_with_carry_engine_unsigned_long__24__10__24_;
        object!(
            values,
            std_linear_congruential_engine_unsigned_int__40014__0__2147483563_::constructor_2(
                if (value) == (0_u64) {
                    19780503 as u32
                } else {
                    ((value).wrapping_rem(2147483563_u64)) as u32
                }
            )
        );
        {
            let mut i: usize = 0_usize;
            'loop_: while (i) < (24_u64 as usize) {
                'for_body: {
                    let mut sum: u64 = 0_u64;
                    {
                        let mut j: usize = 0_usize;
                        'loop_: while (j)
                            < ((((24_u64 as u64).wrapping_add(31_u64)) as u64).wrapping_div(32_u64)
                                as usize)
                        {
                            'for_body: {
                                sum = ( sum ) . wrapping_add (   (   std_linear_congruential_engine_unsigned_int__40014__0__2147483563_ :: operator_call ( LvalueRef::bind(&raw mut values ) , ) as u64   ) << (   ( 32_usize ) . wrapping_mul ( j )   )   ) ;
                            }
                            j.prefix_inc();
                        }
                    }
                    (*this).x_[i] =
                        (sum) & (std_subtract_with_carry_engine_unsigned_long__24__10__24_::max());
                }
                i.prefix_inc();
            }
        }
        (*this).carry_ = if ((*this).x_[((24_u64 as u64).wrapping_sub(1_u64)) as usize]) == (0_u64)
        {
            1
        } else {
            0
        } as u64;
        (*this).next_ = 0_usize;
    }
    pub unsafe fn discard(this: LvalueRef<Self>, mut n: u64) {
        let this = this.as_ptr() as *mut std_subtract_with_carry_engine_unsigned_long__24__10__24_;
        'loop_: while (n) != (0_u64) {
            'for_body: {
                std_subtract_with_carry_engine_unsigned_long__24__10__24_::operator_call(
                    LvalueRef::bind(&raw mut (*this)),
                );
            }
            n.prefix_dec();
        }
    }
    pub unsafe fn operator_call(this: LvalueRef<Self>) -> u64 {
        let this = this.as_ptr() as *mut std_subtract_with_carry_engine_unsigned_long__24__10__24_;
        let a: u64 = (*this).x_[(if ((*this).next_) >= (10_u64 as usize) {
            ((*this).next_ as u64).wrapping_sub(10_u64 as u64)
        } else {
            (((*this).next_ as u64).wrapping_add(24_u64 as u64)).wrapping_sub(10_u64 as u64)
        }) as usize];
        let b: u64 = ((*this).x_[(*this).next_]).wrapping_add((*this).carry_);
        (*this).carry_ = if (a) >= (b) { 0 } else { 1 } as u64;
        let result: u64 = ((a).wrapping_sub(b))
            & (std_subtract_with_carry_engine_unsigned_long__24__10__24_::max());
        (*this).x_[(*this).next_] = result;
        (*this).next_ = if (((*this).next_).wrapping_add(1_usize)) == (24_u64 as usize) {
            0_usize
        } else {
            ((*this).next_).wrapping_add(1_usize)
        };
        return result;
    }
}
pub static mut default_seed_64: std::cell::LazyCell<u32> =
    std::cell::LazyCell::new(|| unsafe { 19780503_u32 });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_subtract_with_carry_engine_unsigned_long__48__5__12_ {
    x_: [u64; 12],
    carry_: u64,
    next_: usize,
}
impl std_subtract_with_carry_engine_unsigned_long__48__5__12_ {
    pub unsafe fn min() -> u64 {
        return 0_u64;
    }
    pub unsafe fn max() -> u64 {
        return (((1_u64) << (48_u64)) as u64).wrapping_sub(1_u64);
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).x_).write([0_u64; 12]);
        (&raw mut (*this).carry_).write(0_u64);
        (&raw mut (*this).next_).write(0_usize);
        std_subtract_with_carry_engine_unsigned_long__48__5__12_::seed(
            LvalueRef::bind(this),
            0_u64,
        );
    }
    pub unsafe fn constructor_2(this: *mut Self, mut value: u64) {
        (&raw mut (*this).x_).write([0_u64; 12]);
        (&raw mut (*this).carry_).write(0_u64);
        (&raw mut (*this).next_).write(0_usize);
        std_subtract_with_carry_engine_unsigned_long__48__5__12_::seed(
            LvalueRef::bind(this),
            value,
        );
    }
    pub unsafe fn seed(this: LvalueRef<Self>, mut value: u64) {
        let this = this.as_ptr() as *mut std_subtract_with_carry_engine_unsigned_long__48__5__12_;
        object!(
            values,
            std_linear_congruential_engine_unsigned_int__40014__0__2147483563_::constructor_2(
                if (value) == (0_u64) {
                    19780503 as u32
                } else {
                    ((value).wrapping_rem(2147483563_u64)) as u32
                }
            )
        );
        {
            let mut i: usize = 0_usize;
            'loop_: while (i) < (12_u64 as usize) {
                'for_body: {
                    let mut sum: u64 = 0_u64;
                    {
                        let mut j: usize = 0_usize;
                        'loop_: while (j)
                            < ((((48_u64 as u64).wrapping_add(31_u64)) as u64).wrapping_div(32_u64)
                                as usize)
                        {
                            'for_body: {
                                sum = ( sum ) . wrapping_add (   (   std_linear_congruential_engine_unsigned_int__40014__0__2147483563_ :: operator_call ( LvalueRef::bind(&raw mut values ) , ) as u64   ) << (   ( 32_usize ) . wrapping_mul ( j )   )   ) ;
                            }
                            j.prefix_inc();
                        }
                    }
                    (*this).x_[i] =
                        (sum) & (std_subtract_with_carry_engine_unsigned_long__48__5__12_::max());
                }
                i.prefix_inc();
            }
        }
        (*this).carry_ = if ((*this).x_[((12_u64 as u64).wrapping_sub(1_u64)) as usize]) == (0_u64)
        {
            1
        } else {
            0
        } as u64;
        (*this).next_ = 0_usize;
    }
    pub unsafe fn discard(this: LvalueRef<Self>, mut n: u64) {
        let this = this.as_ptr() as *mut std_subtract_with_carry_engine_unsigned_long__48__5__12_;
        'loop_: while (n) != (0_u64) {
            'for_body: {
                std_subtract_with_carry_engine_unsigned_long__48__5__12_::operator_call(
                    LvalueRef::bind(&raw mut (*this)),
                );
            }
            n.prefix_dec();
        }
    }
    pub unsafe fn operator_call(this: LvalueRef<Self>) -> u64 {
        let this = this.as_ptr() as *mut std_subtract_with_carry_engine_unsigned_long__48__5__12_;
        let a: u64 = (*this).x_[(if ((*this).next_) >= (5_u64 as usize) {
            ((*this).next_ as u64).wrapping_sub(5_u64 as u64)
        } else {
            (((*this).next_ as u64).wrapping_add(12_u64 as u64)).wrapping_sub(5_u64 as u64)
        }) as usize];
        let b: u64 = ((*this).x_[(*this).next_]).wrapping_add((*this).carry_);
        (*this).carry_ = if (a) >= (b) { 0 } else { 1 } as u64;
        let result: u64 = ((a).wrapping_sub(b))
            & (std_subtract_with_carry_engine_unsigned_long__48__5__12_::max());
        (*this).x_[(*this).next_] = result;
        (*this).next_ = if (((*this).next_).wrapping_add(1_usize)) == (12_u64 as usize) {
            0_usize
        } else {
            ((*this).next_).wrapping_add(1_usize)
        };
        return result;
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_discard_block_engine_std_subtract_with_carry_engine_unsigned_long__24__10__24___223__23_
{
    engine_: std_subtract_with_carry_engine_unsigned_long__24__10__24_,
    used_: usize,
}
impl std_discard_block_engine_std_subtract_with_carry_engine_unsigned_long__24__10__24___223__23_ {
    pub unsafe fn min() -> u64 {
        return std_subtract_with_carry_engine_unsigned_long__24__10__24_::min();
    }
    pub unsafe fn max() -> u64 {
        return std_subtract_with_carry_engine_unsigned_long__24__10__24_::max();
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        std_subtract_with_carry_engine_unsigned_long__24__10__24_::constructor_1(
            &raw mut (*this).engine_,
        );
        (&raw mut (*this).used_).write(0_usize);
    }
    pub unsafe fn constructor_3(this: *mut Self, mut value: u64) {
        std_subtract_with_carry_engine_unsigned_long__24__10__24_::constructor_2(
            &raw mut (*this).engine_,
            value,
        );
        (&raw mut (*this).used_).write(0_usize);
    }
    pub unsafe fn discard(this: LvalueRef<Self>, mut n: u64) {
        let this =  this.as_ptr() as *mut std_discard_block_engine_std_subtract_with_carry_engine_unsigned_long__24__10__24___223__23_  ;
        'loop_: while (n) != (0_u64) {
            'for_body: {
                std_discard_block_engine_std_subtract_with_carry_engine_unsigned_long__24__10__24___223__23_ :: operator_call ( LvalueRef::bind(&raw mut (   * this   ) ) , ) ;
            }
            n.prefix_dec();
        }
    }
    pub unsafe fn operator_call(this: LvalueRef<Self>) -> u64 {
        let this =  this.as_ptr() as *mut std_discard_block_engine_std_subtract_with_carry_engine_unsigned_long__24__10__24___223__23_  ;
        if ((*this).used_) >= (23_u64 as usize) {
            {
                let _n: u64 = (223_u64 as u64).wrapping_sub((*this).used_ as u64);
                std_subtract_with_carry_engine_unsigned_long__24__10__24_::discard(
                    LvalueRef::bind(&raw mut (*this).engine_),
                    _n,
                )
            };
            (*this).used_ = 0_usize;
        }
        (*this).used_.prefix_inc();
        return std_subtract_with_carry_engine_unsigned_long__24__10__24_::operator_call(
            LvalueRef::bind(&raw mut (*this).engine_),
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_discard_block_engine_std_subtract_with_carry_engine_unsigned_long__48__5__12___389__11_
{
    engine_: std_subtract_with_carry_engine_unsigned_long__48__5__12_,
    used_: usize,
}
impl std_discard_block_engine_std_subtract_with_carry_engine_unsigned_long__48__5__12___389__11_ {
    pub unsafe fn min() -> u64 {
        return std_subtract_with_carry_engine_unsigned_long__48__5__12_::min();
    }
    pub unsafe fn max() -> u64 {
        return std_subtract_with_carry_engine_unsigned_long__48__5__12_::max();
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        std_subtract_with_carry_engine_unsigned_long__48__5__12_::constructor_1(
            &raw mut (*this).engine_,
        );
        (&raw mut (*this).used_).write(0_usize);
    }
    pub unsafe fn constructor_3(this: *mut Self, mut value: u64) {
        std_subtract_with_carry_engine_unsigned_long__48__5__12_::constructor_2(
            &raw mut (*this).engine_,
            value,
        );
        (&raw mut (*this).used_).write(0_usize);
    }
    pub unsafe fn discard(this: LvalueRef<Self>, mut n: u64) {
        let this =  this.as_ptr() as *mut std_discard_block_engine_std_subtract_with_carry_engine_unsigned_long__48__5__12___389__11_  ;
        'loop_: while (n) != (0_u64) {
            'for_body: {
                std_discard_block_engine_std_subtract_with_carry_engine_unsigned_long__48__5__12___389__11_ :: operator_call ( LvalueRef::bind(&raw mut (   * this   ) ) , ) ;
            }
            n.prefix_dec();
        }
    }
    pub unsafe fn operator_call(this: LvalueRef<Self>) -> u64 {
        let this =  this.as_ptr() as *mut std_discard_block_engine_std_subtract_with_carry_engine_unsigned_long__48__5__12___389__11_  ;
        if ((*this).used_) >= (11_u64 as usize) {
            {
                let _n: u64 = (389_u64 as u64).wrapping_sub((*this).used_ as u64);
                std_subtract_with_carry_engine_unsigned_long__48__5__12_::discard(
                    LvalueRef::bind(&raw mut (*this).engine_),
                    _n,
                )
            };
            (*this).used_ = 0_usize;
        }
        (*this).used_.prefix_inc();
        return std_subtract_with_carry_engine_unsigned_long__48__5__12_::operator_call(
            LvalueRef::bind(&raw mut (*this).engine_),
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_shuffle_order_engine_std_linear_congruential_engine_unsigned_long__16807__0__2147483647___256_
{
    engine_: std_linear_congruential_engine_unsigned_long__16807__0__2147483647_,
    values_: [u64; 256],
    y_: u64,
}
impl std_shuffle_order_engine_std_linear_congruential_engine_unsigned_long__16807__0__2147483647___256_ { pub unsafe fn min ( ) -> u64 { return std_linear_congruential_engine_unsigned_long__16807__0__2147483647_::min ( ) ;
} pub unsafe fn max ( ) -> u64 { return std_linear_congruential_engine_unsigned_long__16807__0__2147483647_::max ( ) ;
} pub unsafe fn constructor_1(this: *mut Self, ) { std_linear_congruential_engine_unsigned_long__16807__0__2147483647_::constructor_1(&raw mut (*this).engine_) ;
(&raw mut (*this).values_).write([0_u64; 256] ); (&raw mut (*this).y_).write(0_u64 ); std_shuffle_order_engine_std_linear_congruential_engine_unsigned_long__16807__0__2147483647___256_::__initialize ( LvalueRef::bind(this ) , ) ;
} pub unsafe fn constructor_3(this: *mut Self, mut value: u64 , ) { std_linear_congruential_engine_unsigned_long__16807__0__2147483647_::constructor_2(&raw mut (*this).engine_, value ) ;
(&raw mut (*this).values_).write([0_u64; 256] ); (&raw mut (*this).y_).write(0_u64 ); std_shuffle_order_engine_std_linear_congruential_engine_unsigned_long__16807__0__2147483647___256_::__initialize ( LvalueRef::bind(this ) , ) ;
} pub unsafe fn discard ( this: LvalueRef<Self> , mut n : u64 , ) { let this =  this.as_ptr() as *mut std_shuffle_order_engine_std_linear_congruential_engine_unsigned_long__16807__0__2147483647___256_  ; 'loop_: while   ( n ) != ( 0_u64 )   { 'for_body: { std_shuffle_order_engine_std_linear_congruential_engine_unsigned_long__16807__0__2147483647___256_ :: operator_call ( LvalueRef::bind(&raw mut (   * this   ) ) , ) ;
} n .prefix_dec() ;
} } pub unsafe fn operator_call ( this: LvalueRef<Self> , ) -> u64 { let this =  this.as_ptr() as *mut std_shuffle_order_engine_std_linear_congruential_engine_unsigned_long__16807__0__2147483647___256_  ; let j : usize =   (   (   256_u64 as f64   ) * (     (   ( ( ( * this ) . y_ ) . wrapping_sub (   std_shuffle_order_engine_std_linear_congruential_engine_unsigned_long__16807__0__2147483647___256_::min ( ) as u64   ) ) as f64   ) / (     (   ( (   std_shuffle_order_engine_std_linear_congruential_engine_unsigned_long__16807__0__2147483647___256_::max ( ) as u64   ) . wrapping_sub (   std_shuffle_order_engine_std_linear_congruential_engine_unsigned_long__16807__0__2147483647___256_::min ( ) as u64   ) ) as f64   ) + ( 1_f64 )     )     )   ) as usize   ;
;
;
( * this ) . y_ = ( * this ) . values_ [   j   ] ;
( * this ) . values_ [   j   ] = std_linear_congruential_engine_unsigned_long__16807__0__2147483647_ :: operator_call ( LvalueRef::bind(&raw mut ( * this ) . engine_ ) , ) ;
return ( * this ) . y_ ;
} unsafe fn __initialize ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut std_shuffle_order_engine_std_linear_congruential_engine_unsigned_long__16807__0__2147483647___256_  ; { let mut i : usize = 0_usize ;
;
;
'loop_: while   ( i ) < (   256_u64 as usize   )   { 'for_body: { ( * this ) . values_ [   i   ] = std_linear_congruential_engine_unsigned_long__16807__0__2147483647_ :: operator_call ( LvalueRef::bind(&raw mut ( * this ) . engine_ ) , ) ;
} i .prefix_inc() ;
} } ( * this ) . y_ = std_linear_congruential_engine_unsigned_long__16807__0__2147483647_ :: operator_call ( LvalueRef::bind(&raw mut ( * this ) . engine_ ) , ) ;
} }
#[repr(C)]
#[derive(TypeTraits, Copy, Clone, CppRecord, Destructible, TriviallyDestructible)]
pub struct std_random_device {
    __empty: EmptyObject,
}
impl std_random_device {
    pub unsafe fn constructor_1(this: *mut Self) {
        _ = <Self as Default>::default();
    }
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<Vec<libc::c_char>>>) {
        let _a0 = _a0.as_ptr() as *const Vec<libc::c_char>;
    }
    pub unsafe fn min() -> u32 {
        return 0_u32;
    }
    pub unsafe fn max() -> u32 {
        return 4294967295_u32;
    }
    pub unsafe fn entropy(this: LvalueRef<Const<Self>>) -> f64 {
        let this = this.as_ptr() as *const std_random_device;
        return 32_f64;
    }
    pub unsafe fn operator_call(this: LvalueRef<Self>) -> u32 {
        let this = this.as_ptr() as *mut std_random_device;
        let mut value: u32 = 0_u32;
        let mut file: *mut ::libc::FILE = libc::fopen(c"/dev/urandom".as_ptr(), c"rb".as_ptr());
        if !((file).is_null()) {
            {
                let mut i: i32 = 0;
                'loop_: while (i) < (4) {
                    'for_body: {
                        value = ((value) << (8)) | (((libc::fgetc(file)) & (255)) as u32);
                    }
                    i.prefix_inc();
                }
            }
            libc::fclose(file);
        }
        return value;
    }
}
impl Default for std_random_device {
    fn default() -> Self {
        unsafe {
            std_random_device {
                __empty: EmptyObject::new(),
            }
        }
    }
}
pub unsafe fn generate_canonical_70(
    g: LvalueRef<std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_ >,
) -> f64 {
    let g =  g.as_ptr() as *mut std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_  ;
    let digits: usize = (53 as i32) as usize;
    let bits: usize = if (digits) < (53_u64 as usize) {
        digits as u64
    } else {
        53_u64
    } as usize;
    let range : f64 =   ( (   (   std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_::max ( ) as f64   ) - (   std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_::min ( ) as f64   )   ) + ( 1_f64 ) ) as f64   ;
    let range_bits : usize =   ( (  (   (   std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_::max ( ) as f64   ) - (   std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_::min ( ) as f64   )   ) + ( 1_f64 )   ).log2() ) as usize   ;
    let mut count: usize =
        (((bits).wrapping_add(range_bits)).wrapping_sub(1_usize)).wrapping_div(range_bits);
    count = if (count) < (1_usize) { 1_usize } else { count };
    let mut sum: f64 = 0_f64;
    let mut scale: f64 = 1_f64;
    {
        let mut i: usize = 0_usize;
        'loop_: while (i) < (count) {
            'for_body: {
                sum +=   (   ( ( std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_ :: operator_call ( LvalueRef::bind(&raw mut ( * g ) ) , ) ) . wrapping_sub (   std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_::min ( ) as u64   ) ) as f64   ) * ( scale )   ;
                scale *= range;
            }
            i.prefix_inc();
        }
    }
    let result: f64 = (sum) / (scale);
    if (result) >= (1_f64) {
        return libcc2rs::math::nextafter(1_f64, 0_f64);
    }
    return result;
}
pub unsafe fn generate_canonical_71(
    g: LvalueRef<std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_ >,
) -> f32 {
    let g =  g.as_ptr() as *mut std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_  ;
    let digits: usize = (24 as i32) as usize;
    let bits: usize = if (digits) < (24_u64 as usize) {
        digits as u64
    } else {
        24_u64
    } as usize;
    let range : f32 =   (   (   (   std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_::max ( ) as f64   ) - (   std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_::min ( ) as f64   )   ) + ( 1_f64 )   ) as f32   ;
    let range_bits : usize =   ( (  (   (   std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_::max ( ) as f64   ) - (   std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_::min ( ) as f64   )   ) + ( 1_f64 )   ).log2() ) as usize   ;
    let mut count: usize =
        (((bits).wrapping_add(range_bits)).wrapping_sub(1_usize)).wrapping_div(range_bits);
    count = if (count) < (1_usize) { 1_usize } else { count };
    let mut sum: f32 = 0_f32;
    let mut scale: f32 = 1_f32;
    {
        let mut i: usize = 0_usize;
        'loop_: while (i) < (count) {
            'for_body: {
                sum +=   (   ( ( std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_ :: operator_call ( LvalueRef::bind(&raw mut ( * g ) ) , ) ) . wrapping_sub (   std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_::min ( ) as u64   ) ) as f32   ) * ( scale )   ;
                scale *= range;
            }
            i.prefix_inc();
        }
    }
    let result: f32 = (sum) / (scale);
    if (result) >= (1_f32) {
        return libcc2rs::math::nextafterf(1_f32, 0_f32);
    }
    return result;
}
pub unsafe fn generate_canonical_72(
    g: LvalueRef<std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_ >,
) -> f64 {
    let g =  g.as_ptr() as *mut std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_  ;
    let digits: usize = (53 as i32) as usize;
    let bits: usize = if (digits) < (53_u64 as usize) {
        digits as u64
    } else {
        53_u64
    } as usize;
    let range : f64 =   ( (   (   std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_::max ( ) as f64   ) - (   std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_::min ( ) as f64   )   ) + ( 1_f64 ) ) as f64   ;
    let range_bits : usize =   ( (  (   (   std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_::max ( ) as f64   ) - (   std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_::min ( ) as f64   )   ) + ( 1_f64 )   ).log2() ) as usize   ;
    let mut count: usize =
        (((bits).wrapping_add(range_bits)).wrapping_sub(1_usize)).wrapping_div(range_bits);
    count = if (count) < (1_usize) { 1_usize } else { count };
    let mut sum: f64 = 0_f64;
    let mut scale: f64 = 1_f64;
    {
        let mut i: usize = 0_usize;
        'loop_: while (i) < (count) {
            'for_body: {
                sum +=   (   ( ( std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_ :: operator_call ( LvalueRef::bind(&raw mut ( * g ) ) , ) ) . wrapping_sub (   std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_::min ( ) as u64   ) ) as f64   ) * ( scale )   ;
                scale *= range;
            }
            i.prefix_inc();
        }
    }
    let result: f64 = (sum) / (scale);
    if (result) >= (1_f64) {
        return libcc2rs::math::nextafter(1_f64, 0_f64);
    }
    return result;
}
pub unsafe fn generate_canonical_73(
    g: LvalueRef<std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_ >,
) -> f32 {
    let g =  g.as_ptr() as *mut std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_  ;
    let digits: usize = (24 as i32) as usize;
    let bits: usize = if (digits) < (24_u64 as usize) {
        digits as u64
    } else {
        24_u64
    } as usize;
    let range : f32 =   (   (   (   std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_::max ( ) as f64   ) - (   std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_::min ( ) as f64   )   ) + ( 1_f64 )   ) as f32   ;
    let range_bits : usize =   ( (  (   (   std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_::max ( ) as f64   ) - (   std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_::min ( ) as f64   )   ) + ( 1_f64 )   ).log2() ) as usize   ;
    let mut count: usize =
        (((bits).wrapping_add(range_bits)).wrapping_sub(1_usize)).wrapping_div(range_bits);
    count = if (count) < (1_usize) { 1_usize } else { count };
    let mut sum: f32 = 0_f32;
    let mut scale: f32 = 1_f32;
    {
        let mut i: usize = 0_usize;
        'loop_: while (i) < (count) {
            'for_body: {
                sum +=   (   ( ( std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_ :: operator_call ( LvalueRef::bind(&raw mut ( * g ) ) , ) ) . wrapping_sub (   std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_::min ( ) as u64   ) ) as f32   ) * ( scale )   ;
                scale *= range;
            }
            i.prefix_inc();
        }
    }
    let result: f32 = (sum) / (scale);
    if (result) >= (1_f32) {
        return libcc2rs::math::nextafterf(1_f32, 0_f32);
    }
    return result;
}
pub unsafe fn generate_canonical_74(
    g: LvalueRef<std_linear_congruential_engine_unsigned_long__48271__0__2147483647_>,
) -> f64 {
    let g = g.as_ptr() as *mut std_linear_congruential_engine_unsigned_long__48271__0__2147483647_;
    let digits: usize = (53 as i32) as usize;
    let bits: usize = if (digits) < (53_u64 as usize) {
        digits as u64
    } else {
        53_u64
    } as usize;
    let range: f64 = (((std_linear_congruential_engine_unsigned_long__48271__0__2147483647_::max()
        as f64)
        - (std_linear_congruential_engine_unsigned_long__48271__0__2147483647_::min() as f64))
        + (1_f64)) as f64;
    let range_bits: usize =
        ((((std_linear_congruential_engine_unsigned_long__48271__0__2147483647_::max() as f64)
            - (std_linear_congruential_engine_unsigned_long__48271__0__2147483647_::min() as f64))
            + (1_f64))
            .log2()) as usize;
    let mut count: usize =
        (((bits).wrapping_add(range_bits)).wrapping_sub(1_usize)).wrapping_div(range_bits);
    count = if (count) < (1_usize) { 1_usize } else { count };
    let mut sum: f64 = 0_f64;
    let mut scale: f64 = 1_f64;
    {
        let mut i: usize = 0_usize;
        'loop_: while (i) < (count) {
            'for_body: {
                sum +=   (   ( ( std_linear_congruential_engine_unsigned_long__48271__0__2147483647_ :: operator_call ( LvalueRef::bind(&raw mut ( * g ) ) , ) ) . wrapping_sub (   std_linear_congruential_engine_unsigned_long__48271__0__2147483647_::min ( ) as u64   ) ) as f64   ) * ( scale )   ;
                scale *= range;
            }
            i.prefix_inc();
        }
    }
    let result: f64 = (sum) / (scale);
    if (result) >= (1_f64) {
        return libcc2rs::math::nextafter(1_f64, 0_f64);
    }
    return result;
}
pub unsafe fn generate_canonical_75(
    g: LvalueRef<std_linear_congruential_engine_unsigned_long__48271__0__2147483647_>,
) -> f32 {
    let g = g.as_ptr() as *mut std_linear_congruential_engine_unsigned_long__48271__0__2147483647_;
    let digits: usize = (24 as i32) as usize;
    let bits: usize = if (digits) < (24_u64 as usize) {
        digits as u64
    } else {
        24_u64
    } as usize;
    let range: f32 = (((std_linear_congruential_engine_unsigned_long__48271__0__2147483647_::max()
        as f64)
        - (std_linear_congruential_engine_unsigned_long__48271__0__2147483647_::min() as f64))
        + (1_f64)) as f32;
    let range_bits: usize =
        ((((std_linear_congruential_engine_unsigned_long__48271__0__2147483647_::max() as f64)
            - (std_linear_congruential_engine_unsigned_long__48271__0__2147483647_::min() as f64))
            + (1_f64))
            .log2()) as usize;
    let mut count: usize =
        (((bits).wrapping_add(range_bits)).wrapping_sub(1_usize)).wrapping_div(range_bits);
    count = if (count) < (1_usize) { 1_usize } else { count };
    let mut sum: f32 = 0_f32;
    let mut scale: f32 = 1_f32;
    {
        let mut i: usize = 0_usize;
        'loop_: while (i) < (count) {
            'for_body: {
                sum +=   (   ( ( std_linear_congruential_engine_unsigned_long__48271__0__2147483647_ :: operator_call ( LvalueRef::bind(&raw mut ( * g ) ) , ) ) . wrapping_sub (   std_linear_congruential_engine_unsigned_long__48271__0__2147483647_::min ( ) as u64   ) ) as f32   ) * ( scale )   ;
                scale *= range;
            }
            i.prefix_inc();
        }
    }
    let result: f32 = (sum) / (scale);
    if (result) >= (1_f32) {
        return libcc2rs::math::nextafterf(1_f32, 0_f32);
    }
    return result;
}
pub unsafe fn __canonical_76(
    g: LvalueRef<std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_ >,
) -> f64 {
    let g =  g.as_ptr() as *mut std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_  ;
    return generate_canonical_70(LvalueRef::bind(g));
}
pub unsafe fn __canonical_77(
    g: LvalueRef<std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_ >,
) -> f32 {
    let g =  g.as_ptr() as *mut std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_  ;
    return generate_canonical_71(LvalueRef::bind(g));
}
pub unsafe fn __canonical_78(
    g: LvalueRef<std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_ >,
) -> f64 {
    let g =  g.as_ptr() as *mut std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_  ;
    return generate_canonical_72(LvalueRef::bind(g));
}
pub unsafe fn __canonical_79(
    g: LvalueRef<std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_ >,
) -> f32 {
    let g =  g.as_ptr() as *mut std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_  ;
    return generate_canonical_73(LvalueRef::bind(g));
}
pub unsafe fn __canonical_80(
    g: LvalueRef<std_linear_congruential_engine_unsigned_long__48271__0__2147483647_>,
) -> f64 {
    let g = g.as_ptr() as *mut std_linear_congruential_engine_unsigned_long__48271__0__2147483647_;
    return generate_canonical_74(LvalueRef::bind(g));
}
pub unsafe fn __canonical_81(
    g: LvalueRef<std_linear_congruential_engine_unsigned_long__48271__0__2147483647_>,
) -> f32 {
    let g = g.as_ptr() as *mut std_linear_congruential_engine_unsigned_long__48271__0__2147483647_;
    return generate_canonical_75(LvalueRef::bind(g));
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_uniform_real_distribution___param_type {
    a_: f64,
    b_: f64,
}
impl std_uniform_real_distribution___param_type {
    pub unsafe fn constructor_2(this: *mut Self, mut a: f64, mut b: f64) {
        (&raw mut (*this).a_).write(a);
        (&raw mut (*this).b_).write(b);
    }
    pub unsafe fn a(this: LvalueRef<Const<Self>>) -> f64 {
        let this = this.as_ptr() as *const std_uniform_real_distribution___param_type;
        return (*this).a_;
    }
    pub unsafe fn b(this: LvalueRef<Const<Self>>) -> f64 {
        let this = this.as_ptr() as *const std_uniform_real_distribution___param_type;
        return (*this).b_;
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_uniform_real_distribution_double_ {
    param_: std_uniform_real_distribution___param_type,
}
impl std_uniform_real_distribution_double_ {
    pub unsafe fn constructor_2(this: *mut Self, mut a: f64, mut b: f64) {
        std_uniform_real_distribution___param_type::constructor_2(&raw mut (*this).param_, a, b);
    }
    pub unsafe fn operator_call_11_class_std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_(
        this: LvalueRef<Self>,
        g: LvalueRef<std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_ >,
    ) -> f64 {
        let this = this.as_ptr() as *mut std_uniform_real_distribution_double_;
        let g =  g.as_ptr() as *mut std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_  ;
        return {
            let _param: *const std_uniform_real_distribution___param_type = &(*this).param_;
            std_uniform_real_distribution_double_ :: operator_call_12_class_std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_ ( LvalueRef::bind(&raw mut (   * this   ) ) , LvalueRef ::bind ( g ) , LvalueRef ::bind ( _param ) , )
        };
    }
    pub unsafe fn operator_call_11_class_std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_(
        this: LvalueRef<Self>,
        g: LvalueRef<std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_ >,
    ) -> f64 {
        let this = this.as_ptr() as *mut std_uniform_real_distribution_double_;
        let g =  g.as_ptr() as *mut std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_  ;
        return {
            let _param: *const std_uniform_real_distribution___param_type = &(*this).param_;
            std_uniform_real_distribution_double_ :: operator_call_12_class_std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_ ( LvalueRef::bind(&raw mut (   * this   ) ) , LvalueRef ::bind ( g ) , LvalueRef ::bind ( _param ) , )
        };
    }
    pub unsafe fn operator_call_11_class_std_linear_congruential_engine_unsigned_long__48271__0__2147483647_(
        this: LvalueRef<Self>,
        g: LvalueRef<std_linear_congruential_engine_unsigned_long__48271__0__2147483647_>,
    ) -> f64 {
        let this = this.as_ptr() as *mut std_uniform_real_distribution_double_;
        let g =
            g.as_ptr() as *mut std_linear_congruential_engine_unsigned_long__48271__0__2147483647_;
        return {
            let _param: *const std_uniform_real_distribution___param_type = &(*this).param_;
            std_uniform_real_distribution_double_ :: operator_call_12_class_std_linear_congruential_engine_unsigned_long__48271__0__2147483647_ ( LvalueRef::bind(&raw mut (   * this   ) ) , LvalueRef ::bind ( g ) , LvalueRef ::bind ( _param ) , )
        };
    }
    pub unsafe fn operator_call_12_class_std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_(
        this: LvalueRef<Self>,
        g: LvalueRef<std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_ >,
        param: LvalueRef<Const<std_uniform_real_distribution___param_type>>,
    ) -> f64 {
        let this = this.as_ptr() as *mut std_uniform_real_distribution_double_;
        let g =  g.as_ptr() as *mut std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_  ;
        let param = param.as_ptr() as *const std_uniform_real_distribution___param_type;
        return ((__canonical_76(LvalueRef::bind(g)))
            * ((std_uniform_real_distribution___param_type::b(LvalueRef::bind(
                &raw const (*param),
            ))) - (std_uniform_real_distribution___param_type::a(LvalueRef::bind(
                &raw const (*param),
            )))))
            + (std_uniform_real_distribution___param_type::a(LvalueRef::bind(
                &raw const (*param),
            )));
    }
    pub unsafe fn operator_call_12_class_std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_(
        this: LvalueRef<Self>,
        g: LvalueRef<std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_ >,
        param: LvalueRef<Const<std_uniform_real_distribution___param_type>>,
    ) -> f64 {
        let this = this.as_ptr() as *mut std_uniform_real_distribution_double_;
        let g =  g.as_ptr() as *mut std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_  ;
        let param = param.as_ptr() as *const std_uniform_real_distribution___param_type;
        return ((__canonical_78(LvalueRef::bind(g)))
            * ((std_uniform_real_distribution___param_type::b(LvalueRef::bind(
                &raw const (*param),
            ))) - (std_uniform_real_distribution___param_type::a(LvalueRef::bind(
                &raw const (*param),
            )))))
            + (std_uniform_real_distribution___param_type::a(LvalueRef::bind(
                &raw const (*param),
            )));
    }
    pub unsafe fn operator_call_12_class_std_linear_congruential_engine_unsigned_long__48271__0__2147483647_(
        this: LvalueRef<Self>,
        g: LvalueRef<std_linear_congruential_engine_unsigned_long__48271__0__2147483647_>,
        param: LvalueRef<Const<std_uniform_real_distribution___param_type>>,
    ) -> f64 {
        let this = this.as_ptr() as *mut std_uniform_real_distribution_double_;
        let g =
            g.as_ptr() as *mut std_linear_congruential_engine_unsigned_long__48271__0__2147483647_;
        let param = param.as_ptr() as *const std_uniform_real_distribution___param_type;
        return ((__canonical_80(LvalueRef::bind(g)))
            * ((std_uniform_real_distribution___param_type::b(LvalueRef::bind(
                &raw const (*param),
            ))) - (std_uniform_real_distribution___param_type::a(LvalueRef::bind(
                &raw const (*param),
            )))))
            + (std_uniform_real_distribution___param_type::a(LvalueRef::bind(
                &raw const (*param),
            )));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_uniform_real_distribution_float__param_type {
    a_: f32,
    b_: f32,
}
impl std_uniform_real_distribution_float__param_type {
    pub unsafe fn constructor_2(this: *mut Self, mut a: f32, mut b: f32) {
        (&raw mut (*this).a_).write(a);
        (&raw mut (*this).b_).write(b);
    }
    pub unsafe fn a(this: LvalueRef<Const<Self>>) -> f32 {
        let this = this.as_ptr() as *const std_uniform_real_distribution_float__param_type;
        return (*this).a_;
    }
    pub unsafe fn b(this: LvalueRef<Const<Self>>) -> f32 {
        let this = this.as_ptr() as *const std_uniform_real_distribution_float__param_type;
        return (*this).b_;
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_uniform_real_distribution_float_ {
    param_: std_uniform_real_distribution_float__param_type,
}
impl std_uniform_real_distribution_float_ {
    pub unsafe fn constructor_2(this: *mut Self, mut a: f32, mut b: f32) {
        std_uniform_real_distribution_float__param_type::constructor_2(
            &raw mut (*this).param_,
            a,
            b,
        );
    }
    pub unsafe fn operator_call_11_class_std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_(
        this: LvalueRef<Self>,
        g: LvalueRef<std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_ >,
    ) -> f32 {
        let this = this.as_ptr() as *mut std_uniform_real_distribution_float_;
        let g =  g.as_ptr() as *mut std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_  ;
        return {
            let _param: *const std_uniform_real_distribution_float__param_type = &(*this).param_;
            std_uniform_real_distribution_float_ :: operator_call_12_class_std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_ ( LvalueRef::bind(&raw mut (   * this   ) ) , LvalueRef ::bind ( g ) , LvalueRef ::bind ( _param ) , )
        };
    }
    pub unsafe fn operator_call_11_class_std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_(
        this: LvalueRef<Self>,
        g: LvalueRef<std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_ >,
    ) -> f32 {
        let this = this.as_ptr() as *mut std_uniform_real_distribution_float_;
        let g =  g.as_ptr() as *mut std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_  ;
        return {
            let _param: *const std_uniform_real_distribution_float__param_type = &(*this).param_;
            std_uniform_real_distribution_float_ :: operator_call_12_class_std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_ ( LvalueRef::bind(&raw mut (   * this   ) ) , LvalueRef ::bind ( g ) , LvalueRef ::bind ( _param ) , )
        };
    }
    pub unsafe fn operator_call_11_class_std_linear_congruential_engine_unsigned_long__48271__0__2147483647_(
        this: LvalueRef<Self>,
        g: LvalueRef<std_linear_congruential_engine_unsigned_long__48271__0__2147483647_>,
    ) -> f32 {
        let this = this.as_ptr() as *mut std_uniform_real_distribution_float_;
        let g =
            g.as_ptr() as *mut std_linear_congruential_engine_unsigned_long__48271__0__2147483647_;
        return {
            let _param: *const std_uniform_real_distribution_float__param_type = &(*this).param_;
            std_uniform_real_distribution_float_ :: operator_call_12_class_std_linear_congruential_engine_unsigned_long__48271__0__2147483647_ ( LvalueRef::bind(&raw mut (   * this   ) ) , LvalueRef ::bind ( g ) , LvalueRef ::bind ( _param ) , )
        };
    }
    pub unsafe fn operator_call_12_class_std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_(
        this: LvalueRef<Self>,
        g: LvalueRef<std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_ >,
        param: LvalueRef<Const<std_uniform_real_distribution_float__param_type>>,
    ) -> f32 {
        let this = this.as_ptr() as *mut std_uniform_real_distribution_float_;
        let g =  g.as_ptr() as *mut std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_  ;
        let param = param.as_ptr() as *const std_uniform_real_distribution_float__param_type;
        return ((__canonical_77(LvalueRef::bind(g)))
            * ((std_uniform_real_distribution_float__param_type::b(LvalueRef::bind(
                &raw const (*param),
            ))) - (std_uniform_real_distribution_float__param_type::a(LvalueRef::bind(
                &raw const (*param),
            )))))
            + (std_uniform_real_distribution_float__param_type::a(LvalueRef::bind(
                &raw const (*param),
            )));
    }
    pub unsafe fn operator_call_12_class_std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_(
        this: LvalueRef<Self>,
        g: LvalueRef<std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_ >,
        param: LvalueRef<Const<std_uniform_real_distribution_float__param_type>>,
    ) -> f32 {
        let this = this.as_ptr() as *mut std_uniform_real_distribution_float_;
        let g =  g.as_ptr() as *mut std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_  ;
        let param = param.as_ptr() as *const std_uniform_real_distribution_float__param_type;
        return ((__canonical_79(LvalueRef::bind(g)))
            * ((std_uniform_real_distribution_float__param_type::b(LvalueRef::bind(
                &raw const (*param),
            ))) - (std_uniform_real_distribution_float__param_type::a(LvalueRef::bind(
                &raw const (*param),
            )))))
            + (std_uniform_real_distribution_float__param_type::a(LvalueRef::bind(
                &raw const (*param),
            )));
    }
    pub unsafe fn operator_call_12_class_std_linear_congruential_engine_unsigned_long__48271__0__2147483647_(
        this: LvalueRef<Self>,
        g: LvalueRef<std_linear_congruential_engine_unsigned_long__48271__0__2147483647_>,
        param: LvalueRef<Const<std_uniform_real_distribution_float__param_type>>,
    ) -> f32 {
        let this = this.as_ptr() as *mut std_uniform_real_distribution_float_;
        let g =
            g.as_ptr() as *mut std_linear_congruential_engine_unsigned_long__48271__0__2147483647_;
        let param = param.as_ptr() as *const std_uniform_real_distribution_float__param_type;
        return ((__canonical_81(LvalueRef::bind(g)))
            * ((std_uniform_real_distribution_float__param_type::b(LvalueRef::bind(
                &raw const (*param),
            ))) - (std_uniform_real_distribution_float__param_type::a(LvalueRef::bind(
                &raw const (*param),
            )))))
            + (std_uniform_real_distribution_float__param_type::a(LvalueRef::bind(
                &raw const (*param),
            )));
    }
}
pub unsafe fn operator_eq_82(
    x: LvalueRef<Const<std_bernoulli_distribution>>,
    y: LvalueRef<Const<std_bernoulli_distribution>>,
) -> bool {
    let x = x.as_ptr() as *const std_bernoulli_distribution;
    let y = y.as_ptr() as *const std_bernoulli_distribution;
    return {
        let _x: *const std_bernoulli_distribution_param_type = &(*x).param_;
        let _y: *const std_bernoulli_distribution_param_type = &(*y).param_;
        operator_eq_83(LvalueRef::bind(_x), LvalueRef::bind(_y))
    };
}
pub unsafe fn operator_ne_84(
    x: LvalueRef<Const<std_bernoulli_distribution>>,
    y: LvalueRef<Const<std_bernoulli_distribution>>,
) -> bool {
    let x = x.as_ptr() as *const std_bernoulli_distribution;
    let y = y.as_ptr() as *const std_bernoulli_distribution;
    return !({
        let _x: *const std_bernoulli_distribution = x;
        operator_eq_82(LvalueRef::bind(_x), LvalueRef::bind(y))
    });
}
pub unsafe fn operator_eq_83(
    x: LvalueRef<Const<std_bernoulli_distribution_param_type>>,
    y: LvalueRef<Const<std_bernoulli_distribution_param_type>>,
) -> bool {
    let x = x.as_ptr() as *const std_bernoulli_distribution_param_type;
    let y = y.as_ptr() as *const std_bernoulli_distribution_param_type;
    return ((*x).p_) == ((*y).p_);
}
pub unsafe fn operator_ne_85(
    x: LvalueRef<Const<std_bernoulli_distribution_param_type>>,
    y: LvalueRef<Const<std_bernoulli_distribution_param_type>>,
) -> bool {
    let x = x.as_ptr() as *const std_bernoulli_distribution_param_type;
    let y = y.as_ptr() as *const std_bernoulli_distribution_param_type;
    return !({
        let _x: *const std_bernoulli_distribution_param_type = x;
        operator_eq_83(LvalueRef::bind(_x), LvalueRef::bind(y))
    });
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_bernoulli_distribution_param_type {
    p_: f64,
}
impl std_bernoulli_distribution_param_type {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(this: *mut Self, mut p: f64) {
        (&raw mut (*this).p_).write(p);
    }
    pub unsafe fn p(this: LvalueRef<Const<Self>>) -> f64 {
        let this = this.as_ptr() as *const std_bernoulli_distribution_param_type;
        return (*this).p_;
    }
}
impl Default for std_bernoulli_distribution_param_type {
    fn default() -> Self {
        unsafe { std_bernoulli_distribution_param_type { p_: 0_f64 } }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_bernoulli_distribution {
    param_: std_bernoulli_distribution_param_type,
}
impl std_bernoulli_distribution {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(this: *mut Self, mut p: f64) {
        std_bernoulli_distribution_param_type::constructor_2(&raw mut (*this).param_, p);
    }
    pub unsafe fn constructor_3(
        this: *mut Self,
        param: LvalueRef<Const<std_bernoulli_distribution_param_type>>,
    ) {
        let param = param.as_ptr() as *const std_bernoulli_distribution_param_type;
        (&raw mut (*this).param_).write(*param);
    }
    pub unsafe fn reset(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_bernoulli_distribution;
    }
    pub unsafe fn p(this: LvalueRef<Const<Self>>) -> f64 {
        let this = this.as_ptr() as *const std_bernoulli_distribution;
        return std_bernoulli_distribution_param_type::p(LvalueRef::bind(
            &raw const (*this).param_,
        ));
    }
    pub unsafe fn param_6(this: LvalueRef<Const<Self>>) -> std_bernoulli_distribution_param_type {
        let this = this.as_ptr() as *const std_bernoulli_distribution;
        return (*this).param_;
    }
    pub unsafe fn param_7(
        this: LvalueRef<Self>,
        param: LvalueRef<Const<std_bernoulli_distribution_param_type>>,
    ) {
        let this = this.as_ptr() as *mut std_bernoulli_distribution;
        let param = param.as_ptr() as *const std_bernoulli_distribution_param_type;
        (*this).param_ = *param;
    }
    pub unsafe fn min(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const std_bernoulli_distribution;
        return false;
    }
    pub unsafe fn max(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const std_bernoulli_distribution;
        return true;
    }
    pub unsafe fn operator_call_10_class_std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_(
        this: LvalueRef<Self>,
        g: LvalueRef<std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_ >,
    ) -> bool {
        let this = this.as_ptr() as *mut std_bernoulli_distribution;
        let g =  g.as_ptr() as *mut std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_  ;
        return {
            let _param: *const std_bernoulli_distribution_param_type = &(*this).param_;
            std_bernoulli_distribution :: operator_call_11_class_std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_ ( LvalueRef::bind(&raw mut (   * this   ) ) , LvalueRef ::bind ( g ) , LvalueRef ::bind ( _param ) , )
        };
    }
    pub unsafe fn operator_call_10_class_std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_(
        this: LvalueRef<Self>,
        g: LvalueRef<std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_ >,
    ) -> bool {
        let this = this.as_ptr() as *mut std_bernoulli_distribution;
        let g =  g.as_ptr() as *mut std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_  ;
        return {
            let _param: *const std_bernoulli_distribution_param_type = &(*this).param_;
            std_bernoulli_distribution :: operator_call_11_class_std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_ ( LvalueRef::bind(&raw mut (   * this   ) ) , LvalueRef ::bind ( g ) , LvalueRef ::bind ( _param ) , )
        };
    }
    pub unsafe fn operator_call_10_class_std_linear_congruential_engine_unsigned_long__48271__0__2147483647_(
        this: LvalueRef<Self>,
        g: LvalueRef<std_linear_congruential_engine_unsigned_long__48271__0__2147483647_>,
    ) -> bool {
        let this = this.as_ptr() as *mut std_bernoulli_distribution;
        let g =
            g.as_ptr() as *mut std_linear_congruential_engine_unsigned_long__48271__0__2147483647_;
        return {
            let _param: *const std_bernoulli_distribution_param_type = &(*this).param_;
            std_bernoulli_distribution :: operator_call_11_class_std_linear_congruential_engine_unsigned_long__48271__0__2147483647_ ( LvalueRef::bind(&raw mut (   * this   ) ) , LvalueRef ::bind ( g ) , LvalueRef ::bind ( _param ) , )
        };
    }
    pub unsafe fn operator_call_11_class_std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_(
        this: LvalueRef<Self>,
        g: LvalueRef<std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_ >,
        param: LvalueRef<Const<std_bernoulli_distribution_param_type>>,
    ) -> bool {
        let this = this.as_ptr() as *mut std_bernoulli_distribution;
        let g =  g.as_ptr() as *mut std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_  ;
        let param = param.as_ptr() as *const std_bernoulli_distribution_param_type;
        return (__canonical_76(LvalueRef::bind(g)))
            < (std_bernoulli_distribution_param_type::p(LvalueRef::bind(&raw const (*param))));
    }
    pub unsafe fn operator_call_11_class_std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_(
        this: LvalueRef<Self>,
        g: LvalueRef<std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_ >,
        param: LvalueRef<Const<std_bernoulli_distribution_param_type>>,
    ) -> bool {
        let this = this.as_ptr() as *mut std_bernoulli_distribution;
        let g =  g.as_ptr() as *mut std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_  ;
        let param = param.as_ptr() as *const std_bernoulli_distribution_param_type;
        return (__canonical_78(LvalueRef::bind(g)))
            < (std_bernoulli_distribution_param_type::p(LvalueRef::bind(&raw const (*param))));
    }
    pub unsafe fn operator_call_11_class_std_linear_congruential_engine_unsigned_long__48271__0__2147483647_(
        this: LvalueRef<Self>,
        g: LvalueRef<std_linear_congruential_engine_unsigned_long__48271__0__2147483647_>,
        param: LvalueRef<Const<std_bernoulli_distribution_param_type>>,
    ) -> bool {
        let this = this.as_ptr() as *mut std_bernoulli_distribution;
        let g =
            g.as_ptr() as *mut std_linear_congruential_engine_unsigned_long__48271__0__2147483647_;
        let param = param.as_ptr() as *const std_bernoulli_distribution_param_type;
        return (__canonical_80(LvalueRef::bind(g)))
            < (std_bernoulli_distribution_param_type::p(LvalueRef::bind(&raw const (*param))));
    }
}
impl Default for std_bernoulli_distribution {
    fn default() -> Self {
        unsafe {
            std_bernoulli_distribution {
                param_: <std_bernoulli_distribution_param_type>::default(),
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_exponential_distribution___param_type {
    lambda_: f64,
}
impl std_exponential_distribution___param_type {
    pub unsafe fn constructor_2(this: *mut Self, mut lambda: f64) {
        (&raw mut (*this).lambda_).write(lambda);
    }
    pub unsafe fn lambda(this: LvalueRef<Const<Self>>) -> f64 {
        let this = this.as_ptr() as *const std_exponential_distribution___param_type;
        return (*this).lambda_;
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_exponential_distribution_double_ {
    param_: std_exponential_distribution___param_type,
}
impl std_exponential_distribution_double_ {
    pub unsafe fn constructor_2(this: *mut Self, mut lambda: f64) {
        std_exponential_distribution___param_type::constructor_2(&raw mut (*this).param_, lambda);
    }
    pub unsafe fn operator_call_10_class_std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_(
        this: LvalueRef<Self>,
        g: LvalueRef<std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_ >,
    ) -> f64 {
        let this = this.as_ptr() as *mut std_exponential_distribution_double_;
        let g =  g.as_ptr() as *mut std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_  ;
        return {
            let _param: *const std_exponential_distribution___param_type = &(*this).param_;
            std_exponential_distribution_double_ :: operator_call_11_class_std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_ ( LvalueRef::bind(&raw mut (   * this   ) ) , LvalueRef ::bind ( g ) , LvalueRef ::bind ( _param ) , )
        };
    }
    pub unsafe fn operator_call_10_class_std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_(
        this: LvalueRef<Self>,
        g: LvalueRef<std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_ >,
    ) -> f64 {
        let this = this.as_ptr() as *mut std_exponential_distribution_double_;
        let g =  g.as_ptr() as *mut std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_  ;
        return {
            let _param: *const std_exponential_distribution___param_type = &(*this).param_;
            std_exponential_distribution_double_ :: operator_call_11_class_std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_ ( LvalueRef::bind(&raw mut (   * this   ) ) , LvalueRef ::bind ( g ) , LvalueRef ::bind ( _param ) , )
        };
    }
    pub unsafe fn operator_call_10_class_std_linear_congruential_engine_unsigned_long__48271__0__2147483647_(
        this: LvalueRef<Self>,
        g: LvalueRef<std_linear_congruential_engine_unsigned_long__48271__0__2147483647_>,
    ) -> f64 {
        let this = this.as_ptr() as *mut std_exponential_distribution_double_;
        let g =
            g.as_ptr() as *mut std_linear_congruential_engine_unsigned_long__48271__0__2147483647_;
        return {
            let _param: *const std_exponential_distribution___param_type = &(*this).param_;
            std_exponential_distribution_double_ :: operator_call_11_class_std_linear_congruential_engine_unsigned_long__48271__0__2147483647_ ( LvalueRef::bind(&raw mut (   * this   ) ) , LvalueRef ::bind ( g ) , LvalueRef ::bind ( _param ) , )
        };
    }
    pub unsafe fn operator_call_11_class_std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_(
        this: LvalueRef<Self>,
        g: LvalueRef<std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_ >,
        param: LvalueRef<Const<std_exponential_distribution___param_type>>,
    ) -> f64 {
        let this = this.as_ptr() as *mut std_exponential_distribution_double_;
        let g =  g.as_ptr() as *mut std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_  ;
        let param = param.as_ptr() as *const std_exponential_distribution___param_type;
        return (-((1_f64) - (__canonical_76(LvalueRef::bind(g)))).ln())
            / (std_exponential_distribution___param_type::lambda(LvalueRef::bind(
                &raw const (*param),
            )));
    }
    pub unsafe fn operator_call_11_class_std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_(
        this: LvalueRef<Self>,
        g: LvalueRef<std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_ >,
        param: LvalueRef<Const<std_exponential_distribution___param_type>>,
    ) -> f64 {
        let this = this.as_ptr() as *mut std_exponential_distribution_double_;
        let g =  g.as_ptr() as *mut std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_  ;
        let param = param.as_ptr() as *const std_exponential_distribution___param_type;
        return (-((1_f64) - (__canonical_78(LvalueRef::bind(g)))).ln())
            / (std_exponential_distribution___param_type::lambda(LvalueRef::bind(
                &raw const (*param),
            )));
    }
    pub unsafe fn operator_call_11_class_std_linear_congruential_engine_unsigned_long__48271__0__2147483647_(
        this: LvalueRef<Self>,
        g: LvalueRef<std_linear_congruential_engine_unsigned_long__48271__0__2147483647_>,
        param: LvalueRef<Const<std_exponential_distribution___param_type>>,
    ) -> f64 {
        let this = this.as_ptr() as *mut std_exponential_distribution_double_;
        let g =
            g.as_ptr() as *mut std_linear_congruential_engine_unsigned_long__48271__0__2147483647_;
        let param = param.as_ptr() as *const std_exponential_distribution___param_type;
        return (-((1_f64) - (__canonical_80(LvalueRef::bind(g)))).ln())
            / (std_exponential_distribution___param_type::lambda(LvalueRef::bind(
                &raw const (*param),
            )));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_normal_distribution___param_type {
    mean_: f64,
    stddev_: f64,
}
impl std_normal_distribution___param_type {
    pub unsafe fn constructor_2(this: *mut Self, mut mean: f64, mut stddev: f64) {
        (&raw mut (*this).mean_).write(mean);
        (&raw mut (*this).stddev_).write(stddev);
    }
    pub unsafe fn mean(this: LvalueRef<Const<Self>>) -> f64 {
        let this = this.as_ptr() as *const std_normal_distribution___param_type;
        return (*this).mean_;
    }
    pub unsafe fn stddev(this: LvalueRef<Const<Self>>) -> f64 {
        let this = this.as_ptr() as *const std_normal_distribution___param_type;
        return (*this).stddev_;
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_normal_distribution_double_ {
    param_: std_normal_distribution___param_type,
    saved_: f64,
    has_saved_: bool,
}
impl std_normal_distribution_double_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        std_normal_distribution_double_::constructor_2(this, 0_f64, 1_f64);
    }
    pub unsafe fn constructor_2(this: *mut Self, mut mean: f64, mut stddev: f64) {
        std_normal_distribution___param_type::constructor_2(&raw mut (*this).param_, mean, stddev);
        (&raw mut (*this).saved_).write(0_f64);
        (&raw mut (*this).has_saved_).write(false);
    }
    pub unsafe fn operator_call_11_class_std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_(
        this: LvalueRef<Self>,
        g: LvalueRef<std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_ >,
    ) -> f64 {
        let this = this.as_ptr() as *mut std_normal_distribution_double_;
        let g =  g.as_ptr() as *mut std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_  ;
        return {
            let _param: *const std_normal_distribution___param_type = &(*this).param_;
            std_normal_distribution_double_ :: operator_call_12_class_std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_ ( LvalueRef::bind(&raw mut (   * this   ) ) , LvalueRef ::bind ( g ) , LvalueRef ::bind ( _param ) , )
        };
    }
    pub unsafe fn operator_call_11_class_std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_(
        this: LvalueRef<Self>,
        g: LvalueRef<std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_ >,
    ) -> f64 {
        let this = this.as_ptr() as *mut std_normal_distribution_double_;
        let g =  g.as_ptr() as *mut std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_  ;
        return {
            let _param: *const std_normal_distribution___param_type = &(*this).param_;
            std_normal_distribution_double_ :: operator_call_12_class_std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_ ( LvalueRef::bind(&raw mut (   * this   ) ) , LvalueRef ::bind ( g ) , LvalueRef ::bind ( _param ) , )
        };
    }
    pub unsafe fn operator_call_11_class_std_linear_congruential_engine_unsigned_long__48271__0__2147483647_(
        this: LvalueRef<Self>,
        g: LvalueRef<std_linear_congruential_engine_unsigned_long__48271__0__2147483647_>,
    ) -> f64 {
        let this = this.as_ptr() as *mut std_normal_distribution_double_;
        let g =
            g.as_ptr() as *mut std_linear_congruential_engine_unsigned_long__48271__0__2147483647_;
        return {
            let _param: *const std_normal_distribution___param_type = &(*this).param_;
            std_normal_distribution_double_ :: operator_call_12_class_std_linear_congruential_engine_unsigned_long__48271__0__2147483647_ ( LvalueRef::bind(&raw mut (   * this   ) ) , LvalueRef ::bind ( g ) , LvalueRef ::bind ( _param ) , )
        };
    }
    pub unsafe fn operator_call_12_class_std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_(
        this: LvalueRef<Self>,
        g: LvalueRef<std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_ >,
        param: LvalueRef<Const<std_normal_distribution___param_type>>,
    ) -> f64 {
        let this = this.as_ptr() as *mut std_normal_distribution_double_;
        let g =  g.as_ptr() as *mut std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_  ;
        let param = param.as_ptr() as *const std_normal_distribution___param_type;
        let mut result: f64 = (*this).saved_;
        if (*this).has_saved_ {
            (*this).has_saved_ = false;
        } else {
            let mut x: f64 = 0_f64;
            let mut y: f64 = 0_f64;
            let mut r2: f64 = 0_f64;
            let mut __do_while = true;
            'loop_: while __do_while || (((r2) > (1_f64)) || ((r2) == (0_f64))) {
                __do_while = false;
                x = ((2_f64) * (__canonical_76(LvalueRef::bind(g)))) - (1_f64);
                y = ((2_f64) * (__canonical_76(LvalueRef::bind(g)))) - (1_f64);
                r2 = ((x) * (x)) + ((y) * (y));
            }
            let scale: f64 = (((-2_i32 as f64) * ((r2).ln())) / (r2)).sqrt();
            (*this).saved_ = (x) * (scale);
            (*this).has_saved_ = true;
            result = (y) * (scale);
        }
        return ((result)
            * (std_normal_distribution___param_type::stddev(LvalueRef::bind(
                &raw const (*param),
            ))))
            + (std_normal_distribution___param_type::mean(LvalueRef::bind(&raw const (*param))));
    }
    pub unsafe fn operator_call_12_class_std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_(
        this: LvalueRef<Self>,
        g: LvalueRef<std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_ >,
        param: LvalueRef<Const<std_normal_distribution___param_type>>,
    ) -> f64 {
        let this = this.as_ptr() as *mut std_normal_distribution_double_;
        let g =  g.as_ptr() as *mut std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_  ;
        let param = param.as_ptr() as *const std_normal_distribution___param_type;
        let mut result: f64 = (*this).saved_;
        if (*this).has_saved_ {
            (*this).has_saved_ = false;
        } else {
            let mut x: f64 = 0_f64;
            let mut y: f64 = 0_f64;
            let mut r2: f64 = 0_f64;
            let mut __do_while = true;
            'loop_: while __do_while || (((r2) > (1_f64)) || ((r2) == (0_f64))) {
                __do_while = false;
                x = ((2_f64) * (__canonical_78(LvalueRef::bind(g)))) - (1_f64);
                y = ((2_f64) * (__canonical_78(LvalueRef::bind(g)))) - (1_f64);
                r2 = ((x) * (x)) + ((y) * (y));
            }
            let scale: f64 = (((-2_i32 as f64) * ((r2).ln())) / (r2)).sqrt();
            (*this).saved_ = (x) * (scale);
            (*this).has_saved_ = true;
            result = (y) * (scale);
        }
        return ((result)
            * (std_normal_distribution___param_type::stddev(LvalueRef::bind(
                &raw const (*param),
            ))))
            + (std_normal_distribution___param_type::mean(LvalueRef::bind(&raw const (*param))));
    }
    pub unsafe fn operator_call_12_class_std_linear_congruential_engine_unsigned_long__48271__0__2147483647_(
        this: LvalueRef<Self>,
        g: LvalueRef<std_linear_congruential_engine_unsigned_long__48271__0__2147483647_>,
        param: LvalueRef<Const<std_normal_distribution___param_type>>,
    ) -> f64 {
        let this = this.as_ptr() as *mut std_normal_distribution_double_;
        let g =
            g.as_ptr() as *mut std_linear_congruential_engine_unsigned_long__48271__0__2147483647_;
        let param = param.as_ptr() as *const std_normal_distribution___param_type;
        let mut result: f64 = (*this).saved_;
        if (*this).has_saved_ {
            (*this).has_saved_ = false;
        } else {
            let mut x: f64 = 0_f64;
            let mut y: f64 = 0_f64;
            let mut r2: f64 = 0_f64;
            let mut __do_while = true;
            'loop_: while __do_while || (((r2) > (1_f64)) || ((r2) == (0_f64))) {
                __do_while = false;
                x = ((2_f64) * (__canonical_80(LvalueRef::bind(g)))) - (1_f64);
                y = ((2_f64) * (__canonical_80(LvalueRef::bind(g)))) - (1_f64);
                r2 = ((x) * (x)) + ((y) * (y));
            }
            let scale: f64 = (((-2_i32 as f64) * ((r2).ln())) / (r2)).sqrt();
            (*this).saved_ = (x) * (scale);
            (*this).has_saved_ = true;
            result = (y) * (scale);
        }
        return ((result)
            * (std_normal_distribution___param_type::stddev(LvalueRef::bind(
                &raw const (*param),
            ))))
            + (std_normal_distribution___param_type::mean(LvalueRef::bind(&raw const (*param))));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_normal_distribution_float__param_type {
    mean_: f32,
    stddev_: f32,
}
impl std_normal_distribution_float__param_type {
    pub unsafe fn constructor_2(this: *mut Self, mut mean: f32, mut stddev: f32) {
        (&raw mut (*this).mean_).write(mean);
        (&raw mut (*this).stddev_).write(stddev);
    }
    pub unsafe fn mean(this: LvalueRef<Const<Self>>) -> f32 {
        let this = this.as_ptr() as *const std_normal_distribution_float__param_type;
        return (*this).mean_;
    }
    pub unsafe fn stddev(this: LvalueRef<Const<Self>>) -> f32 {
        let this = this.as_ptr() as *const std_normal_distribution_float__param_type;
        return (*this).stddev_;
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_normal_distribution_float_ {
    param_: std_normal_distribution_float__param_type,
    saved_: f32,
    has_saved_: bool,
}
impl std_normal_distribution_float_ {
    pub unsafe fn constructor_2(this: *mut Self, mut mean: f32, mut stddev: f32) {
        std_normal_distribution_float__param_type::constructor_2(
            &raw mut (*this).param_,
            mean,
            stddev,
        );
        (&raw mut (*this).saved_).write(0_f32);
        (&raw mut (*this).has_saved_).write(false);
    }
    pub unsafe fn operator_call_11_class_std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_(
        this: LvalueRef<Self>,
        g: LvalueRef<std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_ >,
    ) -> f32 {
        let this = this.as_ptr() as *mut std_normal_distribution_float_;
        let g =  g.as_ptr() as *mut std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_  ;
        return {
            let _param: *const std_normal_distribution_float__param_type = &(*this).param_;
            std_normal_distribution_float_ :: operator_call_12_class_std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_ ( LvalueRef::bind(&raw mut (   * this   ) ) , LvalueRef ::bind ( g ) , LvalueRef ::bind ( _param ) , )
        };
    }
    pub unsafe fn operator_call_11_class_std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_(
        this: LvalueRef<Self>,
        g: LvalueRef<std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_ >,
    ) -> f32 {
        let this = this.as_ptr() as *mut std_normal_distribution_float_;
        let g =  g.as_ptr() as *mut std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_  ;
        return {
            let _param: *const std_normal_distribution_float__param_type = &(*this).param_;
            std_normal_distribution_float_ :: operator_call_12_class_std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_ ( LvalueRef::bind(&raw mut (   * this   ) ) , LvalueRef ::bind ( g ) , LvalueRef ::bind ( _param ) , )
        };
    }
    pub unsafe fn operator_call_11_class_std_linear_congruential_engine_unsigned_long__48271__0__2147483647_(
        this: LvalueRef<Self>,
        g: LvalueRef<std_linear_congruential_engine_unsigned_long__48271__0__2147483647_>,
    ) -> f32 {
        let this = this.as_ptr() as *mut std_normal_distribution_float_;
        let g =
            g.as_ptr() as *mut std_linear_congruential_engine_unsigned_long__48271__0__2147483647_;
        return {
            let _param: *const std_normal_distribution_float__param_type = &(*this).param_;
            std_normal_distribution_float_ :: operator_call_12_class_std_linear_congruential_engine_unsigned_long__48271__0__2147483647_ ( LvalueRef::bind(&raw mut (   * this   ) ) , LvalueRef ::bind ( g ) , LvalueRef ::bind ( _param ) , )
        };
    }
    pub unsafe fn operator_call_12_class_std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_(
        this: LvalueRef<Self>,
        g: LvalueRef<std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_ >,
        param: LvalueRef<Const<std_normal_distribution_float__param_type>>,
    ) -> f32 {
        let this = this.as_ptr() as *mut std_normal_distribution_float_;
        let g =  g.as_ptr() as *mut std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_  ;
        let param = param.as_ptr() as *const std_normal_distribution_float__param_type;
        let mut result: f32 = (*this).saved_;
        if (*this).has_saved_ {
            (*this).has_saved_ = false;
        } else {
            let mut x: f32 = 0_f32;
            let mut y: f32 = 0_f32;
            let mut r2: f32 = 0_f32;
            let mut __do_while = true;
            'loop_: while __do_while || (((r2) > (1_f32)) || ((r2) == (0_f32))) {
                __do_while = false;
                x = ((2_f32) * (__canonical_77(LvalueRef::bind(g)))) - (1_f32);
                y = ((2_f32) * (__canonical_77(LvalueRef::bind(g)))) - (1_f32);
                r2 = ((x) * (x)) + ((y) * (y));
            }
            let scale: f32 = (((-2_i32 as f32) * ((r2).ln())) / (r2)).sqrt();
            (*this).saved_ = (x) * (scale);
            (*this).has_saved_ = true;
            result = (y) * (scale);
        }
        return ((result)
            * (std_normal_distribution_float__param_type::stddev(LvalueRef::bind(
                &raw const (*param),
            ))))
            + (std_normal_distribution_float__param_type::mean(LvalueRef::bind(
                &raw const (*param),
            )));
    }
    pub unsafe fn operator_call_12_class_std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_(
        this: LvalueRef<Self>,
        g: LvalueRef<std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_ >,
        param: LvalueRef<Const<std_normal_distribution_float__param_type>>,
    ) -> f32 {
        let this = this.as_ptr() as *mut std_normal_distribution_float_;
        let g =  g.as_ptr() as *mut std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_  ;
        let param = param.as_ptr() as *const std_normal_distribution_float__param_type;
        let mut result: f32 = (*this).saved_;
        if (*this).has_saved_ {
            (*this).has_saved_ = false;
        } else {
            let mut x: f32 = 0_f32;
            let mut y: f32 = 0_f32;
            let mut r2: f32 = 0_f32;
            let mut __do_while = true;
            'loop_: while __do_while || (((r2) > (1_f32)) || ((r2) == (0_f32))) {
                __do_while = false;
                x = ((2_f32) * (__canonical_79(LvalueRef::bind(g)))) - (1_f32);
                y = ((2_f32) * (__canonical_79(LvalueRef::bind(g)))) - (1_f32);
                r2 = ((x) * (x)) + ((y) * (y));
            }
            let scale: f32 = (((-2_i32 as f32) * ((r2).ln())) / (r2)).sqrt();
            (*this).saved_ = (x) * (scale);
            (*this).has_saved_ = true;
            result = (y) * (scale);
        }
        return ((result)
            * (std_normal_distribution_float__param_type::stddev(LvalueRef::bind(
                &raw const (*param),
            ))))
            + (std_normal_distribution_float__param_type::mean(LvalueRef::bind(
                &raw const (*param),
            )));
    }
    pub unsafe fn operator_call_12_class_std_linear_congruential_engine_unsigned_long__48271__0__2147483647_(
        this: LvalueRef<Self>,
        g: LvalueRef<std_linear_congruential_engine_unsigned_long__48271__0__2147483647_>,
        param: LvalueRef<Const<std_normal_distribution_float__param_type>>,
    ) -> f32 {
        let this = this.as_ptr() as *mut std_normal_distribution_float_;
        let g =
            g.as_ptr() as *mut std_linear_congruential_engine_unsigned_long__48271__0__2147483647_;
        let param = param.as_ptr() as *const std_normal_distribution_float__param_type;
        let mut result: f32 = (*this).saved_;
        if (*this).has_saved_ {
            (*this).has_saved_ = false;
        } else {
            let mut x: f32 = 0_f32;
            let mut y: f32 = 0_f32;
            let mut r2: f32 = 0_f32;
            let mut __do_while = true;
            'loop_: while __do_while || (((r2) > (1_f32)) || ((r2) == (0_f32))) {
                __do_while = false;
                x = ((2_f32) * (__canonical_81(LvalueRef::bind(g)))) - (1_f32);
                y = ((2_f32) * (__canonical_81(LvalueRef::bind(g)))) - (1_f32);
                r2 = ((x) * (x)) + ((y) * (y));
            }
            let scale: f32 = (((-2_i32 as f32) * ((r2).ln())) / (r2)).sqrt();
            (*this).saved_ = (x) * (scale);
            (*this).has_saved_ = true;
            result = (y) * (scale);
        }
        return ((result)
            * (std_normal_distribution_float__param_type::stddev(LvalueRef::bind(
                &raw const (*param),
            ))))
            + (std_normal_distribution_float__param_type::mean(LvalueRef::bind(
                &raw const (*param),
            )));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_lognormal_distribution___param_type {
    m_: f64,
    s_: f64,
}
impl std_lognormal_distribution___param_type {
    pub unsafe fn constructor_2(this: *mut Self, mut m: f64, mut s: f64) {
        (&raw mut (*this).m_).write(m);
        (&raw mut (*this).s_).write(s);
    }
    pub unsafe fn m(this: LvalueRef<Const<Self>>) -> f64 {
        let this = this.as_ptr() as *const std_lognormal_distribution___param_type;
        return (*this).m_;
    }
    pub unsafe fn s(this: LvalueRef<Const<Self>>) -> f64 {
        let this = this.as_ptr() as *const std_lognormal_distribution___param_type;
        return (*this).s_;
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_lognormal_distribution_double_ {
    param_: std_lognormal_distribution___param_type,
    normal_: std_normal_distribution_double_,
}
impl std_lognormal_distribution_double_ {
    pub unsafe fn constructor_2(this: *mut Self, mut m: f64, mut s: f64) {
        std_lognormal_distribution___param_type::constructor_2(&raw mut (*this).param_, m, s);
        std_normal_distribution_double_::constructor_1(&raw mut (*this).normal_);
    }
    pub unsafe fn operator_call_11_class_std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_(
        this: LvalueRef<Self>,
        g: LvalueRef<std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_ >,
    ) -> f64 {
        let this = this.as_ptr() as *mut std_lognormal_distribution_double_;
        let g =  g.as_ptr() as *mut std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_  ;
        return {
            let _param: *const std_lognormal_distribution___param_type = &(*this).param_;
            std_lognormal_distribution_double_ :: operator_call_12_class_std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_ ( LvalueRef::bind(&raw mut (   * this   ) ) , LvalueRef ::bind ( g ) , LvalueRef ::bind ( _param ) , )
        };
    }
    pub unsafe fn operator_call_11_class_std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_(
        this: LvalueRef<Self>,
        g: LvalueRef<std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_ >,
    ) -> f64 {
        let this = this.as_ptr() as *mut std_lognormal_distribution_double_;
        let g =  g.as_ptr() as *mut std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_  ;
        return {
            let _param: *const std_lognormal_distribution___param_type = &(*this).param_;
            std_lognormal_distribution_double_ :: operator_call_12_class_std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_ ( LvalueRef::bind(&raw mut (   * this   ) ) , LvalueRef ::bind ( g ) , LvalueRef ::bind ( _param ) , )
        };
    }
    pub unsafe fn operator_call_11_class_std_linear_congruential_engine_unsigned_long__48271__0__2147483647_(
        this: LvalueRef<Self>,
        g: LvalueRef<std_linear_congruential_engine_unsigned_long__48271__0__2147483647_>,
    ) -> f64 {
        let this = this.as_ptr() as *mut std_lognormal_distribution_double_;
        let g =
            g.as_ptr() as *mut std_linear_congruential_engine_unsigned_long__48271__0__2147483647_;
        return {
            let _param: *const std_lognormal_distribution___param_type = &(*this).param_;
            std_lognormal_distribution_double_ :: operator_call_12_class_std_linear_congruential_engine_unsigned_long__48271__0__2147483647_ ( LvalueRef::bind(&raw mut (   * this   ) ) , LvalueRef ::bind ( g ) , LvalueRef ::bind ( _param ) , )
        };
    }
    pub unsafe fn operator_call_12_class_std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_(
        this: LvalueRef<Self>,
        g: LvalueRef<std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_ >,
        param: LvalueRef<Const<std_lognormal_distribution___param_type>>,
    ) -> f64 {
        let this = this.as_ptr() as *mut std_lognormal_distribution_double_;
        let g =  g.as_ptr() as *mut std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_  ;
        let param = param.as_ptr() as *const std_lognormal_distribution___param_type;
        return (  (   ( std_lognormal_distribution___param_type::s ( LvalueRef::bind(&raw const ( * param ) ) , ) ) * ( std_normal_distribution_double_ :: operator_call_11_class_std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_ ( LvalueRef::bind(&raw mut ( * this ) . normal_ ) , LvalueRef ::bind ( g ) , ) )   ) + ( std_lognormal_distribution___param_type::m ( LvalueRef::bind(&raw const ( * param ) ) , ) )   ).exp() ;
    }
    pub unsafe fn operator_call_12_class_std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_(
        this: LvalueRef<Self>,
        g: LvalueRef<std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_ >,
        param: LvalueRef<Const<std_lognormal_distribution___param_type>>,
    ) -> f64 {
        let this = this.as_ptr() as *mut std_lognormal_distribution_double_;
        let g =  g.as_ptr() as *mut std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_  ;
        let param = param.as_ptr() as *const std_lognormal_distribution___param_type;
        return (  (   ( std_lognormal_distribution___param_type::s ( LvalueRef::bind(&raw const ( * param ) ) , ) ) * ( std_normal_distribution_double_ :: operator_call_11_class_std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_ ( LvalueRef::bind(&raw mut ( * this ) . normal_ ) , LvalueRef ::bind ( g ) , ) )   ) + ( std_lognormal_distribution___param_type::m ( LvalueRef::bind(&raw const ( * param ) ) , ) )   ).exp() ;
    }
    pub unsafe fn operator_call_12_class_std_linear_congruential_engine_unsigned_long__48271__0__2147483647_(
        this: LvalueRef<Self>,
        g: LvalueRef<std_linear_congruential_engine_unsigned_long__48271__0__2147483647_>,
        param: LvalueRef<Const<std_lognormal_distribution___param_type>>,
    ) -> f64 {
        let this = this.as_ptr() as *mut std_lognormal_distribution_double_;
        let g =
            g.as_ptr() as *mut std_linear_congruential_engine_unsigned_long__48271__0__2147483647_;
        let param = param.as_ptr() as *const std_lognormal_distribution___param_type;
        return (  (   ( std_lognormal_distribution___param_type::s ( LvalueRef::bind(&raw const ( * param ) ) , ) ) * ( std_normal_distribution_double_ :: operator_call_11_class_std_linear_congruential_engine_unsigned_long__48271__0__2147483647_ ( LvalueRef::bind(&raw mut ( * this ) . normal_ ) , LvalueRef ::bind ( g ) , ) )   ) + ( std_lognormal_distribution___param_type::m ( LvalueRef::bind(&raw const ( * param ) ) , ) )   ).exp() ;
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_gamma_distribution___param_type {
    alpha_: f64,
    beta_: f64,
}
impl std_gamma_distribution___param_type {
    pub unsafe fn constructor_2(this: *mut Self, mut alpha: f64, mut beta: f64) {
        (&raw mut (*this).alpha_).write(alpha);
        (&raw mut (*this).beta_).write(beta);
    }
    pub unsafe fn alpha(this: LvalueRef<Const<Self>>) -> f64 {
        let this = this.as_ptr() as *const std_gamma_distribution___param_type;
        return (*this).alpha_;
    }
    pub unsafe fn beta(this: LvalueRef<Const<Self>>) -> f64 {
        let this = this.as_ptr() as *const std_gamma_distribution___param_type;
        return (*this).beta_;
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_gamma_distribution_double_ {
    param_: std_gamma_distribution___param_type,
    normal_: std_normal_distribution_double_,
}
impl std_gamma_distribution_double_ {
    pub unsafe fn constructor_2(this: *mut Self, mut alpha: f64, mut beta: f64) {
        std_gamma_distribution___param_type::constructor_2(&raw mut (*this).param_, alpha, beta);
        std_normal_distribution_double_::constructor_1(&raw mut (*this).normal_);
    }
    pub unsafe fn operator_call_11_class_std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_(
        this: LvalueRef<Self>,
        g: LvalueRef<std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_ >,
    ) -> f64 {
        let this = this.as_ptr() as *mut std_gamma_distribution_double_;
        let g =  g.as_ptr() as *mut std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_  ;
        return {
            let _param: *const std_gamma_distribution___param_type = &(*this).param_;
            std_gamma_distribution_double_ :: operator_call_12_class_std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_ ( LvalueRef::bind(&raw mut (   * this   ) ) , LvalueRef ::bind ( g ) , LvalueRef ::bind ( _param ) , )
        };
    }
    pub unsafe fn operator_call_11_class_std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_(
        this: LvalueRef<Self>,
        g: LvalueRef<std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_ >,
    ) -> f64 {
        let this = this.as_ptr() as *mut std_gamma_distribution_double_;
        let g =  g.as_ptr() as *mut std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_  ;
        return {
            let _param: *const std_gamma_distribution___param_type = &(*this).param_;
            std_gamma_distribution_double_ :: operator_call_12_class_std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_ ( LvalueRef::bind(&raw mut (   * this   ) ) , LvalueRef ::bind ( g ) , LvalueRef ::bind ( _param ) , )
        };
    }
    pub unsafe fn operator_call_11_class_std_linear_congruential_engine_unsigned_long__48271__0__2147483647_(
        this: LvalueRef<Self>,
        g: LvalueRef<std_linear_congruential_engine_unsigned_long__48271__0__2147483647_>,
    ) -> f64 {
        let this = this.as_ptr() as *mut std_gamma_distribution_double_;
        let g =
            g.as_ptr() as *mut std_linear_congruential_engine_unsigned_long__48271__0__2147483647_;
        return {
            let _param: *const std_gamma_distribution___param_type = &(*this).param_;
            std_gamma_distribution_double_ :: operator_call_12_class_std_linear_congruential_engine_unsigned_long__48271__0__2147483647_ ( LvalueRef::bind(&raw mut (   * this   ) ) , LvalueRef ::bind ( g ) , LvalueRef ::bind ( _param ) , )
        };
    }
    pub unsafe fn operator_call_12_class_std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_(
        this: LvalueRef<Self>,
        g: LvalueRef<std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_ >,
        param: LvalueRef<Const<std_gamma_distribution___param_type>>,
    ) -> f64 {
        let this = this.as_ptr() as *mut std_gamma_distribution_double_;
        let g =  g.as_ptr() as *mut std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_  ;
        let param = param.as_ptr() as *const std_gamma_distribution___param_type;
        let alpha: f64 =
            if (std_gamma_distribution___param_type::alpha(LvalueRef::bind(&raw const (*param))))
                < (1_f64)
            {
                (std_gamma_distribution___param_type::alpha(LvalueRef::bind(&raw const (*param))))
                    + (1_f64)
            } else {
                std_gamma_distribution___param_type::alpha(LvalueRef::bind(&raw const (*param)))
            };
        let a1: f64 = (alpha) - ((1_f64) / (3_f64));
        let a2: f64 = (1_f64) / (((9_f64) * (a1)).sqrt());
        let mut u: f64 = 0_f64;
        let mut v: f64 = 0_f64;
        let mut n: f64 = 0_f64;
        let mut __do_while = true;
        'loop_: while __do_while
            || (((u) > ((1_f64) - (((((0.0331_f64) * (n)) * (n)) * (n)) * (n))))
                && (((u).ln())
                    > ((((0.5_f64) * (n)) * (n)) + ((a1) * (((1_f64) - (v)) + ((v).ln()))))))
        {
            __do_while = false;
            let mut __do_while = true;
            'loop_: while __do_while || ((v) <= (0_f64)) {
                __do_while = false;
                n = std_normal_distribution_double_ :: operator_call_11_class_std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_ ( LvalueRef::bind(&raw mut ( * this ) . normal_ ) , LvalueRef ::bind ( g ) , ) ;
                v = (1_f64) + ((a2) * (n));
            }
            v = ((v) * (v)) * (v);
            u = __canonical_76(LvalueRef::bind(g));
        }
        if (alpha)
            == (std_gamma_distribution___param_type::alpha(LvalueRef::bind(&raw const (*param))))
        {
            return ((a1) * (v))
                * (std_gamma_distribution___param_type::beta(LvalueRef::bind(
                    &raw const (*param),
                )));
        }
        let mut __do_while = true;
        'loop_: while __do_while || ((u) == (0_f64)) {
            __do_while = false;
            u = __canonical_76(LvalueRef::bind(g));
        }
        return ((((u).powf(
            (1_f64)
                / (std_gamma_distribution___param_type::alpha(LvalueRef::bind(
                    &raw const (*param),
                ))),
        )) * (a1))
            * (v))
            * (std_gamma_distribution___param_type::beta(LvalueRef::bind(&raw const (*param))));
    }
    pub unsafe fn operator_call_12_class_std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_(
        this: LvalueRef<Self>,
        g: LvalueRef<std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_ >,
        param: LvalueRef<Const<std_gamma_distribution___param_type>>,
    ) -> f64 {
        let this = this.as_ptr() as *mut std_gamma_distribution_double_;
        let g =  g.as_ptr() as *mut std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_  ;
        let param = param.as_ptr() as *const std_gamma_distribution___param_type;
        let alpha: f64 =
            if (std_gamma_distribution___param_type::alpha(LvalueRef::bind(&raw const (*param))))
                < (1_f64)
            {
                (std_gamma_distribution___param_type::alpha(LvalueRef::bind(&raw const (*param))))
                    + (1_f64)
            } else {
                std_gamma_distribution___param_type::alpha(LvalueRef::bind(&raw const (*param)))
            };
        let a1: f64 = (alpha) - ((1_f64) / (3_f64));
        let a2: f64 = (1_f64) / (((9_f64) * (a1)).sqrt());
        let mut u: f64 = 0_f64;
        let mut v: f64 = 0_f64;
        let mut n: f64 = 0_f64;
        let mut __do_while = true;
        'loop_: while __do_while
            || (((u) > ((1_f64) - (((((0.0331_f64) * (n)) * (n)) * (n)) * (n))))
                && (((u).ln())
                    > ((((0.5_f64) * (n)) * (n)) + ((a1) * (((1_f64) - (v)) + ((v).ln()))))))
        {
            __do_while = false;
            let mut __do_while = true;
            'loop_: while __do_while || ((v) <= (0_f64)) {
                __do_while = false;
                n = std_normal_distribution_double_ :: operator_call_11_class_std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_ ( LvalueRef::bind(&raw mut ( * this ) . normal_ ) , LvalueRef ::bind ( g ) , ) ;
                v = (1_f64) + ((a2) * (n));
            }
            v = ((v) * (v)) * (v);
            u = __canonical_78(LvalueRef::bind(g));
        }
        if (alpha)
            == (std_gamma_distribution___param_type::alpha(LvalueRef::bind(&raw const (*param))))
        {
            return ((a1) * (v))
                * (std_gamma_distribution___param_type::beta(LvalueRef::bind(
                    &raw const (*param),
                )));
        }
        let mut __do_while = true;
        'loop_: while __do_while || ((u) == (0_f64)) {
            __do_while = false;
            u = __canonical_78(LvalueRef::bind(g));
        }
        return ((((u).powf(
            (1_f64)
                / (std_gamma_distribution___param_type::alpha(LvalueRef::bind(
                    &raw const (*param),
                ))),
        )) * (a1))
            * (v))
            * (std_gamma_distribution___param_type::beta(LvalueRef::bind(&raw const (*param))));
    }
    pub unsafe fn operator_call_12_class_std_linear_congruential_engine_unsigned_long__48271__0__2147483647_(
        this: LvalueRef<Self>,
        g: LvalueRef<std_linear_congruential_engine_unsigned_long__48271__0__2147483647_>,
        param: LvalueRef<Const<std_gamma_distribution___param_type>>,
    ) -> f64 {
        let this = this.as_ptr() as *mut std_gamma_distribution_double_;
        let g =
            g.as_ptr() as *mut std_linear_congruential_engine_unsigned_long__48271__0__2147483647_;
        let param = param.as_ptr() as *const std_gamma_distribution___param_type;
        let alpha: f64 =
            if (std_gamma_distribution___param_type::alpha(LvalueRef::bind(&raw const (*param))))
                < (1_f64)
            {
                (std_gamma_distribution___param_type::alpha(LvalueRef::bind(&raw const (*param))))
                    + (1_f64)
            } else {
                std_gamma_distribution___param_type::alpha(LvalueRef::bind(&raw const (*param)))
            };
        let a1: f64 = (alpha) - ((1_f64) / (3_f64));
        let a2: f64 = (1_f64) / (((9_f64) * (a1)).sqrt());
        let mut u: f64 = 0_f64;
        let mut v: f64 = 0_f64;
        let mut n: f64 = 0_f64;
        let mut __do_while = true;
        'loop_: while __do_while
            || (((u) > ((1_f64) - (((((0.0331_f64) * (n)) * (n)) * (n)) * (n))))
                && (((u).ln())
                    > ((((0.5_f64) * (n)) * (n)) + ((a1) * (((1_f64) - (v)) + ((v).ln()))))))
        {
            __do_while = false;
            let mut __do_while = true;
            'loop_: while __do_while || ((v) <= (0_f64)) {
                __do_while = false;
                n = std_normal_distribution_double_ :: operator_call_11_class_std_linear_congruential_engine_unsigned_long__48271__0__2147483647_ ( LvalueRef::bind(&raw mut ( * this ) . normal_ ) , LvalueRef ::bind ( g ) , ) ;
                v = (1_f64) + ((a2) * (n));
            }
            v = ((v) * (v)) * (v);
            u = __canonical_80(LvalueRef::bind(g));
        }
        if (alpha)
            == (std_gamma_distribution___param_type::alpha(LvalueRef::bind(&raw const (*param))))
        {
            return ((a1) * (v))
                * (std_gamma_distribution___param_type::beta(LvalueRef::bind(
                    &raw const (*param),
                )));
        }
        let mut __do_while = true;
        'loop_: while __do_while || ((u) == (0_f64)) {
            __do_while = false;
            u = __canonical_80(LvalueRef::bind(g));
        }
        return ((((u).powf(
            (1_f64)
                / (std_gamma_distribution___param_type::alpha(LvalueRef::bind(
                    &raw const (*param),
                ))),
        )) * (a1))
            * (v))
            * (std_gamma_distribution___param_type::beta(LvalueRef::bind(&raw const (*param))));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_chi_squared_distribution___param_type {
    n_: f64,
}
impl std_chi_squared_distribution___param_type {
    pub unsafe fn constructor_2(this: *mut Self, mut n: f64) {
        (&raw mut (*this).n_).write(n);
    }
    pub unsafe fn n(this: LvalueRef<Const<Self>>) -> f64 {
        let this = this.as_ptr() as *const std_chi_squared_distribution___param_type;
        return (*this).n_;
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_chi_squared_distribution_double_ {
    param_: std_chi_squared_distribution___param_type,
    gamma_: std_gamma_distribution_double_,
}
impl std_chi_squared_distribution_double_ {
    pub unsafe fn constructor_2(this: *mut Self, mut n: f64) {
        {
            temporary!(__tmp_6: std_chi_squared_distribution___param_type = ZeroInitialization::zero_init());
            std_chi_squared_distribution_double_::constructor_3(
                this,
                LvalueRef::bind(temporary!(
                    __tmp_6,
                    std_chi_squared_distribution___param_type::constructor_2(&raw mut __tmp_6, n)
                )),
            )
        };
    }
    pub unsafe fn constructor_3(
        this: *mut Self,
        param: LvalueRef<Const<std_chi_squared_distribution___param_type>>,
    ) {
        let param = param.as_ptr() as *const std_chi_squared_distribution___param_type;
        (&raw mut (*this).param_).write(*param);
        std_gamma_distribution_double_::constructor_2(
            &raw mut (*this).gamma_,
            (std_chi_squared_distribution___param_type::n(LvalueRef::bind(&raw const (*param))))
                / (2_f64),
            1_f64,
        );
    }
    pub unsafe fn operator_call_10_class_std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_(
        this: LvalueRef<Self>,
        g: LvalueRef<std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_ >,
    ) -> f64 {
        let this = this.as_ptr() as *mut std_chi_squared_distribution_double_;
        let g =  g.as_ptr() as *mut std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_  ;
        return {
            let _param: *const std_chi_squared_distribution___param_type = &(*this).param_;
            std_chi_squared_distribution_double_ :: operator_call_11_class_std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_ ( LvalueRef::bind(&raw mut (   * this   ) ) , LvalueRef ::bind ( g ) , LvalueRef ::bind ( _param ) , )
        };
    }
    pub unsafe fn operator_call_10_class_std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_(
        this: LvalueRef<Self>,
        g: LvalueRef<std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_ >,
    ) -> f64 {
        let this = this.as_ptr() as *mut std_chi_squared_distribution_double_;
        let g =  g.as_ptr() as *mut std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_  ;
        return {
            let _param: *const std_chi_squared_distribution___param_type = &(*this).param_;
            std_chi_squared_distribution_double_ :: operator_call_11_class_std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_ ( LvalueRef::bind(&raw mut (   * this   ) ) , LvalueRef ::bind ( g ) , LvalueRef ::bind ( _param ) , )
        };
    }
    pub unsafe fn operator_call_10_class_std_linear_congruential_engine_unsigned_long__48271__0__2147483647_(
        this: LvalueRef<Self>,
        g: LvalueRef<std_linear_congruential_engine_unsigned_long__48271__0__2147483647_>,
    ) -> f64 {
        let this = this.as_ptr() as *mut std_chi_squared_distribution_double_;
        let g =
            g.as_ptr() as *mut std_linear_congruential_engine_unsigned_long__48271__0__2147483647_;
        return {
            let _param: *const std_chi_squared_distribution___param_type = &(*this).param_;
            std_chi_squared_distribution_double_ :: operator_call_11_class_std_linear_congruential_engine_unsigned_long__48271__0__2147483647_ ( LvalueRef::bind(&raw mut (   * this   ) ) , LvalueRef ::bind ( g ) , LvalueRef ::bind ( _param ) , )
        };
    }
    pub unsafe fn operator_call_11_class_std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_(
        this: LvalueRef<Self>,
        g: LvalueRef<std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_ >,
        param: LvalueRef<Const<std_chi_squared_distribution___param_type>>,
    ) -> f64 {
        let this = this.as_ptr() as *mut std_chi_squared_distribution_double_;
        let g =  g.as_ptr() as *mut std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_  ;
        let param = param.as_ptr() as *const std_chi_squared_distribution___param_type;
        return {
            temporary!(__tmp_7: std_gamma_distribution___param_type = ZeroInitialization::zero_init());
            (2_f64)
                * ({
                    let __object = &raw mut (*this).gamma_;
                    temporary!(
                        __tmp_7,
                        std_gamma_distribution___param_type::constructor_2(
                            &raw mut __tmp_7,
                            (std_chi_squared_distribution___param_type::n(LvalueRef::bind(
                                &raw const (*param)
                            ),)) / (2_f64),
                            1_f64
                        )
                    );
                    std_gamma_distribution_double_ :: operator_call_12_class_std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_ ( LvalueRef::bind(__object) , LvalueRef ::bind ( g ) , LvalueRef ::bind ( & mut __tmp_7 ) , )
                })
        };
    }
    pub unsafe fn operator_call_11_class_std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_(
        this: LvalueRef<Self>,
        g: LvalueRef<std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_ >,
        param: LvalueRef<Const<std_chi_squared_distribution___param_type>>,
    ) -> f64 {
        let this = this.as_ptr() as *mut std_chi_squared_distribution_double_;
        let g =  g.as_ptr() as *mut std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_  ;
        let param = param.as_ptr() as *const std_chi_squared_distribution___param_type;
        return {
            temporary!(__tmp_8: std_gamma_distribution___param_type = ZeroInitialization::zero_init());
            (2_f64)
                * ({
                    let __object = &raw mut (*this).gamma_;
                    temporary!(
                        __tmp_8,
                        std_gamma_distribution___param_type::constructor_2(
                            &raw mut __tmp_8,
                            (std_chi_squared_distribution___param_type::n(LvalueRef::bind(
                                &raw const (*param)
                            ),)) / (2_f64),
                            1_f64
                        )
                    );
                    std_gamma_distribution_double_ :: operator_call_12_class_std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_ ( LvalueRef::bind(__object) , LvalueRef ::bind ( g ) , LvalueRef ::bind ( & mut __tmp_8 ) , )
                })
        };
    }
    pub unsafe fn operator_call_11_class_std_linear_congruential_engine_unsigned_long__48271__0__2147483647_(
        this: LvalueRef<Self>,
        g: LvalueRef<std_linear_congruential_engine_unsigned_long__48271__0__2147483647_>,
        param: LvalueRef<Const<std_chi_squared_distribution___param_type>>,
    ) -> f64 {
        let this = this.as_ptr() as *mut std_chi_squared_distribution_double_;
        let g =
            g.as_ptr() as *mut std_linear_congruential_engine_unsigned_long__48271__0__2147483647_;
        let param = param.as_ptr() as *const std_chi_squared_distribution___param_type;
        return {
            temporary!(__tmp_9: std_gamma_distribution___param_type = ZeroInitialization::zero_init());
            (2_f64)
                * ({
                    let __object = &raw mut (*this).gamma_;
                    temporary!(
                        __tmp_9,
                        std_gamma_distribution___param_type::constructor_2(
                            &raw mut __tmp_9,
                            (std_chi_squared_distribution___param_type::n(LvalueRef::bind(
                                &raw const (*param)
                            ),)) / (2_f64),
                            1_f64
                        )
                    );
                    std_gamma_distribution_double_ :: operator_call_12_class_std_linear_congruential_engine_unsigned_long__48271__0__2147483647_ ( LvalueRef::bind(__object) , LvalueRef ::bind ( g ) , LvalueRef ::bind ( & mut __tmp_9 ) , )
                })
        };
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_cauchy_distribution___param_type {
    a_: f64,
    b_: f64,
}
impl std_cauchy_distribution___param_type {
    pub unsafe fn constructor_2(this: *mut Self, mut a: f64, mut b: f64) {
        (&raw mut (*this).a_).write(a);
        (&raw mut (*this).b_).write(b);
    }
    pub unsafe fn a(this: LvalueRef<Const<Self>>) -> f64 {
        let this = this.as_ptr() as *const std_cauchy_distribution___param_type;
        return (*this).a_;
    }
    pub unsafe fn b(this: LvalueRef<Const<Self>>) -> f64 {
        let this = this.as_ptr() as *const std_cauchy_distribution___param_type;
        return (*this).b_;
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_cauchy_distribution_double_ {
    param_: std_cauchy_distribution___param_type,
}
impl std_cauchy_distribution_double_ {
    pub unsafe fn constructor_2(this: *mut Self, mut a: f64, mut b: f64) {
        std_cauchy_distribution___param_type::constructor_2(&raw mut (*this).param_, a, b);
    }
    pub unsafe fn operator_call_11_class_std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_(
        this: LvalueRef<Self>,
        g: LvalueRef<std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_ >,
    ) -> f64 {
        let this = this.as_ptr() as *mut std_cauchy_distribution_double_;
        let g =  g.as_ptr() as *mut std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_  ;
        return {
            let _param: *const std_cauchy_distribution___param_type = &(*this).param_;
            std_cauchy_distribution_double_ :: operator_call_12_class_std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_ ( LvalueRef::bind(&raw mut (   * this   ) ) , LvalueRef ::bind ( g ) , LvalueRef ::bind ( _param ) , )
        };
    }
    pub unsafe fn operator_call_11_class_std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_(
        this: LvalueRef<Self>,
        g: LvalueRef<std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_ >,
    ) -> f64 {
        let this = this.as_ptr() as *mut std_cauchy_distribution_double_;
        let g =  g.as_ptr() as *mut std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_  ;
        return {
            let _param: *const std_cauchy_distribution___param_type = &(*this).param_;
            std_cauchy_distribution_double_ :: operator_call_12_class_std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_ ( LvalueRef::bind(&raw mut (   * this   ) ) , LvalueRef ::bind ( g ) , LvalueRef ::bind ( _param ) , )
        };
    }
    pub unsafe fn operator_call_11_class_std_linear_congruential_engine_unsigned_long__48271__0__2147483647_(
        this: LvalueRef<Self>,
        g: LvalueRef<std_linear_congruential_engine_unsigned_long__48271__0__2147483647_>,
    ) -> f64 {
        let this = this.as_ptr() as *mut std_cauchy_distribution_double_;
        let g =
            g.as_ptr() as *mut std_linear_congruential_engine_unsigned_long__48271__0__2147483647_;
        return {
            let _param: *const std_cauchy_distribution___param_type = &(*this).param_;
            std_cauchy_distribution_double_ :: operator_call_12_class_std_linear_congruential_engine_unsigned_long__48271__0__2147483647_ ( LvalueRef::bind(&raw mut (   * this   ) ) , LvalueRef ::bind ( g ) , LvalueRef ::bind ( _param ) , )
        };
    }
    pub unsafe fn operator_call_12_class_std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_(
        this: LvalueRef<Self>,
        g: LvalueRef<std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_ >,
        param: LvalueRef<Const<std_cauchy_distribution___param_type>>,
    ) -> f64 {
        let this = this.as_ptr() as *mut std_cauchy_distribution_double_;
        let g =  g.as_ptr() as *mut std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_  ;
        let param = param.as_ptr() as *const std_cauchy_distribution___param_type;
        let mut u: f64 = __canonical_76(LvalueRef::bind(g));
        'loop_: while (u) == (0.5_f64) {
            u = __canonical_76(LvalueRef::bind(g));
        }
        return (std_cauchy_distribution___param_type::a(LvalueRef::bind(&raw const (*param))))
            + ((std_cauchy_distribution___param_type::b(LvalueRef::bind(&raw const (*param))))
                * (((3.141592653589793_f64) * (u)).tan()));
    }
    pub unsafe fn operator_call_12_class_std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_(
        this: LvalueRef<Self>,
        g: LvalueRef<std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_ >,
        param: LvalueRef<Const<std_cauchy_distribution___param_type>>,
    ) -> f64 {
        let this = this.as_ptr() as *mut std_cauchy_distribution_double_;
        let g =  g.as_ptr() as *mut std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_  ;
        let param = param.as_ptr() as *const std_cauchy_distribution___param_type;
        let mut u: f64 = __canonical_78(LvalueRef::bind(g));
        'loop_: while (u) == (0.5_f64) {
            u = __canonical_78(LvalueRef::bind(g));
        }
        return (std_cauchy_distribution___param_type::a(LvalueRef::bind(&raw const (*param))))
            + ((std_cauchy_distribution___param_type::b(LvalueRef::bind(&raw const (*param))))
                * (((3.141592653589793_f64) * (u)).tan()));
    }
    pub unsafe fn operator_call_12_class_std_linear_congruential_engine_unsigned_long__48271__0__2147483647_(
        this: LvalueRef<Self>,
        g: LvalueRef<std_linear_congruential_engine_unsigned_long__48271__0__2147483647_>,
        param: LvalueRef<Const<std_cauchy_distribution___param_type>>,
    ) -> f64 {
        let this = this.as_ptr() as *mut std_cauchy_distribution_double_;
        let g =
            g.as_ptr() as *mut std_linear_congruential_engine_unsigned_long__48271__0__2147483647_;
        let param = param.as_ptr() as *const std_cauchy_distribution___param_type;
        let mut u: f64 = __canonical_80(LvalueRef::bind(g));
        'loop_: while (u) == (0.5_f64) {
            u = __canonical_80(LvalueRef::bind(g));
        }
        return (std_cauchy_distribution___param_type::a(LvalueRef::bind(&raw const (*param))))
            + ((std_cauchy_distribution___param_type::b(LvalueRef::bind(&raw const (*param))))
                * (((3.141592653589793_f64) * (u)).tan()));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_fisher_f_distribution___param_type {
    m_: f64,
    n_: f64,
}
impl std_fisher_f_distribution___param_type {
    pub unsafe fn constructor_2(this: *mut Self, mut m: f64, mut n: f64) {
        (&raw mut (*this).m_).write(m);
        (&raw mut (*this).n_).write(n);
    }
    pub unsafe fn m(this: LvalueRef<Const<Self>>) -> f64 {
        let this = this.as_ptr() as *const std_fisher_f_distribution___param_type;
        return (*this).m_;
    }
    pub unsafe fn n(this: LvalueRef<Const<Self>>) -> f64 {
        let this = this.as_ptr() as *const std_fisher_f_distribution___param_type;
        return (*this).n_;
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_fisher_f_distribution_double_ {
    param_: std_fisher_f_distribution___param_type,
    x_: std_gamma_distribution_double_,
    y_: std_gamma_distribution_double_,
}
impl std_fisher_f_distribution_double_ {
    pub unsafe fn constructor_2(this: *mut Self, mut m: f64, mut n: f64) {
        {
            temporary!(__tmp_10: std_fisher_f_distribution___param_type = ZeroInitialization::zero_init());
            std_fisher_f_distribution_double_::constructor_3(
                this,
                LvalueRef::bind(temporary!(
                    __tmp_10,
                    std_fisher_f_distribution___param_type::constructor_2(&raw mut __tmp_10, m, n)
                )),
            )
        };
    }
    pub unsafe fn constructor_3(
        this: *mut Self,
        param: LvalueRef<Const<std_fisher_f_distribution___param_type>>,
    ) {
        let param = param.as_ptr() as *const std_fisher_f_distribution___param_type;
        (&raw mut (*this).param_).write(*param);
        std_gamma_distribution_double_::constructor_2(
            &raw mut (*this).x_,
            (std_fisher_f_distribution___param_type::m(LvalueRef::bind(&raw const (*param))))
                / (2_f64),
            1_f64,
        );
        std_gamma_distribution_double_::constructor_2(
            &raw mut (*this).y_,
            (std_fisher_f_distribution___param_type::n(LvalueRef::bind(&raw const (*param))))
                / (2_f64),
            1_f64,
        );
    }
    pub unsafe fn operator_call_11_class_std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_(
        this: LvalueRef<Self>,
        g: LvalueRef<std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_ >,
    ) -> f64 {
        let this = this.as_ptr() as *mut std_fisher_f_distribution_double_;
        let g =  g.as_ptr() as *mut std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_  ;
        return {
            let _param: *const std_fisher_f_distribution___param_type = &(*this).param_;
            std_fisher_f_distribution_double_ :: operator_call_12_class_std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_ ( LvalueRef::bind(&raw mut (   * this   ) ) , LvalueRef ::bind ( g ) , LvalueRef ::bind ( _param ) , )
        };
    }
    pub unsafe fn operator_call_11_class_std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_(
        this: LvalueRef<Self>,
        g: LvalueRef<std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_ >,
    ) -> f64 {
        let this = this.as_ptr() as *mut std_fisher_f_distribution_double_;
        let g =  g.as_ptr() as *mut std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_  ;
        return {
            let _param: *const std_fisher_f_distribution___param_type = &(*this).param_;
            std_fisher_f_distribution_double_ :: operator_call_12_class_std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_ ( LvalueRef::bind(&raw mut (   * this   ) ) , LvalueRef ::bind ( g ) , LvalueRef ::bind ( _param ) , )
        };
    }
    pub unsafe fn operator_call_11_class_std_linear_congruential_engine_unsigned_long__48271__0__2147483647_(
        this: LvalueRef<Self>,
        g: LvalueRef<std_linear_congruential_engine_unsigned_long__48271__0__2147483647_>,
    ) -> f64 {
        let this = this.as_ptr() as *mut std_fisher_f_distribution_double_;
        let g =
            g.as_ptr() as *mut std_linear_congruential_engine_unsigned_long__48271__0__2147483647_;
        return {
            let _param: *const std_fisher_f_distribution___param_type = &(*this).param_;
            std_fisher_f_distribution_double_ :: operator_call_12_class_std_linear_congruential_engine_unsigned_long__48271__0__2147483647_ ( LvalueRef::bind(&raw mut (   * this   ) ) , LvalueRef ::bind ( g ) , LvalueRef ::bind ( _param ) , )
        };
    }
    pub unsafe fn operator_call_12_class_std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_(
        this: LvalueRef<Self>,
        g: LvalueRef<std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_ >,
        param: LvalueRef<Const<std_fisher_f_distribution___param_type>>,
    ) -> f64 {
        let this = this.as_ptr() as *mut std_fisher_f_distribution_double_;
        let g =  g.as_ptr() as *mut std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_  ;
        let param = param.as_ptr() as *const std_fisher_f_distribution___param_type;
        let x: f64 = {
            temporary!(__tmp_11: std_gamma_distribution___param_type = ZeroInitialization::zero_init());
            {
                let __object = &raw mut (*this).x_;
                temporary!(
                    __tmp_11,
                    std_gamma_distribution___param_type::constructor_2(
                        &raw mut __tmp_11,
                        (std_fisher_f_distribution___param_type::m(LvalueRef::bind(
                            &raw const (*param)
                        ),)) / (2_f64),
                        1_f64
                    )
                );
                std_gamma_distribution_double_ :: operator_call_12_class_std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_ ( LvalueRef::bind(__object) , LvalueRef ::bind ( g ) , LvalueRef ::bind ( & mut __tmp_11 ) , )
            }
        };
        let y: f64 = {
            temporary!(__tmp_12: std_gamma_distribution___param_type = ZeroInitialization::zero_init());
            {
                let __object = &raw mut (*this).y_;
                temporary!(
                    __tmp_12,
                    std_gamma_distribution___param_type::constructor_2(
                        &raw mut __tmp_12,
                        (std_fisher_f_distribution___param_type::n(LvalueRef::bind(
                            &raw const (*param)
                        ),)) / (2_f64),
                        1_f64
                    )
                );
                std_gamma_distribution_double_ :: operator_call_12_class_std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_ ( LvalueRef::bind(__object) , LvalueRef ::bind ( g ) , LvalueRef ::bind ( & mut __tmp_12 ) , )
            }
        };
        return ((x)
            * (std_fisher_f_distribution___param_type::n(LvalueRef::bind(&raw const (*param)))))
            / ((y)
                * (std_fisher_f_distribution___param_type::m(LvalueRef::bind(
                    &raw const (*param),
                ))));
    }
    pub unsafe fn operator_call_12_class_std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_(
        this: LvalueRef<Self>,
        g: LvalueRef<std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_ >,
        param: LvalueRef<Const<std_fisher_f_distribution___param_type>>,
    ) -> f64 {
        let this = this.as_ptr() as *mut std_fisher_f_distribution_double_;
        let g =  g.as_ptr() as *mut std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_  ;
        let param = param.as_ptr() as *const std_fisher_f_distribution___param_type;
        let x: f64 = {
            temporary!(__tmp_13: std_gamma_distribution___param_type = ZeroInitialization::zero_init());
            {
                let __object = &raw mut (*this).x_;
                temporary!(
                    __tmp_13,
                    std_gamma_distribution___param_type::constructor_2(
                        &raw mut __tmp_13,
                        (std_fisher_f_distribution___param_type::m(LvalueRef::bind(
                            &raw const (*param)
                        ),)) / (2_f64),
                        1_f64
                    )
                );
                std_gamma_distribution_double_ :: operator_call_12_class_std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_ ( LvalueRef::bind(__object) , LvalueRef ::bind ( g ) , LvalueRef ::bind ( & mut __tmp_13 ) , )
            }
        };
        let y: f64 = {
            temporary!(__tmp_14: std_gamma_distribution___param_type = ZeroInitialization::zero_init());
            {
                let __object = &raw mut (*this).y_;
                temporary!(
                    __tmp_14,
                    std_gamma_distribution___param_type::constructor_2(
                        &raw mut __tmp_14,
                        (std_fisher_f_distribution___param_type::n(LvalueRef::bind(
                            &raw const (*param)
                        ),)) / (2_f64),
                        1_f64
                    )
                );
                std_gamma_distribution_double_ :: operator_call_12_class_std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_ ( LvalueRef::bind(__object) , LvalueRef ::bind ( g ) , LvalueRef ::bind ( & mut __tmp_14 ) , )
            }
        };
        return ((x)
            * (std_fisher_f_distribution___param_type::n(LvalueRef::bind(&raw const (*param)))))
            / ((y)
                * (std_fisher_f_distribution___param_type::m(LvalueRef::bind(
                    &raw const (*param),
                ))));
    }
    pub unsafe fn operator_call_12_class_std_linear_congruential_engine_unsigned_long__48271__0__2147483647_(
        this: LvalueRef<Self>,
        g: LvalueRef<std_linear_congruential_engine_unsigned_long__48271__0__2147483647_>,
        param: LvalueRef<Const<std_fisher_f_distribution___param_type>>,
    ) -> f64 {
        let this = this.as_ptr() as *mut std_fisher_f_distribution_double_;
        let g =
            g.as_ptr() as *mut std_linear_congruential_engine_unsigned_long__48271__0__2147483647_;
        let param = param.as_ptr() as *const std_fisher_f_distribution___param_type;
        let x: f64 = {
            temporary!(__tmp_15: std_gamma_distribution___param_type = ZeroInitialization::zero_init());
            {
                let __object = &raw mut (*this).x_;
                temporary!(
                    __tmp_15,
                    std_gamma_distribution___param_type::constructor_2(
                        &raw mut __tmp_15,
                        (std_fisher_f_distribution___param_type::m(LvalueRef::bind(
                            &raw const (*param)
                        ),)) / (2_f64),
                        1_f64
                    )
                );
                std_gamma_distribution_double_ :: operator_call_12_class_std_linear_congruential_engine_unsigned_long__48271__0__2147483647_ ( LvalueRef::bind(__object) , LvalueRef ::bind ( g ) , LvalueRef ::bind ( & mut __tmp_15 ) , )
            }
        };
        let y: f64 = {
            temporary!(__tmp_16: std_gamma_distribution___param_type = ZeroInitialization::zero_init());
            {
                let __object = &raw mut (*this).y_;
                temporary!(
                    __tmp_16,
                    std_gamma_distribution___param_type::constructor_2(
                        &raw mut __tmp_16,
                        (std_fisher_f_distribution___param_type::n(LvalueRef::bind(
                            &raw const (*param)
                        ),)) / (2_f64),
                        1_f64
                    )
                );
                std_gamma_distribution_double_ :: operator_call_12_class_std_linear_congruential_engine_unsigned_long__48271__0__2147483647_ ( LvalueRef::bind(__object) , LvalueRef ::bind ( g ) , LvalueRef ::bind ( & mut __tmp_16 ) , )
            }
        };
        return ((x)
            * (std_fisher_f_distribution___param_type::n(LvalueRef::bind(&raw const (*param)))))
            / ((y)
                * (std_fisher_f_distribution___param_type::m(LvalueRef::bind(
                    &raw const (*param),
                ))));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_student_t_distribution___param_type {
    n_: f64,
}
impl std_student_t_distribution___param_type {
    pub unsafe fn constructor_2(this: *mut Self, mut n: f64) {
        (&raw mut (*this).n_).write(n);
    }
    pub unsafe fn n(this: LvalueRef<Const<Self>>) -> f64 {
        let this = this.as_ptr() as *const std_student_t_distribution___param_type;
        return (*this).n_;
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_student_t_distribution_double_ {
    param_: std_student_t_distribution___param_type,
    normal_: std_normal_distribution_double_,
    gamma_: std_gamma_distribution_double_,
}
impl std_student_t_distribution_double_ {
    pub unsafe fn constructor_2(this: *mut Self, mut n: f64) {
        {
            temporary!(__tmp_17: std_student_t_distribution___param_type = ZeroInitialization::zero_init());
            std_student_t_distribution_double_::constructor_3(
                this,
                LvalueRef::bind(temporary!(
                    __tmp_17,
                    std_student_t_distribution___param_type::constructor_2(&raw mut __tmp_17, n)
                )),
            )
        };
    }
    pub unsafe fn constructor_3(
        this: *mut Self,
        param: LvalueRef<Const<std_student_t_distribution___param_type>>,
    ) {
        let param = param.as_ptr() as *const std_student_t_distribution___param_type;
        (&raw mut (*this).param_).write(*param);
        std_normal_distribution_double_::constructor_1(&raw mut (*this).normal_);
        std_gamma_distribution_double_::constructor_2(
            &raw mut (*this).gamma_,
            (std_student_t_distribution___param_type::n(LvalueRef::bind(&raw const (*param))))
                / (2_f64),
            2_f64,
        );
    }
    pub unsafe fn operator_call_10_class_std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_(
        this: LvalueRef<Self>,
        g: LvalueRef<std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_ >,
    ) -> f64 {
        let this = this.as_ptr() as *mut std_student_t_distribution_double_;
        let g =  g.as_ptr() as *mut std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_  ;
        return {
            let _param: *const std_student_t_distribution___param_type = &(*this).param_;
            std_student_t_distribution_double_ :: operator_call_11_class_std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_ ( LvalueRef::bind(&raw mut (   * this   ) ) , LvalueRef ::bind ( g ) , LvalueRef ::bind ( _param ) , )
        };
    }
    pub unsafe fn operator_call_10_class_std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_(
        this: LvalueRef<Self>,
        g: LvalueRef<std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_ >,
    ) -> f64 {
        let this = this.as_ptr() as *mut std_student_t_distribution_double_;
        let g =  g.as_ptr() as *mut std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_  ;
        return {
            let _param: *const std_student_t_distribution___param_type = &(*this).param_;
            std_student_t_distribution_double_ :: operator_call_11_class_std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_ ( LvalueRef::bind(&raw mut (   * this   ) ) , LvalueRef ::bind ( g ) , LvalueRef ::bind ( _param ) , )
        };
    }
    pub unsafe fn operator_call_10_class_std_linear_congruential_engine_unsigned_long__48271__0__2147483647_(
        this: LvalueRef<Self>,
        g: LvalueRef<std_linear_congruential_engine_unsigned_long__48271__0__2147483647_>,
    ) -> f64 {
        let this = this.as_ptr() as *mut std_student_t_distribution_double_;
        let g =
            g.as_ptr() as *mut std_linear_congruential_engine_unsigned_long__48271__0__2147483647_;
        return {
            let _param: *const std_student_t_distribution___param_type = &(*this).param_;
            std_student_t_distribution_double_ :: operator_call_11_class_std_linear_congruential_engine_unsigned_long__48271__0__2147483647_ ( LvalueRef::bind(&raw mut (   * this   ) ) , LvalueRef ::bind ( g ) , LvalueRef ::bind ( _param ) , )
        };
    }
    pub unsafe fn operator_call_11_class_std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_(
        this: LvalueRef<Self>,
        g: LvalueRef<std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_ >,
        param: LvalueRef<Const<std_student_t_distribution___param_type>>,
    ) -> f64 {
        let this = this.as_ptr() as *mut std_student_t_distribution_double_;
        let g =  g.as_ptr() as *mut std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_  ;
        let param = param.as_ptr() as *const std_student_t_distribution___param_type;
        let x : f64 = std_normal_distribution_double_ :: operator_call_11_class_std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_ ( LvalueRef::bind(&raw mut ( * this ) . normal_ ) , LvalueRef ::bind ( g ) , ) ;
        let y: f64 = {
            temporary!(__tmp_18: std_gamma_distribution___param_type = ZeroInitialization::zero_init());
            {
                let __object = &raw mut (*this).gamma_;
                temporary!(
                    __tmp_18,
                    std_gamma_distribution___param_type::constructor_2(
                        &raw mut __tmp_18,
                        (std_student_t_distribution___param_type::n(LvalueRef::bind(
                            &raw const (*param)
                        ),)) / (2_f64),
                        2_f64
                    )
                );
                std_gamma_distribution_double_ :: operator_call_12_class_std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_ ( LvalueRef::bind(__object) , LvalueRef ::bind ( g ) , LvalueRef ::bind ( & mut __tmp_18 ) , )
            }
        };
        return (x)
            * (((std_student_t_distribution___param_type::n(LvalueRef::bind(
                &raw const (*param),
            ))) / (y))
                .sqrt());
    }
    pub unsafe fn operator_call_11_class_std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_(
        this: LvalueRef<Self>,
        g: LvalueRef<std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_ >,
        param: LvalueRef<Const<std_student_t_distribution___param_type>>,
    ) -> f64 {
        let this = this.as_ptr() as *mut std_student_t_distribution_double_;
        let g =  g.as_ptr() as *mut std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_  ;
        let param = param.as_ptr() as *const std_student_t_distribution___param_type;
        let x : f64 = std_normal_distribution_double_ :: operator_call_11_class_std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_ ( LvalueRef::bind(&raw mut ( * this ) . normal_ ) , LvalueRef ::bind ( g ) , ) ;
        let y: f64 = {
            temporary!(__tmp_19: std_gamma_distribution___param_type = ZeroInitialization::zero_init());
            {
                let __object = &raw mut (*this).gamma_;
                temporary!(
                    __tmp_19,
                    std_gamma_distribution___param_type::constructor_2(
                        &raw mut __tmp_19,
                        (std_student_t_distribution___param_type::n(LvalueRef::bind(
                            &raw const (*param)
                        ),)) / (2_f64),
                        2_f64
                    )
                );
                std_gamma_distribution_double_ :: operator_call_12_class_std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_ ( LvalueRef::bind(__object) , LvalueRef ::bind ( g ) , LvalueRef ::bind ( & mut __tmp_19 ) , )
            }
        };
        return (x)
            * (((std_student_t_distribution___param_type::n(LvalueRef::bind(
                &raw const (*param),
            ))) / (y))
                .sqrt());
    }
    pub unsafe fn operator_call_11_class_std_linear_congruential_engine_unsigned_long__48271__0__2147483647_(
        this: LvalueRef<Self>,
        g: LvalueRef<std_linear_congruential_engine_unsigned_long__48271__0__2147483647_>,
        param: LvalueRef<Const<std_student_t_distribution___param_type>>,
    ) -> f64 {
        let this = this.as_ptr() as *mut std_student_t_distribution_double_;
        let g =
            g.as_ptr() as *mut std_linear_congruential_engine_unsigned_long__48271__0__2147483647_;
        let param = param.as_ptr() as *const std_student_t_distribution___param_type;
        let x : f64 = std_normal_distribution_double_ :: operator_call_11_class_std_linear_congruential_engine_unsigned_long__48271__0__2147483647_ ( LvalueRef::bind(&raw mut ( * this ) . normal_ ) , LvalueRef ::bind ( g ) , ) ;
        let y: f64 = {
            temporary!(__tmp_20: std_gamma_distribution___param_type = ZeroInitialization::zero_init());
            {
                let __object = &raw mut (*this).gamma_;
                temporary!(
                    __tmp_20,
                    std_gamma_distribution___param_type::constructor_2(
                        &raw mut __tmp_20,
                        (std_student_t_distribution___param_type::n(LvalueRef::bind(
                            &raw const (*param)
                        ),)) / (2_f64),
                        2_f64
                    )
                );
                std_gamma_distribution_double_ :: operator_call_12_class_std_linear_congruential_engine_unsigned_long__48271__0__2147483647_ ( LvalueRef::bind(__object) , LvalueRef ::bind ( g ) , LvalueRef ::bind ( & mut __tmp_20 ) , )
            }
        };
        return (x)
            * (((std_student_t_distribution___param_type::n(LvalueRef::bind(
                &raw const (*param),
            ))) / (y))
                .sqrt());
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_weibull_distribution___param_type {
    a_: f64,
    b_: f64,
}
impl std_weibull_distribution___param_type {
    pub unsafe fn constructor_2(this: *mut Self, mut a: f64, mut b: f64) {
        (&raw mut (*this).a_).write(a);
        (&raw mut (*this).b_).write(b);
    }
    pub unsafe fn a(this: LvalueRef<Const<Self>>) -> f64 {
        let this = this.as_ptr() as *const std_weibull_distribution___param_type;
        return (*this).a_;
    }
    pub unsafe fn b(this: LvalueRef<Const<Self>>) -> f64 {
        let this = this.as_ptr() as *const std_weibull_distribution___param_type;
        return (*this).b_;
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_weibull_distribution_double_ {
    param_: std_weibull_distribution___param_type,
}
impl std_weibull_distribution_double_ {
    pub unsafe fn constructor_2(this: *mut Self, mut a: f64, mut b: f64) {
        std_weibull_distribution___param_type::constructor_2(&raw mut (*this).param_, a, b);
    }
    pub unsafe fn operator_call_11_class_std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_(
        this: LvalueRef<Self>,
        g: LvalueRef<std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_ >,
    ) -> f64 {
        let this = this.as_ptr() as *mut std_weibull_distribution_double_;
        let g =  g.as_ptr() as *mut std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_  ;
        return {
            let _param: *const std_weibull_distribution___param_type = &(*this).param_;
            std_weibull_distribution_double_ :: operator_call_12_class_std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_ ( LvalueRef::bind(&raw mut (   * this   ) ) , LvalueRef ::bind ( g ) , LvalueRef ::bind ( _param ) , )
        };
    }
    pub unsafe fn operator_call_11_class_std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_(
        this: LvalueRef<Self>,
        g: LvalueRef<std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_ >,
    ) -> f64 {
        let this = this.as_ptr() as *mut std_weibull_distribution_double_;
        let g =  g.as_ptr() as *mut std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_  ;
        return {
            let _param: *const std_weibull_distribution___param_type = &(*this).param_;
            std_weibull_distribution_double_ :: operator_call_12_class_std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_ ( LvalueRef::bind(&raw mut (   * this   ) ) , LvalueRef ::bind ( g ) , LvalueRef ::bind ( _param ) , )
        };
    }
    pub unsafe fn operator_call_11_class_std_linear_congruential_engine_unsigned_long__48271__0__2147483647_(
        this: LvalueRef<Self>,
        g: LvalueRef<std_linear_congruential_engine_unsigned_long__48271__0__2147483647_>,
    ) -> f64 {
        let this = this.as_ptr() as *mut std_weibull_distribution_double_;
        let g =
            g.as_ptr() as *mut std_linear_congruential_engine_unsigned_long__48271__0__2147483647_;
        return {
            let _param: *const std_weibull_distribution___param_type = &(*this).param_;
            std_weibull_distribution_double_ :: operator_call_12_class_std_linear_congruential_engine_unsigned_long__48271__0__2147483647_ ( LvalueRef::bind(&raw mut (   * this   ) ) , LvalueRef ::bind ( g ) , LvalueRef ::bind ( _param ) , )
        };
    }
    pub unsafe fn operator_call_12_class_std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_(
        this: LvalueRef<Self>,
        g: LvalueRef<std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_ >,
        param: LvalueRef<Const<std_weibull_distribution___param_type>>,
    ) -> f64 {
        let this = this.as_ptr() as *mut std_weibull_distribution_double_;
        let g =  g.as_ptr() as *mut std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_  ;
        let param = param.as_ptr() as *const std_weibull_distribution___param_type;
        return (std_weibull_distribution___param_type::b(LvalueRef::bind(&raw const (*param))))
            * ((-((1_f64) - (__canonical_76(LvalueRef::bind(g)))).ln()).powf(
                (1_f64)
                    / (std_weibull_distribution___param_type::a(LvalueRef::bind(
                        &raw const (*param),
                    ))),
            ));
    }
    pub unsafe fn operator_call_12_class_std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_(
        this: LvalueRef<Self>,
        g: LvalueRef<std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_ >,
        param: LvalueRef<Const<std_weibull_distribution___param_type>>,
    ) -> f64 {
        let this = this.as_ptr() as *mut std_weibull_distribution_double_;
        let g =  g.as_ptr() as *mut std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_  ;
        let param = param.as_ptr() as *const std_weibull_distribution___param_type;
        return (std_weibull_distribution___param_type::b(LvalueRef::bind(&raw const (*param))))
            * ((-((1_f64) - (__canonical_78(LvalueRef::bind(g)))).ln()).powf(
                (1_f64)
                    / (std_weibull_distribution___param_type::a(LvalueRef::bind(
                        &raw const (*param),
                    ))),
            ));
    }
    pub unsafe fn operator_call_12_class_std_linear_congruential_engine_unsigned_long__48271__0__2147483647_(
        this: LvalueRef<Self>,
        g: LvalueRef<std_linear_congruential_engine_unsigned_long__48271__0__2147483647_>,
        param: LvalueRef<Const<std_weibull_distribution___param_type>>,
    ) -> f64 {
        let this = this.as_ptr() as *mut std_weibull_distribution_double_;
        let g =
            g.as_ptr() as *mut std_linear_congruential_engine_unsigned_long__48271__0__2147483647_;
        let param = param.as_ptr() as *const std_weibull_distribution___param_type;
        return (std_weibull_distribution___param_type::b(LvalueRef::bind(&raw const (*param))))
            * ((-((1_f64) - (__canonical_80(LvalueRef::bind(g)))).ln()).powf(
                (1_f64)
                    / (std_weibull_distribution___param_type::a(LvalueRef::bind(
                        &raw const (*param),
                    ))),
            ));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_extreme_value_distribution___param_type {
    a_: f64,
    b_: f64,
}
impl std_extreme_value_distribution___param_type {
    pub unsafe fn constructor_2(this: *mut Self, mut a: f64, mut b: f64) {
        (&raw mut (*this).a_).write(a);
        (&raw mut (*this).b_).write(b);
    }
    pub unsafe fn a(this: LvalueRef<Const<Self>>) -> f64 {
        let this = this.as_ptr() as *const std_extreme_value_distribution___param_type;
        return (*this).a_;
    }
    pub unsafe fn b(this: LvalueRef<Const<Self>>) -> f64 {
        let this = this.as_ptr() as *const std_extreme_value_distribution___param_type;
        return (*this).b_;
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_extreme_value_distribution_double_ {
    param_: std_extreme_value_distribution___param_type,
}
impl std_extreme_value_distribution_double_ {
    pub unsafe fn constructor_2(this: *mut Self, mut a: f64, mut b: f64) {
        std_extreme_value_distribution___param_type::constructor_2(&raw mut (*this).param_, a, b);
    }
    pub unsafe fn operator_call_11_class_std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_(
        this: LvalueRef<Self>,
        g: LvalueRef<std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_ >,
    ) -> f64 {
        let this = this.as_ptr() as *mut std_extreme_value_distribution_double_;
        let g =  g.as_ptr() as *mut std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_  ;
        return {
            let _param: *const std_extreme_value_distribution___param_type = &(*this).param_;
            std_extreme_value_distribution_double_ :: operator_call_12_class_std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_ ( LvalueRef::bind(&raw mut (   * this   ) ) , LvalueRef ::bind ( g ) , LvalueRef ::bind ( _param ) , )
        };
    }
    pub unsafe fn operator_call_11_class_std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_(
        this: LvalueRef<Self>,
        g: LvalueRef<std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_ >,
    ) -> f64 {
        let this = this.as_ptr() as *mut std_extreme_value_distribution_double_;
        let g =  g.as_ptr() as *mut std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_  ;
        return {
            let _param: *const std_extreme_value_distribution___param_type = &(*this).param_;
            std_extreme_value_distribution_double_ :: operator_call_12_class_std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_ ( LvalueRef::bind(&raw mut (   * this   ) ) , LvalueRef ::bind ( g ) , LvalueRef ::bind ( _param ) , )
        };
    }
    pub unsafe fn operator_call_11_class_std_linear_congruential_engine_unsigned_long__48271__0__2147483647_(
        this: LvalueRef<Self>,
        g: LvalueRef<std_linear_congruential_engine_unsigned_long__48271__0__2147483647_>,
    ) -> f64 {
        let this = this.as_ptr() as *mut std_extreme_value_distribution_double_;
        let g =
            g.as_ptr() as *mut std_linear_congruential_engine_unsigned_long__48271__0__2147483647_;
        return {
            let _param: *const std_extreme_value_distribution___param_type = &(*this).param_;
            std_extreme_value_distribution_double_ :: operator_call_12_class_std_linear_congruential_engine_unsigned_long__48271__0__2147483647_ ( LvalueRef::bind(&raw mut (   * this   ) ) , LvalueRef ::bind ( g ) , LvalueRef ::bind ( _param ) , )
        };
    }
    pub unsafe fn operator_call_12_class_std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_(
        this: LvalueRef<Self>,
        g: LvalueRef<std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_ >,
        param: LvalueRef<Const<std_extreme_value_distribution___param_type>>,
    ) -> f64 {
        let this = this.as_ptr() as *mut std_extreme_value_distribution_double_;
        let g =  g.as_ptr() as *mut std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_  ;
        let param = param.as_ptr() as *const std_extreme_value_distribution___param_type;
        return (std_extreme_value_distribution___param_type::a(LvalueRef::bind(
            &raw const (*param),
        ))) - ((std_extreme_value_distribution___param_type::b(LvalueRef::bind(
            &raw const (*param),
        ))) * ((-((1_f64) - (__canonical_76(LvalueRef::bind(g)))).ln()).ln()));
    }
    pub unsafe fn operator_call_12_class_std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_(
        this: LvalueRef<Self>,
        g: LvalueRef<std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_ >,
        param: LvalueRef<Const<std_extreme_value_distribution___param_type>>,
    ) -> f64 {
        let this = this.as_ptr() as *mut std_extreme_value_distribution_double_;
        let g =  g.as_ptr() as *mut std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_  ;
        let param = param.as_ptr() as *const std_extreme_value_distribution___param_type;
        return (std_extreme_value_distribution___param_type::a(LvalueRef::bind(
            &raw const (*param),
        ))) - ((std_extreme_value_distribution___param_type::b(LvalueRef::bind(
            &raw const (*param),
        ))) * ((-((1_f64) - (__canonical_78(LvalueRef::bind(g)))).ln()).ln()));
    }
    pub unsafe fn operator_call_12_class_std_linear_congruential_engine_unsigned_long__48271__0__2147483647_(
        this: LvalueRef<Self>,
        g: LvalueRef<std_linear_congruential_engine_unsigned_long__48271__0__2147483647_>,
        param: LvalueRef<Const<std_extreme_value_distribution___param_type>>,
    ) -> f64 {
        let this = this.as_ptr() as *mut std_extreme_value_distribution_double_;
        let g =
            g.as_ptr() as *mut std_linear_congruential_engine_unsigned_long__48271__0__2147483647_;
        let param = param.as_ptr() as *const std_extreme_value_distribution___param_type;
        return (std_extreme_value_distribution___param_type::a(LvalueRef::bind(
            &raw const (*param),
        ))) - ((std_extreme_value_distribution___param_type::b(LvalueRef::bind(
            &raw const (*param),
        ))) * ((-((1_f64) - (__canonical_80(LvalueRef::bind(g)))).ln()).ln()));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_geometric_distribution___param_type {
    p_: f64,
}
impl std_geometric_distribution___param_type {
    pub unsafe fn constructor_2(this: *mut Self, mut p: f64) {
        (&raw mut (*this).p_).write(p);
    }
    pub unsafe fn p(this: LvalueRef<Const<Self>>) -> f64 {
        let this = this.as_ptr() as *const std_geometric_distribution___param_type;
        return (*this).p_;
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_geometric_distribution_int_ {
    param_: std_geometric_distribution___param_type,
}
impl std_geometric_distribution_int_ {
    pub unsafe fn constructor_2(this: *mut Self, mut p: f64) {
        std_geometric_distribution___param_type::constructor_2(&raw mut (*this).param_, p);
    }
    pub unsafe fn operator_call_10_class_std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_(
        this: LvalueRef<Self>,
        g: LvalueRef<std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_ >,
    ) -> i32 {
        let this = this.as_ptr() as *mut std_geometric_distribution_int_;
        let g =  g.as_ptr() as *mut std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_  ;
        return {
            let _param: *const std_geometric_distribution___param_type = &(*this).param_;
            std_geometric_distribution_int_ :: operator_call_11_class_std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_ ( LvalueRef::bind(&raw mut (   * this   ) ) , LvalueRef ::bind ( g ) , LvalueRef ::bind ( _param ) , )
        };
    }
    pub unsafe fn operator_call_10_class_std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_(
        this: LvalueRef<Self>,
        g: LvalueRef<std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_ >,
    ) -> i32 {
        let this = this.as_ptr() as *mut std_geometric_distribution_int_;
        let g =  g.as_ptr() as *mut std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_  ;
        return {
            let _param: *const std_geometric_distribution___param_type = &(*this).param_;
            std_geometric_distribution_int_ :: operator_call_11_class_std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_ ( LvalueRef::bind(&raw mut (   * this   ) ) , LvalueRef ::bind ( g ) , LvalueRef ::bind ( _param ) , )
        };
    }
    pub unsafe fn operator_call_10_class_std_linear_congruential_engine_unsigned_long__48271__0__2147483647_(
        this: LvalueRef<Self>,
        g: LvalueRef<std_linear_congruential_engine_unsigned_long__48271__0__2147483647_>,
    ) -> i32 {
        let this = this.as_ptr() as *mut std_geometric_distribution_int_;
        let g =
            g.as_ptr() as *mut std_linear_congruential_engine_unsigned_long__48271__0__2147483647_;
        return {
            let _param: *const std_geometric_distribution___param_type = &(*this).param_;
            std_geometric_distribution_int_ :: operator_call_11_class_std_linear_congruential_engine_unsigned_long__48271__0__2147483647_ ( LvalueRef::bind(&raw mut (   * this   ) ) , LvalueRef ::bind ( g ) , LvalueRef ::bind ( _param ) , )
        };
    }
    pub unsafe fn operator_call_11_class_std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_(
        this: LvalueRef<Self>,
        g: LvalueRef<std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_ >,
        param: LvalueRef<Const<std_geometric_distribution___param_type>>,
    ) -> i32 {
        let this = this.as_ptr() as *mut std_geometric_distribution_int_;
        let g =  g.as_ptr() as *mut std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_  ;
        let param = param.as_ptr() as *const std_geometric_distribution___param_type;
        let naf: f64 = ((1_f64) - (2.220446049250313e-16_f64 as f64)) / (2_f64);
        let end: f64 = ((<i32>::MAX) as f64) + (naf);
        let mut result: f64 = 0_f64;
        let mut __do_while = true;
        'loop_: while __do_while || ((result) >= (end)) {
            __do_while = false;
            result = ((((1_f64) - (__canonical_76(LvalueRef::bind(g)))).ln())
                / (((1_f64)
                    - (std_geometric_distribution___param_type::p(LvalueRef::bind(
                        &raw const (*param),
                    ))))
                .ln()))
            .floor();
        }
        return ((result) + (naf)) as i32;
    }
    pub unsafe fn operator_call_11_class_std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_(
        this: LvalueRef<Self>,
        g: LvalueRef<std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_ >,
        param: LvalueRef<Const<std_geometric_distribution___param_type>>,
    ) -> i32 {
        let this = this.as_ptr() as *mut std_geometric_distribution_int_;
        let g =  g.as_ptr() as *mut std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_  ;
        let param = param.as_ptr() as *const std_geometric_distribution___param_type;
        let naf: f64 = ((1_f64) - (2.220446049250313e-16_f64 as f64)) / (2_f64);
        let end: f64 = ((<i32>::MAX) as f64) + (naf);
        let mut result: f64 = 0_f64;
        let mut __do_while = true;
        'loop_: while __do_while || ((result) >= (end)) {
            __do_while = false;
            result = ((((1_f64) - (__canonical_78(LvalueRef::bind(g)))).ln())
                / (((1_f64)
                    - (std_geometric_distribution___param_type::p(LvalueRef::bind(
                        &raw const (*param),
                    ))))
                .ln()))
            .floor();
        }
        return ((result) + (naf)) as i32;
    }
    pub unsafe fn operator_call_11_class_std_linear_congruential_engine_unsigned_long__48271__0__2147483647_(
        this: LvalueRef<Self>,
        g: LvalueRef<std_linear_congruential_engine_unsigned_long__48271__0__2147483647_>,
        param: LvalueRef<Const<std_geometric_distribution___param_type>>,
    ) -> i32 {
        let this = this.as_ptr() as *mut std_geometric_distribution_int_;
        let g =
            g.as_ptr() as *mut std_linear_congruential_engine_unsigned_long__48271__0__2147483647_;
        let param = param.as_ptr() as *const std_geometric_distribution___param_type;
        let naf: f64 = ((1_f64) - (2.220446049250313e-16_f64 as f64)) / (2_f64);
        let end: f64 = ((<i32>::MAX) as f64) + (naf);
        let mut result: f64 = 0_f64;
        let mut __do_while = true;
        'loop_: while __do_while || ((result) >= (end)) {
            __do_while = false;
            result = ((((1_f64) - (__canonical_80(LvalueRef::bind(g)))).ln())
                / (((1_f64)
                    - (std_geometric_distribution___param_type::p(LvalueRef::bind(
                        &raw const (*param),
                    ))))
                .ln()))
            .floor();
        }
        return ((result) + (naf)) as i32;
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_poisson_distribution___param_type {
    mean_: f64,
}
impl std_poisson_distribution___param_type {
    pub unsafe fn constructor_2(this: *mut Self, mut mean: f64) {
        (&raw mut (*this).mean_).write(mean);
    }
    pub unsafe fn mean(this: LvalueRef<Const<Self>>) -> f64 {
        let this = this.as_ptr() as *const std_poisson_distribution___param_type;
        return (*this).mean_;
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_poisson_distribution_int_ {
    param_: std_poisson_distribution___param_type,
    normal_: std_normal_distribution_double_,
}
impl std_poisson_distribution_int_ {
    pub unsafe fn constructor_2(this: *mut Self, mut mean: f64) {
        std_poisson_distribution___param_type::constructor_2(&raw mut (*this).param_, mean);
        std_normal_distribution_double_::constructor_1(&raw mut (*this).normal_);
    }
    pub unsafe fn operator_call_10_class_std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_(
        this: LvalueRef<Self>,
        g: LvalueRef<std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_ >,
    ) -> i32 {
        let this = this.as_ptr() as *mut std_poisson_distribution_int_;
        let g =  g.as_ptr() as *mut std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_  ;
        return {
            let _param: *const std_poisson_distribution___param_type = &(*this).param_;
            std_poisson_distribution_int_ :: operator_call_11_class_std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_ ( LvalueRef::bind(&raw mut (   * this   ) ) , LvalueRef ::bind ( g ) , LvalueRef ::bind ( _param ) , )
        };
    }
    pub unsafe fn operator_call_10_class_std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_(
        this: LvalueRef<Self>,
        g: LvalueRef<std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_ >,
    ) -> i32 {
        let this = this.as_ptr() as *mut std_poisson_distribution_int_;
        let g =  g.as_ptr() as *mut std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_  ;
        return {
            let _param: *const std_poisson_distribution___param_type = &(*this).param_;
            std_poisson_distribution_int_ :: operator_call_11_class_std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_ ( LvalueRef::bind(&raw mut (   * this   ) ) , LvalueRef ::bind ( g ) , LvalueRef ::bind ( _param ) , )
        };
    }
    pub unsafe fn operator_call_10_class_std_linear_congruential_engine_unsigned_long__48271__0__2147483647_(
        this: LvalueRef<Self>,
        g: LvalueRef<std_linear_congruential_engine_unsigned_long__48271__0__2147483647_>,
    ) -> i32 {
        let this = this.as_ptr() as *mut std_poisson_distribution_int_;
        let g =
            g.as_ptr() as *mut std_linear_congruential_engine_unsigned_long__48271__0__2147483647_;
        return {
            let _param: *const std_poisson_distribution___param_type = &(*this).param_;
            std_poisson_distribution_int_ :: operator_call_11_class_std_linear_congruential_engine_unsigned_long__48271__0__2147483647_ ( LvalueRef::bind(&raw mut (   * this   ) ) , LvalueRef ::bind ( g ) , LvalueRef ::bind ( _param ) , )
        };
    }
    pub unsafe fn operator_call_11_class_std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_(
        this: LvalueRef<Self>,
        g: LvalueRef<std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_ >,
        param: LvalueRef<Const<std_poisson_distribution___param_type>>,
    ) -> i32 {
        let this = this.as_ptr() as *mut std_poisson_distribution_int_;
        let g =  g.as_ptr() as *mut std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_  ;
        let param = param.as_ptr() as *const std_poisson_distribution___param_type;
        let mean: f64 =
            std_poisson_distribution___param_type::mean(LvalueRef::bind(&raw const (*param)));
        if (mean) < (12_f64) {
            let end: f64 = (-mean).exp();
            let mut count: i32 = 0;
            let mut product: f64 = __canonical_76(LvalueRef::bind(g));
            'loop_: while (product) > (end) {
                product *= __canonical_76(LvalueRef::bind(g));
                count.prefix_inc();
            }
            return count;
        }
        let m: f64 = (mean).floor();
        let pi_4: f64 = 0.7853981633974483_f64;
        let sm: f64 = (m).sqrt();
        let dx: f64 = (((2_f64) * (m)) * ((((32_f64) * (m)) / (pi_4)).ln())).sqrt();
        let d: f64 = ((6_f64).max((m).min(dx))).round();
        let cx: f64 = ((2_f64) * (m)) + (d);
        let scx: f64 = ((cx) / (2_f64)).sqrt();
        let inverse_cx: f64 = (1_f64) / (cx);
        let c1: f64 = (sm) * (1.2533141373155003_f64);
        let c2: f64 = ((((pi_4) * (cx)).sqrt()) * ((inverse_cx).exp())) + (c1);
        let c3: f64 = (c2) + (1_f64);
        let c4: f64 = (c3) + (1_f64);
        let inverse_78: f64 = 0.01282051282051282_f64;
        let c5: f64 = (c4) + ((inverse_78).exp());
        let c: f64 = ((((2_f64) * (cx))
            * ((((-d) * (inverse_cx)) * ((1_f64) + ((d) / (2_f64)))).exp()))
            / (d))
            + (c5);
        let naf: f64 = ((1_f64) - (2.220446049250313e-16_f64 as f64)) / (2_f64);
        let end: f64 = ((<i32>::MAX) as f64) + (naf);
        'loop_: while true {
            let u: f64 = (c) * (__canonical_76(LvalueRef::bind(g)));
            let e: f64 = -((1_f64) - (__canonical_76(LvalueRef::bind(g)))).ln();
            let mut w: f64 = 0_f64;
            let mut x: f64 = 0_f64;
            if (u) <= (c1) {
                let n : f64 = std_normal_distribution_double_ :: operator_call_11_class_std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_ ( LvalueRef::bind(&raw mut ( * this ) . normal_ ) , LvalueRef ::bind ( g ) , ) ;
                x = (((-(n).abs()) * (sm)) - (1_f64)).floor();
                w = ((-n) * (n)) / (2_f64);
                if (x) < (-m) {
                    continue 'loop_;
                }
            } else if (u) <= (c2) {
                let y : f64 =   ( 1_f64 ) + (   ( (std_normal_distribution_double_ :: operator_call_11_class_std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_ ( LvalueRef::bind(&raw mut ( * this ) . normal_ ) , LvalueRef ::bind ( g ) , ) ).abs() ) * ( scx )   )   ;
                x = (y).ceil();
                w = ((y) * ((2_f64) - (y))) * (inverse_cx);
                if (x) > (d) {
                    continue 'loop_;
                }
            } else if (u) <= (c3) {
                x = -1_i32 as f64;
            } else if (u) <= (c4) {
                x = 0_f64;
            } else if (u) <= (c5) {
                x = 1_f64;
                w = inverse_78;
            } else {
                let v: f64 = -((1_f64) - (__canonical_76(LvalueRef::bind(g)))).ln();
                let y: f64 = (d) + ((((v) * (2_f64)) * (cx)) / (d));
                x = (y).ceil();
                w = ((-d) * (inverse_cx)) * ((1_f64) + ((y) / (2_f64)));
            }
            if ((((w) - (e)) - ((x) * ((mean).ln())))
                <= ((libcc2rs::math::lgamma((m) + (1_f64)))
                    - (libcc2rs::math::lgamma(((x) + (m)) + (1_f64)))))
                && (((x) + (m)) < (end))
            {
                return (((x) + (m)) + (naf)) as i32;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn operator_call_11_class_std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_(
        this: LvalueRef<Self>,
        g: LvalueRef<std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_ >,
        param: LvalueRef<Const<std_poisson_distribution___param_type>>,
    ) -> i32 {
        let this = this.as_ptr() as *mut std_poisson_distribution_int_;
        let g =  g.as_ptr() as *mut std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_  ;
        let param = param.as_ptr() as *const std_poisson_distribution___param_type;
        let mean: f64 =
            std_poisson_distribution___param_type::mean(LvalueRef::bind(&raw const (*param)));
        if (mean) < (12_f64) {
            let end: f64 = (-mean).exp();
            let mut count: i32 = 0;
            let mut product: f64 = __canonical_78(LvalueRef::bind(g));
            'loop_: while (product) > (end) {
                product *= __canonical_78(LvalueRef::bind(g));
                count.prefix_inc();
            }
            return count;
        }
        let m: f64 = (mean).floor();
        let pi_4: f64 = 0.7853981633974483_f64;
        let sm: f64 = (m).sqrt();
        let dx: f64 = (((2_f64) * (m)) * ((((32_f64) * (m)) / (pi_4)).ln())).sqrt();
        let d: f64 = ((6_f64).max((m).min(dx))).round();
        let cx: f64 = ((2_f64) * (m)) + (d);
        let scx: f64 = ((cx) / (2_f64)).sqrt();
        let inverse_cx: f64 = (1_f64) / (cx);
        let c1: f64 = (sm) * (1.2533141373155003_f64);
        let c2: f64 = ((((pi_4) * (cx)).sqrt()) * ((inverse_cx).exp())) + (c1);
        let c3: f64 = (c2) + (1_f64);
        let c4: f64 = (c3) + (1_f64);
        let inverse_78: f64 = 0.01282051282051282_f64;
        let c5: f64 = (c4) + ((inverse_78).exp());
        let c: f64 = ((((2_f64) * (cx))
            * ((((-d) * (inverse_cx)) * ((1_f64) + ((d) / (2_f64)))).exp()))
            / (d))
            + (c5);
        let naf: f64 = ((1_f64) - (2.220446049250313e-16_f64 as f64)) / (2_f64);
        let end: f64 = ((<i32>::MAX) as f64) + (naf);
        'loop_: while true {
            let u: f64 = (c) * (__canonical_78(LvalueRef::bind(g)));
            let e: f64 = -((1_f64) - (__canonical_78(LvalueRef::bind(g)))).ln();
            let mut w: f64 = 0_f64;
            let mut x: f64 = 0_f64;
            if (u) <= (c1) {
                let n : f64 = std_normal_distribution_double_ :: operator_call_11_class_std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_ ( LvalueRef::bind(&raw mut ( * this ) . normal_ ) , LvalueRef ::bind ( g ) , ) ;
                x = (((-(n).abs()) * (sm)) - (1_f64)).floor();
                w = ((-n) * (n)) / (2_f64);
                if (x) < (-m) {
                    continue 'loop_;
                }
            } else if (u) <= (c2) {
                let y : f64 =   ( 1_f64 ) + (   ( (std_normal_distribution_double_ :: operator_call_11_class_std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_ ( LvalueRef::bind(&raw mut ( * this ) . normal_ ) , LvalueRef ::bind ( g ) , ) ).abs() ) * ( scx )   )   ;
                x = (y).ceil();
                w = ((y) * ((2_f64) - (y))) * (inverse_cx);
                if (x) > (d) {
                    continue 'loop_;
                }
            } else if (u) <= (c3) {
                x = -1_i32 as f64;
            } else if (u) <= (c4) {
                x = 0_f64;
            } else if (u) <= (c5) {
                x = 1_f64;
                w = inverse_78;
            } else {
                let v: f64 = -((1_f64) - (__canonical_78(LvalueRef::bind(g)))).ln();
                let y: f64 = (d) + ((((v) * (2_f64)) * (cx)) / (d));
                x = (y).ceil();
                w = ((-d) * (inverse_cx)) * ((1_f64) + ((y) / (2_f64)));
            }
            if ((((w) - (e)) - ((x) * ((mean).ln())))
                <= ((libcc2rs::math::lgamma((m) + (1_f64)))
                    - (libcc2rs::math::lgamma(((x) + (m)) + (1_f64)))))
                && (((x) + (m)) < (end))
            {
                return (((x) + (m)) + (naf)) as i32;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn operator_call_11_class_std_linear_congruential_engine_unsigned_long__48271__0__2147483647_(
        this: LvalueRef<Self>,
        g: LvalueRef<std_linear_congruential_engine_unsigned_long__48271__0__2147483647_>,
        param: LvalueRef<Const<std_poisson_distribution___param_type>>,
    ) -> i32 {
        let this = this.as_ptr() as *mut std_poisson_distribution_int_;
        let g =
            g.as_ptr() as *mut std_linear_congruential_engine_unsigned_long__48271__0__2147483647_;
        let param = param.as_ptr() as *const std_poisson_distribution___param_type;
        let mean: f64 =
            std_poisson_distribution___param_type::mean(LvalueRef::bind(&raw const (*param)));
        if (mean) < (12_f64) {
            let end: f64 = (-mean).exp();
            let mut count: i32 = 0;
            let mut product: f64 = __canonical_80(LvalueRef::bind(g));
            'loop_: while (product) > (end) {
                product *= __canonical_80(LvalueRef::bind(g));
                count.prefix_inc();
            }
            return count;
        }
        let m: f64 = (mean).floor();
        let pi_4: f64 = 0.7853981633974483_f64;
        let sm: f64 = (m).sqrt();
        let dx: f64 = (((2_f64) * (m)) * ((((32_f64) * (m)) / (pi_4)).ln())).sqrt();
        let d: f64 = ((6_f64).max((m).min(dx))).round();
        let cx: f64 = ((2_f64) * (m)) + (d);
        let scx: f64 = ((cx) / (2_f64)).sqrt();
        let inverse_cx: f64 = (1_f64) / (cx);
        let c1: f64 = (sm) * (1.2533141373155003_f64);
        let c2: f64 = ((((pi_4) * (cx)).sqrt()) * ((inverse_cx).exp())) + (c1);
        let c3: f64 = (c2) + (1_f64);
        let c4: f64 = (c3) + (1_f64);
        let inverse_78: f64 = 0.01282051282051282_f64;
        let c5: f64 = (c4) + ((inverse_78).exp());
        let c: f64 = ((((2_f64) * (cx))
            * ((((-d) * (inverse_cx)) * ((1_f64) + ((d) / (2_f64)))).exp()))
            / (d))
            + (c5);
        let naf: f64 = ((1_f64) - (2.220446049250313e-16_f64 as f64)) / (2_f64);
        let end: f64 = ((<i32>::MAX) as f64) + (naf);
        'loop_: while true {
            let u: f64 = (c) * (__canonical_80(LvalueRef::bind(g)));
            let e: f64 = -((1_f64) - (__canonical_80(LvalueRef::bind(g)))).ln();
            let mut w: f64 = 0_f64;
            let mut x: f64 = 0_f64;
            if (u) <= (c1) {
                let n : f64 = std_normal_distribution_double_ :: operator_call_11_class_std_linear_congruential_engine_unsigned_long__48271__0__2147483647_ ( LvalueRef::bind(&raw mut ( * this ) . normal_ ) , LvalueRef ::bind ( g ) , ) ;
                x = (((-(n).abs()) * (sm)) - (1_f64)).floor();
                w = ((-n) * (n)) / (2_f64);
                if (x) < (-m) {
                    continue 'loop_;
                }
            } else if (u) <= (c2) {
                let y : f64 =   ( 1_f64 ) + (   ( (std_normal_distribution_double_ :: operator_call_11_class_std_linear_congruential_engine_unsigned_long__48271__0__2147483647_ ( LvalueRef::bind(&raw mut ( * this ) . normal_ ) , LvalueRef ::bind ( g ) , ) ).abs() ) * ( scx )   )   ;
                x = (y).ceil();
                w = ((y) * ((2_f64) - (y))) * (inverse_cx);
                if (x) > (d) {
                    continue 'loop_;
                }
            } else if (u) <= (c3) {
                x = -1_i32 as f64;
            } else if (u) <= (c4) {
                x = 0_f64;
            } else if (u) <= (c5) {
                x = 1_f64;
                w = inverse_78;
            } else {
                let v: f64 = -((1_f64) - (__canonical_80(LvalueRef::bind(g)))).ln();
                let y: f64 = (d) + ((((v) * (2_f64)) * (cx)) / (d));
                x = (y).ceil();
                w = ((-d) * (inverse_cx)) * ((1_f64) + ((y) / (2_f64)));
            }
            if ((((w) - (e)) - ((x) * ((mean).ln())))
                <= ((libcc2rs::math::lgamma((m) + (1_f64)))
                    - (libcc2rs::math::lgamma(((x) + (m)) + (1_f64)))))
                && (((x) + (m)) < (end))
            {
                return (((x) + (m)) + (naf)) as i32;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_binomial_distribution___param_type {
    t_: i32,
    p_: f64,
}
impl std_binomial_distribution___param_type {
    pub unsafe fn constructor_2(this: *mut Self, mut t: i32, mut p: f64) {
        (&raw mut (*this).t_).write(t);
        (&raw mut (*this).p_).write(p);
    }
    pub unsafe fn t(this: LvalueRef<Const<Self>>) -> i32 {
        let this = this.as_ptr() as *const std_binomial_distribution___param_type;
        return (*this).t_;
    }
    pub unsafe fn p(this: LvalueRef<Const<Self>>) -> f64 {
        let this = this.as_ptr() as *const std_binomial_distribution___param_type;
        return (*this).p_;
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_binomial_distribution_int_ {
    param_: std_binomial_distribution___param_type,
}
impl std_binomial_distribution_int_ {
    pub unsafe fn constructor_2(this: *mut Self, mut t: i32, mut p: f64) {
        std_binomial_distribution___param_type::constructor_2(&raw mut (*this).param_, t, p);
    }
    pub unsafe fn operator_call_11_class_std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_(
        this: LvalueRef<Self>,
        g: LvalueRef<std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_ >,
    ) -> i32 {
        let this = this.as_ptr() as *mut std_binomial_distribution_int_;
        let g =  g.as_ptr() as *mut std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_  ;
        return {
            let _param: *const std_binomial_distribution___param_type = &(*this).param_;
            std_binomial_distribution_int_ :: operator_call_12_class_std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_ ( LvalueRef::bind(&raw mut (   * this   ) ) , LvalueRef ::bind ( g ) , LvalueRef ::bind ( _param ) , )
        };
    }
    pub unsafe fn operator_call_11_class_std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_(
        this: LvalueRef<Self>,
        g: LvalueRef<std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_ >,
    ) -> i32 {
        let this = this.as_ptr() as *mut std_binomial_distribution_int_;
        let g =  g.as_ptr() as *mut std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_  ;
        return {
            let _param: *const std_binomial_distribution___param_type = &(*this).param_;
            std_binomial_distribution_int_ :: operator_call_12_class_std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_ ( LvalueRef::bind(&raw mut (   * this   ) ) , LvalueRef ::bind ( g ) , LvalueRef ::bind ( _param ) , )
        };
    }
    pub unsafe fn operator_call_11_class_std_linear_congruential_engine_unsigned_long__48271__0__2147483647_(
        this: LvalueRef<Self>,
        g: LvalueRef<std_linear_congruential_engine_unsigned_long__48271__0__2147483647_>,
    ) -> i32 {
        let this = this.as_ptr() as *mut std_binomial_distribution_int_;
        let g =
            g.as_ptr() as *mut std_linear_congruential_engine_unsigned_long__48271__0__2147483647_;
        return {
            let _param: *const std_binomial_distribution___param_type = &(*this).param_;
            std_binomial_distribution_int_ :: operator_call_12_class_std_linear_congruential_engine_unsigned_long__48271__0__2147483647_ ( LvalueRef::bind(&raw mut (   * this   ) ) , LvalueRef ::bind ( g ) , LvalueRef ::bind ( _param ) , )
        };
    }
    pub unsafe fn operator_call_12_class_std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_(
        this: LvalueRef<Self>,
        g: LvalueRef<std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_ >,
        param: LvalueRef<Const<std_binomial_distribution___param_type>>,
    ) -> i32 {
        let this = this.as_ptr() as *mut std_binomial_distribution_int_;
        let g =  g.as_ptr() as *mut std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_  ;
        let param = param.as_ptr() as *const std_binomial_distribution___param_type;
        let p: f64 =
            if (std_binomial_distribution___param_type::p(LvalueRef::bind(&raw const (*param))))
                <= (0.5_f64)
            {
                std_binomial_distribution___param_type::p(LvalueRef::bind(&raw const (*param)))
            } else {
                (1_f64)
                    - (std_binomial_distribution___param_type::p(LvalueRef::bind(
                        &raw const (*param),
                    )))
            };
        let end: f64 = -((1_f64) - (p)).ln();
        let mut count: i32 = 0;
        let mut sum: f64 = 0_f64;
        'loop_: while (count)
            != (std_binomial_distribution___param_type::t(LvalueRef::bind(&raw const (*param))))
        {
            sum += (-((1_f64) - (__canonical_76(LvalueRef::bind(g)))).ln())
                / (((std_binomial_distribution___param_type::t(LvalueRef::bind(
                    &raw const (*param),
                ))) - (count)) as f64);
            if (sum) > (end) {
                break;
            }
            count.prefix_inc();
        }
        return if (p)
            == (std_binomial_distribution___param_type::p(LvalueRef::bind(&raw const (*param))))
        {
            count
        } else {
            (std_binomial_distribution___param_type::t(LvalueRef::bind(&raw const (*param))))
                - (count)
        };
    }
    pub unsafe fn operator_call_12_class_std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_(
        this: LvalueRef<Self>,
        g: LvalueRef<std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_ >,
        param: LvalueRef<Const<std_binomial_distribution___param_type>>,
    ) -> i32 {
        let this = this.as_ptr() as *mut std_binomial_distribution_int_;
        let g =  g.as_ptr() as *mut std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_  ;
        let param = param.as_ptr() as *const std_binomial_distribution___param_type;
        let p: f64 =
            if (std_binomial_distribution___param_type::p(LvalueRef::bind(&raw const (*param))))
                <= (0.5_f64)
            {
                std_binomial_distribution___param_type::p(LvalueRef::bind(&raw const (*param)))
            } else {
                (1_f64)
                    - (std_binomial_distribution___param_type::p(LvalueRef::bind(
                        &raw const (*param),
                    )))
            };
        let end: f64 = -((1_f64) - (p)).ln();
        let mut count: i32 = 0;
        let mut sum: f64 = 0_f64;
        'loop_: while (count)
            != (std_binomial_distribution___param_type::t(LvalueRef::bind(&raw const (*param))))
        {
            sum += (-((1_f64) - (__canonical_78(LvalueRef::bind(g)))).ln())
                / (((std_binomial_distribution___param_type::t(LvalueRef::bind(
                    &raw const (*param),
                ))) - (count)) as f64);
            if (sum) > (end) {
                break;
            }
            count.prefix_inc();
        }
        return if (p)
            == (std_binomial_distribution___param_type::p(LvalueRef::bind(&raw const (*param))))
        {
            count
        } else {
            (std_binomial_distribution___param_type::t(LvalueRef::bind(&raw const (*param))))
                - (count)
        };
    }
    pub unsafe fn operator_call_12_class_std_linear_congruential_engine_unsigned_long__48271__0__2147483647_(
        this: LvalueRef<Self>,
        g: LvalueRef<std_linear_congruential_engine_unsigned_long__48271__0__2147483647_>,
        param: LvalueRef<Const<std_binomial_distribution___param_type>>,
    ) -> i32 {
        let this = this.as_ptr() as *mut std_binomial_distribution_int_;
        let g =
            g.as_ptr() as *mut std_linear_congruential_engine_unsigned_long__48271__0__2147483647_;
        let param = param.as_ptr() as *const std_binomial_distribution___param_type;
        let p: f64 =
            if (std_binomial_distribution___param_type::p(LvalueRef::bind(&raw const (*param))))
                <= (0.5_f64)
            {
                std_binomial_distribution___param_type::p(LvalueRef::bind(&raw const (*param)))
            } else {
                (1_f64)
                    - (std_binomial_distribution___param_type::p(LvalueRef::bind(
                        &raw const (*param),
                    )))
            };
        let end: f64 = -((1_f64) - (p)).ln();
        let mut count: i32 = 0;
        let mut sum: f64 = 0_f64;
        'loop_: while (count)
            != (std_binomial_distribution___param_type::t(LvalueRef::bind(&raw const (*param))))
        {
            sum += (-((1_f64) - (__canonical_80(LvalueRef::bind(g)))).ln())
                / (((std_binomial_distribution___param_type::t(LvalueRef::bind(
                    &raw const (*param),
                ))) - (count)) as f64);
            if (sum) > (end) {
                break;
            }
            count.prefix_inc();
        }
        return if (p)
            == (std_binomial_distribution___param_type::p(LvalueRef::bind(&raw const (*param))))
        {
            count
        } else {
            (std_binomial_distribution___param_type::t(LvalueRef::bind(&raw const (*param))))
                - (count)
        };
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_negative_binomial_distribution___param_type {
    k_: i32,
    p_: f64,
}
impl std_negative_binomial_distribution___param_type {
    pub unsafe fn constructor_2(this: *mut Self, mut k: i32, mut p: f64) {
        (&raw mut (*this).k_).write(k);
        (&raw mut (*this).p_).write(p);
    }
    pub unsafe fn k(this: LvalueRef<Const<Self>>) -> i32 {
        let this = this.as_ptr() as *const std_negative_binomial_distribution___param_type;
        return (*this).k_;
    }
    pub unsafe fn p(this: LvalueRef<Const<Self>>) -> f64 {
        let this = this.as_ptr() as *const std_negative_binomial_distribution___param_type;
        return (*this).p_;
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_negative_binomial_distribution_int_ {
    param_: std_negative_binomial_distribution___param_type,
    gamma_: std_gamma_distribution_double_,
}
impl std_negative_binomial_distribution_int_ {
    pub unsafe fn constructor_2(this: *mut Self, mut k: i32, mut p: f64) {
        {
            temporary!(__tmp_21: std_negative_binomial_distribution___param_type = ZeroInitialization::zero_init());
            std_negative_binomial_distribution_int_::constructor_3(
                this,
                LvalueRef::bind(temporary!(
                    __tmp_21,
                    std_negative_binomial_distribution___param_type::constructor_2(
                        &raw mut __tmp_21,
                        k,
                        p
                    )
                )),
            )
        };
    }
    pub unsafe fn constructor_3(
        this: *mut Self,
        param: LvalueRef<Const<std_negative_binomial_distribution___param_type>>,
    ) {
        let param = param.as_ptr() as *const std_negative_binomial_distribution___param_type;
        (&raw mut (*this).param_).write(*param);
        std_gamma_distribution_double_::constructor_2(
            &raw mut (*this).gamma_,
            std_negative_binomial_distribution___param_type::k(LvalueRef::bind(&raw const (*param)))
                as f64,
            ((1_f64)
                - (std_negative_binomial_distribution___param_type::p(LvalueRef::bind(
                    &raw const (*param),
                ))))
                / (std_negative_binomial_distribution___param_type::p(LvalueRef::bind(
                    &raw const (*param),
                ))),
        );
    }
    pub unsafe fn operator_call_11_class_std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_(
        this: LvalueRef<Self>,
        g: LvalueRef<std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_ >,
    ) -> i32 {
        let this = this.as_ptr() as *mut std_negative_binomial_distribution_int_;
        let g =  g.as_ptr() as *mut std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_  ;
        return {
            let _param: *const std_negative_binomial_distribution___param_type = &(*this).param_;
            std_negative_binomial_distribution_int_ :: operator_call_12_class_std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_ ( LvalueRef::bind(&raw mut (   * this   ) ) , LvalueRef ::bind ( g ) , LvalueRef ::bind ( _param ) , )
        };
    }
    pub unsafe fn operator_call_11_class_std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_(
        this: LvalueRef<Self>,
        g: LvalueRef<std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_ >,
    ) -> i32 {
        let this = this.as_ptr() as *mut std_negative_binomial_distribution_int_;
        let g =  g.as_ptr() as *mut std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_  ;
        return {
            let _param: *const std_negative_binomial_distribution___param_type = &(*this).param_;
            std_negative_binomial_distribution_int_ :: operator_call_12_class_std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_ ( LvalueRef::bind(&raw mut (   * this   ) ) , LvalueRef ::bind ( g ) , LvalueRef ::bind ( _param ) , )
        };
    }
    pub unsafe fn operator_call_11_class_std_linear_congruential_engine_unsigned_long__48271__0__2147483647_(
        this: LvalueRef<Self>,
        g: LvalueRef<std_linear_congruential_engine_unsigned_long__48271__0__2147483647_>,
    ) -> i32 {
        let this = this.as_ptr() as *mut std_negative_binomial_distribution_int_;
        let g =
            g.as_ptr() as *mut std_linear_congruential_engine_unsigned_long__48271__0__2147483647_;
        return {
            let _param: *const std_negative_binomial_distribution___param_type = &(*this).param_;
            std_negative_binomial_distribution_int_ :: operator_call_12_class_std_linear_congruential_engine_unsigned_long__48271__0__2147483647_ ( LvalueRef::bind(&raw mut (   * this   ) ) , LvalueRef ::bind ( g ) , LvalueRef ::bind ( _param ) , )
        };
    }
    pub unsafe fn operator_call_12_class_std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_(
        this: LvalueRef<Self>,
        g: LvalueRef<std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_ >,
        param: LvalueRef<Const<std_negative_binomial_distribution___param_type>>,
    ) -> i32 {
        let this = this.as_ptr() as *mut std_negative_binomial_distribution_int_;
        let g =  g.as_ptr() as *mut std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_  ;
        let param = param.as_ptr() as *const std_negative_binomial_distribution___param_type;
        let mean: f64 = {
            temporary!(__tmp_22: std_gamma_distribution___param_type = ZeroInitialization::zero_init());
            {
                let __object = &raw mut (*this).gamma_;
                temporary!(
                    __tmp_22,
                    std_gamma_distribution___param_type::constructor_2(
                        &raw mut __tmp_22,
                        std_negative_binomial_distribution___param_type::k(LvalueRef::bind(
                            &raw const (*param)
                        ),) as f64,
                        ((1_f64)
                            - (std_negative_binomial_distribution___param_type::p(
                                LvalueRef::bind(&raw const (*param)),
                            )))
                            / (std_negative_binomial_distribution___param_type::p(
                                LvalueRef::bind(&raw const (*param)),
                            ))
                    )
                );
                std_gamma_distribution_double_ :: operator_call_12_class_std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_ ( LvalueRef::bind(__object) , LvalueRef ::bind ( g ) , LvalueRef ::bind ( & mut __tmp_22 ) , )
            }
        };
        object!(poisson, std_poisson_distribution_int_::constructor_2(mean));
        return std_poisson_distribution_int_ :: operator_call_10_class_std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_ ( LvalueRef::bind(&raw mut poisson ) , LvalueRef ::bind ( g ) , ) ;
    }
    pub unsafe fn operator_call_12_class_std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_(
        this: LvalueRef<Self>,
        g: LvalueRef<std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_ >,
        param: LvalueRef<Const<std_negative_binomial_distribution___param_type>>,
    ) -> i32 {
        let this = this.as_ptr() as *mut std_negative_binomial_distribution_int_;
        let g =  g.as_ptr() as *mut std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_  ;
        let param = param.as_ptr() as *const std_negative_binomial_distribution___param_type;
        let mean: f64 = {
            temporary!(__tmp_23: std_gamma_distribution___param_type = ZeroInitialization::zero_init());
            {
                let __object = &raw mut (*this).gamma_;
                temporary!(
                    __tmp_23,
                    std_gamma_distribution___param_type::constructor_2(
                        &raw mut __tmp_23,
                        std_negative_binomial_distribution___param_type::k(LvalueRef::bind(
                            &raw const (*param)
                        ),) as f64,
                        ((1_f64)
                            - (std_negative_binomial_distribution___param_type::p(
                                LvalueRef::bind(&raw const (*param)),
                            )))
                            / (std_negative_binomial_distribution___param_type::p(
                                LvalueRef::bind(&raw const (*param)),
                            ))
                    )
                );
                std_gamma_distribution_double_ :: operator_call_12_class_std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_ ( LvalueRef::bind(__object) , LvalueRef ::bind ( g ) , LvalueRef ::bind ( & mut __tmp_23 ) , )
            }
        };
        object!(poisson, std_poisson_distribution_int_::constructor_2(mean));
        return std_poisson_distribution_int_ :: operator_call_10_class_std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_ ( LvalueRef::bind(&raw mut poisson ) , LvalueRef ::bind ( g ) , ) ;
    }
    pub unsafe fn operator_call_12_class_std_linear_congruential_engine_unsigned_long__48271__0__2147483647_(
        this: LvalueRef<Self>,
        g: LvalueRef<std_linear_congruential_engine_unsigned_long__48271__0__2147483647_>,
        param: LvalueRef<Const<std_negative_binomial_distribution___param_type>>,
    ) -> i32 {
        let this = this.as_ptr() as *mut std_negative_binomial_distribution_int_;
        let g =
            g.as_ptr() as *mut std_linear_congruential_engine_unsigned_long__48271__0__2147483647_;
        let param = param.as_ptr() as *const std_negative_binomial_distribution___param_type;
        let mean: f64 = {
            temporary!(__tmp_24: std_gamma_distribution___param_type = ZeroInitialization::zero_init());
            {
                let __object = &raw mut (*this).gamma_;
                temporary!(
                    __tmp_24,
                    std_gamma_distribution___param_type::constructor_2(
                        &raw mut __tmp_24,
                        std_negative_binomial_distribution___param_type::k(LvalueRef::bind(
                            &raw const (*param)
                        ),) as f64,
                        ((1_f64)
                            - (std_negative_binomial_distribution___param_type::p(
                                LvalueRef::bind(&raw const (*param)),
                            )))
                            / (std_negative_binomial_distribution___param_type::p(
                                LvalueRef::bind(&raw const (*param)),
                            ))
                    )
                );
                std_gamma_distribution_double_ :: operator_call_12_class_std_linear_congruential_engine_unsigned_long__48271__0__2147483647_ ( LvalueRef::bind(__object) , LvalueRef ::bind ( g ) , LvalueRef ::bind ( & mut __tmp_24 ) , )
            }
        };
        object!(poisson, std_poisson_distribution_int_::constructor_2(mean));
        return std_poisson_distribution_int_ :: operator_call_10_class_std_linear_congruential_engine_unsigned_long__48271__0__2147483647_ ( LvalueRef::bind(&raw mut poisson ) , LvalueRef ::bind ( g ) , ) ;
    }
}
impl std_discrete_distribution___param_type {
    pub unsafe fn constructor_2_1(this: *mut Self, mut first: *const f64, mut last: *const f64) {
        Constructor::construct(&raw mut (*this).weights_, ());
        Constructor::construct(&raw mut (*this).sums_, ());
        'loop_: while (first) != (last) {
            'for_body: {
                CxxVector::push_back((&mut (*this).weights_).bind_lvalue(), *first);
            }
            first.prefix_inc();
        }
        std_discrete_distribution___param_type::__initialize(LvalueRef::bind(this));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std_discrete_distribution___param_type {
    weights_: CxxVector<f64>,
    sums_: CxxVector<f64>,
}
impl std_discrete_distribution___param_type {
    pub unsafe fn constructor_3(
        this: *mut Self,
        weights: ParameterObject<CxxInitializerList<f64>>,
    ) {
        let weights = weights.as_ptr() as *mut CxxInitializerList<f64>;
        std_discrete_distribution___param_type::constructor_2_1(
            this,
            (*weights).begin(),
            (*weights).end(),
        );
    }
    pub unsafe fn __sums(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<CxxVector<f64>>> {
        let this = this.as_ptr() as *const std_discrete_distribution___param_type;
        return LvalueRef::bind(&(*this).sums_);
    }
    unsafe fn __initialize(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_discrete_distribution___param_type;
        if (((*this).weights_).size()) < (2_usize) {
            CxxVector::clear((&mut (*this).weights_).bind_lvalue());
            return;
        }
        let mut total: f64 = 0_f64;
        {
            let mut i: usize = 0_usize;
            'loop_: while (i) < (((*this).weights_).size()) {
                'for_body: {
                    total += *((*this).weights_).element(i);
                }
                i.prefix_inc();
            }
        }
        let mut sum: f64 = 0_f64;
        {
            let mut i: usize = 0_usize;
            'loop_: while (i) < (((*this).weights_).size()) {
                'for_body: {
                    (*((*this).weights_).element(i)) /= total;
                    sum += *((*this).weights_).element(i);
                    CxxVector::push_back((&mut (*this).sums_).bind_lvalue(), sum);
                }
                i.prefix_inc();
            }
        }
        (*((*this).sums_).element((((*this).sums_).size()).wrapping_sub(1_usize))) = 1_f64;
    }
    pub unsafe fn constructor_7(
        this: *mut Self,
        _a0: RvalueRef<std_discrete_distribution___param_type>,
    ) {
        let _a0 = _a0.as_ptr() as *mut std_discrete_distribution___param_type;
        Constructor::construct(
            &raw mut (*this).weights_,
            ((&mut (*_a0).weights_).bind_rvalue(),),
        );
        Constructor::construct(&raw mut (*this).sums_, ((&mut (*_a0).sums_).bind_rvalue(),));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std_discrete_distribution_int_ {
    param_: std_discrete_distribution___param_type,
}
impl std_discrete_distribution_int_ {
    pub unsafe fn constructor_3(
        this: *mut Self,
        weights: ParameterObject<CxxInitializerList<f64>>,
    ) {
        let weights = weights.as_ptr() as *mut CxxInitializerList<f64>;
        {
            temporary!(__tmp_25: CxxInitializerList<f64> = ZeroInitialization::zero_init());
            std_discrete_distribution___param_type::constructor_3(
                &raw mut (*this).param_,
                ParameterObject::bind(temporary!(__tmp_25 = (*weights).clone())),
            )
        };
    }
    pub unsafe fn constructor_8(this: *mut Self, _a0: RvalueRef<std_discrete_distribution_int_>) {
        let _a0 = _a0.as_ptr() as *mut std_discrete_distribution_int_;
        std_discrete_distribution___param_type::constructor_7(
            &raw mut (*this).param_,
            RvalueRef::bind(&mut (*_a0).param_),
        );
    }
    pub unsafe fn operator_call_12_class_std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_(
        this: LvalueRef<Self>,
        g: LvalueRef<std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_ >,
    ) -> i32 {
        let this = this.as_ptr() as *mut std_discrete_distribution_int_;
        let g =  g.as_ptr() as *mut std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_  ;
        return {
            let _param: *const std_discrete_distribution___param_type = &(*this).param_;
            std_discrete_distribution_int_ :: operator_call_13_class_std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_ ( LvalueRef::bind(&raw mut (   * this   ) ) , LvalueRef ::bind ( g ) , LvalueRef ::bind ( _param ) , )
        };
    }
    pub unsafe fn operator_call_12_class_std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_(
        this: LvalueRef<Self>,
        g: LvalueRef<std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_ >,
    ) -> i32 {
        let this = this.as_ptr() as *mut std_discrete_distribution_int_;
        let g =  g.as_ptr() as *mut std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_  ;
        return {
            let _param: *const std_discrete_distribution___param_type = &(*this).param_;
            std_discrete_distribution_int_ :: operator_call_13_class_std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_ ( LvalueRef::bind(&raw mut (   * this   ) ) , LvalueRef ::bind ( g ) , LvalueRef ::bind ( _param ) , )
        };
    }
    pub unsafe fn operator_call_12_class_std_linear_congruential_engine_unsigned_long__48271__0__2147483647_(
        this: LvalueRef<Self>,
        g: LvalueRef<std_linear_congruential_engine_unsigned_long__48271__0__2147483647_>,
    ) -> i32 {
        let this = this.as_ptr() as *mut std_discrete_distribution_int_;
        let g =
            g.as_ptr() as *mut std_linear_congruential_engine_unsigned_long__48271__0__2147483647_;
        return {
            let _param: *const std_discrete_distribution___param_type = &(*this).param_;
            std_discrete_distribution_int_ :: operator_call_13_class_std_linear_congruential_engine_unsigned_long__48271__0__2147483647_ ( LvalueRef::bind(&raw mut (   * this   ) ) , LvalueRef ::bind ( g ) , LvalueRef ::bind ( _param ) , )
        };
    }
    pub unsafe fn operator_call_13_class_std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_(
        this: LvalueRef<Self>,
        g: LvalueRef<std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_ >,
        param: LvalueRef<Const<std_discrete_distribution___param_type>>,
    ) -> i32 {
        let this = this.as_ptr() as *mut std_discrete_distribution_int_;
        let g =  g.as_ptr() as *mut std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_  ;
        let param = param.as_ptr() as *const std_discrete_distribution___param_type;
        let sums: *const CxxVector<f64> =
            (std_discrete_distribution___param_type::__sums(LvalueRef::bind(&raw const (*param))))
                .as_ptr() as *const CxxVector<f64>;
        if (*sums).empty() {
            return 0;
        }
        let p: f64 = __canonical_76(LvalueRef::bind(g));
        let mut i: usize = 0_usize;
        'loop_: while (*(*sums).element(i)) < (p) {
            i.prefix_inc();
        }
        return i as i32;
    }
    pub unsafe fn operator_call_13_class_std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_(
        this: LvalueRef<Self>,
        g: LvalueRef<std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_ >,
        param: LvalueRef<Const<std_discrete_distribution___param_type>>,
    ) -> i32 {
        let this = this.as_ptr() as *mut std_discrete_distribution_int_;
        let g =  g.as_ptr() as *mut std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_  ;
        let param = param.as_ptr() as *const std_discrete_distribution___param_type;
        let sums: *const CxxVector<f64> =
            (std_discrete_distribution___param_type::__sums(LvalueRef::bind(&raw const (*param))))
                .as_ptr() as *const CxxVector<f64>;
        if (*sums).empty() {
            return 0;
        }
        let p: f64 = __canonical_78(LvalueRef::bind(g));
        let mut i: usize = 0_usize;
        'loop_: while (*(*sums).element(i)) < (p) {
            i.prefix_inc();
        }
        return i as i32;
    }
    pub unsafe fn operator_call_13_class_std_linear_congruential_engine_unsigned_long__48271__0__2147483647_(
        this: LvalueRef<Self>,
        g: LvalueRef<std_linear_congruential_engine_unsigned_long__48271__0__2147483647_>,
        param: LvalueRef<Const<std_discrete_distribution___param_type>>,
    ) -> i32 {
        let this = this.as_ptr() as *mut std_discrete_distribution_int_;
        let g =
            g.as_ptr() as *mut std_linear_congruential_engine_unsigned_long__48271__0__2147483647_;
        let param = param.as_ptr() as *const std_discrete_distribution___param_type;
        let sums: *const CxxVector<f64> =
            (std_discrete_distribution___param_type::__sums(LvalueRef::bind(&raw const (*param))))
                .as_ptr() as *const CxxVector<f64>;
        if (*sums).empty() {
            return 0;
        }
        let p: f64 = __canonical_80(LvalueRef::bind(g));
        let mut i: usize = 0_usize;
        'loop_: while (*(*sums).element(i)) < (p) {
            i.prefix_inc();
        }
        return i as i32;
    }
}
pub unsafe fn show_86(
    mut name: *const libc::c_char,
    mut d: std_uniform_int_distribution_int_,
    g: LvalueRef<std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_ >,
) {
    let g =  g.as_ptr() as *mut std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_  ;
    libc::printf(c"%s".as_ptr() as *const libc::c_char, name);
    {
        let mut i: i32 = 0;
        'loop_: while (i) < (6) {
            'for_body: {
                libc:: printf ( c" %.9g" .as_ptr() as *const libc::c_char ,     std_uniform_int_distribution_int_ :: operator_call_11_class_std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_ ( LvalueRef::bind(&raw mut d ) , LvalueRef ::bind ( g ) , ) as f64     , ) ;
            }
            i.prefix_inc();
        }
    }
    libc::printf(c"\n".as_ptr() as *const libc::c_char);
}
pub unsafe fn show_87(
    mut name: *const libc::c_char,
    mut d: std_uniform_int_distribution_unsigned_short_,
    g: LvalueRef<std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_ >,
) {
    let g =  g.as_ptr() as *mut std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_  ;
    libc::printf(c"%s".as_ptr() as *const libc::c_char, name);
    {
        let mut i: i32 = 0;
        'loop_: while (i) < (6) {
            'for_body: {
                libc:: printf ( c" %.9g" .as_ptr() as *const libc::c_char ,     std_uniform_int_distribution_unsigned_short_ :: operator_call_11_class_std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_ ( LvalueRef::bind(&raw mut d ) , LvalueRef ::bind ( g ) , ) as f64     , ) ;
            }
            i.prefix_inc();
        }
    }
    libc::printf(c"\n".as_ptr() as *const libc::c_char);
}
pub unsafe fn show_88(
    mut name: *const libc::c_char,
    mut d: std_uniform_int_distribution_long_long_,
    g: LvalueRef<std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_ >,
) {
    let g =  g.as_ptr() as *mut std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_  ;
    libc::printf(c"%s".as_ptr() as *const libc::c_char, name);
    {
        let mut i: i32 = 0;
        'loop_: while (i) < (6) {
            'for_body: {
                libc:: printf ( c" %.9g" .as_ptr() as *const libc::c_char ,     std_uniform_int_distribution_long_long_ :: operator_call_11_class_std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_ ( LvalueRef::bind(&raw mut d ) , LvalueRef ::bind ( g ) , ) as f64     , ) ;
            }
            i.prefix_inc();
        }
    }
    libc::printf(c"\n".as_ptr() as *const libc::c_char);
}
pub unsafe fn show_89(
    mut name: *const libc::c_char,
    mut d: std_uniform_int_distribution_unsigned_long_,
    g: LvalueRef<std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_ >,
) {
    let g =  g.as_ptr() as *mut std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_  ;
    libc::printf(c"%s".as_ptr() as *const libc::c_char, name);
    {
        let mut i: i32 = 0;
        'loop_: while (i) < (6) {
            'for_body: {
                libc:: printf ( c" %.9g" .as_ptr() as *const libc::c_char ,     std_uniform_int_distribution_unsigned_long_ :: operator_call_11_class_std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_ ( LvalueRef::bind(&raw mut d ) , LvalueRef ::bind ( g ) , ) as f64     , ) ;
            }
            i.prefix_inc();
        }
    }
    libc::printf(c"\n".as_ptr() as *const libc::c_char);
}
pub unsafe fn show_90(
    mut name: *const libc::c_char,
    mut d: std_uniform_real_distribution_double_,
    g: LvalueRef<std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_ >,
) {
    let g =  g.as_ptr() as *mut std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_  ;
    libc::printf(c"%s".as_ptr() as *const libc::c_char, name);
    {
        let mut i: i32 = 0;
        'loop_: while (i) < (6) {
            'for_body: {
                libc:: printf ( c" %.9g" .as_ptr() as *const libc::c_char ,     std_uniform_real_distribution_double_ :: operator_call_11_class_std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_ ( LvalueRef::bind(&raw mut d ) , LvalueRef ::bind ( g ) , ) as f64     , ) ;
            }
            i.prefix_inc();
        }
    }
    libc::printf(c"\n".as_ptr() as *const libc::c_char);
}
pub unsafe fn show_91(
    mut name: *const libc::c_char,
    mut d: std_uniform_real_distribution_float_,
    g: LvalueRef<std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_ >,
) {
    let g =  g.as_ptr() as *mut std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_  ;
    libc::printf(c"%s".as_ptr() as *const libc::c_char, name);
    {
        let mut i: i32 = 0;
        'loop_: while (i) < (6) {
            'for_body: {
                libc:: printf ( c" %.9g" .as_ptr() as *const libc::c_char ,     std_uniform_real_distribution_float_ :: operator_call_11_class_std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_ ( LvalueRef::bind(&raw mut d ) , LvalueRef ::bind ( g ) , ) as f64     , ) ;
            }
            i.prefix_inc();
        }
    }
    libc::printf(c"\n".as_ptr() as *const libc::c_char);
}
pub unsafe fn show_92(
    mut name: *const libc::c_char,
    mut d: std_exponential_distribution_double_,
    g: LvalueRef<std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_ >,
) {
    let g =  g.as_ptr() as *mut std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_  ;
    libc::printf(c"%s".as_ptr() as *const libc::c_char, name);
    {
        let mut i: i32 = 0;
        'loop_: while (i) < (6) {
            'for_body: {
                libc:: printf ( c" %.9g" .as_ptr() as *const libc::c_char ,     std_exponential_distribution_double_ :: operator_call_10_class_std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_ ( LvalueRef::bind(&raw mut d ) , LvalueRef ::bind ( g ) , ) as f64     , ) ;
            }
            i.prefix_inc();
        }
    }
    libc::printf(c"\n".as_ptr() as *const libc::c_char);
}
pub unsafe fn show_93(
    mut name: *const libc::c_char,
    mut d: std_normal_distribution_double_,
    g: LvalueRef<std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_ >,
) {
    let g =  g.as_ptr() as *mut std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_  ;
    libc::printf(c"%s".as_ptr() as *const libc::c_char, name);
    {
        let mut i: i32 = 0;
        'loop_: while (i) < (6) {
            'for_body: {
                libc:: printf ( c" %.9g" .as_ptr() as *const libc::c_char ,     std_normal_distribution_double_ :: operator_call_11_class_std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_ ( LvalueRef::bind(&raw mut d ) , LvalueRef ::bind ( g ) , ) as f64     , ) ;
            }
            i.prefix_inc();
        }
    }
    libc::printf(c"\n".as_ptr() as *const libc::c_char);
}
pub unsafe fn show_94(
    mut name: *const libc::c_char,
    mut d: std_normal_distribution_float_,
    g: LvalueRef<std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_ >,
) {
    let g =  g.as_ptr() as *mut std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_  ;
    libc::printf(c"%s".as_ptr() as *const libc::c_char, name);
    {
        let mut i: i32 = 0;
        'loop_: while (i) < (6) {
            'for_body: {
                libc:: printf ( c" %.9g" .as_ptr() as *const libc::c_char ,     std_normal_distribution_float_ :: operator_call_11_class_std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_ ( LvalueRef::bind(&raw mut d ) , LvalueRef ::bind ( g ) , ) as f64     , ) ;
            }
            i.prefix_inc();
        }
    }
    libc::printf(c"\n".as_ptr() as *const libc::c_char);
}
pub unsafe fn show_95(
    mut name: *const libc::c_char,
    mut d: std_lognormal_distribution_double_,
    g: LvalueRef<std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_ >,
) {
    let g =  g.as_ptr() as *mut std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_  ;
    libc::printf(c"%s".as_ptr() as *const libc::c_char, name);
    {
        let mut i: i32 = 0;
        'loop_: while (i) < (6) {
            'for_body: {
                libc:: printf ( c" %.9g" .as_ptr() as *const libc::c_char ,     std_lognormal_distribution_double_ :: operator_call_11_class_std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_ ( LvalueRef::bind(&raw mut d ) , LvalueRef ::bind ( g ) , ) as f64     , ) ;
            }
            i.prefix_inc();
        }
    }
    libc::printf(c"\n".as_ptr() as *const libc::c_char);
}
pub unsafe fn show_96(
    mut name: *const libc::c_char,
    mut d: std_gamma_distribution_double_,
    g: LvalueRef<std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_ >,
) {
    let g =  g.as_ptr() as *mut std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_  ;
    libc::printf(c"%s".as_ptr() as *const libc::c_char, name);
    {
        let mut i: i32 = 0;
        'loop_: while (i) < (6) {
            'for_body: {
                libc:: printf ( c" %.9g" .as_ptr() as *const libc::c_char ,     std_gamma_distribution_double_ :: operator_call_11_class_std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_ ( LvalueRef::bind(&raw mut d ) , LvalueRef ::bind ( g ) , ) as f64     , ) ;
            }
            i.prefix_inc();
        }
    }
    libc::printf(c"\n".as_ptr() as *const libc::c_char);
}
pub unsafe fn show_97(
    mut name: *const libc::c_char,
    mut d: std_chi_squared_distribution_double_,
    g: LvalueRef<std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_ >,
) {
    let g =  g.as_ptr() as *mut std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_  ;
    libc::printf(c"%s".as_ptr() as *const libc::c_char, name);
    {
        let mut i: i32 = 0;
        'loop_: while (i) < (6) {
            'for_body: {
                libc:: printf ( c" %.9g" .as_ptr() as *const libc::c_char ,     std_chi_squared_distribution_double_ :: operator_call_10_class_std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_ ( LvalueRef::bind(&raw mut d ) , LvalueRef ::bind ( g ) , ) as f64     , ) ;
            }
            i.prefix_inc();
        }
    }
    libc::printf(c"\n".as_ptr() as *const libc::c_char);
}
pub unsafe fn show_98(
    mut name: *const libc::c_char,
    mut d: std_cauchy_distribution_double_,
    g: LvalueRef<std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_ >,
) {
    let g =  g.as_ptr() as *mut std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_  ;
    libc::printf(c"%s".as_ptr() as *const libc::c_char, name);
    {
        let mut i: i32 = 0;
        'loop_: while (i) < (6) {
            'for_body: {
                libc:: printf ( c" %.9g" .as_ptr() as *const libc::c_char ,     std_cauchy_distribution_double_ :: operator_call_11_class_std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_ ( LvalueRef::bind(&raw mut d ) , LvalueRef ::bind ( g ) , ) as f64     , ) ;
            }
            i.prefix_inc();
        }
    }
    libc::printf(c"\n".as_ptr() as *const libc::c_char);
}
pub unsafe fn show_99(
    mut name: *const libc::c_char,
    mut d: std_fisher_f_distribution_double_,
    g: LvalueRef<std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_ >,
) {
    let g =  g.as_ptr() as *mut std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_  ;
    libc::printf(c"%s".as_ptr() as *const libc::c_char, name);
    {
        let mut i: i32 = 0;
        'loop_: while (i) < (6) {
            'for_body: {
                libc:: printf ( c" %.9g" .as_ptr() as *const libc::c_char ,     std_fisher_f_distribution_double_ :: operator_call_11_class_std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_ ( LvalueRef::bind(&raw mut d ) , LvalueRef ::bind ( g ) , ) as f64     , ) ;
            }
            i.prefix_inc();
        }
    }
    libc::printf(c"\n".as_ptr() as *const libc::c_char);
}
pub unsafe fn show_100(
    mut name: *const libc::c_char,
    mut d: std_student_t_distribution_double_,
    g: LvalueRef<std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_ >,
) {
    let g =  g.as_ptr() as *mut std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_  ;
    libc::printf(c"%s".as_ptr() as *const libc::c_char, name);
    {
        let mut i: i32 = 0;
        'loop_: while (i) < (6) {
            'for_body: {
                libc:: printf ( c" %.9g" .as_ptr() as *const libc::c_char ,     std_student_t_distribution_double_ :: operator_call_10_class_std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_ ( LvalueRef::bind(&raw mut d ) , LvalueRef ::bind ( g ) , ) as f64     , ) ;
            }
            i.prefix_inc();
        }
    }
    libc::printf(c"\n".as_ptr() as *const libc::c_char);
}
pub unsafe fn show_101(
    mut name: *const libc::c_char,
    mut d: std_weibull_distribution_double_,
    g: LvalueRef<std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_ >,
) {
    let g =  g.as_ptr() as *mut std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_  ;
    libc::printf(c"%s".as_ptr() as *const libc::c_char, name);
    {
        let mut i: i32 = 0;
        'loop_: while (i) < (6) {
            'for_body: {
                libc:: printf ( c" %.9g" .as_ptr() as *const libc::c_char ,     std_weibull_distribution_double_ :: operator_call_11_class_std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_ ( LvalueRef::bind(&raw mut d ) , LvalueRef ::bind ( g ) , ) as f64     , ) ;
            }
            i.prefix_inc();
        }
    }
    libc::printf(c"\n".as_ptr() as *const libc::c_char);
}
pub unsafe fn show_102(
    mut name: *const libc::c_char,
    mut d: std_extreme_value_distribution_double_,
    g: LvalueRef<std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_ >,
) {
    let g =  g.as_ptr() as *mut std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_  ;
    libc::printf(c"%s".as_ptr() as *const libc::c_char, name);
    {
        let mut i: i32 = 0;
        'loop_: while (i) < (6) {
            'for_body: {
                libc:: printf ( c" %.9g" .as_ptr() as *const libc::c_char ,     std_extreme_value_distribution_double_ :: operator_call_11_class_std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_ ( LvalueRef::bind(&raw mut d ) , LvalueRef ::bind ( g ) , ) as f64     , ) ;
            }
            i.prefix_inc();
        }
    }
    libc::printf(c"\n".as_ptr() as *const libc::c_char);
}
pub unsafe fn show_103(
    mut name: *const libc::c_char,
    mut d: std_geometric_distribution_int_,
    g: LvalueRef<std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_ >,
) {
    let g =  g.as_ptr() as *mut std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_  ;
    libc::printf(c"%s".as_ptr() as *const libc::c_char, name);
    {
        let mut i: i32 = 0;
        'loop_: while (i) < (6) {
            'for_body: {
                libc:: printf ( c" %.9g" .as_ptr() as *const libc::c_char ,     std_geometric_distribution_int_ :: operator_call_10_class_std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_ ( LvalueRef::bind(&raw mut d ) , LvalueRef ::bind ( g ) , ) as f64     , ) ;
            }
            i.prefix_inc();
        }
    }
    libc::printf(c"\n".as_ptr() as *const libc::c_char);
}
pub unsafe fn show_104(
    mut name: *const libc::c_char,
    mut d: std_poisson_distribution_int_,
    g: LvalueRef<std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_ >,
) {
    let g =  g.as_ptr() as *mut std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_  ;
    libc::printf(c"%s".as_ptr() as *const libc::c_char, name);
    {
        let mut i: i32 = 0;
        'loop_: while (i) < (6) {
            'for_body: {
                libc:: printf ( c" %.9g" .as_ptr() as *const libc::c_char ,     std_poisson_distribution_int_ :: operator_call_10_class_std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_ ( LvalueRef::bind(&raw mut d ) , LvalueRef ::bind ( g ) , ) as f64     , ) ;
            }
            i.prefix_inc();
        }
    }
    libc::printf(c"\n".as_ptr() as *const libc::c_char);
}
pub unsafe fn show_105(
    mut name: *const libc::c_char,
    mut d: std_binomial_distribution_int_,
    g: LvalueRef<std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_ >,
) {
    let g =  g.as_ptr() as *mut std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_  ;
    libc::printf(c"%s".as_ptr() as *const libc::c_char, name);
    {
        let mut i: i32 = 0;
        'loop_: while (i) < (6) {
            'for_body: {
                libc:: printf ( c" %.9g" .as_ptr() as *const libc::c_char ,     std_binomial_distribution_int_ :: operator_call_11_class_std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_ ( LvalueRef::bind(&raw mut d ) , LvalueRef ::bind ( g ) , ) as f64     , ) ;
            }
            i.prefix_inc();
        }
    }
    libc::printf(c"\n".as_ptr() as *const libc::c_char);
}
pub unsafe fn show_106(
    mut name: *const libc::c_char,
    mut d: std_negative_binomial_distribution_int_,
    g: LvalueRef<std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_ >,
) {
    let g =  g.as_ptr() as *mut std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_  ;
    libc::printf(c"%s".as_ptr() as *const libc::c_char, name);
    {
        let mut i: i32 = 0;
        'loop_: while (i) < (6) {
            'for_body: {
                libc:: printf ( c" %.9g" .as_ptr() as *const libc::c_char ,     std_negative_binomial_distribution_int_ :: operator_call_11_class_std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_ ( LvalueRef::bind(&raw mut d ) , LvalueRef ::bind ( g ) , ) as f64     , ) ;
            }
            i.prefix_inc();
        }
    }
    libc::printf(c"\n".as_ptr() as *const libc::c_char);
}
pub unsafe fn show_107(
    mut name: *const libc::c_char,
    d: ParameterObject<std_discrete_distribution_int_>,
    g: LvalueRef<std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_ >,
) {
    let d = d.as_ptr() as *mut std_discrete_distribution_int_;
    let g =  g.as_ptr() as *mut std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_  ;
    libc::printf(c"%s".as_ptr() as *const libc::c_char, name);
    {
        let mut i: i32 = 0;
        'loop_: while (i) < (6) {
            'for_body: {
                libc:: printf ( c" %.9g" .as_ptr() as *const libc::c_char ,     std_discrete_distribution_int_ :: operator_call_12_class_std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_ ( LvalueRef::bind(&raw mut ( * d ) ) , LvalueRef ::bind ( g ) , ) as f64     , ) ;
            }
            i.prefix_inc();
        }
    }
    libc::printf(c"\n".as_ptr() as *const libc::c_char);
}
pub unsafe fn show_108(
    mut name: *const libc::c_char,
    mut d: std_bernoulli_distribution,
    g: LvalueRef<std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_ >,
) {
    let g =  g.as_ptr() as *mut std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_  ;
    libc::printf(c"%s".as_ptr() as *const libc::c_char, name);
    {
        let mut i: i32 = 0;
        'loop_: while (i) < (6) {
            'for_body: {
                libc:: printf ( c" %.9g" .as_ptr() as *const libc::c_char ,     std_bernoulli_distribution :: operator_call_10_class_std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_ ( LvalueRef::bind(&raw mut d ) , LvalueRef ::bind ( g ) , ) as u8 as f64     , ) ;
            }
            i.prefix_inc();
        }
    }
    libc::printf(c"\n".as_ptr() as *const libc::c_char);
}
pub unsafe fn show_109(
    mut name: *const libc::c_char,
    mut d: std_uniform_int_distribution_int_,
    g: LvalueRef<std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_ >,
) {
    let g =  g.as_ptr() as *mut std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_  ;
    libc::printf(c"%s".as_ptr() as *const libc::c_char, name);
    {
        let mut i: i32 = 0;
        'loop_: while (i) < (6) {
            'for_body: {
                libc:: printf ( c" %.9g" .as_ptr() as *const libc::c_char ,     std_uniform_int_distribution_int_ :: operator_call_11_class_std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_ ( LvalueRef::bind(&raw mut d ) , LvalueRef ::bind ( g ) , ) as f64     , ) ;
            }
            i.prefix_inc();
        }
    }
    libc::printf(c"\n".as_ptr() as *const libc::c_char);
}
pub unsafe fn show_110(
    mut name: *const libc::c_char,
    mut d: std_uniform_int_distribution_unsigned_short_,
    g: LvalueRef<std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_ >,
) {
    let g =  g.as_ptr() as *mut std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_  ;
    libc::printf(c"%s".as_ptr() as *const libc::c_char, name);
    {
        let mut i: i32 = 0;
        'loop_: while (i) < (6) {
            'for_body: {
                libc:: printf ( c" %.9g" .as_ptr() as *const libc::c_char ,     std_uniform_int_distribution_unsigned_short_ :: operator_call_11_class_std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_ ( LvalueRef::bind(&raw mut d ) , LvalueRef ::bind ( g ) , ) as f64     , ) ;
            }
            i.prefix_inc();
        }
    }
    libc::printf(c"\n".as_ptr() as *const libc::c_char);
}
pub unsafe fn show_111(
    mut name: *const libc::c_char,
    mut d: std_uniform_int_distribution_long_long_,
    g: LvalueRef<std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_ >,
) {
    let g =  g.as_ptr() as *mut std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_  ;
    libc::printf(c"%s".as_ptr() as *const libc::c_char, name);
    {
        let mut i: i32 = 0;
        'loop_: while (i) < (6) {
            'for_body: {
                libc:: printf ( c" %.9g" .as_ptr() as *const libc::c_char ,     std_uniform_int_distribution_long_long_ :: operator_call_11_class_std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_ ( LvalueRef::bind(&raw mut d ) , LvalueRef ::bind ( g ) , ) as f64     , ) ;
            }
            i.prefix_inc();
        }
    }
    libc::printf(c"\n".as_ptr() as *const libc::c_char);
}
pub unsafe fn show_112(
    mut name: *const libc::c_char,
    mut d: std_uniform_int_distribution_unsigned_long_,
    g: LvalueRef<std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_ >,
) {
    let g =  g.as_ptr() as *mut std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_  ;
    libc::printf(c"%s".as_ptr() as *const libc::c_char, name);
    {
        let mut i: i32 = 0;
        'loop_: while (i) < (6) {
            'for_body: {
                libc:: printf ( c" %.9g" .as_ptr() as *const libc::c_char ,     std_uniform_int_distribution_unsigned_long_ :: operator_call_11_class_std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_ ( LvalueRef::bind(&raw mut d ) , LvalueRef ::bind ( g ) , ) as f64     , ) ;
            }
            i.prefix_inc();
        }
    }
    libc::printf(c"\n".as_ptr() as *const libc::c_char);
}
pub unsafe fn show_113(
    mut name: *const libc::c_char,
    mut d: std_uniform_real_distribution_double_,
    g: LvalueRef<std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_ >,
) {
    let g =  g.as_ptr() as *mut std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_  ;
    libc::printf(c"%s".as_ptr() as *const libc::c_char, name);
    {
        let mut i: i32 = 0;
        'loop_: while (i) < (6) {
            'for_body: {
                libc:: printf ( c" %.9g" .as_ptr() as *const libc::c_char ,     std_uniform_real_distribution_double_ :: operator_call_11_class_std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_ ( LvalueRef::bind(&raw mut d ) , LvalueRef ::bind ( g ) , ) as f64     , ) ;
            }
            i.prefix_inc();
        }
    }
    libc::printf(c"\n".as_ptr() as *const libc::c_char);
}
pub unsafe fn show_114(
    mut name: *const libc::c_char,
    mut d: std_uniform_real_distribution_float_,
    g: LvalueRef<std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_ >,
) {
    let g =  g.as_ptr() as *mut std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_  ;
    libc::printf(c"%s".as_ptr() as *const libc::c_char, name);
    {
        let mut i: i32 = 0;
        'loop_: while (i) < (6) {
            'for_body: {
                libc:: printf ( c" %.9g" .as_ptr() as *const libc::c_char ,     std_uniform_real_distribution_float_ :: operator_call_11_class_std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_ ( LvalueRef::bind(&raw mut d ) , LvalueRef ::bind ( g ) , ) as f64     , ) ;
            }
            i.prefix_inc();
        }
    }
    libc::printf(c"\n".as_ptr() as *const libc::c_char);
}
pub unsafe fn show_115(
    mut name: *const libc::c_char,
    mut d: std_exponential_distribution_double_,
    g: LvalueRef<std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_ >,
) {
    let g =  g.as_ptr() as *mut std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_  ;
    libc::printf(c"%s".as_ptr() as *const libc::c_char, name);
    {
        let mut i: i32 = 0;
        'loop_: while (i) < (6) {
            'for_body: {
                libc:: printf ( c" %.9g" .as_ptr() as *const libc::c_char ,     std_exponential_distribution_double_ :: operator_call_10_class_std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_ ( LvalueRef::bind(&raw mut d ) , LvalueRef ::bind ( g ) , ) as f64     , ) ;
            }
            i.prefix_inc();
        }
    }
    libc::printf(c"\n".as_ptr() as *const libc::c_char);
}
pub unsafe fn show_116(
    mut name: *const libc::c_char,
    mut d: std_normal_distribution_double_,
    g: LvalueRef<std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_ >,
) {
    let g =  g.as_ptr() as *mut std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_  ;
    libc::printf(c"%s".as_ptr() as *const libc::c_char, name);
    {
        let mut i: i32 = 0;
        'loop_: while (i) < (6) {
            'for_body: {
                libc:: printf ( c" %.9g" .as_ptr() as *const libc::c_char ,     std_normal_distribution_double_ :: operator_call_11_class_std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_ ( LvalueRef::bind(&raw mut d ) , LvalueRef ::bind ( g ) , ) as f64     , ) ;
            }
            i.prefix_inc();
        }
    }
    libc::printf(c"\n".as_ptr() as *const libc::c_char);
}
pub unsafe fn show_117(
    mut name: *const libc::c_char,
    mut d: std_normal_distribution_float_,
    g: LvalueRef<std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_ >,
) {
    let g =  g.as_ptr() as *mut std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_  ;
    libc::printf(c"%s".as_ptr() as *const libc::c_char, name);
    {
        let mut i: i32 = 0;
        'loop_: while (i) < (6) {
            'for_body: {
                libc:: printf ( c" %.9g" .as_ptr() as *const libc::c_char ,     std_normal_distribution_float_ :: operator_call_11_class_std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_ ( LvalueRef::bind(&raw mut d ) , LvalueRef ::bind ( g ) , ) as f64     , ) ;
            }
            i.prefix_inc();
        }
    }
    libc::printf(c"\n".as_ptr() as *const libc::c_char);
}
pub unsafe fn show_118(
    mut name: *const libc::c_char,
    mut d: std_lognormal_distribution_double_,
    g: LvalueRef<std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_ >,
) {
    let g =  g.as_ptr() as *mut std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_  ;
    libc::printf(c"%s".as_ptr() as *const libc::c_char, name);
    {
        let mut i: i32 = 0;
        'loop_: while (i) < (6) {
            'for_body: {
                libc:: printf ( c" %.9g" .as_ptr() as *const libc::c_char ,     std_lognormal_distribution_double_ :: operator_call_11_class_std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_ ( LvalueRef::bind(&raw mut d ) , LvalueRef ::bind ( g ) , ) as f64     , ) ;
            }
            i.prefix_inc();
        }
    }
    libc::printf(c"\n".as_ptr() as *const libc::c_char);
}
pub unsafe fn show_119(
    mut name: *const libc::c_char,
    mut d: std_gamma_distribution_double_,
    g: LvalueRef<std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_ >,
) {
    let g =  g.as_ptr() as *mut std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_  ;
    libc::printf(c"%s".as_ptr() as *const libc::c_char, name);
    {
        let mut i: i32 = 0;
        'loop_: while (i) < (6) {
            'for_body: {
                libc:: printf ( c" %.9g" .as_ptr() as *const libc::c_char ,     std_gamma_distribution_double_ :: operator_call_11_class_std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_ ( LvalueRef::bind(&raw mut d ) , LvalueRef ::bind ( g ) , ) as f64     , ) ;
            }
            i.prefix_inc();
        }
    }
    libc::printf(c"\n".as_ptr() as *const libc::c_char);
}
pub unsafe fn show_120(
    mut name: *const libc::c_char,
    mut d: std_chi_squared_distribution_double_,
    g: LvalueRef<std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_ >,
) {
    let g =  g.as_ptr() as *mut std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_  ;
    libc::printf(c"%s".as_ptr() as *const libc::c_char, name);
    {
        let mut i: i32 = 0;
        'loop_: while (i) < (6) {
            'for_body: {
                libc:: printf ( c" %.9g" .as_ptr() as *const libc::c_char ,     std_chi_squared_distribution_double_ :: operator_call_10_class_std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_ ( LvalueRef::bind(&raw mut d ) , LvalueRef ::bind ( g ) , ) as f64     , ) ;
            }
            i.prefix_inc();
        }
    }
    libc::printf(c"\n".as_ptr() as *const libc::c_char);
}
pub unsafe fn show_121(
    mut name: *const libc::c_char,
    mut d: std_cauchy_distribution_double_,
    g: LvalueRef<std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_ >,
) {
    let g =  g.as_ptr() as *mut std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_  ;
    libc::printf(c"%s".as_ptr() as *const libc::c_char, name);
    {
        let mut i: i32 = 0;
        'loop_: while (i) < (6) {
            'for_body: {
                libc:: printf ( c" %.9g" .as_ptr() as *const libc::c_char ,     std_cauchy_distribution_double_ :: operator_call_11_class_std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_ ( LvalueRef::bind(&raw mut d ) , LvalueRef ::bind ( g ) , ) as f64     , ) ;
            }
            i.prefix_inc();
        }
    }
    libc::printf(c"\n".as_ptr() as *const libc::c_char);
}
pub unsafe fn show_122(
    mut name: *const libc::c_char,
    mut d: std_fisher_f_distribution_double_,
    g: LvalueRef<std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_ >,
) {
    let g =  g.as_ptr() as *mut std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_  ;
    libc::printf(c"%s".as_ptr() as *const libc::c_char, name);
    {
        let mut i: i32 = 0;
        'loop_: while (i) < (6) {
            'for_body: {
                libc:: printf ( c" %.9g" .as_ptr() as *const libc::c_char ,     std_fisher_f_distribution_double_ :: operator_call_11_class_std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_ ( LvalueRef::bind(&raw mut d ) , LvalueRef ::bind ( g ) , ) as f64     , ) ;
            }
            i.prefix_inc();
        }
    }
    libc::printf(c"\n".as_ptr() as *const libc::c_char);
}
pub unsafe fn show_123(
    mut name: *const libc::c_char,
    mut d: std_student_t_distribution_double_,
    g: LvalueRef<std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_ >,
) {
    let g =  g.as_ptr() as *mut std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_  ;
    libc::printf(c"%s".as_ptr() as *const libc::c_char, name);
    {
        let mut i: i32 = 0;
        'loop_: while (i) < (6) {
            'for_body: {
                libc:: printf ( c" %.9g" .as_ptr() as *const libc::c_char ,     std_student_t_distribution_double_ :: operator_call_10_class_std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_ ( LvalueRef::bind(&raw mut d ) , LvalueRef ::bind ( g ) , ) as f64     , ) ;
            }
            i.prefix_inc();
        }
    }
    libc::printf(c"\n".as_ptr() as *const libc::c_char);
}
pub unsafe fn show_124(
    mut name: *const libc::c_char,
    mut d: std_weibull_distribution_double_,
    g: LvalueRef<std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_ >,
) {
    let g =  g.as_ptr() as *mut std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_  ;
    libc::printf(c"%s".as_ptr() as *const libc::c_char, name);
    {
        let mut i: i32 = 0;
        'loop_: while (i) < (6) {
            'for_body: {
                libc:: printf ( c" %.9g" .as_ptr() as *const libc::c_char ,     std_weibull_distribution_double_ :: operator_call_11_class_std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_ ( LvalueRef::bind(&raw mut d ) , LvalueRef ::bind ( g ) , ) as f64     , ) ;
            }
            i.prefix_inc();
        }
    }
    libc::printf(c"\n".as_ptr() as *const libc::c_char);
}
pub unsafe fn show_125(
    mut name: *const libc::c_char,
    mut d: std_extreme_value_distribution_double_,
    g: LvalueRef<std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_ >,
) {
    let g =  g.as_ptr() as *mut std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_  ;
    libc::printf(c"%s".as_ptr() as *const libc::c_char, name);
    {
        let mut i: i32 = 0;
        'loop_: while (i) < (6) {
            'for_body: {
                libc:: printf ( c" %.9g" .as_ptr() as *const libc::c_char ,     std_extreme_value_distribution_double_ :: operator_call_11_class_std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_ ( LvalueRef::bind(&raw mut d ) , LvalueRef ::bind ( g ) , ) as f64     , ) ;
            }
            i.prefix_inc();
        }
    }
    libc::printf(c"\n".as_ptr() as *const libc::c_char);
}
pub unsafe fn show_126(
    mut name: *const libc::c_char,
    mut d: std_geometric_distribution_int_,
    g: LvalueRef<std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_ >,
) {
    let g =  g.as_ptr() as *mut std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_  ;
    libc::printf(c"%s".as_ptr() as *const libc::c_char, name);
    {
        let mut i: i32 = 0;
        'loop_: while (i) < (6) {
            'for_body: {
                libc:: printf ( c" %.9g" .as_ptr() as *const libc::c_char ,     std_geometric_distribution_int_ :: operator_call_10_class_std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_ ( LvalueRef::bind(&raw mut d ) , LvalueRef ::bind ( g ) , ) as f64     , ) ;
            }
            i.prefix_inc();
        }
    }
    libc::printf(c"\n".as_ptr() as *const libc::c_char);
}
pub unsafe fn show_127(
    mut name: *const libc::c_char,
    mut d: std_poisson_distribution_int_,
    g: LvalueRef<std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_ >,
) {
    let g =  g.as_ptr() as *mut std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_  ;
    libc::printf(c"%s".as_ptr() as *const libc::c_char, name);
    {
        let mut i: i32 = 0;
        'loop_: while (i) < (6) {
            'for_body: {
                libc:: printf ( c" %.9g" .as_ptr() as *const libc::c_char ,     std_poisson_distribution_int_ :: operator_call_10_class_std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_ ( LvalueRef::bind(&raw mut d ) , LvalueRef ::bind ( g ) , ) as f64     , ) ;
            }
            i.prefix_inc();
        }
    }
    libc::printf(c"\n".as_ptr() as *const libc::c_char);
}
pub unsafe fn show_128(
    mut name: *const libc::c_char,
    mut d: std_binomial_distribution_int_,
    g: LvalueRef<std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_ >,
) {
    let g =  g.as_ptr() as *mut std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_  ;
    libc::printf(c"%s".as_ptr() as *const libc::c_char, name);
    {
        let mut i: i32 = 0;
        'loop_: while (i) < (6) {
            'for_body: {
                libc:: printf ( c" %.9g" .as_ptr() as *const libc::c_char ,     std_binomial_distribution_int_ :: operator_call_11_class_std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_ ( LvalueRef::bind(&raw mut d ) , LvalueRef ::bind ( g ) , ) as f64     , ) ;
            }
            i.prefix_inc();
        }
    }
    libc::printf(c"\n".as_ptr() as *const libc::c_char);
}
pub unsafe fn show_129(
    mut name: *const libc::c_char,
    mut d: std_negative_binomial_distribution_int_,
    g: LvalueRef<std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_ >,
) {
    let g =  g.as_ptr() as *mut std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_  ;
    libc::printf(c"%s".as_ptr() as *const libc::c_char, name);
    {
        let mut i: i32 = 0;
        'loop_: while (i) < (6) {
            'for_body: {
                libc:: printf ( c" %.9g" .as_ptr() as *const libc::c_char ,     std_negative_binomial_distribution_int_ :: operator_call_11_class_std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_ ( LvalueRef::bind(&raw mut d ) , LvalueRef ::bind ( g ) , ) as f64     , ) ;
            }
            i.prefix_inc();
        }
    }
    libc::printf(c"\n".as_ptr() as *const libc::c_char);
}
pub unsafe fn show_130(
    mut name: *const libc::c_char,
    d: ParameterObject<std_discrete_distribution_int_>,
    g: LvalueRef<std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_ >,
) {
    let d = d.as_ptr() as *mut std_discrete_distribution_int_;
    let g =  g.as_ptr() as *mut std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_  ;
    libc::printf(c"%s".as_ptr() as *const libc::c_char, name);
    {
        let mut i: i32 = 0;
        'loop_: while (i) < (6) {
            'for_body: {
                libc:: printf ( c" %.9g" .as_ptr() as *const libc::c_char ,     std_discrete_distribution_int_ :: operator_call_12_class_std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_ ( LvalueRef::bind(&raw mut ( * d ) ) , LvalueRef ::bind ( g ) , ) as f64     , ) ;
            }
            i.prefix_inc();
        }
    }
    libc::printf(c"\n".as_ptr() as *const libc::c_char);
}
pub unsafe fn show_131(
    mut name: *const libc::c_char,
    mut d: std_bernoulli_distribution,
    g: LvalueRef<std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_ >,
) {
    let g =  g.as_ptr() as *mut std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_  ;
    libc::printf(c"%s".as_ptr() as *const libc::c_char, name);
    {
        let mut i: i32 = 0;
        'loop_: while (i) < (6) {
            'for_body: {
                libc:: printf ( c" %.9g" .as_ptr() as *const libc::c_char ,     std_bernoulli_distribution :: operator_call_10_class_std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_ ( LvalueRef::bind(&raw mut d ) , LvalueRef ::bind ( g ) , ) as u8 as f64     , ) ;
            }
            i.prefix_inc();
        }
    }
    libc::printf(c"\n".as_ptr() as *const libc::c_char);
}
pub unsafe fn show_132(
    mut name: *const libc::c_char,
    mut d: std_uniform_int_distribution_int_,
    g: LvalueRef<std_linear_congruential_engine_unsigned_long__48271__0__2147483647_>,
) {
    let g = g.as_ptr() as *mut std_linear_congruential_engine_unsigned_long__48271__0__2147483647_;
    libc::printf(c"%s".as_ptr() as *const libc::c_char, name);
    {
        let mut i: i32 = 0;
        'loop_: while (i) < (6) {
            'for_body: {
                libc:: printf ( c" %.9g" .as_ptr() as *const libc::c_char ,     std_uniform_int_distribution_int_ :: operator_call_11_class_std_linear_congruential_engine_unsigned_long__48271__0__2147483647_ ( LvalueRef::bind(&raw mut d ) , LvalueRef ::bind ( g ) , ) as f64     , ) ;
            }
            i.prefix_inc();
        }
    }
    libc::printf(c"\n".as_ptr() as *const libc::c_char);
}
pub unsafe fn show_133(
    mut name: *const libc::c_char,
    mut d: std_uniform_int_distribution_unsigned_short_,
    g: LvalueRef<std_linear_congruential_engine_unsigned_long__48271__0__2147483647_>,
) {
    let g = g.as_ptr() as *mut std_linear_congruential_engine_unsigned_long__48271__0__2147483647_;
    libc::printf(c"%s".as_ptr() as *const libc::c_char, name);
    {
        let mut i: i32 = 0;
        'loop_: while (i) < (6) {
            'for_body: {
                libc:: printf ( c" %.9g" .as_ptr() as *const libc::c_char ,     std_uniform_int_distribution_unsigned_short_ :: operator_call_11_class_std_linear_congruential_engine_unsigned_long__48271__0__2147483647_ ( LvalueRef::bind(&raw mut d ) , LvalueRef ::bind ( g ) , ) as f64     , ) ;
            }
            i.prefix_inc();
        }
    }
    libc::printf(c"\n".as_ptr() as *const libc::c_char);
}
pub unsafe fn show_134(
    mut name: *const libc::c_char,
    mut d: std_uniform_int_distribution_long_long_,
    g: LvalueRef<std_linear_congruential_engine_unsigned_long__48271__0__2147483647_>,
) {
    let g = g.as_ptr() as *mut std_linear_congruential_engine_unsigned_long__48271__0__2147483647_;
    libc::printf(c"%s".as_ptr() as *const libc::c_char, name);
    {
        let mut i: i32 = 0;
        'loop_: while (i) < (6) {
            'for_body: {
                libc:: printf ( c" %.9g" .as_ptr() as *const libc::c_char ,     std_uniform_int_distribution_long_long_ :: operator_call_11_class_std_linear_congruential_engine_unsigned_long__48271__0__2147483647_ ( LvalueRef::bind(&raw mut d ) , LvalueRef ::bind ( g ) , ) as f64     , ) ;
            }
            i.prefix_inc();
        }
    }
    libc::printf(c"\n".as_ptr() as *const libc::c_char);
}
pub unsafe fn show_135(
    mut name: *const libc::c_char,
    mut d: std_uniform_int_distribution_unsigned_long_,
    g: LvalueRef<std_linear_congruential_engine_unsigned_long__48271__0__2147483647_>,
) {
    let g = g.as_ptr() as *mut std_linear_congruential_engine_unsigned_long__48271__0__2147483647_;
    libc::printf(c"%s".as_ptr() as *const libc::c_char, name);
    {
        let mut i: i32 = 0;
        'loop_: while (i) < (6) {
            'for_body: {
                libc:: printf ( c" %.9g" .as_ptr() as *const libc::c_char ,     std_uniform_int_distribution_unsigned_long_ :: operator_call_11_class_std_linear_congruential_engine_unsigned_long__48271__0__2147483647_ ( LvalueRef::bind(&raw mut d ) , LvalueRef ::bind ( g ) , ) as f64     , ) ;
            }
            i.prefix_inc();
        }
    }
    libc::printf(c"\n".as_ptr() as *const libc::c_char);
}
pub unsafe fn show_136(
    mut name: *const libc::c_char,
    mut d: std_uniform_real_distribution_double_,
    g: LvalueRef<std_linear_congruential_engine_unsigned_long__48271__0__2147483647_>,
) {
    let g = g.as_ptr() as *mut std_linear_congruential_engine_unsigned_long__48271__0__2147483647_;
    libc::printf(c"%s".as_ptr() as *const libc::c_char, name);
    {
        let mut i: i32 = 0;
        'loop_: while (i) < (6) {
            'for_body: {
                libc:: printf ( c" %.9g" .as_ptr() as *const libc::c_char ,     std_uniform_real_distribution_double_ :: operator_call_11_class_std_linear_congruential_engine_unsigned_long__48271__0__2147483647_ ( LvalueRef::bind(&raw mut d ) , LvalueRef ::bind ( g ) , ) as f64     , ) ;
            }
            i.prefix_inc();
        }
    }
    libc::printf(c"\n".as_ptr() as *const libc::c_char);
}
pub unsafe fn show_137(
    mut name: *const libc::c_char,
    mut d: std_uniform_real_distribution_float_,
    g: LvalueRef<std_linear_congruential_engine_unsigned_long__48271__0__2147483647_>,
) {
    let g = g.as_ptr() as *mut std_linear_congruential_engine_unsigned_long__48271__0__2147483647_;
    libc::printf(c"%s".as_ptr() as *const libc::c_char, name);
    {
        let mut i: i32 = 0;
        'loop_: while (i) < (6) {
            'for_body: {
                libc:: printf ( c" %.9g" .as_ptr() as *const libc::c_char ,     std_uniform_real_distribution_float_ :: operator_call_11_class_std_linear_congruential_engine_unsigned_long__48271__0__2147483647_ ( LvalueRef::bind(&raw mut d ) , LvalueRef ::bind ( g ) , ) as f64     , ) ;
            }
            i.prefix_inc();
        }
    }
    libc::printf(c"\n".as_ptr() as *const libc::c_char);
}
pub unsafe fn show_138(
    mut name: *const libc::c_char,
    mut d: std_exponential_distribution_double_,
    g: LvalueRef<std_linear_congruential_engine_unsigned_long__48271__0__2147483647_>,
) {
    let g = g.as_ptr() as *mut std_linear_congruential_engine_unsigned_long__48271__0__2147483647_;
    libc::printf(c"%s".as_ptr() as *const libc::c_char, name);
    {
        let mut i: i32 = 0;
        'loop_: while (i) < (6) {
            'for_body: {
                libc:: printf ( c" %.9g" .as_ptr() as *const libc::c_char ,     std_exponential_distribution_double_ :: operator_call_10_class_std_linear_congruential_engine_unsigned_long__48271__0__2147483647_ ( LvalueRef::bind(&raw mut d ) , LvalueRef ::bind ( g ) , ) as f64     , ) ;
            }
            i.prefix_inc();
        }
    }
    libc::printf(c"\n".as_ptr() as *const libc::c_char);
}
pub unsafe fn show_139(
    mut name: *const libc::c_char,
    mut d: std_normal_distribution_double_,
    g: LvalueRef<std_linear_congruential_engine_unsigned_long__48271__0__2147483647_>,
) {
    let g = g.as_ptr() as *mut std_linear_congruential_engine_unsigned_long__48271__0__2147483647_;
    libc::printf(c"%s".as_ptr() as *const libc::c_char, name);
    {
        let mut i: i32 = 0;
        'loop_: while (i) < (6) {
            'for_body: {
                libc:: printf ( c" %.9g" .as_ptr() as *const libc::c_char ,     std_normal_distribution_double_ :: operator_call_11_class_std_linear_congruential_engine_unsigned_long__48271__0__2147483647_ ( LvalueRef::bind(&raw mut d ) , LvalueRef ::bind ( g ) , ) as f64     , ) ;
            }
            i.prefix_inc();
        }
    }
    libc::printf(c"\n".as_ptr() as *const libc::c_char);
}
pub unsafe fn show_140(
    mut name: *const libc::c_char,
    mut d: std_normal_distribution_float_,
    g: LvalueRef<std_linear_congruential_engine_unsigned_long__48271__0__2147483647_>,
) {
    let g = g.as_ptr() as *mut std_linear_congruential_engine_unsigned_long__48271__0__2147483647_;
    libc::printf(c"%s".as_ptr() as *const libc::c_char, name);
    {
        let mut i: i32 = 0;
        'loop_: while (i) < (6) {
            'for_body: {
                libc:: printf ( c" %.9g" .as_ptr() as *const libc::c_char ,     std_normal_distribution_float_ :: operator_call_11_class_std_linear_congruential_engine_unsigned_long__48271__0__2147483647_ ( LvalueRef::bind(&raw mut d ) , LvalueRef ::bind ( g ) , ) as f64     , ) ;
            }
            i.prefix_inc();
        }
    }
    libc::printf(c"\n".as_ptr() as *const libc::c_char);
}
pub unsafe fn show_141(
    mut name: *const libc::c_char,
    mut d: std_lognormal_distribution_double_,
    g: LvalueRef<std_linear_congruential_engine_unsigned_long__48271__0__2147483647_>,
) {
    let g = g.as_ptr() as *mut std_linear_congruential_engine_unsigned_long__48271__0__2147483647_;
    libc::printf(c"%s".as_ptr() as *const libc::c_char, name);
    {
        let mut i: i32 = 0;
        'loop_: while (i) < (6) {
            'for_body: {
                libc:: printf ( c" %.9g" .as_ptr() as *const libc::c_char ,     std_lognormal_distribution_double_ :: operator_call_11_class_std_linear_congruential_engine_unsigned_long__48271__0__2147483647_ ( LvalueRef::bind(&raw mut d ) , LvalueRef ::bind ( g ) , ) as f64     , ) ;
            }
            i.prefix_inc();
        }
    }
    libc::printf(c"\n".as_ptr() as *const libc::c_char);
}
pub unsafe fn show_142(
    mut name: *const libc::c_char,
    mut d: std_gamma_distribution_double_,
    g: LvalueRef<std_linear_congruential_engine_unsigned_long__48271__0__2147483647_>,
) {
    let g = g.as_ptr() as *mut std_linear_congruential_engine_unsigned_long__48271__0__2147483647_;
    libc::printf(c"%s".as_ptr() as *const libc::c_char, name);
    {
        let mut i: i32 = 0;
        'loop_: while (i) < (6) {
            'for_body: {
                libc:: printf ( c" %.9g" .as_ptr() as *const libc::c_char ,     std_gamma_distribution_double_ :: operator_call_11_class_std_linear_congruential_engine_unsigned_long__48271__0__2147483647_ ( LvalueRef::bind(&raw mut d ) , LvalueRef ::bind ( g ) , ) as f64     , ) ;
            }
            i.prefix_inc();
        }
    }
    libc::printf(c"\n".as_ptr() as *const libc::c_char);
}
pub unsafe fn show_143(
    mut name: *const libc::c_char,
    mut d: std_chi_squared_distribution_double_,
    g: LvalueRef<std_linear_congruential_engine_unsigned_long__48271__0__2147483647_>,
) {
    let g = g.as_ptr() as *mut std_linear_congruential_engine_unsigned_long__48271__0__2147483647_;
    libc::printf(c"%s".as_ptr() as *const libc::c_char, name);
    {
        let mut i: i32 = 0;
        'loop_: while (i) < (6) {
            'for_body: {
                libc:: printf ( c" %.9g" .as_ptr() as *const libc::c_char ,     std_chi_squared_distribution_double_ :: operator_call_10_class_std_linear_congruential_engine_unsigned_long__48271__0__2147483647_ ( LvalueRef::bind(&raw mut d ) , LvalueRef ::bind ( g ) , ) as f64     , ) ;
            }
            i.prefix_inc();
        }
    }
    libc::printf(c"\n".as_ptr() as *const libc::c_char);
}
pub unsafe fn show_144(
    mut name: *const libc::c_char,
    mut d: std_cauchy_distribution_double_,
    g: LvalueRef<std_linear_congruential_engine_unsigned_long__48271__0__2147483647_>,
) {
    let g = g.as_ptr() as *mut std_linear_congruential_engine_unsigned_long__48271__0__2147483647_;
    libc::printf(c"%s".as_ptr() as *const libc::c_char, name);
    {
        let mut i: i32 = 0;
        'loop_: while (i) < (6) {
            'for_body: {
                libc:: printf ( c" %.9g" .as_ptr() as *const libc::c_char ,     std_cauchy_distribution_double_ :: operator_call_11_class_std_linear_congruential_engine_unsigned_long__48271__0__2147483647_ ( LvalueRef::bind(&raw mut d ) , LvalueRef ::bind ( g ) , ) as f64     , ) ;
            }
            i.prefix_inc();
        }
    }
    libc::printf(c"\n".as_ptr() as *const libc::c_char);
}
pub unsafe fn show_145(
    mut name: *const libc::c_char,
    mut d: std_fisher_f_distribution_double_,
    g: LvalueRef<std_linear_congruential_engine_unsigned_long__48271__0__2147483647_>,
) {
    let g = g.as_ptr() as *mut std_linear_congruential_engine_unsigned_long__48271__0__2147483647_;
    libc::printf(c"%s".as_ptr() as *const libc::c_char, name);
    {
        let mut i: i32 = 0;
        'loop_: while (i) < (6) {
            'for_body: {
                libc:: printf ( c" %.9g" .as_ptr() as *const libc::c_char ,     std_fisher_f_distribution_double_ :: operator_call_11_class_std_linear_congruential_engine_unsigned_long__48271__0__2147483647_ ( LvalueRef::bind(&raw mut d ) , LvalueRef ::bind ( g ) , ) as f64     , ) ;
            }
            i.prefix_inc();
        }
    }
    libc::printf(c"\n".as_ptr() as *const libc::c_char);
}
pub unsafe fn show_146(
    mut name: *const libc::c_char,
    mut d: std_student_t_distribution_double_,
    g: LvalueRef<std_linear_congruential_engine_unsigned_long__48271__0__2147483647_>,
) {
    let g = g.as_ptr() as *mut std_linear_congruential_engine_unsigned_long__48271__0__2147483647_;
    libc::printf(c"%s".as_ptr() as *const libc::c_char, name);
    {
        let mut i: i32 = 0;
        'loop_: while (i) < (6) {
            'for_body: {
                libc:: printf ( c" %.9g" .as_ptr() as *const libc::c_char ,     std_student_t_distribution_double_ :: operator_call_10_class_std_linear_congruential_engine_unsigned_long__48271__0__2147483647_ ( LvalueRef::bind(&raw mut d ) , LvalueRef ::bind ( g ) , ) as f64     , ) ;
            }
            i.prefix_inc();
        }
    }
    libc::printf(c"\n".as_ptr() as *const libc::c_char);
}
pub unsafe fn show_147(
    mut name: *const libc::c_char,
    mut d: std_weibull_distribution_double_,
    g: LvalueRef<std_linear_congruential_engine_unsigned_long__48271__0__2147483647_>,
) {
    let g = g.as_ptr() as *mut std_linear_congruential_engine_unsigned_long__48271__0__2147483647_;
    libc::printf(c"%s".as_ptr() as *const libc::c_char, name);
    {
        let mut i: i32 = 0;
        'loop_: while (i) < (6) {
            'for_body: {
                libc:: printf ( c" %.9g" .as_ptr() as *const libc::c_char ,     std_weibull_distribution_double_ :: operator_call_11_class_std_linear_congruential_engine_unsigned_long__48271__0__2147483647_ ( LvalueRef::bind(&raw mut d ) , LvalueRef ::bind ( g ) , ) as f64     , ) ;
            }
            i.prefix_inc();
        }
    }
    libc::printf(c"\n".as_ptr() as *const libc::c_char);
}
pub unsafe fn show_148(
    mut name: *const libc::c_char,
    mut d: std_extreme_value_distribution_double_,
    g: LvalueRef<std_linear_congruential_engine_unsigned_long__48271__0__2147483647_>,
) {
    let g = g.as_ptr() as *mut std_linear_congruential_engine_unsigned_long__48271__0__2147483647_;
    libc::printf(c"%s".as_ptr() as *const libc::c_char, name);
    {
        let mut i: i32 = 0;
        'loop_: while (i) < (6) {
            'for_body: {
                libc:: printf ( c" %.9g" .as_ptr() as *const libc::c_char ,     std_extreme_value_distribution_double_ :: operator_call_11_class_std_linear_congruential_engine_unsigned_long__48271__0__2147483647_ ( LvalueRef::bind(&raw mut d ) , LvalueRef ::bind ( g ) , ) as f64     , ) ;
            }
            i.prefix_inc();
        }
    }
    libc::printf(c"\n".as_ptr() as *const libc::c_char);
}
pub unsafe fn show_149(
    mut name: *const libc::c_char,
    mut d: std_geometric_distribution_int_,
    g: LvalueRef<std_linear_congruential_engine_unsigned_long__48271__0__2147483647_>,
) {
    let g = g.as_ptr() as *mut std_linear_congruential_engine_unsigned_long__48271__0__2147483647_;
    libc::printf(c"%s".as_ptr() as *const libc::c_char, name);
    {
        let mut i: i32 = 0;
        'loop_: while (i) < (6) {
            'for_body: {
                libc:: printf ( c" %.9g" .as_ptr() as *const libc::c_char ,     std_geometric_distribution_int_ :: operator_call_10_class_std_linear_congruential_engine_unsigned_long__48271__0__2147483647_ ( LvalueRef::bind(&raw mut d ) , LvalueRef ::bind ( g ) , ) as f64     , ) ;
            }
            i.prefix_inc();
        }
    }
    libc::printf(c"\n".as_ptr() as *const libc::c_char);
}
pub unsafe fn show_150(
    mut name: *const libc::c_char,
    mut d: std_poisson_distribution_int_,
    g: LvalueRef<std_linear_congruential_engine_unsigned_long__48271__0__2147483647_>,
) {
    let g = g.as_ptr() as *mut std_linear_congruential_engine_unsigned_long__48271__0__2147483647_;
    libc::printf(c"%s".as_ptr() as *const libc::c_char, name);
    {
        let mut i: i32 = 0;
        'loop_: while (i) < (6) {
            'for_body: {
                libc:: printf ( c" %.9g" .as_ptr() as *const libc::c_char ,     std_poisson_distribution_int_ :: operator_call_10_class_std_linear_congruential_engine_unsigned_long__48271__0__2147483647_ ( LvalueRef::bind(&raw mut d ) , LvalueRef ::bind ( g ) , ) as f64     , ) ;
            }
            i.prefix_inc();
        }
    }
    libc::printf(c"\n".as_ptr() as *const libc::c_char);
}
pub unsafe fn show_151(
    mut name: *const libc::c_char,
    mut d: std_binomial_distribution_int_,
    g: LvalueRef<std_linear_congruential_engine_unsigned_long__48271__0__2147483647_>,
) {
    let g = g.as_ptr() as *mut std_linear_congruential_engine_unsigned_long__48271__0__2147483647_;
    libc::printf(c"%s".as_ptr() as *const libc::c_char, name);
    {
        let mut i: i32 = 0;
        'loop_: while (i) < (6) {
            'for_body: {
                libc:: printf ( c" %.9g" .as_ptr() as *const libc::c_char ,     std_binomial_distribution_int_ :: operator_call_11_class_std_linear_congruential_engine_unsigned_long__48271__0__2147483647_ ( LvalueRef::bind(&raw mut d ) , LvalueRef ::bind ( g ) , ) as f64     , ) ;
            }
            i.prefix_inc();
        }
    }
    libc::printf(c"\n".as_ptr() as *const libc::c_char);
}
pub unsafe fn show_152(
    mut name: *const libc::c_char,
    mut d: std_negative_binomial_distribution_int_,
    g: LvalueRef<std_linear_congruential_engine_unsigned_long__48271__0__2147483647_>,
) {
    let g = g.as_ptr() as *mut std_linear_congruential_engine_unsigned_long__48271__0__2147483647_;
    libc::printf(c"%s".as_ptr() as *const libc::c_char, name);
    {
        let mut i: i32 = 0;
        'loop_: while (i) < (6) {
            'for_body: {
                libc:: printf ( c" %.9g" .as_ptr() as *const libc::c_char ,     std_negative_binomial_distribution_int_ :: operator_call_11_class_std_linear_congruential_engine_unsigned_long__48271__0__2147483647_ ( LvalueRef::bind(&raw mut d ) , LvalueRef ::bind ( g ) , ) as f64     , ) ;
            }
            i.prefix_inc();
        }
    }
    libc::printf(c"\n".as_ptr() as *const libc::c_char);
}
pub unsafe fn show_153(
    mut name: *const libc::c_char,
    d: ParameterObject<std_discrete_distribution_int_>,
    g: LvalueRef<std_linear_congruential_engine_unsigned_long__48271__0__2147483647_>,
) {
    let d = d.as_ptr() as *mut std_discrete_distribution_int_;
    let g = g.as_ptr() as *mut std_linear_congruential_engine_unsigned_long__48271__0__2147483647_;
    libc::printf(c"%s".as_ptr() as *const libc::c_char, name);
    {
        let mut i: i32 = 0;
        'loop_: while (i) < (6) {
            'for_body: {
                libc:: printf ( c" %.9g" .as_ptr() as *const libc::c_char ,     std_discrete_distribution_int_ :: operator_call_12_class_std_linear_congruential_engine_unsigned_long__48271__0__2147483647_ ( LvalueRef::bind(&raw mut ( * d ) ) , LvalueRef ::bind ( g ) , ) as f64     , ) ;
            }
            i.prefix_inc();
        }
    }
    libc::printf(c"\n".as_ptr() as *const libc::c_char);
}
pub unsafe fn show_154(
    mut name: *const libc::c_char,
    mut d: std_bernoulli_distribution,
    g: LvalueRef<std_linear_congruential_engine_unsigned_long__48271__0__2147483647_>,
) {
    let g = g.as_ptr() as *mut std_linear_congruential_engine_unsigned_long__48271__0__2147483647_;
    libc::printf(c"%s".as_ptr() as *const libc::c_char, name);
    {
        let mut i: i32 = 0;
        'loop_: while (i) < (6) {
            'for_body: {
                libc:: printf ( c" %.9g" .as_ptr() as *const libc::c_char ,     std_bernoulli_distribution :: operator_call_10_class_std_linear_congruential_engine_unsigned_long__48271__0__2147483647_ ( LvalueRef::bind(&raw mut d ) , LvalueRef ::bind ( g ) , ) as u8 as f64     , ) ;
            }
            i.prefix_inc();
        }
    }
    libc::printf(c"\n".as_ptr() as *const libc::c_char);
}
pub unsafe fn engines_155(mut name: *const libc::c_char) {
    object!(g, std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_::constructor_1());
    std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_ :: operator_call ( LvalueRef::bind(&raw mut g ) , ) ;
    object!(h, std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_::constructor_2(77_u64 ));
    std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_::discard ( LvalueRef::bind(&raw mut h ) , 1000_u64 , ) ;
    libc:: printf ( c"%s %llu %llu %llu %llu\n" .as_ptr() as *const libc::c_char ,   name   ,   std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_ :: operator_call ( LvalueRef::bind(&raw mut g ) , )   ,   std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_ :: operator_call ( LvalueRef::bind(&raw mut h ) , )   ,   std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_::min ( )   ,   std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_::max ( )   , ) ;
}
pub unsafe fn engines_156(mut name: *const libc::c_char) {
    object!(g, std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_::constructor_1());
    std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_ :: operator_call ( LvalueRef::bind(&raw mut g ) , ) ;
    object!(h, std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_::constructor_2(77_u64 ));
    std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_::discard ( LvalueRef::bind(&raw mut h ) , 1000_u64 , ) ;
    libc:: printf ( c"%s %llu %llu %llu %llu\n" .as_ptr() as *const libc::c_char ,   name   ,   std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_ :: operator_call ( LvalueRef::bind(&raw mut g ) , )   ,   std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_ :: operator_call ( LvalueRef::bind(&raw mut h ) , )   ,   std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_::min ( )   ,   std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_::max ( )   , ) ;
}
pub unsafe fn engines_157(mut name: *const libc::c_char) {
    object!(
        g,
        std_linear_congruential_engine_unsigned_long__16807__0__2147483647_::constructor_1()
    );
    std_linear_congruential_engine_unsigned_long__16807__0__2147483647_::operator_call(
        LvalueRef::bind(&raw mut g),
    );
    object!(
        h,
        std_linear_congruential_engine_unsigned_long__16807__0__2147483647_::constructor_2(77_u64)
    );
    std_linear_congruential_engine_unsigned_long__16807__0__2147483647_::discard(
        LvalueRef::bind(&raw mut h),
        1000_u64,
    );
    libc::printf(
        c"%s %llu %llu %llu %llu\n".as_ptr() as *const libc::c_char,
        name,
        std_linear_congruential_engine_unsigned_long__16807__0__2147483647_::operator_call(
            LvalueRef::bind(&raw mut g),
        ),
        std_linear_congruential_engine_unsigned_long__16807__0__2147483647_::operator_call(
            LvalueRef::bind(&raw mut h),
        ),
        std_linear_congruential_engine_unsigned_long__16807__0__2147483647_::min(),
        std_linear_congruential_engine_unsigned_long__16807__0__2147483647_::max(),
    );
}
pub unsafe fn engines_158(mut name: *const libc::c_char) {
    object!(
        g,
        std_linear_congruential_engine_unsigned_long__48271__0__2147483647_::constructor_1()
    );
    std_linear_congruential_engine_unsigned_long__48271__0__2147483647_::operator_call(
        LvalueRef::bind(&raw mut g),
    );
    object!(
        h,
        std_linear_congruential_engine_unsigned_long__48271__0__2147483647_::constructor_2(77_u64)
    );
    std_linear_congruential_engine_unsigned_long__48271__0__2147483647_::discard(
        LvalueRef::bind(&raw mut h),
        1000_u64,
    );
    libc::printf(
        c"%s %llu %llu %llu %llu\n".as_ptr() as *const libc::c_char,
        name,
        std_linear_congruential_engine_unsigned_long__48271__0__2147483647_::operator_call(
            LvalueRef::bind(&raw mut g),
        ),
        std_linear_congruential_engine_unsigned_long__48271__0__2147483647_::operator_call(
            LvalueRef::bind(&raw mut h),
        ),
        std_linear_congruential_engine_unsigned_long__48271__0__2147483647_::min(),
        std_linear_congruential_engine_unsigned_long__48271__0__2147483647_::max(),
    );
}
pub unsafe fn engines_159(mut name: *const libc::c_char) {
    object!(
        g,
        std_subtract_with_carry_engine_unsigned_long__24__10__24_::constructor_1()
    );
    std_subtract_with_carry_engine_unsigned_long__24__10__24_::operator_call(LvalueRef::bind(
        &raw mut g,
    ));
    object!(
        h,
        std_subtract_with_carry_engine_unsigned_long__24__10__24_::constructor_2(77_u64)
    );
    std_subtract_with_carry_engine_unsigned_long__24__10__24_::discard(
        LvalueRef::bind(&raw mut h),
        1000_u64,
    );
    libc::printf(
        c"%s %llu %llu %llu %llu\n".as_ptr() as *const libc::c_char,
        name,
        std_subtract_with_carry_engine_unsigned_long__24__10__24_::operator_call(LvalueRef::bind(
            &raw mut g,
        )),
        std_subtract_with_carry_engine_unsigned_long__24__10__24_::operator_call(LvalueRef::bind(
            &raw mut h,
        )),
        std_subtract_with_carry_engine_unsigned_long__24__10__24_::min(),
        std_subtract_with_carry_engine_unsigned_long__24__10__24_::max(),
    );
}
pub unsafe fn engines_160(mut name: *const libc::c_char) {
    object!(g, std_discard_block_engine_std_subtract_with_carry_engine_unsigned_long__24__10__24___223__23_::constructor_1());
    std_discard_block_engine_std_subtract_with_carry_engine_unsigned_long__24__10__24___223__23_ :: operator_call ( LvalueRef::bind(&raw mut g ) , ) ;
    object!(h, std_discard_block_engine_std_subtract_with_carry_engine_unsigned_long__24__10__24___223__23_::constructor_3(77_u64 ));
    std_discard_block_engine_std_subtract_with_carry_engine_unsigned_long__24__10__24___223__23_::discard ( LvalueRef::bind(&raw mut h ) , 1000_u64 , ) ;
    libc:: printf ( c"%s %llu %llu %llu %llu\n" .as_ptr() as *const libc::c_char ,   name   ,   std_discard_block_engine_std_subtract_with_carry_engine_unsigned_long__24__10__24___223__23_ :: operator_call ( LvalueRef::bind(&raw mut g ) , )   ,   std_discard_block_engine_std_subtract_with_carry_engine_unsigned_long__24__10__24___223__23_ :: operator_call ( LvalueRef::bind(&raw mut h ) , )   ,   std_discard_block_engine_std_subtract_with_carry_engine_unsigned_long__24__10__24___223__23_::min ( )   ,   std_discard_block_engine_std_subtract_with_carry_engine_unsigned_long__24__10__24___223__23_::max ( )   , ) ;
}
pub unsafe fn engines_161(mut name: *const libc::c_char) {
    object!(g, std_discard_block_engine_std_subtract_with_carry_engine_unsigned_long__48__5__12___389__11_::constructor_1());
    std_discard_block_engine_std_subtract_with_carry_engine_unsigned_long__48__5__12___389__11_ :: operator_call ( LvalueRef::bind(&raw mut g ) , ) ;
    object!(h, std_discard_block_engine_std_subtract_with_carry_engine_unsigned_long__48__5__12___389__11_::constructor_3(77_u64 ));
    std_discard_block_engine_std_subtract_with_carry_engine_unsigned_long__48__5__12___389__11_::discard ( LvalueRef::bind(&raw mut h ) , 1000_u64 , ) ;
    libc:: printf ( c"%s %llu %llu %llu %llu\n" .as_ptr() as *const libc::c_char ,   name   ,   std_discard_block_engine_std_subtract_with_carry_engine_unsigned_long__48__5__12___389__11_ :: operator_call ( LvalueRef::bind(&raw mut g ) , )   ,   std_discard_block_engine_std_subtract_with_carry_engine_unsigned_long__48__5__12___389__11_ :: operator_call ( LvalueRef::bind(&raw mut h ) , )   ,   std_discard_block_engine_std_subtract_with_carry_engine_unsigned_long__48__5__12___389__11_::min ( )   ,   std_discard_block_engine_std_subtract_with_carry_engine_unsigned_long__48__5__12___389__11_::max ( )   , ) ;
}
pub unsafe fn engines_162(mut name: *const libc::c_char) {
    object!(g, std_shuffle_order_engine_std_linear_congruential_engine_unsigned_long__16807__0__2147483647___256_::constructor_1());
    std_shuffle_order_engine_std_linear_congruential_engine_unsigned_long__16807__0__2147483647___256_ :: operator_call ( LvalueRef::bind(&raw mut g ) , ) ;
    object!(h, std_shuffle_order_engine_std_linear_congruential_engine_unsigned_long__16807__0__2147483647___256_::constructor_3(77_u64 ));
    std_shuffle_order_engine_std_linear_congruential_engine_unsigned_long__16807__0__2147483647___256_::discard ( LvalueRef::bind(&raw mut h ) , 1000_u64 , ) ;
    libc:: printf ( c"%s %llu %llu %llu %llu\n" .as_ptr() as *const libc::c_char ,   name   ,   std_shuffle_order_engine_std_linear_congruential_engine_unsigned_long__16807__0__2147483647___256_ :: operator_call ( LvalueRef::bind(&raw mut g ) , )   ,   std_shuffle_order_engine_std_linear_congruential_engine_unsigned_long__16807__0__2147483647___256_ :: operator_call ( LvalueRef::bind(&raw mut h ) , )   ,   std_shuffle_order_engine_std_linear_congruential_engine_unsigned_long__16807__0__2147483647___256_::min ( )   ,   std_shuffle_order_engine_std_linear_congruential_engine_unsigned_long__16807__0__2147483647___256_::max ( )   , ) ;
}
pub unsafe fn all_163(
    g: LvalueRef<std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_ >,
) {
    let g =  g.as_ptr() as *mut std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_  ;
    show_86(
        c"uint".as_ptr(),
        {
            let mut __v: std_uniform_int_distribution_int_ = ZeroInitialization::zero_init();
            std_uniform_int_distribution_int_::constructor_2(&raw mut __v, -5_i32, 100);
            __v
        },
        LvalueRef::bind(g),
    );
    show_87(
        c"u8".as_ptr(),
        {
            let mut __v: std_uniform_int_distribution_unsigned_short_ =
                ZeroInitialization::zero_init();
            std_uniform_int_distribution_unsigned_short_::constructor_2(
                &raw mut __v,
                0_u16,
                65535_u16,
            );
            __v
        },
        LvalueRef::bind(g),
    );
    show_88(
        c"i64".as_ptr(),
        {
            let mut __v: std_uniform_int_distribution_long_long_ = ZeroInitialization::zero_init();
            std_uniform_int_distribution_long_long_::constructor_2(
                &raw mut __v,
                -1000000000000_i64,
                1000000000000_i64,
            );
            __v
        },
        LvalueRef::bind(g),
    );
    show_89(
        c"full".as_ptr(),
        {
            let mut __v: std_uniform_int_distribution_unsigned_long_ =
                ZeroInitialization::zero_init();
            std_uniform_int_distribution_unsigned_long_::constructor_1(&raw mut __v);
            __v
        },
        LvalueRef::bind(g),
    );
    show_90(
        c"real".as_ptr(),
        {
            let mut __v: std_uniform_real_distribution_double_ = ZeroInitialization::zero_init();
            std_uniform_real_distribution_double_::constructor_2(
                &raw mut __v,
                -1_i32 as f64,
                1_f64,
            );
            __v
        },
        LvalueRef::bind(g),
    );
    show_91(
        c"realf".as_ptr(),
        {
            let mut __v: std_uniform_real_distribution_float_ = ZeroInitialization::zero_init();
            std_uniform_real_distribution_float_::constructor_2(&raw mut __v, 0_f32, 3_f32);
            __v
        },
        LvalueRef::bind(g),
    );
    show_92(
        c"exp".as_ptr(),
        {
            let mut __v: std_exponential_distribution_double_ = ZeroInitialization::zero_init();
            std_exponential_distribution_double_::constructor_2(&raw mut __v, 2_f64);
            __v
        },
        LvalueRef::bind(g),
    );
    show_93(
        c"norm".as_ptr(),
        {
            let mut __v: std_normal_distribution_double_ = ZeroInitialization::zero_init();
            std_normal_distribution_double_::constructor_2(&raw mut __v, 5_f64, 2_f64);
            __v
        },
        LvalueRef::bind(g),
    );
    show_94(
        c"normf".as_ptr(),
        {
            let mut __v: std_normal_distribution_float_ = ZeroInitialization::zero_init();
            std_normal_distribution_float_::constructor_2(&raw mut __v, 5_f32, 2_f32);
            __v
        },
        LvalueRef::bind(g),
    );
    show_95(
        c"logn".as_ptr(),
        {
            let mut __v: std_lognormal_distribution_double_ = ZeroInitialization::zero_init();
            std_lognormal_distribution_double_::constructor_2(&raw mut __v, 0.5_f64, 0.25_f64);
            __v
        },
        LvalueRef::bind(g),
    );
    show_96(
        c"gamma".as_ptr(),
        {
            let mut __v: std_gamma_distribution_double_ = ZeroInitialization::zero_init();
            std_gamma_distribution_double_::constructor_2(&raw mut __v, 2.5_f64, 1.5_f64);
            __v
        },
        LvalueRef::bind(g),
    );
    show_96(
        c"gamma2".as_ptr(),
        {
            let mut __v: std_gamma_distribution_double_ = ZeroInitialization::zero_init();
            std_gamma_distribution_double_::constructor_2(&raw mut __v, 0.5_f64, 1_f64);
            __v
        },
        LvalueRef::bind(g),
    );
    show_97(
        c"chi".as_ptr(),
        {
            let mut __v: std_chi_squared_distribution_double_ = ZeroInitialization::zero_init();
            std_chi_squared_distribution_double_::constructor_2(&raw mut __v, 3_f64);
            __v
        },
        LvalueRef::bind(g),
    );
    show_98(
        c"cauchy".as_ptr(),
        {
            let mut __v: std_cauchy_distribution_double_ = ZeroInitialization::zero_init();
            std_cauchy_distribution_double_::constructor_2(&raw mut __v, 0_f64, 1_f64);
            __v
        },
        LvalueRef::bind(g),
    );
    show_99(
        c"fisher".as_ptr(),
        {
            let mut __v: std_fisher_f_distribution_double_ = ZeroInitialization::zero_init();
            std_fisher_f_distribution_double_::constructor_2(&raw mut __v, 3_f64, 4_f64);
            __v
        },
        LvalueRef::bind(g),
    );
    show_100(
        c"student".as_ptr(),
        {
            let mut __v: std_student_t_distribution_double_ = ZeroInitialization::zero_init();
            std_student_t_distribution_double_::constructor_2(&raw mut __v, 5_f64);
            __v
        },
        LvalueRef::bind(g),
    );
    show_101(
        c"weibull".as_ptr(),
        {
            let mut __v: std_weibull_distribution_double_ = ZeroInitialization::zero_init();
            std_weibull_distribution_double_::constructor_2(&raw mut __v, 2_f64, 3_f64);
            __v
        },
        LvalueRef::bind(g),
    );
    show_102(
        c"ev".as_ptr(),
        {
            let mut __v: std_extreme_value_distribution_double_ = ZeroInitialization::zero_init();
            std_extreme_value_distribution_double_::constructor_2(&raw mut __v, 1_f64, 2_f64);
            __v
        },
        LvalueRef::bind(g),
    );
    show_103(
        c"geo".as_ptr(),
        {
            let mut __v: std_geometric_distribution_int_ = ZeroInitialization::zero_init();
            std_geometric_distribution_int_::constructor_2(&raw mut __v, 0.2_f64);
            __v
        },
        LvalueRef::bind(g),
    );
    show_104(
        c"poisson".as_ptr(),
        {
            let mut __v: std_poisson_distribution_int_ = ZeroInitialization::zero_init();
            std_poisson_distribution_int_::constructor_2(&raw mut __v, 4.5_f64);
            __v
        },
        LvalueRef::bind(g),
    );
    show_104(
        c"poisson2".as_ptr(),
        {
            let mut __v: std_poisson_distribution_int_ = ZeroInitialization::zero_init();
            std_poisson_distribution_int_::constructor_2(&raw mut __v, 50_f64);
            __v
        },
        LvalueRef::bind(g),
    );
    show_105(
        c"binom".as_ptr(),
        {
            let mut __v: std_binomial_distribution_int_ = ZeroInitialization::zero_init();
            std_binomial_distribution_int_::constructor_2(&raw mut __v, 10, 0.3_f64);
            __v
        },
        LvalueRef::bind(g),
    );
    show_106(
        c"negb".as_ptr(),
        {
            let mut __v: std_negative_binomial_distribution_int_ = ZeroInitialization::zero_init();
            std_negative_binomial_distribution_int_::constructor_2(&raw mut __v, 5, 0.5_f64);
            __v
        },
        LvalueRef::bind(g),
    );
    {
        temporary!(__tmp_28: [ f64 ; 5] = ZeroInitialization::zero_init());
        temporary!(__tmp_27: CxxInitializerList<f64> = ZeroInitialization::zero_init());
        temporary!(__tmp_26: std_discrete_distribution_int_ = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_26,
                std_discrete_distribution_int_::constructor_3(
                    &raw mut __tmp_26,
                    ParameterObject::bind(temporary!(
                        __tmp_27 = CxxInitializerList::new(
                            temporary!(__tmp_28 = [1_f64, 5_f64, 2_f64, 0_f64, 3_f64,])
                                as *const f64,
                            5
                        )
                    ))
                )
            );
            show_107(
                c"disc".as_ptr(),
                ParameterObject::bind(&mut __tmp_26),
                LvalueRef::bind(g),
            )
        }
    };
    show_108(
        c"bern".as_ptr(),
        {
            let mut __v: std_bernoulli_distribution = ZeroInitialization::zero_init();
            std_bernoulli_distribution::constructor_2(&raw mut __v, 0.7_f64);
            __v
        },
        LvalueRef::bind(g),
    );
}
pub unsafe fn all_164(
    g: LvalueRef<std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_ >,
) {
    let g =  g.as_ptr() as *mut std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_  ;
    show_109(
        c"uint".as_ptr(),
        {
            let mut __v: std_uniform_int_distribution_int_ = ZeroInitialization::zero_init();
            std_uniform_int_distribution_int_::constructor_2(&raw mut __v, -5_i32, 100);
            __v
        },
        LvalueRef::bind(g),
    );
    show_110(
        c"u8".as_ptr(),
        {
            let mut __v: std_uniform_int_distribution_unsigned_short_ =
                ZeroInitialization::zero_init();
            std_uniform_int_distribution_unsigned_short_::constructor_2(
                &raw mut __v,
                0_u16,
                65535_u16,
            );
            __v
        },
        LvalueRef::bind(g),
    );
    show_111(
        c"i64".as_ptr(),
        {
            let mut __v: std_uniform_int_distribution_long_long_ = ZeroInitialization::zero_init();
            std_uniform_int_distribution_long_long_::constructor_2(
                &raw mut __v,
                -1000000000000_i64,
                1000000000000_i64,
            );
            __v
        },
        LvalueRef::bind(g),
    );
    show_112(
        c"full".as_ptr(),
        {
            let mut __v: std_uniform_int_distribution_unsigned_long_ =
                ZeroInitialization::zero_init();
            std_uniform_int_distribution_unsigned_long_::constructor_1(&raw mut __v);
            __v
        },
        LvalueRef::bind(g),
    );
    show_113(
        c"real".as_ptr(),
        {
            let mut __v: std_uniform_real_distribution_double_ = ZeroInitialization::zero_init();
            std_uniform_real_distribution_double_::constructor_2(
                &raw mut __v,
                -1_i32 as f64,
                1_f64,
            );
            __v
        },
        LvalueRef::bind(g),
    );
    show_114(
        c"realf".as_ptr(),
        {
            let mut __v: std_uniform_real_distribution_float_ = ZeroInitialization::zero_init();
            std_uniform_real_distribution_float_::constructor_2(&raw mut __v, 0_f32, 3_f32);
            __v
        },
        LvalueRef::bind(g),
    );
    show_115(
        c"exp".as_ptr(),
        {
            let mut __v: std_exponential_distribution_double_ = ZeroInitialization::zero_init();
            std_exponential_distribution_double_::constructor_2(&raw mut __v, 2_f64);
            __v
        },
        LvalueRef::bind(g),
    );
    show_116(
        c"norm".as_ptr(),
        {
            let mut __v: std_normal_distribution_double_ = ZeroInitialization::zero_init();
            std_normal_distribution_double_::constructor_2(&raw mut __v, 5_f64, 2_f64);
            __v
        },
        LvalueRef::bind(g),
    );
    show_117(
        c"normf".as_ptr(),
        {
            let mut __v: std_normal_distribution_float_ = ZeroInitialization::zero_init();
            std_normal_distribution_float_::constructor_2(&raw mut __v, 5_f32, 2_f32);
            __v
        },
        LvalueRef::bind(g),
    );
    show_118(
        c"logn".as_ptr(),
        {
            let mut __v: std_lognormal_distribution_double_ = ZeroInitialization::zero_init();
            std_lognormal_distribution_double_::constructor_2(&raw mut __v, 0.5_f64, 0.25_f64);
            __v
        },
        LvalueRef::bind(g),
    );
    show_119(
        c"gamma".as_ptr(),
        {
            let mut __v: std_gamma_distribution_double_ = ZeroInitialization::zero_init();
            std_gamma_distribution_double_::constructor_2(&raw mut __v, 2.5_f64, 1.5_f64);
            __v
        },
        LvalueRef::bind(g),
    );
    show_119(
        c"gamma2".as_ptr(),
        {
            let mut __v: std_gamma_distribution_double_ = ZeroInitialization::zero_init();
            std_gamma_distribution_double_::constructor_2(&raw mut __v, 0.5_f64, 1_f64);
            __v
        },
        LvalueRef::bind(g),
    );
    show_120(
        c"chi".as_ptr(),
        {
            let mut __v: std_chi_squared_distribution_double_ = ZeroInitialization::zero_init();
            std_chi_squared_distribution_double_::constructor_2(&raw mut __v, 3_f64);
            __v
        },
        LvalueRef::bind(g),
    );
    show_121(
        c"cauchy".as_ptr(),
        {
            let mut __v: std_cauchy_distribution_double_ = ZeroInitialization::zero_init();
            std_cauchy_distribution_double_::constructor_2(&raw mut __v, 0_f64, 1_f64);
            __v
        },
        LvalueRef::bind(g),
    );
    show_122(
        c"fisher".as_ptr(),
        {
            let mut __v: std_fisher_f_distribution_double_ = ZeroInitialization::zero_init();
            std_fisher_f_distribution_double_::constructor_2(&raw mut __v, 3_f64, 4_f64);
            __v
        },
        LvalueRef::bind(g),
    );
    show_123(
        c"student".as_ptr(),
        {
            let mut __v: std_student_t_distribution_double_ = ZeroInitialization::zero_init();
            std_student_t_distribution_double_::constructor_2(&raw mut __v, 5_f64);
            __v
        },
        LvalueRef::bind(g),
    );
    show_124(
        c"weibull".as_ptr(),
        {
            let mut __v: std_weibull_distribution_double_ = ZeroInitialization::zero_init();
            std_weibull_distribution_double_::constructor_2(&raw mut __v, 2_f64, 3_f64);
            __v
        },
        LvalueRef::bind(g),
    );
    show_125(
        c"ev".as_ptr(),
        {
            let mut __v: std_extreme_value_distribution_double_ = ZeroInitialization::zero_init();
            std_extreme_value_distribution_double_::constructor_2(&raw mut __v, 1_f64, 2_f64);
            __v
        },
        LvalueRef::bind(g),
    );
    show_126(
        c"geo".as_ptr(),
        {
            let mut __v: std_geometric_distribution_int_ = ZeroInitialization::zero_init();
            std_geometric_distribution_int_::constructor_2(&raw mut __v, 0.2_f64);
            __v
        },
        LvalueRef::bind(g),
    );
    show_127(
        c"poisson".as_ptr(),
        {
            let mut __v: std_poisson_distribution_int_ = ZeroInitialization::zero_init();
            std_poisson_distribution_int_::constructor_2(&raw mut __v, 4.5_f64);
            __v
        },
        LvalueRef::bind(g),
    );
    show_127(
        c"poisson2".as_ptr(),
        {
            let mut __v: std_poisson_distribution_int_ = ZeroInitialization::zero_init();
            std_poisson_distribution_int_::constructor_2(&raw mut __v, 50_f64);
            __v
        },
        LvalueRef::bind(g),
    );
    show_128(
        c"binom".as_ptr(),
        {
            let mut __v: std_binomial_distribution_int_ = ZeroInitialization::zero_init();
            std_binomial_distribution_int_::constructor_2(&raw mut __v, 10, 0.3_f64);
            __v
        },
        LvalueRef::bind(g),
    );
    show_129(
        c"negb".as_ptr(),
        {
            let mut __v: std_negative_binomial_distribution_int_ = ZeroInitialization::zero_init();
            std_negative_binomial_distribution_int_::constructor_2(&raw mut __v, 5, 0.5_f64);
            __v
        },
        LvalueRef::bind(g),
    );
    {
        temporary!(__tmp_31: [ f64 ; 5] = ZeroInitialization::zero_init());
        temporary!(__tmp_30: CxxInitializerList<f64> = ZeroInitialization::zero_init());
        temporary!(__tmp_29: std_discrete_distribution_int_ = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_29,
                std_discrete_distribution_int_::constructor_3(
                    &raw mut __tmp_29,
                    ParameterObject::bind(temporary!(
                        __tmp_30 = CxxInitializerList::new(
                            temporary!(__tmp_31 = [1_f64, 5_f64, 2_f64, 0_f64, 3_f64,])
                                as *const f64,
                            5
                        )
                    ))
                )
            );
            show_130(
                c"disc".as_ptr(),
                ParameterObject::bind(&mut __tmp_29),
                LvalueRef::bind(g),
            )
        }
    };
    show_131(
        c"bern".as_ptr(),
        {
            let mut __v: std_bernoulli_distribution = ZeroInitialization::zero_init();
            std_bernoulli_distribution::constructor_2(&raw mut __v, 0.7_f64);
            __v
        },
        LvalueRef::bind(g),
    );
}
pub unsafe fn all_165(
    g: LvalueRef<std_linear_congruential_engine_unsigned_long__48271__0__2147483647_>,
) {
    let g = g.as_ptr() as *mut std_linear_congruential_engine_unsigned_long__48271__0__2147483647_;
    show_132(
        c"uint".as_ptr(),
        {
            let mut __v: std_uniform_int_distribution_int_ = ZeroInitialization::zero_init();
            std_uniform_int_distribution_int_::constructor_2(&raw mut __v, -5_i32, 100);
            __v
        },
        LvalueRef::bind(g),
    );
    show_133(
        c"u8".as_ptr(),
        {
            let mut __v: std_uniform_int_distribution_unsigned_short_ =
                ZeroInitialization::zero_init();
            std_uniform_int_distribution_unsigned_short_::constructor_2(
                &raw mut __v,
                0_u16,
                65535_u16,
            );
            __v
        },
        LvalueRef::bind(g),
    );
    show_134(
        c"i64".as_ptr(),
        {
            let mut __v: std_uniform_int_distribution_long_long_ = ZeroInitialization::zero_init();
            std_uniform_int_distribution_long_long_::constructor_2(
                &raw mut __v,
                -1000000000000_i64,
                1000000000000_i64,
            );
            __v
        },
        LvalueRef::bind(g),
    );
    show_135(
        c"full".as_ptr(),
        {
            let mut __v: std_uniform_int_distribution_unsigned_long_ =
                ZeroInitialization::zero_init();
            std_uniform_int_distribution_unsigned_long_::constructor_1(&raw mut __v);
            __v
        },
        LvalueRef::bind(g),
    );
    show_136(
        c"real".as_ptr(),
        {
            let mut __v: std_uniform_real_distribution_double_ = ZeroInitialization::zero_init();
            std_uniform_real_distribution_double_::constructor_2(
                &raw mut __v,
                -1_i32 as f64,
                1_f64,
            );
            __v
        },
        LvalueRef::bind(g),
    );
    show_137(
        c"realf".as_ptr(),
        {
            let mut __v: std_uniform_real_distribution_float_ = ZeroInitialization::zero_init();
            std_uniform_real_distribution_float_::constructor_2(&raw mut __v, 0_f32, 3_f32);
            __v
        },
        LvalueRef::bind(g),
    );
    show_138(
        c"exp".as_ptr(),
        {
            let mut __v: std_exponential_distribution_double_ = ZeroInitialization::zero_init();
            std_exponential_distribution_double_::constructor_2(&raw mut __v, 2_f64);
            __v
        },
        LvalueRef::bind(g),
    );
    show_139(
        c"norm".as_ptr(),
        {
            let mut __v: std_normal_distribution_double_ = ZeroInitialization::zero_init();
            std_normal_distribution_double_::constructor_2(&raw mut __v, 5_f64, 2_f64);
            __v
        },
        LvalueRef::bind(g),
    );
    show_140(
        c"normf".as_ptr(),
        {
            let mut __v: std_normal_distribution_float_ = ZeroInitialization::zero_init();
            std_normal_distribution_float_::constructor_2(&raw mut __v, 5_f32, 2_f32);
            __v
        },
        LvalueRef::bind(g),
    );
    show_141(
        c"logn".as_ptr(),
        {
            let mut __v: std_lognormal_distribution_double_ = ZeroInitialization::zero_init();
            std_lognormal_distribution_double_::constructor_2(&raw mut __v, 0.5_f64, 0.25_f64);
            __v
        },
        LvalueRef::bind(g),
    );
    show_142(
        c"gamma".as_ptr(),
        {
            let mut __v: std_gamma_distribution_double_ = ZeroInitialization::zero_init();
            std_gamma_distribution_double_::constructor_2(&raw mut __v, 2.5_f64, 1.5_f64);
            __v
        },
        LvalueRef::bind(g),
    );
    show_142(
        c"gamma2".as_ptr(),
        {
            let mut __v: std_gamma_distribution_double_ = ZeroInitialization::zero_init();
            std_gamma_distribution_double_::constructor_2(&raw mut __v, 0.5_f64, 1_f64);
            __v
        },
        LvalueRef::bind(g),
    );
    show_143(
        c"chi".as_ptr(),
        {
            let mut __v: std_chi_squared_distribution_double_ = ZeroInitialization::zero_init();
            std_chi_squared_distribution_double_::constructor_2(&raw mut __v, 3_f64);
            __v
        },
        LvalueRef::bind(g),
    );
    show_144(
        c"cauchy".as_ptr(),
        {
            let mut __v: std_cauchy_distribution_double_ = ZeroInitialization::zero_init();
            std_cauchy_distribution_double_::constructor_2(&raw mut __v, 0_f64, 1_f64);
            __v
        },
        LvalueRef::bind(g),
    );
    show_145(
        c"fisher".as_ptr(),
        {
            let mut __v: std_fisher_f_distribution_double_ = ZeroInitialization::zero_init();
            std_fisher_f_distribution_double_::constructor_2(&raw mut __v, 3_f64, 4_f64);
            __v
        },
        LvalueRef::bind(g),
    );
    show_146(
        c"student".as_ptr(),
        {
            let mut __v: std_student_t_distribution_double_ = ZeroInitialization::zero_init();
            std_student_t_distribution_double_::constructor_2(&raw mut __v, 5_f64);
            __v
        },
        LvalueRef::bind(g),
    );
    show_147(
        c"weibull".as_ptr(),
        {
            let mut __v: std_weibull_distribution_double_ = ZeroInitialization::zero_init();
            std_weibull_distribution_double_::constructor_2(&raw mut __v, 2_f64, 3_f64);
            __v
        },
        LvalueRef::bind(g),
    );
    show_148(
        c"ev".as_ptr(),
        {
            let mut __v: std_extreme_value_distribution_double_ = ZeroInitialization::zero_init();
            std_extreme_value_distribution_double_::constructor_2(&raw mut __v, 1_f64, 2_f64);
            __v
        },
        LvalueRef::bind(g),
    );
    show_149(
        c"geo".as_ptr(),
        {
            let mut __v: std_geometric_distribution_int_ = ZeroInitialization::zero_init();
            std_geometric_distribution_int_::constructor_2(&raw mut __v, 0.2_f64);
            __v
        },
        LvalueRef::bind(g),
    );
    show_150(
        c"poisson".as_ptr(),
        {
            let mut __v: std_poisson_distribution_int_ = ZeroInitialization::zero_init();
            std_poisson_distribution_int_::constructor_2(&raw mut __v, 4.5_f64);
            __v
        },
        LvalueRef::bind(g),
    );
    show_150(
        c"poisson2".as_ptr(),
        {
            let mut __v: std_poisson_distribution_int_ = ZeroInitialization::zero_init();
            std_poisson_distribution_int_::constructor_2(&raw mut __v, 50_f64);
            __v
        },
        LvalueRef::bind(g),
    );
    show_151(
        c"binom".as_ptr(),
        {
            let mut __v: std_binomial_distribution_int_ = ZeroInitialization::zero_init();
            std_binomial_distribution_int_::constructor_2(&raw mut __v, 10, 0.3_f64);
            __v
        },
        LvalueRef::bind(g),
    );
    show_152(
        c"negb".as_ptr(),
        {
            let mut __v: std_negative_binomial_distribution_int_ = ZeroInitialization::zero_init();
            std_negative_binomial_distribution_int_::constructor_2(&raw mut __v, 5, 0.5_f64);
            __v
        },
        LvalueRef::bind(g),
    );
    {
        temporary!(__tmp_34: [ f64 ; 5] = ZeroInitialization::zero_init());
        temporary!(__tmp_33: CxxInitializerList<f64> = ZeroInitialization::zero_init());
        temporary!(__tmp_32: std_discrete_distribution_int_ = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_32,
                std_discrete_distribution_int_::constructor_3(
                    &raw mut __tmp_32,
                    ParameterObject::bind(temporary!(
                        __tmp_33 = CxxInitializerList::new(
                            temporary!(__tmp_34 = [1_f64, 5_f64, 2_f64, 0_f64, 3_f64,])
                                as *const f64,
                            5
                        )
                    ))
                )
            );
            show_153(
                c"disc".as_ptr(),
                ParameterObject::bind(&mut __tmp_32),
                LvalueRef::bind(g),
            )
        }
    };
    show_154(
        c"bern".as_ptr(),
        {
            let mut __v: std_bernoulli_distribution = ZeroInitialization::zero_init();
            std_bernoulli_distribution::constructor_2(&raw mut __v, 0.7_f64);
            __v
        },
        LvalueRef::bind(g),
    );
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    engines_155(c"mt".as_ptr());
    engines_156(c"mt64".as_ptr());
    engines_157(c"min0".as_ptr());
    engines_158(c"min".as_ptr());
    engines_159(c"r24b".as_ptr());
    engines_160(c"r24".as_ptr());
    engines_161(c"r48".as_ptr());
    engines_162(c"knuth".as_ptr());
    object!(a, std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_::constructor_2(1_u64 ));
    all_163(LvalueRef::bind(&mut a));
    object!(b, std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_::constructor_2(2_u64 ));
    all_164(LvalueRef::bind(&mut b));
    object!(
        c,
        std_linear_congruential_engine_unsigned_long__48271__0__2147483647_::constructor_2(3_u64)
    );
    all_165(LvalueRef::bind(&mut c));
    object!(seq, std_seed_seq, |seq| {
        temporary!(__tmp_36: [ i32 ; 3] = ZeroInitialization::zero_init());
        temporary!(__tmp_35: CxxInitializerList<i32> = ZeroInitialization::zero_init());
        std_seed_seq::constructor_2_1(
            seq,
            ParameterObject::bind(temporary!(
                __tmp_35 =
                    CxxInitializerList::new(temporary!(__tmp_36 = [1, 2, 3,]) as *const i32, 3)
            )),
        )
    });
    object!(s, std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_::constructor_3_1(LvalueRef::bind(& mut seq )));
    libc:: printf ( c"%u\n" .as_ptr() as *const libc::c_char ,     std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_ :: operator_call ( LvalueRef::bind(&raw mut s ) , ) as u32     , ) ;
    object!(v, CxxVector<i32>, |v| Constructor::construct(
        v,
        (101_usize,)
    ));
    {
        temporary!(__tmp_37: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_38: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        {
            temporary!(__tmp_37 = (v).begin());
            temporary!(__tmp_38 = (v).end());
            iota_166(
                ParameterObject::bind(&mut __tmp_37),
                ParameterObject::bind(&mut __tmp_38),
                0,
            )
        }
    };
    {
        temporary!(__tmp_39: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_40: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        {
            temporary!(__tmp_39 = (v).begin());
            temporary!(__tmp_40 = (v).end());
            shuffle_167(
                ParameterObject::bind(&mut __tmp_39),
                ParameterObject::bind(&mut __tmp_40),
                LvalueRef::bind(&mut a),
            )
        }
    };
    {
        let mut __begin1: RandomAccessIterator<i32> = (v).begin();
        let mut __end1: RandomAccessIterator<i32> = (v).end();
        'loop_: for _ in Iterator::new(
            (&mut __begin1).bind_lvalue(),
            (&mut __end1).bind_lvalue_const(),
        ) {
            let mut x: i32 = *((Indirection::indirection((&mut __begin1).bind_lvalue_const()))
                .as_ptr() as *mut i32);
            libc::printf(c"%d ".as_ptr() as *const libc::c_char, x);
        }
    }
    libc::printf(c"\n".as_ptr() as *const libc::c_char);
    {
        temporary!(__tmp_41: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_42: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        {
            temporary!(__tmp_41 = (v).begin());
            temporary!(
                __tmp_42,
                Addition::addition(
                    &raw mut __tmp_42,
                    (&mut ((v).begin())).bind_lvalue_const(),
                    (&(10_isize)).bind_lvalue_const()
                )
            );
            shuffle_168(
                ParameterObject::bind(&mut __tmp_41),
                ParameterObject::bind(&mut __tmp_42),
                LvalueRef::bind(&mut c),
            )
        }
    };
    {
        temporary!(__tmp_43: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_44: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        {
            temporary!(__tmp_43 = (v).begin());
            temporary!(__tmp_44 = (v).end());
            shuffle_169(
                ParameterObject::bind(&mut __tmp_43),
                ParameterObject::bind(&mut __tmp_44),
                LvalueRef::bind(&mut b),
            )
        }
    };
    let mut h: i64 = 0_i64;
    {
        let mut __begin1: RandomAccessIterator<i32> = (v).begin();
        let mut __end1: RandomAccessIterator<i32> = (v).end();
        'loop_: for _ in Iterator::new(
            (&mut __begin1).bind_lvalue(),
            (&mut __end1).bind_lvalue_const(),
        ) {
            let mut x: i32 = *((Indirection::indirection((&mut __begin1).bind_lvalue_const()))
                .as_ptr() as *mut i32);
            h = (((h) * (31_i64)) % (1000003_i64)) + (x as i64);
        }
    }
    libc::printf(c"%ld\n".as_ptr() as *const libc::c_char, h);
    let mut dice : std___cpp2rust_bind_std___cpp2rust_deduced__std_uniform_int_distribution_int___std_reference_wrapper_std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253___ = { temporary!(__tmp_45: std_uniform_int_distribution_int_ = ZeroInitialization::zero_init());temporary!(__tmp_46: *mut std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_ = ZeroInitialization::zero_init());  { temporary!(__tmp_45, std_uniform_int_distribution_int_::constructor_2(&raw mut __tmp_45, 1 , 6 ) ); temporary!(__tmp_46 = ref_170 ( LvalueRef ::bind ( & mut a ) , ) ); bind_15 ( RvalueRef ::bind ( & mut __tmp_45 ) , RvalueRef ::bind ( & mut __tmp_46 ) , ) }   } ;
    libc:: printf ( c"%d %d\n" .as_ptr() as *const libc::c_char ,   std___cpp2rust_bind_std___cpp2rust_deduced__std_uniform_int_distribution_int___std_reference_wrapper_std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253___ :: operator_call_2 ( LvalueRef::bind(&raw mut dice ) , )   ,   std___cpp2rust_bind_std___cpp2rust_deduced__std_uniform_int_distribution_int___std_reference_wrapper_std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253___ :: operator_call_2 ( LvalueRef::bind(&raw mut dice ) , )   , ) ;
    let mut rd: std_random_device = <std_random_device>::default();
    object!(r, std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_::constructor_2(  std_random_device :: operator_call ( LvalueRef::bind(&raw mut rd ) , ) as u64   ));
    {
        temporary!(__tmp_47: std_uniform_int_distribution_int_ = ZeroInitialization::zero_init());
        libc:: printf ( c"%d\n" .as_ptr() as *const libc::c_char ,     (   ( std_uniform_int_distribution_int_ :: operator_call_11_class_std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_ ( LvalueRef::bind(&mut ( * (temporary!(__tmp_47, std_uniform_int_distribution_int_::constructor_2(&raw mut __tmp_47, 0 , 9 ) ) ) ) ) , LvalueRef ::bind ( & mut r ) , ) ) < ( 10 )   ) as i32     , )
    };
    object!(c1, std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_::constructor_2(5_u64 ));
    object!(c2, std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_::constructor_2(5_u64 ));
    libc::printf(
        c"%d".as_ptr() as *const libc::c_char,
        ({
            let _a: *const std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_  = & c1 ;
            operator_eq_42(LvalueRef::bind(_a), LvalueRef::bind(&c2))
        }) as i32,
    );
    std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_ :: operator_call ( LvalueRef::bind(&raw mut c1 ) , ) ;
    libc::printf(
        c"%d\n".as_ptr() as *const libc::c_char,
        ({
            let _a: *const std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_  = & c1 ;
            operator_eq_42(LvalueRef::bind(_a), LvalueRef::bind(&c2))
        }) as i32,
    );
    0
}
pub unsafe fn iter_swap_171(
    a: ParameterObject<RandomAccessIterator<i32>>,
    b: ParameterObject<RandomAccessIterator<i32>>,
) {
    let a = a.as_ptr() as *mut RandomAccessIterator<i32>;
    let b = b.as_ptr() as *mut RandomAccessIterator<i32>;
    swap(
        ((Indirection::indirection((a).bind_lvalue_const())).as_ptr() as *mut i32).bind_lvalue(),
        ((Indirection::indirection((b).bind_lvalue_const())).as_ptr() as *mut i32).bind_lvalue(),
    );
}
pub unsafe fn iota_166(
    first: ParameterObject<RandomAccessIterator<i32>>,
    last: ParameterObject<RandomAccessIterator<i32>>,
    mut value: i32,
) {
    let first = first.as_ptr() as *mut RandomAccessIterator<i32>;
    let last = last.as_ptr() as *mut RandomAccessIterator<i32>;
    'loop_: while NotEqualComparable::is_not_equal(
        (first).bind_lvalue_const(),
        (last).bind_lvalue_const(),
    ) {
        'for_body: {
            (*((Indirection::indirection((first).bind_lvalue_const())).as_ptr() as *mut i32)) =
                value;
            value.prefix_inc();
        }
        PrefixIncrement::prefix_increment((first).bind_lvalue()).as_ptr();
    }
}
pub unsafe fn shuffle_167(
    first: ParameterObject<RandomAccessIterator<i32>>,
    last: ParameterObject<RandomAccessIterator<i32>>,
    g: LvalueRef<std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_ >,
) {
    let first = first.as_ptr() as *mut RandomAccessIterator<i32>;
    let last = last.as_ptr() as *mut RandomAccessIterator<i32>;
    let g =  g.as_ptr() as *mut std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_  ;
    if Cpp17EqualityComparable::is_equal((first).bind_lvalue_const(), (last).bind_lvalue_const()) {
        return;
    }
    let size: u64 = ({
        let mut __r: isize = 0;
        Subtraction::subtraction(
            &raw mut __r,
            (last).bind_lvalue_const(),
            (first).bind_lvalue_const(),
        );
        __r
    }) as u64;
    let generated : u64 = (   ( std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_::max ( ) as u64 ) as u64   ) . wrapping_sub (   ( std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_::min ( ) as u64 ) as u64   ) ;
    let mut i: u64 = 1_u64;
    if ((generated).wrapping_div(size)) >= (size) {
        if ((size).wrapping_rem(2_u64)) == (0_u64) {
            let j: u64 = __random_up_to_6(LvalueRef::bind(g), 1_u64);
            {
                temporary!(__tmp_48: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
                temporary!(__tmp_49: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
                {
                    temporary!(
                        __tmp_48,
                        Addition::addition(
                            &raw mut __tmp_48,
                            (first).bind_lvalue_const(),
                            (&(i as isize)).bind_lvalue_const()
                        )
                    );
                    temporary!(
                        __tmp_49,
                        Addition::addition(
                            &raw mut __tmp_49,
                            (first).bind_lvalue_const(),
                            (&(j as isize)).bind_lvalue_const()
                        )
                    );
                    iter_swap_171(
                        ParameterObject::bind(&mut __tmp_48),
                        ParameterObject::bind(&mut __tmp_49),
                    )
                }
            };
            i.prefix_inc();
        }
        'loop_: while (i) < (size) {
            let x: u64 = __random_up_to_6(
                LvalueRef::bind(g),
                (((i).wrapping_add(1_u64)).wrapping_mul((i).wrapping_add(2_u64)))
                    .wrapping_sub(1_u64),
            );
            {
                temporary!(__tmp_50: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
                temporary!(__tmp_51: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
                {
                    temporary!(
                        __tmp_50,
                        Addition::addition(
                            &raw mut __tmp_50,
                            (first).bind_lvalue_const(),
                            (&(i as isize)).bind_lvalue_const()
                        )
                    );
                    temporary!(
                        __tmp_51,
                        Addition::addition(
                            &raw mut __tmp_51,
                            (first).bind_lvalue_const(),
                            (&(((x).wrapping_div((i).wrapping_add(2_u64))) as isize))
                                .bind_lvalue_const()
                        )
                    );
                    iter_swap_171(
                        ParameterObject::bind(&mut __tmp_50),
                        ParameterObject::bind(&mut __tmp_51),
                    )
                }
            };
            i.prefix_inc();
            {
                temporary!(__tmp_52: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
                temporary!(__tmp_53: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
                {
                    temporary!(
                        __tmp_52,
                        Addition::addition(
                            &raw mut __tmp_52,
                            (first).bind_lvalue_const(),
                            (&(i as isize)).bind_lvalue_const()
                        )
                    );
                    temporary!(
                        __tmp_53,
                        Addition::addition(
                            &raw mut __tmp_53,
                            (first).bind_lvalue_const(),
                            (&(((x).wrapping_rem((i).wrapping_add(1_u64))) as isize))
                                .bind_lvalue_const()
                        )
                    );
                    iter_swap_171(
                        ParameterObject::bind(&mut __tmp_52),
                        ParameterObject::bind(&mut __tmp_53),
                    )
                }
            };
            i.prefix_inc();
        }
        return;
    }
    'loop_: while (i) < (size) {
        'for_body: {
            {
                temporary!(__tmp_54: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
                temporary!(__tmp_55: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
                {
                    temporary!(
                        __tmp_54,
                        Addition::addition(
                            &raw mut __tmp_54,
                            (first).bind_lvalue_const(),
                            (&(i as isize)).bind_lvalue_const()
                        )
                    );
                    temporary!(
                        __tmp_55,
                        Addition::addition(
                            &raw mut __tmp_55,
                            (first).bind_lvalue_const(),
                            (&(__random_up_to_6(LvalueRef::bind(g), i,) as isize))
                                .bind_lvalue_const()
                        )
                    );
                    iter_swap_171(
                        ParameterObject::bind(&mut __tmp_54),
                        ParameterObject::bind(&mut __tmp_55),
                    )
                }
            };
        }
        i.prefix_inc();
    }
}
pub unsafe fn shuffle_168(
    first: ParameterObject<RandomAccessIterator<i32>>,
    last: ParameterObject<RandomAccessIterator<i32>>,
    g: LvalueRef<std_linear_congruential_engine_unsigned_long__48271__0__2147483647_>,
) {
    let first = first.as_ptr() as *mut RandomAccessIterator<i32>;
    let last = last.as_ptr() as *mut RandomAccessIterator<i32>;
    let g = g.as_ptr() as *mut std_linear_congruential_engine_unsigned_long__48271__0__2147483647_;
    if Cpp17EqualityComparable::is_equal((first).bind_lvalue_const(), (last).bind_lvalue_const()) {
        return;
    }
    let size: u64 = ({
        let mut __r: isize = 0;
        Subtraction::subtraction(
            &raw mut __r,
            (last).bind_lvalue_const(),
            (first).bind_lvalue_const(),
        );
        __r
    }) as u64;
    let generated: u64 =
        ((std_linear_congruential_engine_unsigned_long__48271__0__2147483647_::max() as u64)
            as u64)
            .wrapping_sub(
                (std_linear_congruential_engine_unsigned_long__48271__0__2147483647_::min() as u64)
                    as u64,
            );
    let mut i: u64 = 1_u64;
    if ((generated).wrapping_div(size)) >= (size) {
        if ((size).wrapping_rem(2_u64)) == (0_u64) {
            let j: u64 = __random_up_to_10(LvalueRef::bind(g), 1_u64);
            {
                temporary!(__tmp_56: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
                temporary!(__tmp_57: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
                {
                    temporary!(
                        __tmp_56,
                        Addition::addition(
                            &raw mut __tmp_56,
                            (first).bind_lvalue_const(),
                            (&(i as isize)).bind_lvalue_const()
                        )
                    );
                    temporary!(
                        __tmp_57,
                        Addition::addition(
                            &raw mut __tmp_57,
                            (first).bind_lvalue_const(),
                            (&(j as isize)).bind_lvalue_const()
                        )
                    );
                    iter_swap_171(
                        ParameterObject::bind(&mut __tmp_56),
                        ParameterObject::bind(&mut __tmp_57),
                    )
                }
            };
            i.prefix_inc();
        }
        'loop_: while (i) < (size) {
            let x: u64 = __random_up_to_10(
                LvalueRef::bind(g),
                (((i).wrapping_add(1_u64)).wrapping_mul((i).wrapping_add(2_u64)))
                    .wrapping_sub(1_u64),
            );
            {
                temporary!(__tmp_58: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
                temporary!(__tmp_59: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
                {
                    temporary!(
                        __tmp_58,
                        Addition::addition(
                            &raw mut __tmp_58,
                            (first).bind_lvalue_const(),
                            (&(i as isize)).bind_lvalue_const()
                        )
                    );
                    temporary!(
                        __tmp_59,
                        Addition::addition(
                            &raw mut __tmp_59,
                            (first).bind_lvalue_const(),
                            (&(((x).wrapping_div((i).wrapping_add(2_u64))) as isize))
                                .bind_lvalue_const()
                        )
                    );
                    iter_swap_171(
                        ParameterObject::bind(&mut __tmp_58),
                        ParameterObject::bind(&mut __tmp_59),
                    )
                }
            };
            i.prefix_inc();
            {
                temporary!(__tmp_60: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
                temporary!(__tmp_61: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
                {
                    temporary!(
                        __tmp_60,
                        Addition::addition(
                            &raw mut __tmp_60,
                            (first).bind_lvalue_const(),
                            (&(i as isize)).bind_lvalue_const()
                        )
                    );
                    temporary!(
                        __tmp_61,
                        Addition::addition(
                            &raw mut __tmp_61,
                            (first).bind_lvalue_const(),
                            (&(((x).wrapping_rem((i).wrapping_add(1_u64))) as isize))
                                .bind_lvalue_const()
                        )
                    );
                    iter_swap_171(
                        ParameterObject::bind(&mut __tmp_60),
                        ParameterObject::bind(&mut __tmp_61),
                    )
                }
            };
            i.prefix_inc();
        }
        return;
    }
    'loop_: while (i) < (size) {
        'for_body: {
            {
                temporary!(__tmp_62: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
                temporary!(__tmp_63: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
                {
                    temporary!(
                        __tmp_62,
                        Addition::addition(
                            &raw mut __tmp_62,
                            (first).bind_lvalue_const(),
                            (&(i as isize)).bind_lvalue_const()
                        )
                    );
                    temporary!(
                        __tmp_63,
                        Addition::addition(
                            &raw mut __tmp_63,
                            (first).bind_lvalue_const(),
                            (&(__random_up_to_10(LvalueRef::bind(g), i,) as isize))
                                .bind_lvalue_const()
                        )
                    );
                    iter_swap_171(
                        ParameterObject::bind(&mut __tmp_62),
                        ParameterObject::bind(&mut __tmp_63),
                    )
                }
            };
        }
        i.prefix_inc();
    }
}
pub unsafe fn shuffle_169(
    first: ParameterObject<RandomAccessIterator<i32>>,
    last: ParameterObject<RandomAccessIterator<i32>>,
    g: LvalueRef<std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_ >,
) {
    let first = first.as_ptr() as *mut RandomAccessIterator<i32>;
    let last = last.as_ptr() as *mut RandomAccessIterator<i32>;
    let g =  g.as_ptr() as *mut std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_  ;
    if Cpp17EqualityComparable::is_equal((first).bind_lvalue_const(), (last).bind_lvalue_const()) {
        return;
    }
    let size: u64 = ({
        let mut __r: isize = 0;
        Subtraction::subtraction(
            &raw mut __r,
            (last).bind_lvalue_const(),
            (first).bind_lvalue_const(),
        );
        __r
    }) as u64;
    let generated : u64 = (   ( std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_::max ( ) as u64 ) as u64   ) . wrapping_sub (   ( std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_::min ( ) as u64 ) as u64   ) ;
    let mut i: u64 = 1_u64;
    if ((generated).wrapping_div(size)) >= (size) {
        if ((size).wrapping_rem(2_u64)) == (0_u64) {
            let j: u64 = __random_up_to_8(LvalueRef::bind(g), 1_u64);
            {
                temporary!(__tmp_64: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
                temporary!(__tmp_65: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
                {
                    temporary!(
                        __tmp_64,
                        Addition::addition(
                            &raw mut __tmp_64,
                            (first).bind_lvalue_const(),
                            (&(i as isize)).bind_lvalue_const()
                        )
                    );
                    temporary!(
                        __tmp_65,
                        Addition::addition(
                            &raw mut __tmp_65,
                            (first).bind_lvalue_const(),
                            (&(j as isize)).bind_lvalue_const()
                        )
                    );
                    iter_swap_171(
                        ParameterObject::bind(&mut __tmp_64),
                        ParameterObject::bind(&mut __tmp_65),
                    )
                }
            };
            i.prefix_inc();
        }
        'loop_: while (i) < (size) {
            let x: u64 = __random_up_to_8(
                LvalueRef::bind(g),
                (((i).wrapping_add(1_u64)).wrapping_mul((i).wrapping_add(2_u64)))
                    .wrapping_sub(1_u64),
            );
            {
                temporary!(__tmp_66: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
                temporary!(__tmp_67: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
                {
                    temporary!(
                        __tmp_66,
                        Addition::addition(
                            &raw mut __tmp_66,
                            (first).bind_lvalue_const(),
                            (&(i as isize)).bind_lvalue_const()
                        )
                    );
                    temporary!(
                        __tmp_67,
                        Addition::addition(
                            &raw mut __tmp_67,
                            (first).bind_lvalue_const(),
                            (&(((x).wrapping_div((i).wrapping_add(2_u64))) as isize))
                                .bind_lvalue_const()
                        )
                    );
                    iter_swap_171(
                        ParameterObject::bind(&mut __tmp_66),
                        ParameterObject::bind(&mut __tmp_67),
                    )
                }
            };
            i.prefix_inc();
            {
                temporary!(__tmp_68: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
                temporary!(__tmp_69: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
                {
                    temporary!(
                        __tmp_68,
                        Addition::addition(
                            &raw mut __tmp_68,
                            (first).bind_lvalue_const(),
                            (&(i as isize)).bind_lvalue_const()
                        )
                    );
                    temporary!(
                        __tmp_69,
                        Addition::addition(
                            &raw mut __tmp_69,
                            (first).bind_lvalue_const(),
                            (&(((x).wrapping_rem((i).wrapping_add(1_u64))) as isize))
                                .bind_lvalue_const()
                        )
                    );
                    iter_swap_171(
                        ParameterObject::bind(&mut __tmp_68),
                        ParameterObject::bind(&mut __tmp_69),
                    )
                }
            };
            i.prefix_inc();
        }
        return;
    }
    'loop_: while (i) < (size) {
        'for_body: {
            {
                temporary!(__tmp_70: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
                temporary!(__tmp_71: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
                {
                    temporary!(
                        __tmp_70,
                        Addition::addition(
                            &raw mut __tmp_70,
                            (first).bind_lvalue_const(),
                            (&(i as isize)).bind_lvalue_const()
                        )
                    );
                    temporary!(
                        __tmp_71,
                        Addition::addition(
                            &raw mut __tmp_71,
                            (first).bind_lvalue_const(),
                            (&(__random_up_to_8(LvalueRef::bind(g), i,) as isize))
                                .bind_lvalue_const()
                        )
                    );
                    iter_swap_171(
                        ParameterObject::bind(&mut __tmp_70),
                        ParameterObject::bind(&mut __tmp_71),
                    )
                }
            };
        }
        i.prefix_inc();
    }
}pub unsafe fn ref_170 ( object: LvalueRef<std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_ >, ) -> *mut std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_{
    let object =  object.as_ptr() as *mut std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_  ;
    return (object).bind_lvalue().as_ptr();
}
pub unsafe fn allocator_allocate_172(
    self_: LvalueRef<CxxAllocator<u32>>,
    mut n: usize,
    mut _a2: *const ::libc::c_void,
) -> *mut u32 {
    let self_ = self_.as_ptr() as *mut CxxAllocator<u32>;
    return <CxxAllocator<u32> as Cpp17Allocator>::allocate((self_).bind_lvalue(), n);
}
pub unsafe fn allocator_allocate_173(
    self_: LvalueRef<CxxAllocator<f64>>,
    mut n: usize,
    mut _a2: *const ::libc::c_void,
) -> *mut f64 {
    let self_ = self_.as_ptr() as *mut CxxAllocator<f64>;
    return <CxxAllocator<f64> as Cpp17Allocator>::allocate((self_).bind_lvalue(), n);
}
pub unsafe fn allocator_allocate_174(
    self_: LvalueRef<CxxAllocator<i32>>,
    mut n: usize,
    mut _a2: *const ::libc::c_void,
) -> *mut i32 {
    let self_ = self_.as_ptr() as *mut CxxAllocator<i32>;
    return <CxxAllocator<i32> as Cpp17Allocator>::allocate((self_).bind_lvalue(), n);
}
pub unsafe fn allocator_max_size_175(_a0: LvalueRef<Const<CxxAllocator<u32>>>) -> usize {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<u32>;
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<u32>() as u64) as usize;
}
pub unsafe fn allocator_max_size_176(_a0: LvalueRef<Const<CxxAllocator<f64>>>) -> usize {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<f64>;
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<f64>() as u64) as usize;
}
pub unsafe fn allocator_max_size_177(_a0: LvalueRef<Const<CxxAllocator<i32>>>) -> usize {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<i32>;
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<i32>() as u64) as usize;
}
pub unsafe fn allocator_construct_178(
    _a0: LvalueRef<CxxAllocator<u32>>,
    mut object: *mut u32,
    args: RvalueRef<u32>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<u32>;
    let args = args.as_ptr() as *mut u32;
    {
        let __p: *mut u32 = (object as *mut ::libc::c_void).cast();
        (__p).write(*args);
        __p
    };
}
pub unsafe fn allocator_construct_179(
    _a0: LvalueRef<CxxAllocator<u32>>,
    mut object: *mut u32,
    args: LvalueRef<Const<u32>>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<u32>;
    let args = args.as_ptr() as *const u32;
    {
        let __p: *mut u32 = (object as *mut ::libc::c_void).cast();
        (__p).write(*args);
        __p
    };
}
pub unsafe fn allocator_construct_180(_a0: LvalueRef<CxxAllocator<u32>>, mut object: *mut u32) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<u32>;
    {
        let __p: *mut u32 = (object as *mut ::libc::c_void).cast();
        (__p).write(0_u32);
        __p
    };
}
pub unsafe fn allocator_construct_181(
    _a0: LvalueRef<CxxAllocator<f64>>,
    mut object: *mut f64,
    args: LvalueRef<Const<f64>>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<f64>;
    let args = args.as_ptr() as *const f64;
    {
        let __p: *mut f64 = (object as *mut ::libc::c_void).cast();
        (__p).write(*args);
        __p
    };
}
pub unsafe fn allocator_construct_182(
    _a0: LvalueRef<CxxAllocator<f64>>,
    mut object: *mut f64,
    args: RvalueRef<f64>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<f64>;
    let args = args.as_ptr() as *mut f64;
    {
        let __p: *mut f64 = (object as *mut ::libc::c_void).cast();
        (__p).write(*args);
        __p
    };
}
pub unsafe fn allocator_construct_183(_a0: LvalueRef<CxxAllocator<i32>>, mut object: *mut i32) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<i32>;
    {
        let __p: *mut i32 = (object as *mut ::libc::c_void).cast();
        (__p).write(0_i32);
        __p
    };
}
pub unsafe fn allocator_destroy_184(_a0: LvalueRef<CxxAllocator<u32>>, mut object: *mut u32) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<u32>;
}
pub unsafe fn allocator_destroy_185(_a0: LvalueRef<CxxAllocator<f64>>, mut object: *mut f64) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<f64>;
}
pub unsafe fn allocator_destroy_186(_a0: LvalueRef<CxxAllocator<i32>>, mut object: *mut i32) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<i32>;
}
pub unsafe fn allocator_operator_EqualEqual_187(
    _a0: LvalueRef<Const<CxxAllocator<f64>>>,
    _a1: LvalueRef<Const<CxxAllocator<f64>>>,
) -> bool {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<f64>;
    let _a1 = _a1.as_ptr() as *const CxxAllocator<f64>;
    return true;
}
impl CopyAssignable for std_tuple_std_reference_wrapper_std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253___ { unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> { unreachable!("std_tuple_std_reference_wrapper_std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253___::copy_assign is never defined") } }
impl MoveAssignable for std_tuple_std_reference_wrapper_std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253___ { unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> { unreachable!("std_tuple_std_reference_wrapper_std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253___::move_assign is never defined") } }
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const default_seed_19);
    std::cell::LazyCell::force(&*&raw const default_seed_23);
    std::cell::LazyCell::force(&*&raw const default_seed_41);
    std::cell::LazyCell::force(&*&raw const default_seed_56);
    std::cell::LazyCell::force(&*&raw const default_seed_60);
    std::cell::LazyCell::force(&*&raw const default_seed_64);
}
