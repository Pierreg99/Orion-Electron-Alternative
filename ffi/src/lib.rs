//! Isolated FFI wrapper: one scalar return, no pointers or host capabilities.
#[no_mangle]
pub extern "C" fn omega_abi_version() -> u32 { orion_core::abi::omega_abi_version() }
