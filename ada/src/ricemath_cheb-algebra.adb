with Ricemath_Cheb.Checks; use Ricemath_Cheb.Checks;

package body Ricemath_Cheb.Algebra
  with SPARK_Mode => Off
is
   Zero : constant Real := 0.0;
   Half : constant Real := 0.5;
   Good : constant Error := (Kind => Ok);

   function Len (V : Vector) return Size_Type
   is (Size_Type (V'Length));

   --  The first error of the checks, in order. The checks have no side effect.
   function First
     (A, B : Error; C : Error := Good; D : Error := Good) return Error
   is (if A.Kind /= Ok
       then A
       elsif B.Kind /= Ok
       then B
       elsif C.Kind /= Ok
       then C
       else D);

   function Check_Values (Label : String; V : Vector) return Error;
   procedure Multiply_X_In_Place (Output : in out Vector);

   --  Rust check_values: check_slice, then every value finite.
   function Check_Values (Label : String; V : Vector) return Error is
      Slice : constant Error := Check_Slice (Label, Len (V));
   begin
      if Slice.Kind = Ok then
         for X of V loop
            if not (X = X and then abs X <= Real'Last) then
               return
                 (Kind         => Invalid_Input,
                  Input_Name   => Name (Label),
                  Input_Reason => Name ("every value must be finite"));
            end if;
         end loop;
      end if;
      return Slice;
   end Check_Values;

   procedure Series_Add
     (A, B : Vector; Output : in out Vector; Result : out Error) is
   begin
      Result :=
        First
          (Check_Values ("a", A),
           Check_Values ("b", B),
           Check_Len ("out", Len (Output), Size_Type'Max (Len (A), Len (B))));
      if Result.Kind /= Ok then
         return;
      end if;
      for K in 0 .. Output'Length - 1 loop
         Output (Output'First + K) :=
           (if K < A'Length then A (A'First + K) else Zero)
           + (if K < B'Length then B (B'First + K) else Zero);
      end loop;
   end Series_Add;

   procedure Series_Multiply
     (A, B : Vector; Output : in out Vector; Result : out Error) is
   begin
      Result :=
        First
          (Check_Values ("a", A),
           Check_Values ("b", B),
           Check_Slice ("out", Len (Output)));
      if Result.Kind /= Ok then
         return;
      end if;
      Output := [others => Zero];
      for I in 0 .. A'Length - 1 loop
         for J in 0 .. B'Length - 1 loop
            declare
               P    : constant Real :=
                 Real (A (A'First + I) * B (B'First + J)) * Half;
               Slot : constant array (1 .. 2) of Natural :=
                 [I + J, abs (I - J)];
            begin
               --  Both terms land on one coefficient when I = 0 or J = 0: add P twice.
               for S of Slot loop
                  if S < Output'Length then
                     Output (Output'First + S) :=
                       Output (Output'First + S) + P;
                  end if;
               end loop;
            end;
         end loop;
      end loop;
   end Series_Multiply;

   --  The old left coefficient and the unchanged right coefficient give each new slot.
   procedure Multiply_X_In_Place (Output : in out Vector) is
      Left : Real := Zero;
      Old  : Real;
   begin
      for K in 0 .. Output'Length - 1 loop
         Old := Output (Output'First + K);
         Output (Output'First + K) :=
           (if K + 1 < Output'Length
            then Real (Output (Output'First + K + 1) * Half)
            else Zero)
           + (if K = 1 then Left else Real (Left * Half));
         Left := Old;
      end loop;
   end Multiply_X_In_Place;

   procedure Series_Multiply_X
     (Coeffs : Vector; Output : in out Vector; Result : out Error) is
   begin
      Result :=
        First
          (Check_Values ("coeffs", Coeffs),
           Check_Len ("out", Len (Output), Len (Coeffs) + 1));
      if Result.Kind /= Ok then
         return;
      end if;
      Output (Output'First .. Output'Last - 1) := Coeffs;
      Output (Output'Last) := Zero;
      Multiply_X_In_Place (Output);
   end Series_Multiply_X;

   procedure Series_From_Monomial
     (A : Vector; Output : in out Vector; Result : out Error) is
   begin
      Result :=
        First
          (Check_Values ("a", A), Check_Len ("out", Len (Output), Len (A)));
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
     (Coeffs : Vector;
      Output : in out Vector;
      Work   : in out Vector;
      Result : out Error)
   is
      N    : constant Natural := Coeffs'Length;
      Prev : Natural := 0;  --  offset of the "previous" half in Work
      Cur  : Natural := N;  --  offset of the "current" half in Work
      Tmp  : Natural;
   begin
      Result :=
        First
          (Check_Values ("coeffs", Coeffs),
           Check_Len ("out", Len (Output), Len (Coeffs)),
           Check_Min_Len ("work", Len (Work), 2 * Len (Coeffs)));
      if Result.Kind /= Ok then
         return;
      end if;
      Work (Work'First .. Work'First + 2 * N - 1) := [others => Zero];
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
            begin
               Work (Work'First + Prev + J) :=
                 (if K = 0
                  then Power
                  else Real (2.0 * Power) - Work (Work'First + Prev + J));
            end;
         end loop;
         Tmp := Prev;
         Prev := Cur;
         Cur := Tmp;
      end loop;
   end Series_To_Monomial;
end Ricemath_Cheb.Algebra;
