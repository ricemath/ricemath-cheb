with Interfaces;

--  Ports of the functions of the libm crate (version 0.2.16 of Cargo.lock) that the Rust
--  Float trait calls for f32. See NOTICE-libm.txt in this folder for the notices.

package Ricemath_Cheb.Libm32
  with SPARK_Mode => Off
is
   --  Float arithmetic and bit casts do not use SPARK.

   subtype F32 is Float;

   function To_Bits (X : F32) return Interfaces.Unsigned_32;
   function From_Bits (B : Interfaces.Unsigned_32) return F32;

   function Is_NaN (X : F32) return Boolean;

   function Copy_Sign (X, Sign : F32) return F32;

   --  The correctly rounded square root. NaN for a negative argument.
   function Sqrt (X : F32) return F32;

   --  X * 2**N, as libm scalbnf.
   function Scalbn (X : F32; N : Integer) return F32;

   function Exp (X : F32) return F32;
end Ricemath_Cheb.Libm32;
