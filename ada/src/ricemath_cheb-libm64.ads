with Interfaces;

--  Ports of the functions of the libm crate (version 0.2.16 of Cargo.lock) that the Rust
--  Float trait calls for f64. The Ada library gives other bits, so each function is ported.
--  The libm crate is under the MIT licence. Its functions come from FreeBSD msun and musl,
--  see NOTICE-libm.txt in this folder for the notices.

package Ricemath_Cheb.Libm64
  with SPARK_Mode => Off
is
   --  Float arithmetic and bit casts do not use SPARK.

   subtype F64 is Long_Float;

   function To_Bits (X : F64) return Interfaces.Unsigned_64;
   function From_Bits (B : Interfaces.Unsigned_64) return F64;

   function Is_NaN (X : F64) return Boolean;

   function Copy_Sign (X, Sign : F64) return F64;

   --  The correctly rounded square root. NaN for a negative argument.
   function Sqrt (X : F64) return F64;

   --  X * 2**N, as libm scalbn.
   function Scalbn (X : F64; N : Integer) return F64;

   function Exp (X : F64) return F64;
end Ricemath_Cheb.Libm64;
