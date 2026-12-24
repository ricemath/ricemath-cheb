with Ada.Numerics.Generic_Elementary_Functions;
with Ricemath_Cheb.Checks; use Ricemath_Cheb.Checks;
with Ricemath_Cheb.Points;

package body Ricemath_Cheb.Adaptive
  with SPARK_Mode => Off
is
   --  Float arithmetic does not use SPARK.
   package Fn is new Ada.Numerics.Generic_Elementary_Functions (Real);
   package P is new Ricemath_Cheb.Points (Real);

   function From_Unit (A, B, X : Real) return Real;

   --  Rust Interval::from_unit: the ends are exact.
   function From_Unit (A, B, X : Real) return Real is
   begin
      if X = -1.0 then
         return A;
      elsif X = 1.0 then
         return B;
      end if;
      return (0.5 * A + 0.5 * B) + T.C.Half_Width (A, B) * X;
   end From_Unit;

   procedure From_Fn_Adaptive
     (A, B   : Real;
      Tol    : Real;
      Coeffs : in out Vector;
      Work   : in out Vector;
      Length : out Natural;
      Result : out Error)
   is
      Cap           : constant Natural :=
        Natural'Min (Coeffs'Length, Natural (Max_Len));
      Largest       : Natural := 17;
      N             : Natural := 17;
      Previous      : Boolean := False;
      Resolved      : Boolean;
      Vscale, V, Th : Real;
      First_C       : constant Natural := Coeffs'First;
      First_W       : constant Natural := Work'First;
   begin
      Length := 0;
      Result := T.C.Check_Finite ("tol", Tol);
      if Result.Kind = Ok and then not (Tol > 0.0 and then Tol < 1.0) then
         Result :=
           (Kind         => Invalid_Input,
            Input_Name   => Name ("tol"),
            Input_Reason => Name ("must be greater than 0 and less than 1"));
      end if;
      if Result.Kind = Ok then
         Result := Check_Min_Len ("coeffs", Size_Type (Coeffs'Length), 33);
      end if;
      while 2 * Largest - 1 <= Cap loop
         Largest := 2 * Largest - 1;
      end loop;
      if Result.Kind = Ok then
         Result :=
           Check_Min_Len
             ("work", Size_Type (Work'Length), Size_Type (Largest));
      end if;
      if Result.Kind /= Ok then
         return;
      end if;

      while N <= Largest loop
         Vscale := 0.0;
         for J in 0 .. N - 1 loop
            V := F (From_Unit (A, B, P.Point_Second (J, N)));
            Work (First_W + J) := V;
            Result := T.C.Check_Finite ("f", V);
            if Result.Kind /= Ok then
               return;
            end if;
            Vscale := Real'Max (Vscale, abs V);
         end loop;
         T.Values_To_Coeffs
           (Work (First_W .. First_W + N - 1),
            Coeffs (First_C .. First_C + N - 1),
            Result);
         if Result.Kind /= Ok then
            return;
         end if;
         Th :=
           Vscale
           * Real'Max (Tol, 8.0 * Fn.Sqrt (Real (N)) * Real'Model_Epsilon);
         Resolved := True;
         for K in N / 2 .. N - 1 loop
            Resolved := Resolved and then abs Coeffs (First_C + K) <= Th;
         end loop;
         if Resolved and then Previous then
            Length := 1;
            for K in reverse 0 .. N - 1 loop
               if abs Coeffs (First_C + K) > Th then
                  Length := K + 1;
                  exit;
               end if;
            end loop;
            Coeffs (First_C + Length .. Coeffs'Last) := [others => 0.0];
            return;
         end if;
         Previous := Resolved;
         N := 2 * N - 1;
      end loop;
      Result :=
        (Kind        => No_Convergence,
         Conv_Reason =>
           Name
             ("no consecutive resolved sizes within the coefficient capacity"));
   end From_Fn_Adaptive;
end Ricemath_Cheb.Adaptive;
