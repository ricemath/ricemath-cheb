--  The sum and the product of Chebyshev series (src/algebra.rs).
--  Each routine checks its inputs first and changes no output on error.
--  The error is the last parameter: Kind = Ok on success.

generic
   type Real is digits <>;
package Ricemath_Cheb.Algebra with SPARK_Mode => Off is
   --  Float arithmetic does not use SPARK.

   type Vector is array (Natural range <>) of Real;

   --  Out_k = A_k + B_k, the shorter series padded with 0. Units: those of the summed
   --  function. Errors, in order: Empty_Slice, Too_Large, Invalid_Input for "a"
   --  and "b"; Length_Mismatch "out" unless Out'Length = max (A'Length, B'Length).
   procedure Series_Add
     (A, B : Vector; Output : in out Vector; Result : out Error);

   --  The first Output'Length coefficients of the product, by
   --  T_i T_j = (T_(i+j) + T_|i-j|) / 2. Units: product of the units of A and B.
   --  Errors, in order: "a" and "b" as Series_Add; Empty_Slice or Too_Large "out".
   procedure Series_Multiply
     (A, B : Vector; Output : in out Vector; Result : out Error);

   --  Multiplies the series by x = to_unit (t). Output'Length = Coeffs'Length + 1.
   --  Errors: Coeffs (Empty_Slice, Too_Large, Invalid_Input); Length_Mismatch "out".
   procedure Series_Multiply_X
     (Coeffs : Vector; Output : in out Vector; Result : out Error);

   --  Power coefficients (ascending, in x) to Chebyshev coefficients, by Horner steps.
   --  Errors: A as above; Length_Mismatch "out" unless Output'Length = A'Length.
   procedure Series_From_Monomial
     (A : Vector; Output : in out Vector; Result : out Error);

   --  Chebyshev coefficients to ascending power coefficients, by
   --  T_(k+1) = 2 x T_k - T_(k-1). Errors: Coeffs as above; Length_Mismatch "out"
   --  unless Output'Length = Coeffs'Length; Slice_Too_Short "work" unless
   --  Work'Length >= 2 * Coeffs'Length. Work beyond 2n entries is unchanged.
   procedure Series_To_Monomial
     (Coeffs : Vector;
      Output : in out Vector;
      Work   : in out Vector;
      Result : out Error);
end Ricemath_Cheb.Algebra;
