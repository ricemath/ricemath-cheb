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

   function Weight (J, N : Positive; First : Boolean) return Real;

   procedure Check_Inputs
     (Values : Values_Vector; X : Real; Result : out Error);

   function Interpolate
     (Values : Values_Vector; X : Real; First : Boolean) return Real;

   function Derivative
     (Values : Values_Vector; X : Real; First : Boolean) return Real;

   function Weight (J, N : Positive; First : Boolean) return Real is
      Magnitude : constant Real :=
        (if First
         then Fn.Sin (Pi * Real (2 * J - 1) / Real (2 * N))
         elsif N > 1 and then (J = 1 or else J = N)
         then 0.5
         else 1.0);
   begin
      return (if J mod 2 = 1 then Magnitude else -Magnitude);
   end Weight;

   function Point (J, N : Positive; First : Boolean) return Real
   is (if First then P.Point_First (J - 1, N) else P.Point_Second (J - 1, N));

   procedure Check_Inputs
     (Values : Values_Vector; X : Real; Result : out Error) is
   begin
      Result := C.Check_Values ("values", Values);
      if Result.Kind = Ok then
         Result := C.Check_Finite ("x", X);
      end if;
   end Check_Inputs;

   --  J is 1-based here, so that the loop index is Positive.
   function Interpolate
     (Values : Values_Vector; X : Real; First : Boolean) return Real
   is
      N           : constant Positive := Values'Length;
      Numerator   : Real := 0.0;
      Denominator : Real := 0.0;
      Term        : Real;
   begin
      for J in 1 .. N loop
         if X = Point (J, N, First) then
            return Values (Values'First + J - 1);
         end if;
         Term := Weight (J, N, First) / (X - Point (J, N, First));
         Numerator := Numerator + Term * Values (Values'First + J - 1);
         Denominator := Denominator + Term;
      end loop;
      return Numerator / Denominator;
   end Interpolate;

   function Derivative
     (Values : Values_Vector; X : Real; First : Boolean) return Real
   is
      N                                                       :
        constant Positive := Values'Length;
      Sum, Center, Numerator, Denominator, Term, Delta_X, P_X : Real;
   begin
      if N = 1 then
         return 0.0;
      end if;
      for K in 1 .. N loop
         if X = Point (K, N, First) then
            Sum := 0.0;
            Center := Values (Values'First + K - 1);
            for J in 1 .. N loop
               if J /= K then
                  Sum :=
                    Sum
                    + (Weight (J, N, First) / Weight (K, N, First))
                      * (Values (Values'First + J - 1) - Center)
                      / (X - Point (J, N, First));
               end if;
            end loop;
            return Sum;
         end if;
      end loop;
      P_X := Interpolate (Values, X, First);
      Numerator := 0.0;
      Denominator := 0.0;
      for J in 1 .. N loop
         Delta_X := X - Point (J, N, First);
         Term := Weight (J, N, First) / Delta_X;
         Numerator :=
           Numerator + Term * (P_X - Values (Values'First + J - 1)) / Delta_X;
         Denominator := Denominator + Term;
      end loop;
      return Numerator / Denominator;
   end Derivative;

   procedure Barycentric_Eval
     (Values : Values_Vector;
      X      : Real;
      Value  : in out Real;
      Result : out Error) is
   begin
      Check_Inputs (Values, X, Result);
      if Result.Kind = Ok then
         Value := Interpolate (Values, X, False);
      end if;
   end Barycentric_Eval;

   procedure Barycentric_Eval_First
     (Values : Values_Vector;
      X      : Real;
      Value  : in out Real;
      Result : out Error) is
   begin
      Check_Inputs (Values, X, Result);
      if Result.Kind = Ok then
         Value := Interpolate (Values, X, True);
      end if;
   end Barycentric_Eval_First;

   procedure Barycentric_Derivative
     (Values : Values_Vector;
      X      : Real;
      Value  : in out Real;
      Result : out Error) is
   begin
      Check_Inputs (Values, X, Result);
      if Result.Kind = Ok then
         Value := Derivative (Values, X, False);
      end if;
   end Barycentric_Derivative;

   procedure Barycentric_Derivative_First
     (Values : Values_Vector;
      X      : Real;
      Value  : in out Real;
      Result : out Error) is
   begin
      Check_Inputs (Values, X, Result);
      if Result.Kind = Ok then
         Value := Derivative (Values, X, True);
      end if;
   end Barycentric_Derivative_First;
end Ricemath_Cheb.Barycentric;
