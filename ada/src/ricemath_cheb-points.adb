with Ada.Numerics.Generic_Elementary_Functions;
with Ricemath_Cheb.Checks; use Ricemath_Cheb.Checks;

package body Ricemath_Cheb.Points
  with SPARK_Mode => Off
is
   --  Float arithmetic does not use SPARK.
   package Fn is new Ada.Numerics.Generic_Elementary_Functions (Real);
   Pi_64 : constant Long_Float := 3.141592653589793;
   Pi    : constant Real := Real (Pi_64);

   function Sine_Point (Num : Natural; Den : Positive) return Real
   is (Fn.Sin (Pi * Real (Num) / Real (Den)));

   function Point_First (J : Natural; N : Positive) return Real is
      P : constant Positive := 2 * J + 1;
   begin
      return
        (if P < N
         then -Sine_Point (N - P, 2 * N)
         else Sine_Point (P - N, 2 * N));
   end Point_First;

   function Point_Second (J : Natural; N : Positive) return Real is
      M : constant Natural := N - 1;
   begin
      if N = 1 then
         return 0.0;
      elsif J = 0 then
         return -1.0;
      elsif J = M then
         return 1.0;
      elsif 2 * J < M then
         return -Sine_Point (M - 2 * J, 2 * M);
      end if;
      return Sine_Point (2 * J - M, 2 * M);
   end Point_Second;

   procedure Chebyshev_Points_First
     (Output : in out Vector; Result : out Error) is
   begin
      Result := Check_Slice ("out", Size_Type (Output'Length));
      if Result.Kind /= Ok then
         return;
      end if;
      for J in 0 .. Output'Length - 1 loop
         Output (Output'First + J) := Point_First (J, Output'Length);
      end loop;
   end Chebyshev_Points_First;

   procedure Chebyshev_Points_Second
     (Output : in out Vector; Result : out Error) is
   begin
      Result := Check_Slice ("out", Size_Type (Output'Length));
      if Result.Kind /= Ok then
         return;
      end if;
      for J in 0 .. Output'Length - 1 loop
         Output (Output'First + J) := Point_Second (J, Output'Length);
      end loop;
   end Chebyshev_Points_Second;
end Ricemath_Cheb.Points;
