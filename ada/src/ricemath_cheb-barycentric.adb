with Ada.Numerics.Generic_Elementary_Functions;
with Ricemath_Cheb.Checks; use Ricemath_Cheb.Checks;

package body Ricemath_Cheb.Barycentric
  with SPARK_Mode => Off
is
   --  Float arithmetic does not use SPARK.
   package Fn is new Ada.Numerics.Generic_Elementary_Functions (Real);
   Pi_64 : constant Long_Float := 3.141592653589793;
   Pi    : constant Real := Real (Pi_64);

   procedure Barycentric_Weights_First
     (Output : in out Vector; Result : out Error)
   is
      Magnitude : Real;
   begin
      Result := Check_Slice ("out", Size_Type (Output'Length));
      if Result.Kind /= Ok then
         return;
      end if;
      for J in 0 .. Output'Length - 1 loop
         Magnitude :=
           Fn.Sin (Pi * Real (2 * J + 1) / Real (2 * Output'Length));
         Output (Output'First + J) :=
           (if J mod 2 = 0 then Magnitude else -Magnitude);
      end loop;
   end Barycentric_Weights_First;

   procedure Barycentric_Weights_Second
     (Output : in out Vector; Result : out Error)
   is
      Magnitude : Real;
   begin
      Result := Check_Slice ("out", Size_Type (Output'Length));
      if Result.Kind /= Ok then
         return;
      end if;
      for J in 0 .. Output'Length - 1 loop
         Magnitude :=
           (if Output'Length > 1 and then (J = 0 or else J = Output'Length - 1)
            then 0.5
            else 1.0);
         Output (Output'First + J) :=
           (if J mod 2 = 0 then Magnitude else -Magnitude);
      end loop;
   end Barycentric_Weights_Second;
end Ricemath_Cheb.Barycentric;
