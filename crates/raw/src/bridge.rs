//! Adapters between `lightwaraq_*` types and `waraq_*` types for delegating to `waraq_develop::sensor`.

use waraq_color_transform::{Mat3 as SharedMat3, Xy as SharedXy};
use waraq_develop::raster::Rgb32f as SharedRgb32f;
use lightwaraq_color::{Mat3, Xy};
use lightwaraq_raster::Rgb32f;

use crate::{ColorData, RawData, RawImage};

pub fn to_shared_xy(xy: Xy) -> SharedXy {
    SharedXy { x: xy.x, y: xy.y }
}

pub fn from_shared_xy(xy: SharedXy) -> Xy {
    Xy { x: xy.x, y: xy.y }
}

pub fn from_shared_mat3(m: SharedMat3) -> Mat3 {
    Mat3(m.0)
}

pub fn to_shared_rgb32f(img: &Rgb32f) -> SharedRgb32f {
    SharedRgb32f { width: img.width, height: img.height, data: img.data.clone() }
}

pub fn from_shared_rgb32f(waraq: SharedRgb32f) -> Rgb32f {
    Rgb32f { width: waraq.width, height: waraq.height, data: waraq.data }
}

pub fn take_waraq_rgb32f(img: &mut Rgb32f) -> SharedRgb32f {
    SharedRgb32f { width: img.width, height: img.height, data: std::mem::take(&mut img.data) }
}

pub fn put_waraq_rgb32f(img: &mut Rgb32f, waraq: SharedRgb32f) {
    img.width = waraq.width;
    img.height = waraq.height;
    img.data = waraq.data;
}

pub fn to_shared_color_data(c: &ColorData) -> waraq_raw::ColorData {
    waraq_raw::ColorData {
        illuminant: c.illuminant,
        color_matrix: c.color_matrix.map(|m| m.map(|m| m.0)),
        forward_matrix: c.forward_matrix.map(|m| m.map(|m| m.0)),
        camera_calibration: c.camera_calibration.map(|m| m.map(|m| m.0)),
        analog_balance: c.analog_balance,
        as_shot_neutral: c.as_shot_neutral,
        as_shot_white_xy: c.as_shot_white_xy.map(|xy| [xy.x, xy.y]),
        baseline_exposure: c.baseline_exposure,
        baseline_sharpness: c.baseline_sharpness,
        profile: Default::default(),
        kelvin_presets: None,
    }
}

pub fn to_shared_raw_header(raw: &RawImage) -> waraq_raw::RawImage {
    waraq_raw::RawImage {
        format: raw.format,
        width: raw.width,
        height: raw.height,
        cpp: raw.cpp,
        data: RawData::U16(Vec::new()),
        cfa: raw.cfa.clone(),
        bits: raw.bits,
        black: raw.black.clone(),
        white: raw.white.clone(),
        active_area: raw.active_area,
        crop: raw.crop,
        orientation: waraq_raw::Orientation::Normal,
        color: to_shared_color_data(&raw.color),
        wb_multipliers: raw.wb_multipliers,
        linearized: raw.linearized,
        pixel_aspect: raw.pixel_aspect,
        opcodes: raw.opcodes.clone(),
        lens_metadata: raw.lens_metadata.clone(),
        cinema: Default::default(),
        camera: Default::default(),
        linearization_table: None,
        level_sources: Default::default(),
        notices: Default::default(),
    }
}
