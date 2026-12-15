with Ricemath_Cheb.Points;

generic
   type Real is digits <>;
package Ricemath_Cheb.Barycentric with SPARK_Mode => Off is
   --  Float arithmetic does not use SPARK.
   package P is new Ricemath_Cheb.Points (Real);
   subtype Vector is P.Vector;

   --  Dimensionless w_j = (-1)^j sin(pi*(2*j+1)/(2*n)).
   --  Errors: Empty_Slice "out", then Too_Large "out" above Max_Len.
   --  Output does not change on error.
   procedure Barycentric_Weights_First
     (Output : in out Vector; Result : out Error);

   --  Dimensionless w_j = (-1)^j; halve both ends for n > 1; n=1 gives 1.
   --  Errors and output rules are the same as Barycentric_Weights_First.
   procedure Barycentric_Weights_Second
     (Output : in out Vector; Result : out Error);
end Ricemath_Cheb.Barycentric;
