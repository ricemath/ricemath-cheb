--  The value of a Chebyshev series by the Clenshaw recurrence (src/clenshaw.rs).
--  The error is the last parameter: Kind = Ok on success. Value changes only on success.

generic
   type Real is digits <>;
package Ricemath_Cheb.Clenshaw with SPARK_Mode => Off is
   --  Float arithmetic does not use SPARK.

   type Vector is array (Natural range <>) of Real;

   --  Value = sum_{k < N} c_k T_k (x), by b_k = c_k + 2 x b_(k+1) - b_(k+2) and
   --  p (x) = c_0 + x b_1 - b_2. X is finite and has no units. Any finite X is accepted.
   --  Errors, in order: Empty_Slice, Too_Large, Invalid_Input for "coeffs";
   --  Invalid_Input "x".
   procedure Eval_Series
     (Coeffs : Vector;
      X      : Real;
      Value  : in out Real;
      Result : out Error);

   --  The same series on the interval [A, B] at the point T, with x = (T - mid) / half.
   --  T is finite, in the units of the interval. Errors, in order: "coeffs" as above;
   --  Invalid_Input "t".
   procedure Eval_Series_On
     (A, B   : Real;
      Coeffs : Vector;
      T      : Real;
      Value  : in out Real;
      Result : out Error);

   --  The map of src/interval.rs: -1 at A, 1 at B, else (T - mid) / half.
   function To_Unit (A, B, T : Real) return Real;

   --  Half of the width: B / 2 - A / 2, in the Rust order.
   function Half_Width (A, B : Real) return Real;

   --  The sum without input checks (Coeffs not empty).
   function Sum (Coeffs : Vector; X : Real) return Real;

   --  Rust check_values: Empty_Slice, Too_Large, or Invalid_Input for a value.
   function Check_Values (Label : String; V : Vector) return Error;

   --  Rust check_finite: Invalid_Input unless X is finite.
   function Check_Finite (Label : String; X : Real) return Error;
end Ricemath_Cheb.Clenshaw;
