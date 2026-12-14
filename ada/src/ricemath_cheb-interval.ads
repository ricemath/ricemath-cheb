--  The interval [A, B] of src/interval.rs, generic over the float type.
--  SPARK_Mode is Off: the unit does float arithmetic.
generic
   type Real is digits <>;
package Ricemath_Cheb.Interval
  with SPARK_Mode => Off
is
   type Interval_Type is record
      A : Real;
      B : Real;
   end record;

   --  The unit interval [-1, 1].
   Unit : constant Interval_Type := (A => -1.0, B => 1.0);
end Ricemath_Cheb.Interval;
