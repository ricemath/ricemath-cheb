with Ricemath_Cheb.Clenshaw;
with Ricemath_Cheb.Points;

generic
   type Real is digits <>;
package Ricemath_Cheb.Barycentric with SPARK_Mode => Off is
   --  Float arithmetic does not use SPARK.
   package P is new Ricemath_Cheb.Points (Real);
   subtype Vector is P.Vector;
   package C is new Ricemath_Cheb.Clenshaw (Real);
   subtype Values_Vector is C.Vector;

   --  Dimensionless w_j = (-1)^j sin(pi*(2*j+1)/(2*n)).
   --  Errors: Empty_Slice "out", then Too_Large "out" above Max_Len.
   --  Output does not change on error.
   procedure Barycentric_Weights_First
     (Output : in out Vector; Result : out Error);

   --  Dimensionless w_j = (-1)^j; halve both ends for n > 1; n=1 gives 1.
   --  Errors and output rules are the same as Barycentric_Weights_First.
   procedure Barycentric_Weights_Second
     (Output : in out Vector; Result : out Error);

   --  Value of the interpolant p (x) = sum (w_j f_j / (x - x_j)) / sum (w_j / (x - x_j));
   --  at a point it gives f_j exactly. Second-kind points for the plain name, first-kind
   --  for _First. Errors, in order: Empty_Slice, Too_Large, Invalid_Input "values";
   --  Invalid_Input "x". Value changes only on success (src/barycentric.rs).
   procedure Barycentric_Eval
     (Values : Values_Vector;
      X      : Real;
      Value  : in out Real;
      Result : out Error);

   procedure Barycentric_Eval_First
     (Values : Values_Vector;
      X      : Real;
      Value  : in out Real;
      Result : out Error);

   --  Derivative of the interpolant, with the same points, errors and rules.
   --  At a point x_k: sum over j /= k of (w_j / w_k) (f_j - f_k) / (x_k - x_j); n = 1 gives 0.
   procedure Barycentric_Derivative
     (Values : Values_Vector;
      X      : Real;
      Value  : in out Real;
      Result : out Error);

   procedure Barycentric_Derivative_First
     (Values : Values_Vector;
      X      : Real;
      Value  : in out Real;
      Result : out Error);
end Ricemath_Cheb.Barycentric;
