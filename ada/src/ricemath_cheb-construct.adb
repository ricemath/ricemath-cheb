with Ricemath_Cheb.Checks; use Ricemath_Cheb.Checks;
with Ricemath_Cheb.Points;

package body Ricemath_Cheb.Construct
  with SPARK_Mode => Off
is
   package P is new Ricemath_Cheb.Points (Real);

   function Len (V : Vector) return Size_Type
   is (Size_Type (V'Length));
   function Prepare (A, B, Coeffs, Work : Vector) return Error;

   --  The checks of Rust prepare, in order. Stops at the first error.
   function Prepare (A, B, Coeffs, Work : Vector) return Error is
      Check : Error := T.C.Check_Values ("a", A);
   begin
      if Check.Kind = Ok then
         Check := T.C.Check_Values ("b", B);
      end if;
      if Check.Kind = Ok then
         Check := Check_Slice ("coeffs", Len (Coeffs));
      end if;
      if Check.Kind = Ok then
         Check := Check_Min_Len ("work", Len (Work), 2 * Len (Coeffs));
      end if;
      return Check;
   end Prepare;

   function Bad (Label, Reason : String) return Error
   is (Kind         => Invalid_Input,
       Input_Name   => Name (Label),
       Input_Reason => Name (Reason));

   procedure From_Fn
     (A, B   : Real;
      Coeffs : in out Vector;
      Work   : in out Vector;
      Result : out Error)
   is
      N : constant Natural := Coeffs'Length;
   begin
      Result := T.C.Check_Finite ("a", A);
      if Result.Kind = Ok then
         Result := T.C.Check_Finite ("b", B);
      end if;
      if Result.Kind = Ok
        and then not (A < B and then T.C.Half_Width (A, B) > 0.0)
      then
         Result := Bad ("b", "must exceed a with a positive half width");
      end if;
      if Result.Kind = Ok then
         Result := Check_Slice ("coeffs", Len (Coeffs));
      end if;
      if Result.Kind = Ok then
         Result := Check_Min_Len ("work", Len (Work), Len (Coeffs));
      end if;
      if Result.Kind /= Ok then
         return;
      end if;
      for J in 0 .. N - 1 loop
         declare
            X : constant Real := P.Point_Second (J, N);
            V : constant Real :=
              F
                ((if X = -1.0
                  then A
                  elsif X = 1.0
                  then B
                  else (0.5 * A + 0.5 * B) + T.C.Half_Width (A, B) * X));
         begin
            Work (Work'First + J) := V;
            Result := T.C.Check_Finite ("f", V);
            if Result.Kind /= Ok then
               return;
            end if;
         end;
      end loop;
      T.Values_To_Coeffs
        (Work (Work'First .. Work'First + N - 1), Coeffs, Result);
   end From_Fn;

   procedure Series_Quotient
     (A, B   : Vector;
      Coeffs : in out Vector;
      Work   : in out Vector;
      Result : out Error)
   is
      N : constant Natural := Coeffs'Length;
   begin
      Result := Prepare (A, B, Coeffs, Work);
      if Result.Kind /= Ok then
         return;
      end if;
      declare
         Points  : Vector (0 .. N - 1);
         Samples : Vector (0 .. N - 1);
         Out_C   : Vector (0 .. N - 1);
      begin
         P.Chebyshev_Points_Second (P.Vector (Points), Result);
         for J in Points'Range loop
            declare
               D : constant Real := T.C.Sum (B, Points (J));
               Q : constant Real := T.C.Sum (A, Points (J)) / D;
            begin
               if D = 0.0 or else not (Q = Q and then abs Q <= Real'Last) then
                  Result :=
                    Bad ("b", "b is zero or the quotient is not finite");
                  return;
               end if;
               Samples (J) := Q;
            end;
         end loop;
         T.Values_To_Coeffs (Samples, Out_C, Result);
         if Result.Kind = Ok then
            Coeffs := Out_C;
            Work (Work'First .. Work'First + N - 1) := Samples;
            Work (Work'First + N .. Work'First + 2 * N - 1) := Points;
         end if;
      end;
   end Series_Quotient;

   procedure Series_Compose
     (F, G   : Vector;
      Coeffs : in out Vector;
      Work   : in out Vector;
      Result : out Error)
   is
      N : constant Natural := Coeffs'Length;
   begin
      Result := Prepare (F, G, Coeffs, Work);
      if Result.Kind /= Ok then
         return;
      end if;
      declare
         Points  : Vector (0 .. N - 1);
         Samples : Vector (0 .. N - 1);
         Out_C   : Vector (0 .. N - 1);
      begin
         P.Chebyshev_Points_Second (P.Vector (Points), Result);
         for J in Points'Range loop
            declare
               Y : constant Real := T.C.Sum (G, Points (J));
            begin
               if not (Y = Y and then abs Y <= 1.0) then
                  Result := Bad ("g", "g is outside [-1, 1]");
                  return;
               end if;
               Samples (J) := T.C.Sum (F, Y);
            end;
         end loop;
         T.Values_To_Coeffs (Samples, Out_C, Result);
         if Result.Kind = Ok then
            Coeffs := Out_C;
            Work (Work'First .. Work'First + N - 1) := Samples;
            Work (Work'First + N .. Work'First + 2 * N - 1) := Points;
         end if;
      end;
   end Series_Compose;
end Ricemath_Cheb.Construct;
