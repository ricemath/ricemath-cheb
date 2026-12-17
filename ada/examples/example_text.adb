with Ada.Characters.Latin_1;
with Ricemath_Cheb;           use Ricemath_Cheb;
with Ricemath_Cheb.Points;
with Ricemath_Cheb.Transform;
with Ricemath_Cheb.Calculus;

package body Example_Text is
   package Pts is new Ricemath_Cheb.Points (Long_Float);
   package Tr is new Ricemath_Cheb.Transform (Long_Float);
   package Cal is new Ricemath_Cheb.Calculus (Long_Float);

   LF : constant String := [1 => Ada.Characters.Latin_1.LF];

   function Fmt (X : Long_Float) return String;

   --  The number with 6 decimals, for a stable text.
   function Fmt (X : Long_Float) return String is
      N    : constant Long_Long_Integer :=
        Long_Long_Integer (Long_Float'Rounding (abs X * 1.0E6));
      Frac : constant String := Long_Long_Integer'Image (1_000_000 + N mod 1_000_000);
      Whole : constant String := Long_Long_Integer'Image (N / 1_000_000);
   begin
      return (if X < 0.0 then "-" else "")
        & Whole (Whole'First + 1 .. Whole'Last)
        & "." & Frac (Frac'First + 2 .. Frac'Last);
   end Fmt;

   function Run return String is
      N      : constant := 5;
      A      : constant Long_Float := 0.0;
      B      : constant Long_Float := 2.0;
      Nodes  : Pts.Vector (0 .. N - 1) := [others => 0.0];
      Values : Tr.Vector (0 .. N - 1) := [others => 0.0];
      Coeffs : Tr.Vector (0 .. N - 1) := [others => 0.0];
      Value  : Long_Float := 0.0;
      Slope  : Long_Float := 0.0;
      Area   : Long_Float := 0.0;
      Empty  : Tr.Vector (1 .. 0);
      Status : Error;
   begin
      --  Sample f (t) = t * t at 5 points of [0, 2].
      Pts.Chebyshev_Points_Second (Nodes, Status);
      for J in Nodes'Range loop
         declare
            T : constant Long_Float := (A + B) / 2.0 + (B - A) / 2.0 * Nodes (J);
         begin
            Values (J) := T * T;
         end;
      end loop;
      Tr.Values_To_Coeffs (Values, Coeffs, Status);
      Tr.C.Eval_Series_On (A, B, Coeffs, 1.5, Value, Status);
      Cal.Derivative_At (A, B, Cal.Vector (Coeffs), 1.5, Slope, Status);
      Cal.Definite_Integral (A, B, Cal.Vector (Coeffs), Area, Status);
      declare
         Failure : Error;
         Unused  : Long_Float := 0.0;
      begin
         Tr.C.Eval_Series_On (A, B, Empty, 1.5, Unused, Failure);
         return "f(1.5) = " & Fmt (Value) & LF
           & "f'(1.5) = " & Fmt (Slope) & LF
           & "integral = " & Fmt (Area) & LF
           & "error: " & Display (Failure) & LF;
      end;
   end Run;
end Example_Text;
