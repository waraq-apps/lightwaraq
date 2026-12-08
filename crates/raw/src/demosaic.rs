//! Demosaicing: CFA mosaic → camera RGB, backed by `waraq_develop::sensor::demosaic`.

use crate::{Cfa, Normalized, Rgb32f};

pub use waraq_develop::sensor::demosaic::Method;

pub fn demosaic(n: &Normalized, method: Method) -> Rgb32f {
    crate::bridge::from_shared_rgb32f(waraq_develop::sensor::demosaic::demosaic(n, method))
}

pub fn mosaic_from_rgb(img: &Rgb32f, cfa: &Cfa) -> Normalized {
    waraq_develop::sensor::demosaic::mosaic_from_rgb(&crate::bridge::to_shared_rgb32f(img), cfa)
}

pub fn psnr(a: &Rgb32f, b: &Rgb32f, border: usize) -> f64 {
    waraq_develop::sensor::demosaic::psnr(&crate::bridge::to_shared_rgb32f(a), &crate::bridge::to_shared_rgb32f(b), border)
}
