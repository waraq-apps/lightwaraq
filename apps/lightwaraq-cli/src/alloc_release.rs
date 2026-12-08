//! Give memory the system allocator keeps after frees back to the system
//! ([`lightwaraq_engine::memory::set_release_hook`]). The platform call lives in
//! `lightwaraq-sysmem`, the workspace's only crate allowed `unsafe`.

/// Install the hook.
pub fn install() {
    lightwaraq_engine::memory::set_release_hook(release);
}

fn release() {
    let _ = lightwaraq_sysmem::release_free_memory();
}
