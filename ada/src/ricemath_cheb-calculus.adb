with Ada.Numerics.Generic_Elementary_Functions;
with Ricemath_Cheb.Checks; use Ricemath_Cheb.Checks;

package body Ricemath_Cheb.Calculus
  with SPARK_Mode => Off
is
   package Fn is new Ada.Numerics.Generic_Elementary_Functions (Real);

   Zero : constant Real := 0.0;
   Half : constant Real := 0.5;

   --  The constant pi, built from the Long_Float constant as in Rust.
   Pi_64 : constant Long_Float := 3.141592653589793;
   Pi    : constant Real := Real (Pi_64);

   function Half_Width (A, B : Real) return Real renames C.Half_Width;

   function Idx (V : Vector; K : Natural) return Natural is (V'First + K);

   function Check_Out
     (Coeffs : Vector; Output : Vector; Expected : Size_Type) return Error;
   procedure Quadrature_Weights
     (Output : in out Vector; First : Boolean; Result : out Error);

   --  The first error of "coeffs", then of the output length.
   function Check_Out
     (Coeffs : Vector; Output : Vector; Expected : Size_Type) return Error
   is
      Values : constant Error := C.Check_Values ("coeffs", Coeffs);
   begin
      if Values.Kind /= Ok then
         return Values;
      end if;
      return Check_Len ("out", Size_Type (Output'Length), Expected);
   end Check_Out;

   procedure Derivative
     (A, B   : Real;
      Coeffs : Vector;
      Output : in out Vector;
      Result : out Error)
   is
      N      : constant Natural := Coeffs'Length;
      Higher : Real;
      Width  : Real;
   begin
      Result := Check_Out (Coeffs, Output, Size_Type (N));
      if Result.Kind /= Ok then
         return;
      end if;
      Output (Idx (Output, N - 1)) := Zero;
      for K in reverse 1 .. N - 1 loop
         Higher :=
           (if K + 1 < N then Output (Idx (Output, K + 1)) else Zero);
         Output (Idx (Output, K - 1)) :=
           Higher + 2.0 * Real (K) * Coeffs (Idx (Coeffs, K));
      end loop;
      Output (Output'First) := Output (Output'First) * Half;
      Width := Half_Width (A, B);
      for V of Output loop
         V := V / Width;
      end loop;
   end Derivative;

   procedure Integral
     (A, B   : Real;
      Coeffs : Vector;
      Output : in out Vector;
      Result : out Error)
   is
      N        : constant Natural := Coeffs'Length;
      Constant_Term : Real := Zero;
      Lower, Higher, Value, Width : Real;
   begin
      Result := Check_Out (Coeffs, Output, Size_Type (N) + 1);
      if Result.Kind /= Ok then
         return;
      end if;
      for K in 1 .. N loop
         Lower :=
           (if K = 1
            then 2.0 * Coeffs (Coeffs'First)
            else Coeffs (Idx (Coeffs, K - 1)));
         Higher :=
           (if K + 1 < N then Coeffs (Idx (Coeffs, K + 1)) else Zero);
         Value := (Lower - Higher) / (2.0 * Real (K));
         Output (Idx (Output, K)) := Value;
         Constant_Term :=
           (if K mod 2 = 0 then Constant_Term - Value
            else Constant_Term + Value);
      end loop;
      Output (Output'First) := Constant_Term;
      Width := Half_Width (A, B);
      for V of Output loop
         V := V * Width;
      end loop;
   end Integral;

   procedure Definite_Integral
     (A, B   : Real;
      Coeffs : Vector;
      Value  : in out Real;
      Result : out Error)
   is
      Total : Real := Zero;
      Index : Real;
      K     : Natural := 0;
   begin
      Result := C.Check_Values ("coeffs", Coeffs);
      if Result.Kind /= Ok then
         return;
      end if;
      while K < Coeffs'Length loop
         Index := Real (K);
         Total :=
           Total + Coeffs (Idx (Coeffs, K)) * 2.0 / (1.0 - Index * Index);
         K := K + 2;
      end loop;
      Value := Half_Width (A, B) * Total;
   end Definite_Integral;

   procedure Derivative_At
     (A, B   : Real;
      Coeffs : Vector;
      T      : Real;
      Value  : in out Real;
      Result : out Error)
   is
      X      : Real;
      Next   : Real := Zero;
      Higher : Real := Zero;
      Item   : Real;
   begin
      Result := C.Check_Values ("coeffs", Coeffs);
      if Result.Kind = Ok then
         Result := C.Check_Finite ("t", T);
      end if;
      if Result.Kind /= Ok then
         return;
      end if;
      X := C.To_Unit (A, B, T);
      for K in reverse 1 .. Coeffs'Length - 1 loop
         Item :=
           Real (K) * Coeffs (Idx (Coeffs, K)) + 2.0 * X * Next - Higher;
         Higher := Next;
         Next := Item;
      end loop;
      Value := Next / Half_Width (A, B);
   end Derivative_At;

   procedure Derivative_N
     (A, B   : Real;
      Coeffs : Vector;
      M      : Size_Type;
      Output : in out Vector;
      Result : out Error)
   is
      N      : constant Natural := Coeffs'Length;
      Next   : Real;
      Higher : Real;
      Saved  : Real;
      Width  : Real;
   begin
      Result := Check_Out (Coeffs, Output, Size_Type (N));
      if Result.Kind /= Ok then
         return;
      end if;
      if M >= Size_Type (N) then
         Output := [others => Zero];
         return;
      end if;
      Width := Half_Width (A, B);
      for K in 0 .. N - 1 loop
         Output (Idx (Output, K)) := Coeffs (Idx (Coeffs, K));
      end loop;
      for Pass in 1 .. M loop
         Next := Zero;
         Higher := Zero;
         for K in reverse 0 .. N - 1 loop
            Saved := Next;
            Next := Higher + 2.0 * Real (K) * Output (Idx (Output, K));
            Higher := Saved;
            Output (Idx (Output, K)) :=
              (if K = 0 then Saved * Half else Saved) / Width;
         end loop;
      end loop;
   end Derivative_N;

   procedure Integral_Between
     (A, B   : Real;
      Coeffs : Vector;
      U, V   : Real;
      Value  : in out Real;
      Result : out Error)
   is
      N : constant Natural := Coeffs'Length;

      function Primitive (T : Real) return Real;

      --  The antiderivative at the point T, from the backward recurrence.
      function Primitive (T : Real) return Real is
         X      : constant Real := C.To_Unit (A, B, T);
         Next   : Real := Zero;
         Higher : Real := Zero;
         Lower  : Real;
         Upper  : Real;
         Item   : Real;
      begin
         for K in reverse 1 .. N loop
            Lower :=
              Coeffs (Idx (Coeffs, K - 1)) * (if K = 1 then 2.0 else 1.0);
            Upper :=
              (if K + 1 < N then Coeffs (Idx (Coeffs, K + 1)) else Zero);
            Item :=
              (Lower - Upper) / (2.0 * Real (K)) + 2.0 * X * Next - Higher;
            Higher := Next;
            Next := Item;
         end loop;
         return X * Next - Higher;
      end Primitive;
   begin
      Result := C.Check_Values ("coeffs", Coeffs);
      if Result.Kind = Ok then
         Result := C.Check_Finite ("u", U);
      end if;
      if Result.Kind = Ok then
         Result := C.Check_Finite ("v", V);
      end if;
      if Result.Kind = Ok then
         Value := Half_Width (A, B) * (Primitive (V) - Primitive (U));
      end if;
   end Integral_Between;

   --  The weights of both rules; First is the Fejer first rule.
   procedure Quadrature_Weights
     (Output : in out Vector; First : Boolean; Result : out Error)
   is
      N      : constant Size_Type := Size_Type (Output'Length);
      M      : constant Size_Type :=
        (if First then N else Size_Type'Max (N - 1, 1));
      Den    : constant Size_Type := (if First then 2 * N else M);
      Total  : Real;
      Term   : Real;
      Angle  : Real;
      Node   : Size_Type;
      Weight : Real;
      K      : Size_Type;
   begin
      Result := Check_Slice ("out", N);
      if Result.Kind /= Ok then
         return;
      end if;
      for J in 0 .. (N + 1) / 2 - 1 loop
         Total := 1.0;
         K := 2;
         while K < N loop
            Node := (if First then 2 * J + 1 else J);
            Angle := Pi * Real ((K * Node) mod (2 * Den)) / Real (Den);
            Term :=
              2.0 / (1.0 - Real (K) * Real (K)) * Fn.Cos (Angle);
            Total :=
              Total
              + Term * (if not First and then K = N - 1 then Half else 1.0);
            K := K + 2;
         end loop;
         Weight := Total * 2.0 / Real (M);
         if not First and then N > 1 and then J = 0 then
            Weight := Weight * Half;
         end if;
         Output (Output'First + Natural (J)) := Weight;
         Output (Output'First + Natural (N - 1 - J)) := Weight;
      end loop;
   end Quadrature_Weights;

   procedure Clenshaw_Curtis_Weights
     (Output : in out Vector; Result : out Error) is
   begin
      Quadrature_Weights (Output, False, Result);
   end Clenshaw_Curtis_Weights;

   procedure Fejer_Weights (Output : in out Vector; Result : out Error) is
   begin
      Quadrature_Weights (Output, True, Result);
   end Fejer_Weights;
end Ricemath_Cheb.Calculus;
