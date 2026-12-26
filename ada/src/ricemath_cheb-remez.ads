with Ricemath_Cheb.Transform;

--  The best polynomial approximation of a function on [A, B] (the Remez method,
--  src/remez.rs). Minimax finds the polynomial of a given degree that makes the largest
--  |p (t) - f (t)| on [A, B] as small as possible. Minimax_Weighted does the same for
--  |w (t) (p (t) - f (t))| with W (t) > 0; w = 1 / |f| gives the relative error.
--  The coefficients are in the Chebyshev convention of the crate:
--  p (t) = sum c_k T_k (x), x = (t - mid) / half. Nothing is allocated.
--  W is the weight of Minimax_Weighted. Minimax never calls W: pass any function.

generic
   type Real is digits <>;
   with function F (X : Real) return Real;
   with function W (X : Real) return Real;
package Ricemath_Cheb.Remez with SPARK_Mode => Off is
   --  Float arithmetic does not use SPARK.
   package T is new Ricemath_Cheb.Transform (Real);
   subtype Vector is T.Vector;

   --  The largest degree that Minimax accepts.
   Max_Degree : constant Natural := 50;

   --  Why the loop stopped: Converged means the largest error is at most
   --  (1 + Tol) |E|; Rounding_Limit means |E| is at the rounding level of w f.
   type Status_Type is (Converged, Rounding_Limit);

   --  Levelled_Error is |E|, a lower bound of the best error. Max_Error is the largest
   --  measured |w (p - f)|, an upper bound. Both are in the units of w f.
   type Minimax_Result is record
      Levelled_Error : Real := 0.0;
      Max_Error      : Real := 0.0;
      Iterations     : Natural := 0;
      Status         : Status_Type := Converged;
   end record;

   --  Tol is finite and greater than 0. Max_Iter is 1 or more.
   type Options is record
      Tol      : Real := 1.0E-3;
      Max_Iter : Natural := 60;
   end record;

   --  Length = 7 (Degree + 2) + 2 values, the least length of Work.
   --  Errors: Too_Large "degree" above Max_Degree (Length is 0).
   procedure Minimax_Work_Len
     (Degree : Natural; Length : out Natural; Result : out Error);

   --  Coeffs (Coeffs'Length = Degree + 1) = the minimax polynomial of F on [A, B].
   --  Units: A, B in the units of t; the errors in the units of F. F must be
   --  continuous on [A, B]. Errors, in order: Too_Large "degree"; Invalid_Input "a",
   --  "b" (not finite, B <= A), "tol", "max_iter"; Length_Mismatch "coeffs";
   --  Slice_Too_Short "work"; then Invalid_Input "f" for a value that is not finite
   --  and No_Convergence when the exchange fails or Max_Iter is reached.
   --  Coeffs does not change on error.
   procedure Minimax
     (A, B    : Real;
      Degree  : Natural;
      Opts    : Options;
      Coeffs  : in out Vector;
      Work    : in out Vector;
      Summary : out Minimax_Result;
      Result  : out Error);

   --  As Minimax, for the weighted error. Invalid_Input "w" for a weight that is not
   --  finite or not greater than 0.
   procedure Minimax_Weighted
     (A, B    : Real;
      Degree  : Natural;
      Opts    : Options;
      Coeffs  : in out Vector;
      Work    : in out Vector;
      Summary : out Minimax_Result;
      Result  : out Error);
end Ricemath_Cheb.Remez;
