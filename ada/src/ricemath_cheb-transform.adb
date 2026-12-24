with Ada.Numerics.Generic_Elementary_Functions;
with Ricemath_Cheb.Checks; use Ricemath_Cheb.Checks;
with Ricemath_Cheb.Points;

package body Ricemath_Cheb.Transform
  with SPARK_Mode => Off
is
   --  Float arithmetic does not use SPARK.
   package Fn is new Ada.Numerics.Generic_Elementary_Functions (Real);
   package P is new Ricemath_Cheb.Points (Real);
   Pi_64 : constant Long_Float := 3.141592653589793;
   Pi    : constant Real := Real (Pi_64);
   Half  : constant Real := 0.5;

   function Check_Pair
     (In_Name, Out_Name : String; Input : Vector; Output_Length : Natural)
      return Error;

   --  Check_Values of the input, then the length of the output.
   function Check_Pair
     (In_Name, Out_Name : String; Input : Vector; Output_Length : Natural)
      return Error
   is
      E : constant Error := C.Check_Values (In_Name, Input);
   begin
      if E.Kind /= Ok then
         return E;
      end if;
      return
        Check_Len
          (Out_Name, Size_Type (Output_Length), Size_Type (Input'Length));
   end Check_Pair;

   procedure Values_To_Coeffs
     (Values : Vector; Coeffs : in out Vector; Result : out Error)
   is
      N               : constant Natural := Values'Length;
      M               : constant Natural := (if N = 0 then 0 else N - 1);
      Mf              : Real;
      Scale, S, W, Ck : Real;
   begin
      Result := Check_Pair ("values", "coeffs", Values, Coeffs'Length);
      if Result.Kind /= Ok then
         return;
      elsif N = 1 then
         Coeffs (Coeffs'First) := Values (Values'First);
         return;
      end if;
      Mf := Real (M);
      Scale := 2.0 / Mf;
      for K in 0 .. M loop
         S := 0.0;
         for J in 0 .. M loop
            W := Values (Values'First + J);
            if J = 0 or else J = M then
               W := W * Half;
            end if;
            S := S + Fn.Cos (Pi * Real ((K * J) mod (2 * M)) / Mf) * W;
         end loop;
         Ck := S * Scale;
         if K = 0 or else K = M then
            Ck := Ck * Half;
         end if;
         Coeffs (Coeffs'First + K) := (if K mod 2 = 1 then -Ck else Ck);
      end loop;
   end Values_To_Coeffs;

   procedure Values_First_To_Coeffs
     (Values : Vector; Coeffs : in out Vector; Result : out Error)
   is
      N     : constant Natural := Values'Length;
      Den   : constant Real := Real (2 * N);
      Scale : constant Real := 2.0 / Real (N);
      S, Ck : Real;
   begin
      Result := Check_Pair ("values", "coeffs", Values, Coeffs'Length);
      if Result.Kind /= Ok then
         return;
      end if;
      for K in 0 .. N - 1 loop
         S := 0.0;
         for J in 0 .. N - 1 loop
            S :=
              S
              + Fn.Cos (Pi * Real ((K * (2 * J + 1)) mod (4 * N)) / Den)
                * Values (Values'First + J);
         end loop;
         Ck := S * Scale;
         if K = 0 then
            Ck := Ck * Half;
         end if;
         Coeffs (Coeffs'First + K) := (if K mod 2 = 1 then -Ck else Ck);
      end loop;
   end Values_First_To_Coeffs;

   procedure Coeffs_To_Values
     (Coeffs : Vector; Values : in out Vector; Result : out Error) is
   begin
      Result := Check_Pair ("coeffs", "values", Coeffs, Values'Length);
      if Result.Kind = Ok then
         for J in 0 .. Coeffs'Length - 1 loop
            Values (Values'First + J) :=
              C.Sum (Coeffs, P.Point_Second (J, Coeffs'Length));
         end loop;
      end if;
   end Coeffs_To_Values;

   procedure Coeffs_To_Values_First
     (Coeffs : Vector; Values : in out Vector; Result : out Error) is
   begin
      Result := Check_Pair ("coeffs", "values", Coeffs, Values'Length);
      if Result.Kind = Ok then
         for J in 0 .. Coeffs'Length - 1 loop
            Values (Values'First + J) :=
              C.Sum (Coeffs, P.Point_First (J, Coeffs'Length));
         end loop;
      end if;
   end Coeffs_To_Values_First;
end Ricemath_Cheb.Transform;
