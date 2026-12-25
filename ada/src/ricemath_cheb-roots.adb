with Ada.Numerics.Generic_Elementary_Functions;
with Ricemath_Cheb.Checks; use Ricemath_Cheb.Checks;
with Ricemath_Cheb.Eigen;

package body Ricemath_Cheb.Roots
  with SPARK_Mode => Off
is
   package Fn is new Ada.Numerics.Generic_Elementary_Functions (Real);
   package E is new Ricemath_Cheb.Eigen (Real);

   Zero : constant Real := 0.0;
   One  : constant Real := 1.0;
   Half : constant Real := 0.5;
   Eps  : constant Real := Real'Model_Epsilon;

   type Pair is record
      Value      : Real := Zero;
      Derivative : Real;
   end record;

   function Value_Derivative (Poly : Vector; Scale, X : Real) return Pair;
   function Polish (Poly : Vector; Scale, Start : Real) return Real;
   procedure Insert_Sorted (Output : in out Vector; Count : Natural; X : Real);
   function Degree (Coeffs : Vector; Scale : Real) return Natural;

   --  Differentiate the Clenshaw recurrence. Scaling keeps large coefficients finite.
   function Value_Derivative (Poly : Vector; Scale, X : Real) return Pair is
      B1, B2, Db1, Db2, B, Db : Real := Zero;
   begin
      for K in reverse Poly'First + 1 .. Poly'Last loop
         B := Poly (K) / Scale + 2.0 * X * B1 - B2;
         Db := 2.0 * B1 + 2.0 * X * Db1 - Db2;
         B2 := B1;
         B1 := B;
         Db2 := Db1;
         Db1 := Db;
      end loop;
      return
        (Value      => Poly (Poly'First) / Scale + X * B1 - B2,
         Derivative => B1 + X * Db1 - Db2);
   end Value_Derivative;

   --  Two Newton steps at most, each kept only if it stays in [-1, 1] and lowers |p|.
   function Polish (Poly : Vector; Scale, Start : Real) return Real is
      X    : Real := Start;
      Cur  : Pair;
      Next : Real;
   begin
      for Step in 1 .. 2 loop
         Cur := Value_Derivative (Poly, Scale, X);
         exit when Cur.Derivative = Zero;
         Next := X - Cur.Value / Cur.Derivative;
         exit when not (-One <= Next and then Next <= One);
         exit when
           abs Value_Derivative (Poly, Scale, Next).Value >= abs Cur.Value;
         X := Next;
         pragma Unreferenced (Step);
      end loop;
      return X;
   end Polish;

   --  Insertion keeps the roots sorted even if polishing changes their order.
   procedure Insert_Sorted (Output : in out Vector; Count : Natural; X : Real)
   is
      J : Natural := Count;
   begin
      while J > 0 and then Output (Output'First + J - 1) > X loop
         Output (Output'First + J) := Output (Output'First + J - 1);
         J := J - 1;
      end loop;
      Output (Output'First + J) := X;
   end Insert_Sorted;

   --  The largest index with |c_k| > epsilon * Scale (0 if none).
   function Degree (Coeffs : Vector; Scale : Real) return Natural is
      D : Natural := 0;
   begin
      for K in Coeffs'Range loop
         if abs Coeffs (K) > Eps * Scale then
            D := K - Coeffs'First;
         end if;
      end loop;
      return D;
   end Degree;

   function Largest (Coeffs : Vector) return Real;

   function Largest (Coeffs : Vector) return Real is
      M : Real := Zero;
   begin
      for X of Coeffs loop
         M := Real'Max (M, abs X);
      end loop;
      return M;
   end Largest;

   procedure Roots
     (A, B   : Real;
      Coeffs : Vector;
      Output : in out Vector;
      Work   : Vector;
      Count  : out Size_Type;
      Result : out Error)
   is
      Scale : Real;
      D     : Natural;
      Tau   : constant Real := 8.0 * Fn.Sqrt (Eps);
   begin
      Count := 0;
      Result := C.Check_Values ("coeffs", Coeffs);
      if Result.Kind /= Ok then
         return;
      end if;
      Scale := Largest (Coeffs);
      if Scale = Zero then
         Result :=
           (Kind         => Invalid_Input,
            Input_Name   => Name ("coeffs"),
            Input_Reason => Name ("must not all be zero"));
         return;
      end if;
      D := Degree (Coeffs, Scale);
      if Size_Type (D) > Max_Order then
         Result :=
           (Kind        => Too_Large,
            Large_Name  => Name ("coeffs"),
            Large_Value => Size_Type (D),
            Large_Max   => Max_Order);
         return;
      end if;
      Result :=
        Check_Min_Len ("out", Size_Type (Output'Length), Size_Type (D));
      if Result.Kind /= Ok then
         return;
      end if;
      Result :=
        Check_Min_Len
          ("work", Size_Type (Work'Length), Size_Type (D * D + 2 * D));
      if Result.Kind /= Ok or else D = 0 then
         return;
      end if;
      declare
         H      : E.Vector (0 .. D * D - 1) := [others => Zero];
         Re, Im : E.Vector (0 .. D - 1) := [others => Zero];
         Poly   : constant Vector := Coeffs (Coeffs'First .. Coeffs'First + D);
         X      : Real;
         N      : Natural := 0;
         Mid    : constant Real := Half * A + Half * B;
         Width  : constant Real := C.Half_Width (A, B);
      begin
         if D = 1 then
            Re (0) := -Coeffs (Coeffs'First) / Coeffs (Coeffs'First + 1);
         else
            H (D) := One;
            for K in 1 .. D - 2 loop
               H ((K - 1) * D + K) := Half;
               H ((K + 1) * D + K) := Half;
            end loop;
            H ((D - 2) * D + D - 1) := Half;
            for J in 0 .. D - 1 loop
               H (J * D + D - 1) :=
                 H (J * D + D - 1)
                 - (Coeffs (Coeffs'First + J) / Coeffs (Coeffs'First + D))
                   * Half;
            end loop;
            E.Hessenberg_Eigenvalues (H, Size_Type (D), Re, Im, Result);
            if Result.Kind /= Ok then
               return;
            end if;
         end if;
         for I in 0 .. D - 1 loop
            if abs Im (I) <= Tau
              and then Re (I) >= -One - Tau
              and then Re (I) <= One + Tau
            then
               X := Real'Min (Real'Max (Re (I), -One), One);
               if D > 1 then
                  X := Polish (Poly, Scale, X);
               end if;
               Insert_Sorted (Output, N, X);
               N := N + 1;
            end if;
         end loop;
         for I in 0 .. N - 1 loop
            X := Output (Output'First + I);
            Output (Output'First + I) :=
              (if X = -One then A elsif X = One then B else Mid + Width * X);
         end loop;
         Count := Size_Type (N);
      end;
   end Roots;

   procedure Series_Extrema
     (A, B    : Real;
      Coeffs  : Vector;
      Work    : in out Vector;
      Extrema : out Extrema_Array;
      Result  : out Error)
   is
      N      : constant Natural := Coeffs'Length;
      Scale  : Real;
      D      : Natural;
      Value  : Real := Zero;
      Count  : Size_Type := 0;
      Cand_T : Real;
      Y      : Real := Zero;
      F      : constant Natural := Work'First;
   begin
      Extrema := [others => Zero];
      Result := C.Check_Values ("coeffs", Coeffs);
      if Result.Kind /= Ok then
         return;
      end if;
      Scale := Largest (Coeffs);
      D := Degree (Coeffs, Scale);
      if Size_Type (D) > Max_Order then
         Result :=
           (Kind        => Too_Large,
            Large_Name  => Name ("coeffs"),
            Large_Value => Size_Type (D),
            Large_Max   => Max_Order);
         return;
      end if;
      Result :=
        Check_Min_Len
          ("work", Size_Type (Work'Length), Size_Type (N + D * D + 2 * D));
      if Result.Kind /= Ok then
         return;
      end if;
      C.Eval_Series_On (A, B, Coeffs, A, Value, Result);
      if Result.Kind /= Ok then
         return;
      end if;
      declare
         Best : Extrema_Array := [A, Value, A, Value];
      begin
         if D > 1 then
            K.Derivative
              (A,
               B,
               Coeffs (Coeffs'First .. Coeffs'First + D),
               Work (F .. F + D),
               Result);
            if Result.Kind /= Ok then
               return;
            end if;
            Roots
              (A,
               B,
               Work (F .. F + D),
               Work (F + N .. F + N + D - 1),
               Work (F + N + D .. Work'Last),
               Count,
               Result);
            if Result.Kind /= Ok then
               return;
            end if;
         end if;
         for I in 0 .. Natural (Count) loop
            Cand_T := (if I < Natural (Count) then Work (F + N + I) else B);
            C.Eval_Series_On (A, B, Coeffs, Cand_T, Y, Result);
            if Result.Kind /= Ok then
               return;
            end if;
            if Y < Best (1) or else (Y = Best (1) and then Cand_T < Best (0))
            then
               Best (0) := Cand_T;
               Best (1) := Y;
            end if;
            if Y > Best (3) or else (Y = Best (3) and then Cand_T < Best (2))
            then
               Best (2) := Cand_T;
               Best (3) := Y;
            end if;
         end loop;
         Extrema := Best;
      end;
   end Series_Extrema;
end Ricemath_Cheb.Roots;
