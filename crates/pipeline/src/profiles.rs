//! Base rendering profiles, backed by `waraq_develop::profiles`.

use std::borrow::Cow;

use lightwaraq_develop::DevelopSettings;

pub use waraq_develop::profiles::LOOK_IDS;

/// The settings the pipeline actually renders: user settings plus the profile's look.
pub fn effective(s: &DevelopSettings) -> Cow<'_, DevelopSettings> {
    let waraq = crate::bridge::to_shared_settings(s);
    match waraq_develop::profiles::effective(&waraq) {
        Cow::Borrowed(_) => Cow::Borrowed(s),
        Cow::Owned(modified) => {
            let mut out = s.clone();
            crate::bridge::apply_waraq_profile_fields(&mut out, &modified);
            Cow::Owned(out)
        }
    }
}
