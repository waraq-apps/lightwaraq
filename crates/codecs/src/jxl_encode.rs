//! JPEG XL encoder adapter to the shared `waraq-jxl` codec.

#[cfg(feature = "jxl")]
use crate::encode::Samples;
use crate::encode::{EncodeImage, EncodeMeta};
use crate::{Error, Result};
use serde::{Deserialize, Serialize};

/// Encoder effort exposed by LightWaraq's export settings.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum JxlEffort {
    /// Quick search, producing larger files.
    Fast,
    /// Balanced search.
    #[default]
    Normal,
}

impl JxlEffort {
    pub fn parse(s: &str) -> Option<Self> {
        Some(match s.to_ascii_lowercase().as_str() {
            "fast" => Self::Fast,
            "normal" => Self::Normal,
            _ => return None,
        })
    }
}

/// The color encoding declared by the JPEG XL file.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum JxlColour {
    #[default]
    Srgb,
    /// P3 primaries, D65, and the sRGB curve.
    DisplayP3,
    /// Rec. 2020 primaries and the BT.709 curve.
    Rec2020,
    /// HDR Rec. 2020 using the PQ curve.
    Rec2020Pq,
}

/// JPEG XL export settings.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct JxlOptions {
    /// Lossy quality on a 1..=100 scale; ignored when lossless.
    pub quality: u8,
    /// Use mathematically lossless coding.
    pub lossless: bool,
    /// Encoder search effort.
    pub effort: JxlEffort,
    /// Write a progressive image.
    pub progressive: bool,
    /// Color encoding to declare.
    pub colour: JxlColour,
}

impl Default for JxlOptions {
    fn default() -> Self {
        Self { quality: 90, lossless: false, effort: JxlEffort::Normal, progressive: false, colour: JxlColour::Srgb }
    }
}

/// Encode JPEG XL while preserving LightWaraq's public option and metadata types.
#[cfg(feature = "jxl")]
pub fn encode_jxl(image: &EncodeImage, options: &JxlOptions, metadata: &EncodeMeta) -> Result<Vec<u8>> {
    image.validate()?;
    let layout = match image.channels {
        1 => waraq_jxl::Layout::Gray,
        2 => waraq_jxl::Layout::GrayAlpha,
        3 => waraq_jxl::Layout::Rgb,
        4 => waraq_jxl::Layout::Rgba,
        _ => return Err(Error::Encode(format!("unsupported channel count {}", image.channels))),
    };
    let samples = match image.samples {
        Samples::U8(samples) => waraq_jxl::Samples::U8(samples),
        Samples::U16(samples) => waraq_jxl::Samples::U16(samples),
        Samples::F32(samples) => waraq_jxl::Samples::F32(samples),
    };
    let image = waraq_jxl::ImageRef { width: image.width, height: image.height, layout, samples };
    let options = waraq_jxl::EncodeOptions {
        quality: options.quality,
        lossless: options.lossless,
        effort: match options.effort {
            JxlEffort::Fast => waraq_jxl::Effort::Fast,
            JxlEffort::Normal => waraq_jxl::Effort::Normal,
        },
        progressive: options.progressive,
        colour: match options.colour {
            JxlColour::Srgb => waraq_jxl::JxlColour::Srgb,
            JxlColour::DisplayP3 => waraq_jxl::JxlColour::DisplayP3,
            JxlColour::Rec2020 => waraq_jxl::JxlColour::Rec2020,
            JxlColour::Rec2020Pq => waraq_jxl::JxlColour::Rec2020Pq,
        },
    };
    let metadata = waraq_jxl::Metadata {
        icc: metadata.icc.map(<[u8]>::to_vec),
        exif: metadata.exif.map(<[u8]>::to_vec),
        xmp: metadata.xmp.map(|packet| packet.as_bytes().to_vec()),
    };
    waraq_jxl::encode(&image, options, &metadata).map_err(|error| Error::Encode(error.to_string()))
}

/// Return an encoding error when the JPEG XL codec was disabled at build time.
#[cfg(not(feature = "jxl"))]
pub fn encode_jxl(_image: &EncodeImage, _options: &JxlOptions, _metadata: &EncodeMeta) -> Result<Vec<u8>> {
    Err(Error::Encode("JPEG XL encoding is not included in this build".into()))
}
