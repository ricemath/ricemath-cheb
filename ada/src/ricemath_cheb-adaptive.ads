with Ricemath_Cheb.Transform;

--  Adaptive construction of a Chebyshev series (src/adaptive.rs).
generic
   type Real is digits <>;
   with function F (X : Real) return Real;
package Ricemath_Cheb.Adaptive with SPARK_Mode => Off is
   --  Float arithmetic does not use SPARK.
   package T is new Ricemath_Cheb.Transform (Real);
   subtype Vector is T.Vector;

   --  Sizes n = 17, 33, 65, ... up to min (Coeffs'Length, Max_Len). At each
   --  size: samples of F at the second-kind points mapped onto [A, B],
   --  vscale = max |sample|, th = vscale * max (Tol, 8 sqrt (n) eps). A size
   --  is resolved if every |c_k|, k >= n/2, is at most th. Stops at the
   --  second of two consecutive resolved sizes: Length is one plus the largest
   --  k with |c_k| > th (1 if none), and Coeffs (Length ..) is set to zero.
   --  Units: F takes points of [A, B]; Tol is relative to vscale, 0 < Tol < 1.
   --  Errors, in order, before any call of F: Invalid_Input "tol";
   --  Slice_Too_Short "coeffs" (needed 33); Slice_Too_Short "work" (the
   --  largest size). Then Invalid_Input "f" for a sample that is not finite;
   --  No_Convergence if no pair resolves. Length is 0 on error.
   procedure From_Fn_Adaptive
     (A, B    : Real;
      Tol     : Real;
      Coeffs  : in out Vector;
      Work    : in out Vector;
      Length  : out Natural;
      Result  : out Error);
end Ricemath_Cheb.Adaptive;
