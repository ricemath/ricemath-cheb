with AUnit.Assertions;      use AUnit.Assertions;
with AUnit.Test_Caller;
with AUnit.Test_Fixtures;
with Ricemath_Cheb;         use Ricemath_Cheb;
with Ricemath_Cheb.Barycentric;
with Ricemath_Cheb.Uncertainty;

--  Barycentric reading and the uncertainty forms, f64 (Given / When / Then in each name).
pragma Style_Checks ("-s");

package body Test_Bary_U is
   type Fixture is new AUnit.Test_Fixtures.Test_Fixture with null record;
   package Caller is new AUnit.Test_Caller (Fixture);

   package Bar is new Ricemath_Cheb.Barycentric (Long_Float);
   package Unc is new Ricemath_Cheb.Uncertainty (Long_Float);
   use type Unc.Vector;

   procedure Test_Barycentric (T : in out Fixture);
   procedure Test_Uncertainty (T : in out Fixture);

   function Near (A, B : Long_Float) return Boolean is (abs (A - B) <= 1.0E-14);

   procedure Test_Barycentric (T : in out Fixture) is
      pragma Unreferenced (T);
      V      : Long_Float := 0.0;
      Big    : Long_Float;
      R      : Error;
      Second : constant Bar.Values_Vector := [1.0, 0.0, 1.0];
      First  : constant Bar.Values_Vector := [0.5, 0.5];
   begin
      --  Given x^2 at the second-kind points, when read at 0.5, then value and slope are exact.
      Bar.Barycentric_Eval (Second, 0.5, V, R);
      Assert (R.Kind = Ok and then Near (V, 0.25), "eval");
      Bar.Barycentric_Derivative (Second, 0.5, V, R);
      Assert (R.Kind = Ok and then Near (V, 1.0), "derivative");
      Bar.Barycentric_Derivative (Second, 1.0, V, R);
      Assert (R.Kind = Ok and then Near (V, 2.0), "derivative at a point");
      Bar.Barycentric_Eval_First (First, 0.3, V, R);
      Assert (R.Kind = Ok and then Near (V, 0.5), "eval first");
      Bar.Barycentric_Derivative_First (First, 0.3, V, R);
      Assert (R.Kind = Ok and then Near (V, 0.0), "derivative first");
      --  Given an invalid input, when called, then Invalid_Input and the value is unchanged.
      V := 7.0;
      Big := Long_Float'Last;
      Big := Big + Big;
      Bar.Barycentric_Derivative_First (First, Big, V, R);
      Assert (R.Kind = Invalid_Input and then V = 7.0, "x not finite");
      Bar.Barycentric_Derivative_First (Bar.Values_Vector'(1 .. 0 => 0.0), 0.0, V, R);
      Assert (R.Kind = Empty_Slice, "empty values");
   end Test_Barycentric;

   procedure Test_Uncertainty (T : in out Fixture) is
      pragma Unreferenced (T);
      R      : Error;
      C, S   : Unc.Vector (0 .. 2) := [others => 9.0];
      V, E   : Long_Float := 0.0;
      Short  : Unc.Vector (0 .. 1) := [others => 9.0];
   begin
      Unc.Values_To_Coeffs_U ([1.0, 2.0, 4.0], [0.0], C, S, R);
      Assert (R.Kind = Ok and then S = [0.0, 0.0, 0.0] and then Near (C (0), 2.25),
              "values to coeffs with zero deviation");
      Unc.Coeffs_To_Values_U ([2.5, 1.5, 1.0], [0.1], C, S, R);
      Assert (R.Kind = Ok and then S (0) > 0.0, "coeffs to values with a deviation");
      Unc.Eval_Series_U ([0.0, 0.0, 1.0], [0.1], 0.5, V, E, R);
      Assert (R.Kind = Ok and then Near (V, -0.5)
              and then abs (E - 0.1 * 1.2247448713915890) < 1.0E-14,
              "eval_series_u");
      --  Given invalid input, then the error names the input and nothing changes.
      Unc.Values_To_Coeffs_U ([1.0, 2.0, 4.0], [0.0], Short, S, R);
      Assert (R.Kind = Length_Mismatch and then Short (0) = 9.0, "short output");
      Unc.Eval_Series_U ([1.0], [-1.0], 0.0, V, E, R);
      Assert (R.Kind = Invalid_Input, "negative deviation");
      Unc.Eval_Series_U ([1.0, 2.0], [0.1, 0.1, 0.1], 0.0, V, E, R);
      Assert (R.Kind = Length_Mismatch, "std_dev length");
   end Test_Uncertainty;

   function Suite return AUnit.Test_Suites.Access_Test_Suite is
      Result : constant AUnit.Test_Suites.Access_Test_Suite :=
        new AUnit.Test_Suites.Test_Suite;
   begin
      Result.Add_Test (Caller.Create ("Barycentric reading", Test_Barycentric'Access));
      Result.Add_Test (Caller.Create ("Uncertainty forms", Test_Uncertainty'Access));
      return Result;
   end Suite;
end Test_Bary_U;
