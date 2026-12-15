with Ricemath_Cheb.Clenshaw;

--  The derivative and the integrals of a Chebyshev series on [A, B] (src/calculus.rs).
--  Each routine checks its inputs first and changes no output on error.
--  The error is the last parameter: Kind = Ok on success.

generic
   type Real is digits <>;
package Ricemath_Cheb.Calculus with SPARK_Mode => Off is
   --  Float arithmetic does not use SPARK.

   package C is new Ricemath_Cheb.Clenshaw (Real);

   subtype Vector is C.Vector;

   --  Output = coefficients of p', by d_(k-1) = d_(k+1) + 2 k c_k, scaled by 1 / half.
   --  Units: those of p per unit of t. Errors, in order: "coeffs" (Empty_Slice,
   --  Too_Large, Invalid_Input); Length_Mismatch "out" unless Output'Length = N.
   procedure Derivative
     (A, B   : Real;
      Coeffs : Vector;
      Output : in out Vector;
      Result : out Error);

   --  Output = coefficients of the integral that is 0 at A; length N + 1, scaled by
   --  half. Units: those of p times those of t. Errors: "coeffs"; Length_Mismatch "out"
   --  unless Output'Length = N + 1.
   procedure Integral
     (A, B   : Real;
      Coeffs : Vector;
      Output : in out Vector;
      Result : out Error);

   --  Value = the integral over [A, B], half * sum over even k of 2 c_k / (1 - k k).
   --  Errors: "coeffs".
   procedure Definite_Integral
     (A, B   : Real;
      Coeffs : Vector;
      Value  : in out Real;
      Result : out Error);

   --  Value = p' (T), by the backward recurrence, divided by half. Errors: "coeffs";
   --  Invalid_Input "t".
   procedure Derivative_At
     (A, B   : Real;
      Coeffs : Vector;
      T      : Real;
      Value  : in out Real;
      Result : out Error);

   --  Output = coefficients of the M-th derivative; all 0 if M >= N. Errors: "coeffs";
   --  Length_Mismatch "out" unless Output'Length = N.
   procedure Derivative_N
     (A, B   : Real;
      Coeffs : Vector;
      M      : Size_Type;
      Output : in out Vector;
      Result : out Error);

   --  Value = the integral of p from U to V. Errors: "coeffs"; Invalid_Input "u" and "v".
   procedure Integral_Between
     (A, B   : Real;
      Coeffs : Vector;
      U, V   : Real;
      Value  : in out Real;
      Result : out Error);

   --  Output = Clenshaw-Curtis weights for the nodes cos (j pi / (n - 1)), n = Output'Length.
   --  They sum to 2 on [-1, 1]. Errors: Empty_Slice, Too_Large "out".
   procedure Clenshaw_Curtis_Weights
     (Output : in out Vector; Result : out Error);

   --  Output = Fejer first-rule weights for the nodes cos ((2 j + 1) pi / (2 n)).
   --  Errors: Empty_Slice, Too_Large "out".
   procedure Fejer_Weights (Output : in out Vector; Result : out Error);
end Ricemath_Cheb.Calculus;
