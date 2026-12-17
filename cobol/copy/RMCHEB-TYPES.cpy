*> SPDX-License-Identifier: MIT OR Apache-2.0
*> Slices and intervals of ricemath_cheb.h. COBOL passes a slice BY VALUE as two items:
*>   BY VALUE ADDRESS OF table(1), BY VALUE length   (length is BINARY-DOUBLE, the C size_t)
*> An f64 interval is two COMP-2 items BY VALUE. An f32 interval is two floats packed in one
*> 8-byte register: pass RM-IV32-PACKED BY VALUE.
01 RM-CHEB-INTERVAL.
    05 RM-IV-A                  USAGE COMP-2.
    05 RM-IV-B                  USAGE COMP-2.
01 RM-CHEB-INTERVAL-F32.
    05 RM-IV32-A                USAGE COMP-1.
    05 RM-IV32-B                USAGE COMP-1.
01 RM-IV32-PACKED REDEFINES RM-CHEB-INTERVAL-F32 USAGE COMP-2.
