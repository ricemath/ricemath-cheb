generic
   type Real is digits <>;
package Ricemath_Cheb.Eigen with SPARK_Mode => Off is
   --  Float arithmetic does not use SPARK.
   type Vector is array (Natural range <>) of Real;
   --  Solve det (H - lambda I) = 0 by Francis double-shift QR.
   --  Overwrite row-major H; clear entries below its first subdiagonal.
   --  Re + i Im has H units, sorted by Re then Im.
   --  Errors: Empty_Slice "h" (N = 0); Too_Large "n" (N > 256);
   --  Length_Mismatch "h", "re", "im"; Invalid_Input "h" for a nonfinite band;
   --  No_Convergence "Francis QR" after 30*N steps. Checks precede all writes.
   procedure Hessenberg_Eigenvalues
     (H      : in out Vector;
      N      : Size_Type;
      Re, Im : in out Vector;
      Result : out Error);
end Ricemath_Cheb.Eigen;
