--  Eigenvalues of a real upper Hessenberg matrix (src/eigen.rs).

generic
   type Real is digits <>;
package Ricemath_Cheb.Eigen with SPARK_Mode => Off is
   --  Float arithmetic does not use SPARK.
   type Vector is array (Natural range <>) of Real;

   --  Solve det (H - lambda I) = 0 by Francis double-shift QR.
   --  H is row major and is overwritten. Ignore and clear entries below the
   --  first subdiagonal. Re + i Im has the units of H, sorted by Re then Im.
   --  Errors in order: Empty_Slice "h" for N = 0; Too_Large "n" for N > 256;
   --  Length_Mismatch "h", "re", "im"; Invalid_Input "h" for a nonfinite band;
   --  No_Convergence "Francis QR" after 30*N steps. Checks precede all writes.
   procedure Hessenberg_Eigenvalues
     (H      : in out Vector;
      N      : Size_Type;
      Re, Im : in out Vector;
      Result : out Error);
end Ricemath_Cheb.Eigen;
