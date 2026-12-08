//! Highlight recovery, backed by `waraq_develop::sensor::highlight`.

use crate::Rgb32f;

pub use waraq_develop::sensor::highlight::{CLIPPED_B, CLIPPED_G, CLIPPED_R};

pub fn clip_neutral(img: &mut Rgb32f, wb: [f32; 3], clip: f32) {
    let mut waraq = crate::bridge::take_waraq_rgb32f(img);
    waraq_develop::sensor::highlight::clip_neutral(&mut waraq, wb, clip);
    crate::bridge::put_waraq_rgb32f(img, waraq);
}

pub fn reconstruct(img: &mut Rgb32f, wb: [f32; 3], clip: f32) -> usize {
    let mut waraq = crate::bridge::take_waraq_rgb32f(img);
    let n = waraq_develop::sensor::highlight::reconstruct(&mut waraq, wb, clip);
    crate::bridge::put_waraq_rgb32f(img, waraq);
    n
}

pub fn reconstruct_with(img: &mut Rgb32f, wb: [f32; 3], clip: f32, white: [f32; 3]) -> usize {
    let mut waraq = crate::bridge::take_waraq_rgb32f(img);
    let n = waraq_develop::sensor::highlight::reconstruct_with(&mut waraq, wb, clip, white);
    crate::bridge::put_waraq_rgb32f(img, waraq);
    n
}

pub fn reconstruct_masked(img: &mut Rgb32f, wb: [f32; 3], clip: f32, white: [f32; 3], mask: &[u8]) -> usize {
    let mut waraq = crate::bridge::take_waraq_rgb32f(img);
    let n = waraq_develop::sensor::highlight::reconstruct_masked(&mut waraq, wb, clip, white, mask);
    crate::bridge::put_waraq_rgb32f(img, waraq);
    n
}
