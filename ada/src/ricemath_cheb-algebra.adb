with Ricemath_Cheb.Checks; use Ricemath_Cheb.Checks;

package body Ricemath_Cheb.Algebra
  with SPARK_Mode => Off
is
   Zero : constant Real := 0.0;
   Half : constant Real := 0.5;

   function Len (V : Vector) return Size_Type
   is (Size_Type (V'Length));

   function Check_Values (Label : String; V : Vector) return Error;
   procedure Multiply_X_In_Place (Output : in out Vector);

   --  Rust check_values: check_slice, then every value finite.
   function Check_Values (Label : String; V : Vector) return Error is
      Slice : constant Error := Check_Slice (Label, Len (V));
   begin
      if Slice.Kind /= Ok then
         return Slice;
      end if;
      for X of V loop
         if not (X = X and then abs X <= Real'Last) then
            return
              (Kind         => Invalid_Input,
               Input_Name   => Name (Label),
               Input_Reason => Name ("every value must be finite"));
         end if;
      end loop;
      return (Kind => Ok);
   end Check_Values;

   procedure Series_Add (A, B : Vector; Output : in out Vector; Result : out Error) is
   begin
      Result := Check_Values ("a", A);
      if Result.Kind /= Ok then
         return;
      end if;
      Result := Check_Values ("b", B);
      if Result.Kind /= Ok then
         return;
      end if;
      Result := Check_Len ("out", Len (Output), Size_Type'Max (Len (A), Len (B)));
      if Result.Kind /= Ok then
         return;
      end if;
      for K in 0 .. Output'Length - 1 loop
         declare
            Ak : constant Real := (if K < A'Length then A (A'First + K) else Zero);
            Bk : constant Real := (if K < B'Length then B (B'First + K) else Zero);
         begin
            Output (Output'First + K) := Ak + Bk;
         end;
      end loop;
   end Series_Add;

   procedure Series_Multiply (A, B : Vector; Output : in out Vector; Result : out Error) is
   begin
      Result := Check_Values ("a", A);
      if Result.Kind /= Ok then
         return;
      end if;
      Result := Check_Values ("b", B);
      if Result.Kind /= Ok then
         return;
      end if;
      Result := Check_Slice ("out", Len (Output));
      if Result.Kind /= Ok then
         return;
      end if;
      Output := [others => Zero];
      for I in 0 .. A'Length - 1 loop
         for J in 0 .. B'Length - 1 loop
            declare
               P    : constant Real := Real (A (A'First + I) * B (B'First + J)) * Half;
               Sum  : constant Natural := I + J;
               Diff : constant Natural := abs (I - J);
            begin
               if Sum < Output'Length then
                  Output (Output'First + Sum) := Output (Output'First + Sum) + P;
               end if;
               --  Both terms land on one coefficient when I = 0 or J = 0: add P twice.
               if Diff < Output'Length then
                  Output (Output'First + Diff) := Output (Output'First + Diff) + P;
               end if;
            end;
         end loop;
      end loop;
   end Series_Multiply;

   --  The old left coefficient and the unchanged right coefficient give each new slot.
   procedure Multiply_X_In_Place (Output : in out Vector) is
      Left : Real := Zero;
   begin
      for K in 0 .. Output'Length - 1 loop
         declare
            Old   : constant Real := Output (Output'First + K);
            Right : constant Real :=
              (if K + 1 < Output'Length
               then Real (Output (Output'First + K + 1) * Half)
               else Zero);
            Term  : constant Real := (if K = 1 then Left else Real (Left * Half));
         begin
            Output (Output'First + K) := Right + Term;
            Left := Old;
         end;
      end loop;
   end Multiply_X_In_Place;

   procedure Series_Multiply_X (Coeffs : Vector; Output : in out Vector; Result : out Error) is
   begin
      Result := Check_Values ("coeffs", Coeffs);
      if Result.Kind /= Ok then
         return;
      end if;
      Result := Check_Len ("out", Len (Output), Len (Coeffs) + 1);
      if Result.Kind /= Ok then
         return;
      end if;
      for K in 0 .. Coeffs'Length - 1 loop
         Output (Output'First + K) := Coeffs (Coeffs'First + K);
      end loop;
      Output (Output'Last) := Zero;
      Multiply_X_In_Place (Output);
   end Series_Multiply_X;

   procedure Series_From_Monomial (A : Vector; Output : in out Vector; Result : out Error) is
   begin
      Result := Check_Values ("a", A);
      if Result.Kind /= Ok then
         return;
      end if;
      Result := Check_Len ("out", Len (Output), Len (A));
      if Result.Kind /= Ok then
         return;
      end if;
      Output := [others => Zero];
      for J in reverse 0 .. A'Length - 1 loop
         Multiply_X_In_Place (Output);
         Output (Output'First) := Output (Output'First) + A (A'First + J);
      end loop;
   end Series_From_Monomial;

   procedure Series_To_Monomial
     (Coeffs : Vector; Output : in out Vector; Work : in out Vector; Result : out Error)
   is
      N    : constant Natural := Coeffs'Length;
      Prev : Natural := 0;  --  offset of the "previous" half in Work
      Cur  : Natural := N;  --  offset of the "current" half in Work
      Tmp  : Natural;
   begin
      Result := Check_Values ("coeffs", Coeffs);
      if Result.Kind /= Ok then
         return;
      end if;
      Result := Check_Len ("out", Len (Output), Len (Coeffs));
      if Result.Kind /= Ok then
         return;
      end if;
      Result := Check_Min_Len ("work", Len (Work), 2 * Len (Coeffs));
      if Result.Kind /= Ok then
         return;
      end if;
      for J in 0 .. 2 * N - 1 loop
         Work (Work'First + J) := Zero;
      end loop;
      Work (Work'First + Cur) := 1.0;
      Output := [others => Zero];
      for K in 0 .. N - 1 loop
         for J in 0 .. N - 1 loop
            Output (Output'First + J) :=
              Output (Output'First + J)
              + Real (Coeffs (Coeffs'First + K) * Work (Work'First + Cur + J));
         end loop;
         for J in 0 .. N - 1 loop
            declare
               Power : constant Real :=
                 (if J = 0 then Zero else Work (Work'First + Cur + J - 1));
               Old   : constant Real := Work (Work'First + Prev + J);
            begin
               Work (Work'First + Prev + J) :=
                 (if K = 0 then Power else Real (2.0 * Power) - Old);
            end;
         end loop;
         Tmp := Prev;
         Prev := Cur;
         Cur := Tmp;
      end loop;
   end Series_To_Monomial;
end Ricemath_Cheb.Algebra;
