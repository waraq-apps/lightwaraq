//! Auto tone and auto white balance, backed by `waraq_develop::auto`.

use lightwaraq_develop::DevelopSettings;
use lightwaraq_raster::Rgb32f;

use crate::SourceInfo;

pub use waraq_develop::auto::AutoTone;

/// The scene's log-average luminance under the current white balance, in EV relative to middle grey.
pub fn scene_log_mean(src: &Rgb32f, info: &SourceInfo, s: &DevelopSettings) -> Option<f64> {
    waraq_develop::auto::scene_log_mean(
        &crate::bridge::to_shared_rgb32f(src),
        &crate::bridge::to_shared_wb_source(info),
        &crate::bridge::to_shared_settings(s),
    )
}

/// Auto tone settings for `src`.
pub fn auto_tone(src: &Rgb32f, info: &SourceInfo, s: &DevelopSettings) -> AutoTone {
    waraq_develop::auto::auto_tone(
        &crate::bridge::to_shared_rgb32f(src),
        &crate::bridge::to_shared_wb_source(info),
        &crate::bridge::to_shared_settings(s),
    )
}

/// Auto B&W mix for `src`.
pub fn auto_bw_mix(src: &Rgb32f, info: &SourceInfo, s: &DevelopSettings) -> [f64; 8] {
    waraq_develop::auto::auto_bw_mix(
        &crate::bridge::to_shared_rgb32f(src),
        &crate::bridge::to_shared_wb_source(info),
        &crate::bridge::to_shared_settings(s),
    )
}

/// Auto white balance `(temp, tint)` for `src`.
pub fn auto_wb(src: &Rgb32f, info: &SourceInfo) -> (f64, f64) {
    let waraq_src = crate::bridge::to_shared_rgb32f(src);
    let wb_src = crate::bridge::to_shared_wb_source(info);
    let neutral = |rgb: [f64; 3]| {
        let cc = info.camera_color.as_deref()?;
        lightwaraq_raw::color::neutral_white(&cc.tags, cc.developed_for, rgb).map(crate::bridge::to_shared_xy)
    };
    let cb: Option<&dyn Fn([f64; 3]) -> Option<waraq_color_transform::Xy>> =
        (info.camera_color.is_some() && info.raw && !info.relative_wb).then_some(&neutral);
    waraq_develop::auto::auto_wb_with(&waraq_src, &wb_src, cb)
}

/// Current white balance `(temp, tint)` for `info` and `s`.
pub fn current_wb(info: &SourceInfo, s: &DevelopSettings) -> (f64, f64) {
    waraq_develop::auto::current_wb(&crate::bridge::to_shared_wb_source(info), &crate::bridge::to_shared_settings(s))
}
