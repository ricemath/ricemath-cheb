with Ada.Numerics.Long_Elementary_Functions;
with Ada.Unchecked_Conversion;

package body Ricemath_Cheb.Libm64
  with SPARK_Mode => Off
is
   use Interfaces;

   function Bits_Of is new Ada.Unchecked_Conversion (F64, Unsigned_64);
   function Real_Of is new Ada.Unchecked_Conversion (Unsigned_64, F64);

   function To_Bits (X : F64) return Unsigned_64
   is (Bits_Of (X));
   function From_Bits (B : Unsigned_64) return F64
   is (Real_Of (B));

   function Is_NaN (X : F64) return Boolean
   is ((To_Bits (X) and 16#7FFF_FFFF_FFFF_FFFF#) > 16#7FF0_0000_0000_0000#);

   function Copy_Sign (X, Sign : F64) return F64
   is (From_Bits
         ((To_Bits (X) and 16#7FFF_FFFF_FFFF_FFFF#)
          or (To_Bits (Sign) and 16#8000_0000_0000_0000#)));

   function Sqrt (X : F64) return F64 is
   begin
      if Is_NaN (X) then
         return X;
      elsif X < 0.0 then
         return From_Bits (16#FFF8_0000_0000_0000#);
      elsif X = 0.0 or else To_Bits (X) = 16#7FF0_0000_0000_0000# then
         return X;
      end if;
      return Ada.Numerics.Long_Elementary_Functions.Sqrt (X);
   end Sqrt;

   --  2**E for a normal E.
   function Pow2 (E : Integer) return F64
   is (From_Bits (Unsigned_64 (E + 1023) * 2**52));

   function Scalbn (X : F64; N : Integer) return F64 is
      V   : F64 := X;
      M   : Integer := N;
      Mul : constant F64 := Pow2 (-1022) * Pow2 (53);
      Add : constant Integer := 1022 - 53;
   begin
      if M > 1023 then
         V := V * Pow2 (1023);
         M := M - 1023;
         if M > 1023 then
            V := V * Pow2 (1023);
            M := M - 1023;
            if M > 1023 then
               M := 1023;
            end if;
         end if;
      elsif M < -1022 then
         V := V * Mul;
         M := M + Add;
         if M < -1022 then
            V := V * Mul;
            M := M + Add;
            if M < -1022 then
               M := -1022;
            end if;
         end if;
      end if;
      return V * Pow2 (M);
   end Scalbn;

   Ln2_Hi  : constant F64 := 6.93147180369123816490e-01;
   Ln2_Lo  : constant F64 := 1.90821492927058770002e-10;
   Inv_Ln2 : constant F64 := 1.44269504088896338700e+00;
   P1      : constant F64 := 1.66666666666666019037e-01;
   P2      : constant F64 := -2.77777777770155933842e-03;
   P3      : constant F64 := 6.61375632143793436117e-05;
   P4      : constant F64 := -1.65339022054652515390e-06;
   P5      : constant F64 := 4.13813679705723846039e-08;

   function Exp (X : F64) return F64 is
      V    : F64 := X;
      Hx   : Unsigned_32 := Unsigned_32 (Shift_Right (To_Bits (X), 32));
      Sign : constant Integer := Integer (Shift_Right (Hx, 31));
      K    : Integer;
      Hi   : F64;
      Lo   : F64;
      C    : F64;
      Xx   : F64;
      Y    : F64;
      Half : constant array (0 .. 1) of F64 := [0.5, -0.5];
   begin
      Hx := Hx and 16#7FFF_FFFF#;
      if Hx >= 16#4086_232B# then
         if Is_NaN (X) then
            return X;
         end if;
         if X > 709.782712893383973096 then
            return V * Pow2 (1023);
         end if;
         if X < -745.13321910194110842 then
            return 0.0;
         end if;
      end if;

      if Hx > 16#3FD6_2E42# then
         if Hx >= 16#3FF0_A2B2# then
            K := Integer (F64'Truncation (Inv_Ln2 * V + Half (Sign)));
         else
            K := 1 - Sign - Sign;
         end if;
         Hi := V - F64 (K) * Ln2_Hi;
         Lo := F64 (K) * Ln2_Lo;
         V := Hi - Lo;
      elsif Hx > 16#3E30_0000# then
         K := 0;
         Hi := V;
         Lo := 0.0;
      else
         return 1.0 + V;
      end if;

      Xx := V * V;
      C := V - Xx * (P1 + Xx * (P2 + Xx * (P3 + Xx * (P4 + Xx * P5))));
      Y := 1.0 + (V * C / (2.0 - C) - Lo + Hi);
      if K = 0 then
         return Y;
      end if;
      return Scalbn (Y, K);
   end Exp;
end Ricemath_Cheb.Libm64;
