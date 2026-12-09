# Formal rule prototype

Lean 4 models fixed integer constants, Boolean visibility selection, the
four-tick phase schedule, and frame capacity. It emits a self-contained C
header with scalar and explicit AVX2/AVX-512 intrinsics. The checked-in
header is the expected output of the emitter; run the verification script
to confirm byte-for-byte reproduction.

With elan (Lean version pinned in lean-toolchain), Python 3 and a C compiler:
from the submission root, run `sh tools/verify-core.sh`.

This is a development-only experiment. The production Rust server uses its
own native SIMD dispatch; it does not link this header or require Lean.
The Lean proofs do not establish f32 equivalence, correctness of the C
emitter/compiler, or correctness of the complete server. C tests compare
supported SIMD kernels to scalar results; Rust conformance remains required.

The rectangle acceptance/rejection lemmas establish the squared-distance
inequalities given valid nonnegative component bounds. They do not prove the
Rust f32 cell assignment or IEEE-754 monotonicity assumptions; the native
boundary and end-to-end visibility differential tests cover those separately.
