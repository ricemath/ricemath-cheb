with Ricemath_Cheb.Checks; use Ricemath_Cheb.Checks;

package body Ricemath_Cheb.Clenshaw
  with SPARK_Mode => Off
is
   Zero : constant Real := 0.0;
   Half : constant Real := 0.5;
   Good : constant Error := (Kind => Ok);

   function Check_Values (Label : String; V : Vector) return Error is
      Slice : constant Error := Check_Slice (Label, Size_Type (V'Length));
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

   function Check_Finite (Label : String; X : Real) return Error
   is (if X = X and then abs X <= Real'Last
       then Good
       else
         (Kind         => Invalid_Input,
          Input_Name   => Name (Label),
          Input_Reason => Name ("must be finite")));

   function Half_Width (A, B : Real) return Real is (Half * B - Half * A);

   function To_Unit (A, B, T : Real) return Real is
   begin
      if T = A then
         return -1.0;
      elsif T = B then
         return 1.0;
      end if;
      return (T - (Half * A + Half * B)) / Half_Width (A, B);
   end To_Unit;

   function Sum (Coeffs : Vector; X : Real) return Real is
      B1 : Real := Zero;
      B2 : Real := Zero;
      B0 : Real;
   begin
      for K in reverse Coeffs'First + 1 .. Coeffs'Last loop
         B0 := Coeffs (K) + 2.0 * X * B1 - B2;
         B2 := B1;
         B1 := B0;
      end loop;
      return Coeffs (Coeffs'First) + X * B1 - B2;
   end Sum;

   procedure Eval_Series
     (Coeffs : Vector;
      X      : Real;
      Value  : in out Real;
      Result : out Error) is
   begin
      Result := Check_Values ("coeffs", Coeffs);
      if Result.Kind = Ok then
         Result := Check_Finite ("x", X);
      end if;
      if Result.Kind = Ok then
         Value := Sum (Coeffs, X);
      end if;
   end Eval_Series;

   procedure Eval_Series_On
     (A, B   : Real;
      Coeffs : Vector;
      T      : Real;
      Value  : in out Real;
      Result : out Error) is
   begin
      Result := Check_Values ("coeffs", Coeffs);
      if Result.Kind = Ok then
         Result := Check_Finite ("t", T);
      end if;
      if Result.Kind = Ok then
         Value := Sum (Coeffs, To_Unit (A, B, T));
      end if;
   end Eval_Series_On;
end Ricemath_Cheb.Clenshaw;
