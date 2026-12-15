with Ada.Numerics.Elementary_Functions;
with Ada.Unchecked_Conversion;

package body Ricemath_Cheb.Libm32
  with SPARK_Mode => Off
is
   use Interfaces;

   function Bits_Of is new Ada.Unchecked_Conversion (F32, Unsigned_32);
   function Real_Of is new Ada.Unchecked_Conversion (Unsigned_32, F32);

   function To_Bits (X : F32) return Unsigned_32
   is (Bits_Of (X));
   function From_Bits (B : Unsigned_32) return F32
   is (Real_Of (B));

   function Is_NaN (X : F32) return Boolean
   is ((To_Bits (X) and 16#7FFF_FFFF#) > 16#7F80_0000#);

   function Copy_Sign (X, Sign : F32) return F32
   is (From_Bits
         ((To_Bits (X) and 16#7FFF_FFFF#)
          or (To_Bits (Sign) and 16#8000_0000#)));

   function Sqrt (X : F32) return F32 is
   begin
      if Is_NaN (X) then
         return X;
      elsif X < 0.0 then
         return From_Bits (16#FFC0_0000#);
      elsif X = 0.0 or else To_Bits (X) = 16#7F80_0000# then
         return X;
      end if;
      return Ada.Numerics.Elementary_Functions.Sqrt (X);
   end Sqrt;

   --  2**E for a normal E.
   function Pow2 (E : Integer) return F32
   is (From_Bits (Unsigned_32 (E + 127) * 2**23));

   function Scalbn (X : F32; N : Integer) return F32 is
      V   : F32 := X;
      M   : Integer := N;
      Mul : constant F32 := Pow2 (-126) * Pow2 (24);
      Add : constant Integer := 126 - 24;
   begin
      if M > 127 then
         V := V * Pow2 (127);
         M := M - 127;
         if M > 127 then
            V := V * Pow2 (127);
            M := M - 127;
            if M > 127 then
               M := 127;
            end if;
         end if;
      elsif M < -126 then
         V := V * Mul;
         M := M + Add;
         if M < -126 then
            V := V * Mul;
            M := M + Add;
            if M < -126 then
               M := -126;
            end if;
         end if;
      end if;
      return V * Pow2 (M);
   end Scalbn;

   Ln2_Hi  : constant F32 := 6.9314575195e-01;
   Ln2_Lo  : constant F32 := 1.4286067653e-06;
   Inv_Ln2 : constant F32 := 1.4426950216e+00;
   P1      : constant F32 := 1.6666625440e-1;
   P2      : constant F32 := -2.7667332906e-3;

   function Exp (X : F32) return F32 is
      V    : F32 := X;
      Hx   : Unsigned_32 := To_Bits (X);
      Sign : constant Integer := Integer (Shift_Right (Hx, 31));
      K    : Integer;
      Kf   : F32;
      Hi   : F32;
      Lo   : F32;
      C    : F32;
      Xx   : F32;
      Y    : F32;
      Half : constant array (0 .. 1) of F32 := [0.5, -0.5];
   begin
      Hx := Hx and 16#7FFF_FFFF#;
      if Hx >= 16#42AE_AC50# then
         if Hx > 16#7F80_0000# then
            return X;
         end if;
         if Hx >= 16#42B1_7218# and then Sign = 0 then
            return V * Pow2 (127);
         end if;
         if Sign /= 0 and then Hx >= 16#42CF_F1B5# then
            return 0.0;
         end if;
      end if;

      if Hx > 16#3EB1_7218# then
         if Hx > 16#3F85_1592# then
            K := Integer (F32'Truncation (Inv_Ln2 * V + Half (Sign)));
         else
            K := 1 - Sign - Sign;
         end if;
         Kf := F32 (K);
         Hi := V - Kf * Ln2_Hi;
         Lo := Kf * Ln2_Lo;
         V := Hi - Lo;
      elsif Hx > 16#3900_0000# then
         K := 0;
         Hi := V;
         Lo := 0.0;
      else
         return 1.0 + V;
      end if;

      Xx := V * V;
      C := V - Xx * (P1 + Xx * P2);
      Y := 1.0 + (V * C / (2.0 - C) - Lo + Hi);
      if K = 0 then
         return Y;
      end if;
      return Scalbn (Y, K);
   end Exp;
end Ricemath_Cheb.Libm32;
