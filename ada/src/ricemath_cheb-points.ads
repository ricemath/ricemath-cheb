generic
   type Real is digits <>;
package Ricemath_Cheb.Points with SPARK_Mode => Off is
   --  Float arithmetic does not use SPARK.
   type Vector is array (Natural range <>) of Real;

   --  Dimensionless nodes x_j = sin(pi*(2*j+1-n)/(2*n)), in rising order.
   --  Errors: Empty_Slice "out", then Too_Large "out" above Max_Len.
   --  Output does not change on error.
   procedure Chebyshev_Points_First
     (Output : in out Vector; Result : out Error);

   --  Dimensionless nodes sin(pi*(2*j-m)/(2*m)), m = n-1; n=1 gives zero.
   --  Errors and output rules are the same as Chebyshev_Points_First.
   procedure Chebyshev_Points_Second
     (Output : in out Vector; Result : out Error);

   --  Shared node formulas, without checks: 0 <= J < N <= Max_Len.
   --  Units: dimensionless. No errors when the preconditions hold.
   function Point_First (J : Natural; N : Positive) return Real
   with Pre => J < N and then Size_Type (N) <= Max_Len;
   function Point_Second (J : Natural; N : Positive) return Real
   with Pre => J < N and then Size_Type (N) <= Max_Len;
end Ricemath_Cheb.Points;
