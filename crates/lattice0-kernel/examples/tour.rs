//! A guided tour of every kernel module. Run with:
//!
//!     cargo run -p lattice0-kernel --example tour

use lattice0_kernel::align::align_up_checked;
use lattice0_kernel::arena::{crc16_ccitt, verify_crc16, LexicalArena};
use lattice0_kernel::cegis::{CegisController, CegisStatus};
use lattice0_kernel::consensus::calm_lattice_join;
use lattice0_kernel::effects::{EFF_FS_READ, EFF_NET_TLS, EFF_PURE};
use lattice0_kernel::lifter::{lift_and_verify_jvm_method, JvmOpcode};

fn main() {
    // 1. Arena: allocate, overwrite in place, free everything at once.
    let mut arena = LexicalArena::<64>::new();
    let greeting = arena.alloc_copy(b"hello").expect("fits");
    arena.fbip_reuse(greeting, b"HELLO").expect("same length");
    println!(
        "arena holds {:?}, {} bytes left",
        core::str::from_utf8(arena.read(greeting).unwrap()).unwrap(),
        arena.remaining()
    );
    arena.reset_scope();
    println!("after reset: {} bytes left", arena.remaining());

    // 2. CRC16: detect accidental corruption.
    let crc = crc16_ccitt(b"payload");
    println!(
        "crc16(\"payload\") = {crc:#06x}, verify ok = {}",
        verify_crc16(b"payload", crc).is_ok()
    );

    // 3. Alignment.
    println!("align 13 up to 8 -> {:?}", align_up_checked(13, 8));
    println!("align with 12   -> {:?}", align_up_checked(13, 12));

    // 4. Merge two replicas' counters; order does not matter.
    let mut merged = [0u64; 3];
    calm_lattice_join(&[3, 0, 7], &[1, 5, 7], &mut merged).unwrap();
    println!("merged counters = {merged:?}");

    // 5. Effect inference over a tiny bytecode model.
    let method = [
        JvmOpcode::InvokeFileRead,
        JvmOpcode::ILoad,
        JvmOpcode::IReturn,
    ];
    println!(
        "file-reading method, FS allowed  -> {:?}",
        lift_and_verify_jvm_method(&method, EFF_FS_READ)
    );
    println!(
        "file-reading method, pure only   -> {:?}",
        lift_and_verify_jvm_method(&method, EFF_PURE)
    );

    // 6. Admission controller: retry until a candidate passes, within budget.
    let mut ctl = CegisController::<3>::new();
    let candidates = [(EFF_NET_TLS, false), (EFF_PURE, false), (EFF_PURE, true)];
    for (effects, bounds_ok) in candidates {
        let status = ctl.evaluate_step(effects, EFF_PURE, bounds_ok, None);
        println!("candidate -> {status:?}");
        if matches!(status, Ok(CegisStatus::Admitted { .. })) {
            break;
        }
    }
}
