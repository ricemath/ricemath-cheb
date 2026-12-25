with Ricemath_Cheb.Calculus;

--  The real roots and the extrema of a Chebyshev series on [A, B] (src/roots.rs).
--  Roots use the eigenvalues of the colleague matrix (Ricemath_Cheb.Eigen).
--  The error is the last parameter: Kind = Ok on success. Output changes only on success.

generic
   type Real is digits <>;
package Ricemath_Cheb.Roots with SPARK_Mode => Off is
   --  Float arithmetic does not use SPARK.
   package K is new Ricemath_Cheb.Calculus (Real);
   package C renames K.C;
   subtype Vector is C.Vector;

   --  The four numbers of Series_Extrema: T_Min, Min, T_Max, Max.
   type Extrema_Array is array (0 .. 3) of Real;

   --  The real roots of the series in [A, B], in rising order, in the units of t.
   --  The degree D is the largest index with |c_k| > epsilon * max |c|. Output
   --  needs at least D entries and Work at least D * D + 2 * D entries. Count is the
   --  number of roots; only Output (Output'First .. Output'First + Count - 1)
   --  is written. A nonzero constant has no roots. A double root has no promise of
   --  accuracy or of count. Errors, in order: "coeffs" (Empty_Slice, Too_Large,
   --  Invalid_Input), Invalid_Input "coeffs" if all are zero, Too_Large "coeffs" if
   --  D > Max_Order, Slice_Too_Short "out", Slice_Too_Short "work", No_Convergence.
   --  The Ada code keeps the matrix on the stack; it checks the length of Work as Rust does.
   procedure Roots
     (A, B   : Real;
      Coeffs : Vector;
      Output : in out Vector;
      Work   : in out Vector;
      Count  : out Size_Type;
      Result : out Error);

   --  [T_Min, Min, T_Max, Max] on [A, B]. The candidates are A, B and the real roots
   --  of the derivative. Equal values keep the smaller t. Work needs at least
   --  N + D * D + 2 * D entries (N = Coeffs'Length). Errors, in order: "coeffs",
   --  Too_Large "coeffs" if D > Max_Order, Slice_Too_Short "work"; the errors of
   --  Roots pass through. A zero series is allowed.
   procedure Series_Extrema
     (A, B    : Real;
      Coeffs  : Vector;
      Work    : in out Vector;
      Extrema : out Extrema_Array;
      Result  : out Error);
end Ricemath_Cheb.Roots;
